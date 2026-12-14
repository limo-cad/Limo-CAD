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
    })
}

pub(super) struct Fit {
    room: [f64; 2],
    difference: f64,
    limit: f64,
    goal: f64,
}

impl Holes {
    pub(super) fn check(self, inputs: [Option<f64>; 3]) -> Result<Fit, &'static str> {
        let [pin, spacing, gap] = inputs;
        let d = pin
            .filter(|v| *v > 0.)
            .ok_or("Enter one diameter for both pins.")?;
        let pitch = spacing
            .filter(|v| *v >= d)
            .ok_or("Set pin centres at least one pin diameter apart.")?;
        let goal = gap.ok_or("Use 0 or a positive side gap.")?;
        let [a, b] = self.radii.map(|r| r - d / 2.);
        let difference = (self.spacing - pitch).abs();
        // At side gap g, the two centre offsets can share a pitch
        // mismatch up to (a-g)+(b-g). Each allowance must also be ≥ 0.
        let limit = a.min(b).min((a + b - difference) / 2.);
        Ok(Fit {
            room: [a, b],
            difference,
            limit,
            goal,
        })
    }
}

impl Fit {
    pub(super) fn explain(self) -> (String, &'static str) {
        let [a, b] = self.room;
        let gap = if self.limit.abs() < 1e-9 {
            0.
        } else {
            self.limit
        };
        let diff = if self.difference < 1e-9 {
            0.
        } else {
            self.difference
        };
        let text = format!(
            "Radial room   {} and {}\nSpacing error   {}\nBest side gap   {} mm",
            number(a),
            number(b),
            number(diff),
            number(gap)
        );
        let tip = if a.min(b) < -1e-9 {
            "A pin is wider than a hole. Moving the pair cannot solve that."
        } else if gap < 0. {
            "Overlap even if the pins share the error. Bring the two spacings closer together."
        } else if gap + 1e-9 < self.goal {
            "The pair misses your side gap. Shift alone cannot fix it. Try a smaller pin."
        } else if gap == 0. {
            "At best a pin touches. There is no spare room to slide."
        } else if (gap - self.goal).abs() < 1e-9 {
            "Just meets your gap. No margin. Check the real position in Assembly → Inspect."
        } else {
            "Possible if both pins can shift together. Check the actual pose in Assembly → Inspect."
        };
        (text, tip)
    }
}
