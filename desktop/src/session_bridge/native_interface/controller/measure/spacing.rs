//! Nominal fit for a rigid pair translated together in the plane of two
//! circular through holes. Check current pose and all other faces in Inspect.
use super::{
    channel, native_viewport, number, Channel, DVec3, MeasurementSelection, MeasurementTarget,
    World,
};

#[derive(Clone, Copy)]
pub(super) struct Holes {
    pub(super) spacing: f64,
    pub(super) radii: [f64; 2],
    first: DVec3,
    along: DVec3,
    across: DVec3,
}

const PICK: &str = "Pick two different round openings on one flat side of the same part. Use Back to change a pick.";
const WALL: &str = "I need two straight through holes. A post, slot or floor changes the problem. Check one rim at a time.";

pub(super) fn inspect(
    world: &World,
    picks: &[MeasurementSelection],
) -> Result<Holes, &'static str> {
    let [a, b] = picks else {
        return Err(PICK);
    };
    if a.body_id != b.body_id || a.occurrence_id != b.occurrence_id {
        return Err(PICK);
    }
    let scene = native_viewport::interface_geometry(world).scene;
    if !scene.errors.is_empty() {
        return Err("Repair the failed feature first, then measure both openings again.");
    }
    let body = scene
        .bodies
        .iter()
        .find(|body| body.id == a.body_id)
        .ok_or(PICK)?;
    let rim = |pick: &MeasurementSelection| {
        let MeasurementTarget::Edge { edge_id } = pick.target else {
            return Err(PICK);
        };
        let edge = body
            .edges
            .iter()
            .find(|edge| edge.id == edge_id)
            .ok_or(PICK)?;
        if !matches!(channel(body, edge), Some(Channel::Exit(_))) {
            return Err(WALL);
        }
        let c = edge.circle.as_ref().ok_or(WALL)?;
        let p = DVec3::new(c.center.x, c.center.y, c.center.z);
        let n = DVec3::new(c.normal.x, c.normal.y, c.normal.z)
            .try_normalize()
            .ok_or(WALL)?;
        Ok((p, n, c.radius))
    };
    let (p, n, left) = rim(a)?;
    let (q, m, right) = rim(b)?;
    let delta = q - p;
    let spacing = delta.length();
    if ![spacing, left, right]
        .into_iter()
        .all(|v| v.is_finite() && v > 0.)
        || spacing <= left + right
        || delta.dot(n).abs() > 1e-6
        || n.cross(m).length() > 1e-6
    {
        return Err(PICK);
    }
    Ok(Holes {
        spacing,
        radii: [left, right],
        first: p,
        along: delta / spacing,
        across: n.cross(delta).normalize(),
    })
}

pub(super) struct Fit {
    holes: Holes,
    radius: f64,
    pitch: f64,
    shift: f64,
    gap: f64,
    goal: f64,
    fixed: bool,
}

/// Signed motion from the first centre and the smallest resulting side gap.
/// Callers supply two separate circles and a valid pair of parallel pins.
pub(crate) fn pair_position(
    radii: [f64; 2],
    spacing: f64,
    d: f64,
    pitch: f64,
    fixed: bool,
) -> (f64, f64) {
    let [a, b] = radii.map(|r| r - d / 2.);
    let error = spacing - pitch;
    // Starting with pin 1 centred, moving by t in the direction of
    // the mismatch leaves gaps a-t and b-(|error|-t). Equalise if
    // possible, otherwise centre the pin in the tighter hole.
    let t = if fixed {
        0.
    } else {
        ((a - b + error.abs()) / 2.).clamp(0., error.abs())
    };
    let gap = (a - t).min(b - (error.abs() - t));
    (t.copysign(error), gap)
}

impl Holes {
    pub(super) fn frame(&self) -> [DVec3; 3] {
        [
            self.first,
            self.first + self.spacing * self.along,
            self.along.cross(self.across),
        ]
    }
    pub(super) fn check(self, inputs: [Option<f64>; 3], fixed: bool) -> Result<Fit, &'static str> {
        let [pin, spacing, gap] = inputs;
        let d = pin
            .filter(|v| *v > 0.)
            .ok_or("Enter one diameter for both pins.")?;
        let pitch = spacing
            .filter(|v| *v >= d)
            .ok_or("Set pin centres at least one pin diameter apart.")?;
        let goal = gap.ok_or("Use 0 or a positive side gap.")?;
        let (shift, gap) = pair_position(self.radii, self.spacing, d, pitch, fixed);
        Ok(Fit {
            holes: self,
            radius: d / 2.,
            pitch,
            shift,
            gap,
            goal,
            fixed,
        })
    }
}

impl Fit {
    pub(super) fn explain(&self) -> (String, &'static str) {
        let gap = if self.gap.abs() < 1e-9 { 0. } else { self.gap };
        let diff = (self.holes.spacing - self.pitch).abs();
        let direction = if self.shift.is_sign_negative() {
            "away from"
        } else {
            "toward"
        };
        let position = if self.fixed {
            "Pin 1 held at centre".into()
        } else if self.shift.abs() < 1e-9 {
            "Keep pin 1 centred".into()
        } else {
            format!("Pin 1 · {} mm {direction} #2", number(self.shift.abs()))
        };
        let label = if self.fixed {
            "Side gap"
        } else {
            "Best side gap"
        };
        let text = format!(
            "Spacing error   {} mm\n{position}\n{label}   {} mm",
            number(if diff < 1e-9 { 0. } else { diff }),
            number(gap)
        );
        let tip = if self.holes.radii.iter().any(|r| *r < self.radius - 1e-9) {
            "A pin is wider than a hole. Moving the pair cannot solve that."
        } else if gap < 0. && self.fixed {
            "Pin 2 overlaps the wall. Try Share to let both pins shift."
        } else if gap < 0. {
            "Overlap even after shifting. Bring the spacings closer together."
        } else if gap == 0. {
            "A pin touches the wall. No room for a coating or a printing error."
        } else if gap + 1e-9 < self.goal && self.fixed {
            "Short of your gap. Can sharing the error help?"
        } else if gap + 1e-9 < self.goal {
            "Short of your gap even after shifting. Try a smaller pin."
        } else if (gap - self.goal).abs() < 1e-9 {
            "Exactly at your limit. Inspect flags equality too."
        } else {
            "Room to spare here. Check the actual pose in Assembly → Inspect."
        };
        (text, tip)
    }

    // Project the nominal pins in the picked plane. This is a proposal,
    // independent of any actual occurrence or interference result.
    pub(super) fn draw(
        &self,
        at: impl Fn(DVec3) -> super::Vec3,
        line: &mut impl FnMut(super::Vec3, super::Vec3, [f32; 4], Option<String>),
    ) {
        let h = self.holes;
        let first = h.first + h.along * self.shift;
        let second = first + h.along * self.pitch;
        let ink = [1., 0.19, 0.67, 1.];
        line(
            at(first),
            at(second),
            ink,
            Some(format!("Trial pins · {} mm", number(self.pitch))),
        );
        for centre in [first, second] {
            let point = |i: usize| {
                let (sin, cos) = (std::f64::consts::TAU * i as f64 / 64.).sin_cos();
                at(centre + (h.along * cos + h.across * sin) * self.radius)
            };
            let mut from = point(0);
            for i in 1..=64 {
                let to = point(i);
                line(from, to, ink, None);
                from = to;
            }
        }
    }
}
