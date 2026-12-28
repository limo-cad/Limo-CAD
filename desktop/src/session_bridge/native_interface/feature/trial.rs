//! Rehearse a history edit on a separate engine. Keep the input stage, live
//! model, selection and Undo stack untouched, even on a rejected rebuild.
use super::super::controller::measure::{self, fit_number as size};
use super::super::controller::{body_appearance::MassReading, print_intent, worker};
use super::*;
use bevy::math::{DQuat, DVec3};
use limo_cad_occt::measurement::{MeasurementRequest, MeasurementSelection, MeasurementTarget};
use std::collections::BTreeMap;

/// Only numeric observations leave the feature panel. In particular, no
/// design names, text fields or kernel messages become Annie's speech.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub(crate) enum Rebuild {
    Predict,
    FixField,
    Stopped,
    EmptyHole,
    MissedHole,
    Unsolved,
    Unknown,
    Same,
    AddedBlock {
        body: u64,
        spans: [f64; 3],
    },
    FaceLevels {
        axis: char,
        from: [f64; 2],
        to: [f64; 2],
    },
    Passage {
        from: f64,
        to: f64,
        diameter: f64,
        was_open: bool,
        open: bool,
    },
    Post {
        before: f64,
        after: f64,
        near: f64,
        tight: f64,
    },
    PostUnknown,
    GapUnknown,
    GapRule {
        diameter: f64,
        tight: f64,
        loose: f64,
        misses: (bool, bool),
        through: bool,
    },
    MovedBore {
        axis: char,
        from: f64,
        to: f64,
        diameter: f64,
    },
    Margin {
        from: f64,
        to: f64,
        diameter: f64,
    },
    Material {
        from: f64,
        to: f64,
    },
    Shift {
        body: u64,
        axis: char,
        delta: f64,
    },
    Span {
        body: u64,
        axis: char,
        from: f64,
        to: f64,
    },
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct EditReading {
    pub rebuild: Rebuild,
    pub contact: Option<Contact>,
    pub mass: Option<MassReading>,
    pub band: Option<print_intent::BandChange>,
    editor: u64,
    generation: u64,
}

pub(crate) fn edit_question(
    world: &World,
    owner: &DocumentContext,
    revision: u64,
) -> Option<EditReading> {
    let e = world.get_resource::<NativeFeature>()?.editor.as_ref()?;
    if e.stage.is_none()
        || !e.form.is_feature_edit()
        || e.form.is_busy()
        || e.snapshot.receipt.owner != *owner
        || e.snapshot.receipt.revision != revision
        || e.preview_revision != native_viewport::interface_preview_revision(world)
    {
        return None;
    }
    let answer = |rebuild, result: Option<&Comparison>| {
        Some(EditReading {
            rebuild,
            contact: result.and_then(|r| r.contact),
            mass: result.and_then(|r| r.mass),
            band: result.and_then(|r| r.band),
            editor: e.id,
            generation: e.form.edit_generation(),
        })
    };
    if let Some(t) = e
        .trial
        .as_ref()
        .filter(|t| t.generation == e.form.edit_generation())
    {
        return answer(t.reading, t.result.as_deref());
    }
    answer(
        if e.form.engine_error() == Some(editing::EMPTY_HOLE)
            || e.interaction_error.as_deref() == Some(editing::EMPTY_HOLE)
        {
            Rebuild::EmptyHole
        } else if e.form.engine_error() == Some(editing::MISSED_HOLE)
            || e.interaction_error.as_deref() == Some(editing::MISSED_HOLE)
        {
            Rebuild::MissedHole
        } else if e.form.engine_error().is_some() || e.interaction_error.is_some() {
            Rebuild::FixField
        } else {
            Rebuild::Predict
        },
        None,
    )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum View {
    Input,
    Original,
    Trial,
}

pub(super) struct Trial {
    reading: Rebuild,
    generation: u64,
    lines: Vec<String>,
    // Share only an immutable display snapshot. The second engine is dropped
    // on the worker before the result can be selected in the editor.
    result: Option<Arc<Comparison>>,
    showing: View,
}

impl Editor {
    pub(super) fn comparing(&self) -> bool {
        self.trial
            .as_ref()
            .is_some_and(|t| t.showing != View::Input)
    }
    pub(super) fn compares_end(&self) -> bool {
        self.trial_views().is_some()
            && self
                .trial
                .as_ref()
                .is_some_and(|t| matches!(t.reading, Rebuild::Passage { .. }))
    }
    pub(super) fn compares_band(&self) -> bool {
        self.trial_views().is_some()
            && self
                .trial
                .as_ref()
                .and_then(|t| t.result.as_ref())
                .is_some_and(|r| r.band.is_some())
    }
    pub(super) fn compares_block(&self) -> bool {
        self.trial_views().is_some()
            && self
                .trial
                .as_ref()
                .is_some_and(|t| matches!(t.reading, Rebuild::AddedBlock { .. }))
    }
    pub(super) fn compares_levels(&self) -> bool {
        self.trial_views().is_some()
            && self
                .trial
                .as_ref()
                .is_some_and(|t| matches!(t.reading, Rebuild::FaceLevels { .. }))
    }
    pub(super) fn displayed_end(&self) -> Option<String> {
        if let Some([a, b]) = self.trial.as_ref()?.result.as_ref()?.posts {
            let (view, m) = match self.trial_views()? {
                View::Original => ("Original", a),
                View::Trial => ("Trial", b),
                View::Input => return None,
            };
            return Some(format!("{view} · Offset {} mm", size(m.offset)));
        }
        if let Rebuild::AddedBlock { body, spans } = self.trial.as_ref()?.reading {
            let [x, y, z] = spans.map(mm);
            return match self.trial_views()? {
                View::Original => Some(format!("Original · No B{body}")),
                View::Trial => Some(format!("B{body} · {x} × {y} × {z} mm")),
                View::Input => None,
            };
        }
        if let Rebuild::FaceLevels { from, to, .. } = self.trial.as_ref()?.reading {
            let (view, [a, b]) = match self.trial_views()? {
                View::Original => ("Original", from),
                View::Trial => ("Trial", to),
                View::Input => return None,
            };
            return Some(format!("{view} · Planes {} mm apart", mm(b - a)));
        }
        let Rebuild::Passage {
            from,
            to,
            open,
            was_open,
            ..
        } = self.trial.as_ref()?.reading
        else {
            return None;
        };
        let (name, depth, exit) = match self.trial_views()? {
            View::Original => ("Original", from, was_open),
            View::Trial => ("Trial", to, open),
            View::Input => return None,
        };
        let end = if exit { "Exit at" } else { "Floor at" };
        Some(format!("{name} · {end} {} mm", mm(depth)))
    }
    pub(super) fn displayed_strip(&self) -> Option<f64> {
        let t = self.trial.as_ref()?;
        let views = t.result.as_ref()?;
        let reading = match self.trial_views()? {
            View::Original => views.original_strip?,
            View::Trial => views.trial_strip?,
            View::Input => return None,
        };
        Some(reading.width)
    }
    pub(super) fn rejected_cut(&self) -> bool {
        self.trial.as_ref().is_some_and(|t| {
            t.generation == self.form.edit_generation()
                && matches!(t.reading, Rebuild::MissedHole | Rebuild::EmptyHole)
        })
    }
    pub(super) fn trial_views(&self) -> Option<View> {
        self.trial
            .as_ref()
            .filter(|t| t.generation == self.form.edit_generation() && t.result.is_some())
            .map(|t| t.showing)
    }
    pub(super) fn trial_lines(&self) -> Option<&[String]> {
        self.trial
            .as_ref()
            .filter(|t| t.generation == self.form.edit_generation())
            .map(|t| t.lines.as_slice())
    }
}

type Place = (u64, Option<u64>);
type Bounds = [DVec3; 2];

/// Use displayed positions, including rotated and repeated parts. A box is
/// approximate and cannot certify a fit, a hole, or the rest of a motion.
fn bounds(frame: &ViewportModel) -> Option<BTreeMap<Place, Bounds>> {
    let mut boxes = BTreeMap::new();
    for body in &frame.document.scene.bodies {
        if body.mesh.positions.is_empty() || !body.display_warnings.is_empty() {
            return None;
        }
        let mut add = |id, translation: [f64; 3], rotation: [f64; 4]| {
            let spin = DQuat::from_array(rotation).normalize();
            let offset = DVec3::from_array(translation);
            let mut lo = DVec3::splat(f64::INFINITY);
            let mut hi = -lo;
            for p in body.mesh.positions.as_chunks::<3>().0 {
                let p = spin * DVec3::from_array(p.map(f64::from)) + offset;
                if !p.is_finite() {
                    return None;
                }
                lo = lo.min(p);
                hi = hi.max(p);
            }
            boxes.insert((body.id.0, id), [lo, hi]);
            Some(())
        };
        let mut placed = false;
        for pose in frame
            .instance_body_poses
            .iter()
            .filter(|p| p.body_id == body.id)
        {
            placed = true;
            add(Some(pose.occurrence_id.0), pose.translation, pose.rotation)?;
        }
        if !placed {
            if let Some(pose) = frame.body_poses.iter().find(|p| p.body_id == body.id) {
                add(None, pose.translation, pose.rotation)?;
            } else {
                add(None, [0.; 3], [0., 0., 0., 1.])?;
            }
        }
    }
    Some(boxes)
}

pub(crate) fn mm(n: f64) -> String {
    if n.abs() < 0.0005 {
        return "0".into();
    }
    format!("{n:.3}")
        .trim_end_matches('0')
        .trim_end_matches('.')
        .to_owned()
}

// One body, one copy. Measure the solid itself to catch an internal
// detail even when all six outside limits stay the same.
fn volume(engine: &AppState, frame: &ViewportModel) -> Option<f64> {
    let [body] = frame.document.scene.bodies.as_slice() else {
        return None;
    };
    let occurrence_id = match frame.instance_body_poses.as_slice() {
        [p] if p.visible && p.body_id == body.id => Some(p.occurrence_id.0),
        [] => None,
        _ => return None,
    };
    body_volume(engine, body.id, occurrence_id)
}

pub(super) fn body_volume(
    engine: &AppState,
    body_id: BodyId,
    occurrence_id: Option<u64>,
) -> Option<f64> {
    let request = MeasurementRequest {
        selections: vec![MeasurementSelection {
            body_id,
            occurrence_id,
            target: MeasurementTarget::Body,
        }],
    };
    let v = engine
        .prepare_measurement_review(&request)
        .ok()?
        .inspect()
        .ok()?
        .report()
        .selections
        .first()?
        .volume?;
    (v.is_finite() && v > 0.).then_some(v)
}

// The same result drives the trial readout, the viewport and Ask here.
// Never infer contact from an outline, a saved exercise or a rounded gap.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Contact {
    Overlap,
    Apart(f64),
    Touch(Option<f64>),
    Patch(Seat),
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Seat {
    x: [f64; 2],
    y: [f64; 2],
    z: f64,
    // Center of the upper part's contacting face, not its center of mass.
    middle: [f64; 2],
}

impl Seat {
    pub(crate) fn area(self) -> f64 {
        (self.x[1] - self.x[0]) * (self.y[1] - self.y[0])
    }

    // Pick the direction in which the middle is closest to (or past) a rim.
    pub(crate) fn section(self) -> (char, [f64; 2], f64) {
        let [x, y] = self.middle;
        let margin = |[lo, hi]: [f64; 2], m: f64| (m - lo).min(hi - m);
        if margin(self.x, x) < margin(self.y, y) {
            ('X', self.x, x)
        } else {
            ('Y', self.y, y)
        }
    }

    fn outline(self) -> impl Iterator<Item = native_viewport::ViewportMeasurementLine> {
        let [a, b] = self.x;
        let [c, d] = self.y;
        let corners = [[a, c], [b, c], [b, d], [a, d], [a, c]];
        corners
            .into_iter()
            .zip(corners.into_iter().skip(1))
            .filter_map(move |([x, y], [u, v])| {
                let points = [x, y, self.z, u, v, self.z].map(|s| s as f32);
                points.iter().all(|v| v.is_finite()).then_some(
                    native_viewport::ViewportMeasurementLine {
                        points,
                        color: [1., 0.50, 0.04, 1.],
                        label: None,
                    },
                )
            })
    }
}

impl Contact {
    fn readout(self) -> Vec<String> {
        let mut lines = vec![match self {
            Self::Overlap => "Between solids · overlap".into(),
            Self::Apart(gap) => format!("Between solids · {} mm", size(gap)),
            _ => "Between solids · zero gap".into(),
        }];
        let area = match self {
            Self::Touch(Some(area)) => area,
            Self::Patch(seat) => seat.area(),
            _ => return lines,
        };
        lines.push(format!("Horizontal contact · {} mm²", size(area)));
        if let Self::Patch(seat) = self {
            let (axis, [lo, hi], _) = seat.section();
            lines.push(format!("Contact · {axis} {} to {} mm", size(lo), size(hi)));
        }
        lines
    }
}

struct Comparison {
    after: ViewportModel,
    contact: Option<Contact>,
    mass: Option<MassReading>,
    band: Option<print_intent::BandChange>,
    original_strip: Option<Strip>,
    trial_strip: Option<Strip>,
    posts: Option<[measure::PostMargin; 2]>,
}

// Only after the kernel has found zero clearance without interference at
// the two source placements. A line of contact has zero area. Keep the
// choice of horizontal explicit: this says nothing about load or friction.
fn horizontal_contact(a: &limo_cad_solid::BodyDto, b: &limo_cad_solid::BodyDto) -> Option<Contact> {
    struct Patch {
        z: f64,
        up: bool,
        x: [f64; 2],
        y: [f64; 2],
    }
    fn patches(body: &limo_cad_solid::BodyDto) -> Option<Vec<Patch>> {
        if !body.display_warnings.is_empty() || body.faces.len() > 128 {
            return None;
        }
        let mut patches = Vec::new();
        for face in &body.faces {
            let plane = face.plane?;
            if !plane
                .origin
                .iter()
                .chain(&plane.normal)
                .all(|v| v.is_finite())
            {
                return None;
            }
            if plane.normal[2].abs() < 1e-10 {
                continue;
            }
            let sig = face.signature.as_ref()?;
            if face.outer_shell != Some(true)
                || sig.wire_count != 1
                || sig.edge_count != 4
                || face.edge_keys.len() != 4
                || plane.normal[0].abs() > 1e-10
                || plane.normal[1].abs() > 1e-10
            {
                return None;
            }
            // Each boundary is the intersection of two known planes. Do
            // not infer a straight edge or its position from display samples.
            let mut bounds = [Vec::new(), Vec::new()];
            for key in &face.edge_keys {
                let mut sides = body
                    .faces
                    .iter()
                    .filter(|f| f.id != face.id && f.edge_keys.contains(key));
                let wall = sides.next()?.plane?;
                if sides.next().is_some() {
                    return None;
                }
                let i = usize::from(wall.normal[1].abs() > 0.5);
                if wall.normal[1 - i].abs() > 1e-10 || wall.normal[2].abs() > 1e-10 {
                    return None;
                }
                bounds[i].push(wall.origin[i]);
            }
            let [mut xs, mut ys] = bounds;
            xs.sort_by(f64::total_cmp);
            ys.sort_by(f64::total_cmp);
            let ([x0, x1], [y0, y1]) = (xs.as_slice(), ys.as_slice()) else {
                return None;
            };
            let area = (x1 - x0) * (y1 - y0);
            if !area.is_finite()
                || area <= 0.
                || (sig.area - area).abs() > 1e-7 * area
                || !sig.area.is_finite()
            {
                return None;
            }
            patches.push(Patch {
                z: plane.origin[2],
                up: plane.normal[2] > 0.,
                x: [*x0, *x1],
                y: [*y0, *y1],
            });
        }
        (!patches.is_empty()).then_some(patches)
    }
    let intersect = |a: [f64; 2], b: [f64; 2]| [a[0].max(b[0]), a[1].min(b[1])];
    let left = patches(a)?;
    let right = patches(b)?;
    let mut seats = Vec::new();
    for l in left {
        for r in &right {
            if l.up == r.up || (l.z - r.z).abs() >= 1e-9 {
                continue;
            }
            let x = intersect(l.x, r.x);
            let y = intersect(l.y, r.y);
            if x[1] > x[0] && y[1] > y[0] {
                let bottom = if l.up { r } else { &l };
                seats.push(Seat {
                    x,
                    y,
                    z: l.z,
                    middle: [bottom.x, bottom.y].map(|[a, b]| a.midpoint(b)),
                });
            }
        }
    }
    Some(match seats.as_slice() {
        [seat] => Contact::Patch(*seat),
        _ => Contact::Touch(Some(seats.into_iter().map(Seat::area).sum())),
    })
}

// A pair check belongs to the fully rebuilt document, including downstream
// moves. Hidden, repeated or unsolved instances need an explicit pick instead.
fn placed_gap(engine: &AppState, view: &ViewportModel) -> Option<Contact> {
    let [a, b] = view.document.scene.bodies.as_slice() else {
        return None;
    };
    let review = engine
        .prepare_placed_pair_review([a.id, b.id])
        .ok()?
        .inspect()
        .ok()?;
    engine.validate_interference_review(&review).ok()?;
    let report = review.report();
    let [p] = report.pairs.as_slice() else {
        return None;
    };
    if !review.pair_at_source() || !report.exact || !p.minimum_clearance_mm.is_finite() {
        return None;
    }
    Some(if p.interfering {
        Contact::Overlap
    } else if p.minimum_clearance_mm <= 0. {
        horizontal_contact(a, b).unwrap_or(Contact::Touch(None))
    } else {
        Contact::Apart(p.minimum_clearance_mm)
    })
}

// Size hole describes a proposed diameter. A rebuild measures the actual
// completed passage, which may differ after the rest of the history runs.
fn gap_comparison(
    goal: measure::HoleGoal,
    before: &ViewportModel,
    after: &ViewportModel,
    lines: &mut Vec<String>,
) -> Rebuild {
    let check = || {
        use super::super::controller::single_bore;
        let a = &before.document.scene;
        let b = &after.document.scene;
        let from = single_bore(a)?;
        let to = single_bore(b)?;
        if a.bodies[0].id != b.bodies[0].id {
            return None;
        }
        let sizes = goal.check(a.bodies[0].id, from.diameter, to.diameter)?;
        Some((to, sizes))
    };
    let Some((bore, sizes)) = check() else {
        lines.insert(
            1,
            "Gap unverified · Measure one clear opening again.".into(),
        );
        return Rebuild::GapUnknown;
    };
    let [tight, loose] = sizes.after;
    let verdict = match sizes.misses {
        (true, true) => "Misses both ends",
        (true, false) => "Too tight",
        (false, true) => "Too loose",
        _ => "Both limits met",
    };
    let end = if bore.through { "Exit" } else { "Floor" };
    lines.splice(
        1..1,
        [
            format!(
                "{verdict} · {} to {} mm required",
                size(goal.low),
                size(goal.high)
            ),
            format!(
                "Hole Ø {} planned · {} rebuilt",
                size(goal.requested),
                size(bore.diameter)
            ),
            format!(
                "Total gaps (mm) · {} … {} → {} … {}",
                size(sizes.before[0]),
                size(sizes.before[1]),
                size(tight),
                size(loose)
            ),
            format!(
                "Pin Ø {} ±{} · Hole ±{} mm",
                size(goal.pin),
                size(goal.pin_tol),
                size(goal.tolerance)
            ),
            format!("{end} at {} mm · Check depth too", size(bore.depth)),
        ],
    );
    Rebuild::GapRule {
        diameter: bore.diameter,
        tight,
        loose,
        misses: sizes.misses,
        through: bore.through,
    }
}

fn post_comparison(
    goal: measure::PostGoal,
    before: &ViewportModel,
    after: &ViewportModel,
    lines: &mut Vec<String>,
    reading: &mut Rebuild,
) -> Option<[measure::PostMargin; 2]> {
    let (Some(a), Some(b)) = (goal.recheck(before, true), goal.recheck(after, false)) else {
        lines.insert(
            1,
            "Post unverified · Pick one through hole again in Measure.".into(),
        );
        *reading = Rebuild::PostUnknown;
        return None;
    };
    let outcome = |d: f64| {
        if d < 0. {
            format!("short {} mm", size(-d))
        } else if d == 0. {
            "touching".to_owned()
        } else {
            format!("{} mm free", size(d))
        }
    };
    let mut summary = vec![
        format!(
            "Pink post Ø{} · X {} Y {} mm",
            size(b.pin),
            size(b.axis.x),
            size(b.axis.y)
        ),
        format!("Trial rim · {}", outcome(b.near)),
        format!("Original · {}", outcome(a.near)),
        format!("Trial hole · X {} Y {} mm", size(b.rim.x), size(b.rim.y)),
    ];
    if b.tight != b.near {
        summary.insert(2, format!("Tight sizes · {}", outcome(b.tight)));
    }
    lines.splice(1..1, summary);
    *reading = Rebuild::Post {
        before: a.offset,
        after: b.offset,
        near: b.near,
        tight: b.tight,
    };
    Some([a, b])
}

#[derive(Clone, Copy)]
struct Strip {
    width: f64,
    diameter: f64,
    ends: [Option<[[f64; 3]; 2]>; 2],
}
impl Strip {
    fn marks(self) -> impl Iterator<Item = native_viewport::ViewportMeasurementLine> {
        self.ends.into_iter().flatten().filter_map(|[a, b]| {
            let points = [a[0], a[1], a[2], b[0], b[1], b[2]].map(|v| v as f32);
            points.iter().all(|v| v.is_finite()).then_some(
                native_viewport::ViewportMeasurementLine {
                    points,
                    color: [1., 0.78, 0.12, 1.],
                    label: None,
                },
            )
        })
    }
}

// A single cylindrical passage and four side walls. Ask the same kernel
// as Measure about the bounded faces, never substitute a mesh or a box.
fn margin(engine: &AppState, frame: &ViewportModel) -> Option<Strip> {
    let [body] = frame.document.scene.bodies.as_slice() else {
        return None;
    };
    if body.faces.len() != 7
        || body
            .faces
            .iter()
            .filter(|f| f.planar_inner_ring_edge_keys.len() == 1)
            .count()
            != 2
    {
        return None;
    }
    let bore = body.faces.iter().find(|f| f.cylinder.is_some())?;
    let cyl = bore.cylinder.as_ref()?;
    let axis = DVec3::new(cyl.axis.x, cyl.axis.y, cyl.axis.z);
    let occurrence_id = match frame.instance_body_poses.as_slice() {
        [p] if p.visible && p.body_id == body.id => Some(p.occurrence_id.0),
        [] => None,
        _ => return None,
    };
    let pick = |face_id| MeasurementSelection {
        body_id: body.id,
        occurrence_id,
        target: MeasurementTarget::Face { face_id },
    };
    let mut sides = 0;
    let mut nearest = f64::INFINITY;
    let mut wall = None;
    for face in &body.faces {
        let Some(plane) = &face.plane else { continue };
        if DVec3::from_array(plane.normal).dot(axis).abs() > 1e-7 {
            continue;
        }
        let request = MeasurementRequest {
            selections: vec![pick(bore.id), pick(face.id)],
        };
        let inspection = engine
            .prepare_measurement_review(&request)
            .ok()?
            .inspect()
            .ok()?;
        let report = inspection.report();
        let d = report.distance?;
        if !d.is_finite() || d < 0. {
            return None;
        }
        if d < nearest {
            wall = Some(face.id);
            nearest = d;
        }
        sides += 1;
    }
    if sides != 4 {
        return None;
    }
    // A cylindrical face has a whole family of witnesses. A solver may
    // choose the far end or a point inside the plate. Measure each actual
    // rim against the chosen wall and keep only equally short witnesses.
    let side = wall?;
    let mut ends = [None; 2];
    for (slot, key) in ends.iter_mut().zip(
        body.faces
            .iter()
            .flat_map(|f| &f.planar_inner_ring_edge_keys),
    ) {
        let Some(edge) = body.edges.iter().find(|e| &e.key == key) else {
            continue;
        };
        let rim = MeasurementSelection {
            body_id: body.id,
            occurrence_id,
            target: MeasurementTarget::Edge { edge_id: edge.id },
        };
        let request = MeasurementRequest {
            selections: vec![rim, pick(side)],
        };
        let Ok(review) = engine.prepare_measurement_review(&request) else {
            continue;
        };
        let Ok(check) = review.inspect() else {
            continue;
        };
        let result = check.report();
        if result.distance.is_some_and(|d| (nearest - d).abs() < 1e-6) {
            *slot = result.closest_points;
        }
    }
    Some(Strip {
        width: nearest,
        diameter: 2. * cyl.radius,
        ends,
    })
}

// A successful edit can cap a Through All cut. Only compare one placed
// solid and the same bore size. The test for an exit uses exact topology.
fn passage_change(before: &ViewportModel, after: &ViewportModel) -> Option<Rebuild> {
    use super::super::controller::single_bore;
    let old = single_bore(&before.document.scene)?;
    let new = single_bore(&after.document.scene)?;
    if (old.diameter - new.diameter).abs() > 1e-6
        || old.through == new.through && mm(old.depth) == mm(new.depth)
    {
        return None;
    }
    Some(Rebuild::Passage {
        from: old.depth,
        to: new.depth,
        diameter: new.diameter,
        was_open: old.through,
        open: new.through,
    })
}

pub(crate) fn plane_pair(faces: &[limo_cad_solid::FaceDto], i: usize) -> Option<[f64; 2]> {
    let mut positions = faces.iter().filter_map(|f| {
        let p = f.plane?;
        let n = DVec3::from_array(p.normal);
        (n.is_finite() && (n.abs() - DVec3::AXES[i]).length() < 1e-9 && p.origin[i].is_finite())
            .then_some(p.origin[i])
    });
    let a = positions.next()?;
    let b = positions.next()?;
    (positions.next().is_none() && mm(a) != mm(b)).then_some([a.min(b), a.max(b)])
}

// One new body with three unambiguous face pairs. Use the part planes,
// even if the camera or a placed occurrence turns. Other solids may also
// have changed. Don't infer that the original work survived from a count.
fn added_block(before: &ViewportModel, after: &ViewportModel) -> Option<Rebuild> {
    let old = &before.document.scene.bodies;
    let new = &after.document.scene.bodies;
    if new.len() != old.len() + 1 {
        return None;
    }
    let ids: std::collections::HashSet<_> = old.iter().map(|b| b.id).collect();
    let mut added = new.iter().filter(|b| !ids.contains(&b.id));
    let body = added.next()?;
    if added.next().is_some() || body.faces.len() != 6 || !body.display_warnings.is_empty() {
        return None;
    }
    let span = |axis| {
        let [a, b] = plane_pair(&body.faces, axis)?;
        let d = b - a;
        (d.is_finite() && mm(d) != "0").then_some(d)
    };
    Some(Rebuild::AddedBlock {
        body: body.id.0,
        spans: [span(0)?, span(1)?, span(2)?],
    })
}

// Use the part's plane equations, independent of pose and tessellation.
// Only compare one changed pair. A stepped, split or ambiguous end needs
// explicit picks in Measure. Positions describe planes, not a rigid move.
fn face_change(before: &ViewportModel, after: &ViewportModel) -> Option<Rebuild> {
    let [old] = before.document.scene.bodies.as_slice() else {
        return None;
    };
    let [new] = after.document.scene.bodies.as_slice() else {
        return None;
    };
    if old.id != new.id || !old.display_warnings.is_empty() || !new.display_warnings.is_empty() {
        return None;
    }
    let mut result = None;
    for (i, axis) in ['X', 'Y', 'Z'].into_iter().enumerate() {
        let levels = |faces: &[limo_cad_solid::FaceDto]| plane_pair(faces, i);
        let (Some(from), Some(to)) = (levels(&old.faces), levels(&new.faces)) else {
            continue;
        };
        if from.map(mm) == to.map(mm) {
            continue;
        }
        if result.is_some() {
            return None;
        }
        result = Some(Rebuild::FaceLevels { axis, from, to });
    }
    result
}

fn compare(
    before: &ViewportModel,
    after: &ViewportModel,
    names: &HashMap<BodyId, String>,
    reading: &mut Rebuild,
) -> Vec<String> {
    let (Some(old), Some(new)) = (bounds(before), bounds(after)) else {
        return vec!["The display mesh is incomplete.".into()];
    };
    if old.keys().ne(new.keys()) {
        return vec![
            format!("Placements changed · {} → {}", old.len(), new.len()),
            "Check which bodies remain in Browser.".into(),
        ];
    }
    *reading = Rebuild::Same;
    let mut lines = Vec::new();
    let mut counts = HashMap::new();
    for &(id, _) in old.keys() {
        *counts.entry(id).or_insert(0usize) += 1;
    }
    for (&(id, copy), a) in &old {
        let b = new[&(id, copy)];
        for (i, axis) in ['X', 'Y', 'Z'].into_iter().enumerate() {
            let range = |v: &Bounds| format!("{} to {}", mm(v[0][i]), mm(v[1][i]));
            if range(a) == range(&b) {
                continue;
            }
            // A shift in the limits need not be pure translation of the part.
            // Speak only about a single placement and an actually shown row.
            if lines.len() < 12 && counts[&id] == 1 {
                let from = a[1][i] - a[0][i];
                let to = b[1][i] - b[0][i];
                let delta = b[0][i] - a[0][i];
                if (from - to).abs() < 1e-6 && delta.abs() >= 0.001 {
                    *reading = Rebuild::Shift {
                        body: id,
                        axis,
                        delta,
                    };
                } else if matches!(reading, Rebuild::Same) && mm(from) != mm(to) {
                    *reading = Rebuild::Span {
                        body: id,
                        axis,
                        from,
                        to,
                    };
                } else if matches!(reading, Rebuild::Same) {
                    *reading = Rebuild::Unknown;
                }
            } else if matches!(reading, Rebuild::Same) {
                *reading = Rebuild::Unknown;
            }
            let label = names
                .get(&BodyId(id))
                .cloned()
                .unwrap_or_else(|| format!("B{id}"));
            let label = match copy {
                Some(c) if counts[&id] > 1 => {
                    format!("{label} · copy {c}")
                }
                _ => label,
            };
            lines.push(format!(
                "{label}   {axis}    {}  →  {}",
                range(a),
                range(&b)
            ));
        }
    }
    if lines.len() > 12 {
        let other = lines.len() - 12;
        lines.truncate(12);
        lines.push(format!(
            "Plus {other} changed ranges. Inspect the other parts too."
        ));
    }
    if lines.is_empty() {
        lines.push("Same outer limits at this precision.".into());
    }
    lines
}

fn owns_preview(world: &World, editor: &Editor) -> Result<(), String> {
    if native_viewport::interface_preview_revision(world) != editor.preview_revision
        || native_viewport::interface_view(world).0 != editor.snapshot.receipt.owner.document_id
    {
        return Err("The view changed. Reopen the feature to compare.".into());
    }
    // Visibility and instance poses can change without advancing the document
    // or preview revision. Only the rolled-back input contains the picked support.
    if !editor.comparing() {
        if let Some(placement) = editor.hole_placement {
            placement.validate(world, &editor.snapshot)?;
        }
    }
    Ok(())
}

pub(super) fn view(world: &mut World, editor: &mut Editor, changed: bool) -> Result<Value, String> {
    owns_preview(world, editor)?;
    let t = editor
        .trial
        .as_mut()
        .filter(|t| t.generation == editor.form.edit_generation())
        .ok_or("Choose Try rebuild again")?;
    let comparison = t.result.as_ref().ok_or("No completed trial is available")?;
    let image = if changed {
        &comparison.after
    } else {
        editor
            .original_view
            .as_ref()
            .ok_or("Reopen the feature to compare")?
    };
    if image.session_id != editor.snapshot.receipt.owner.document_id {
        return Err("The comparison belongs to a different document".into());
    }
    native_viewport::apply_interface_edit_model(world, image.clone())?;
    // A transverse line on a depth result looks like a depth witness.
    // Keep the side measurement in the list, off the bore comparison.
    let strip = if matches!(t.reading, Rebuild::Passage { .. }) {
        None
    } else if changed {
        comparison.trial_strip
    } else {
        comparison.original_strip
    };
    let mut marks = Vec::new();
    let seat = comparison.contact.filter(|_| changed);
    if let Some(Contact::Patch(patch)) = seat {
        marks.extend(patch.outline());
    } else if let Some(pair) = comparison.posts {
        pair[usize::from(changed)].draw(&mut |a, b, color, label| {
            if a.is_finite() && b.is_finite() {
                marks.push(native_viewport::ViewportMeasurementLine {
                    points: [a.x, a.y, a.z, b.x, b.y, b.z],
                    color,
                    label,
                });
            }
        });
    } else {
        marks.extend(strip.into_iter().flat_map(Strip::marks));
    }
    let guides = ViewportPreview {
        trial_measurements: Some(
            if comparison.posts.is_some() || matches!(seat, Some(Contact::Patch(_))) {
                native_viewport::TrialMarks::Outline(Arc::new(marks))
            } else {
                native_viewport::TrialMarks::Nearest(Arc::new(marks))
            },
        ),
        ..Default::default()
    };
    native_viewport::apply_interface_preview(world, &image.session_id, guides)?;
    editor.preview_revision = native_viewport::interface_preview_revision(world);
    t.showing = if changed { View::Trial } else { View::Original };
    Ok(json!({"view":if changed{"trial"}else{"original"},"applied":false}))
}

pub(super) fn resume(world: &mut World, editor: &mut Editor) -> Result<(), String> {
    if editor.comparing() {
        owns_preview(world, editor)?;
        native_viewport::apply_interface_edit_model(world, editor.snapshot.viewport.clone())?;
        editor.trial = None;
        update_preview(editor, world)?;
    }
    Ok(())
}

pub(super) fn begin(world: &mut World, editor: &mut Editor) -> Result<Value, String> {
    if editor.trial_lines().is_some() {
        resume(world, editor)?;
        editor.trial = None;
        return Ok(json!({"hidden":true}));
    }
    owns_preview(world, editor)?;
    let stage = editor
        .stage
        .clone()
        .ok_or("Open a history step to try a rebuild")?;
    let before = editor
        .original_view
        .clone()
        .ok_or("Reopen the feature to compare it")?;
    let (op, args) = editor
        .form
        .trial_payload(&editor.snapshot.model(editor.form.parameter_sketch()))?;
    let names = before
        .document
        .scene
        .bodies
        .iter()
        .filter_map(|b| {
            let feature = editor
                .snapshot
                .document
                .features
                .iter()
                .find(|f| f.id == b.feature_id)?;
            let name = feature
                .name
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ");
            if name.is_empty() {
                return None;
            }
            Some((
                b.id,
                if name.chars().count() > 16 {
                    format!(
                        "{}… · B{}",
                        name.chars().take(13).collect::<String>(),
                        b.id.0
                    )
                } else {
                    format!("{name} · B{}", b.id.0)
                },
            ))
        })
        .collect();
    let generation = editor.form.edit_generation();
    let form_id = editor.id;
    let receipt = editor.snapshot.receipt.clone();
    let mass_limit = editor.mass_limit;
    let post = editor.post_goal;
    let hole = editor.hole_goal;
    let result_view = Arc::new(std::sync::OnceLock::new());
    let retained = result_view.clone();
    worker::enqueue_document_io(
        world,
        "trial_feature_rebuild".into(),
        move |services, guard| {
            let original =
                with_receipt(&services.bridge, &services.engine, &receipt.owner, |now| {
                    if now != receipt {
                        return Err("The model changed. Reopen the feature.".into());
                    }
                    guard.validate()?;
                    Ok((
                        volume(&services.engine, &before),
                        margin(&services.engine, &before),
                    ))
                })?;
            let value = match stage.rehearse(op, &args) {
                Ok((copy, solved, later)) => {
                    let after = model_snapshot(&copy);
                    let mut lines = vec![match later {
                        0 => "Trial only · Last active step".to_owned(),
                        1 => "Trial only · Includes one later step".to_owned(),
                        n => format!("Trial only · Includes {n} later steps"),
                    }];
                    let mut reading = if solved {
                        Rebuild::Unknown
                    } else {
                        Rebuild::Unsolved
                    };
                    if solved {
                        let mut contact = None;
                        let mut mass = None;
                        let limits = compare(&before, &after, &names, &mut reading);
                        // Keep both clearances together above the fold for a post trial.
                        if let Some(block @ Rebuild::AddedBlock { body, spans }) =
                            added_block(&before, &after)
                        {
                            reading = block;
                            let [x, y, z] = spans.map(mm);
                            lines.extend([
                                format!(
                                    "Bodies {} → {}   ·   New B{body}",
                                    before.document.scene.bodies.len(),
                                    after.document.scene.bodies.len()
                                ),
                                format!("Part axes (mm)   X {x}   Y {y}   Z {z}"),
                                "Check the size against your plan.".into(),
                            ]);
                        } else if (post.is_none() && hole.is_none()) || reading != Rebuild::Same {
                            lines.push("Mesh limits (mm)   ·   Now → Trial".into());
                            lines.extend(limits);
                        }
                        if let (Some(a), Some(b)) = (original.0, volume(&copy, &after)) {
                            if matches!(op, "solid_edit_extrude" | "construction_plane_edit_offset")
                            {
                                if let Some(change @ Rebuild::FaceLevels { axis, from, to }) =
                                    face_change(&before, &after)
                                {
                                    lines.splice(
                                        1..1,
                                        [
                                            format!("Part {axis} planes (mm) · Now → Trial"),
                                            format!(
                                                "Low   {} → {}     High   {} → {}",
                                                mm(from[0]),
                                                mm(to[0]),
                                                mm(from[1]),
                                                mm(to[1])
                                            ),
                                            format!(
                                                "Apart   {} → {} mm",
                                                mm(from[1] - from[0]),
                                                mm(to[1] - to[0])
                                            ),
                                        ],
                                    );
                                    reading = change;
                                }
                            }
                            if reading == Rebuild::Same && mm(a) != mm(b) {
                                reading = Rebuild::Material { from: a, to: b };
                            }
                            if let Some(
                                change @ Rebuild::Passage {
                                    from,
                                    to,
                                    was_open,
                                    open,
                                    ..
                                },
                            ) = passage_change(&before, &after)
                            {
                                let end = |through| if through { "Exit" } else { "Floor" };
                                lines.insert(
                                    1,
                                    format!(
                                        "{} {} → {} {} mm",
                                        end(was_open),
                                        mm(from),
                                        end(open),
                                        mm(to)
                                    ),
                                );
                                reading = change;
                            }
                            if reading == Rebuild::Same && op == "solid_edit_hole" {
                                if let Some((axis, from, to, diameter)) =
                                    super::super::controller::moved_bore(
                                        &before.document.scene,
                                        &after.document.scene,
                                    )
                                    .filter(|(_, a, b, _)| mm(*a) != mm(*b))
                                {
                                    lines.insert(
                                        1,
                                        format!(
                                            "Ø{} · Part {axis} (mm)   {} → {}",
                                            mm(diameter),
                                            mm(from),
                                            mm(to)
                                        ),
                                    );
                                    reading = Rebuild::MovedBore {
                                        axis,
                                        from,
                                        to,
                                        diameter,
                                    };
                                }
                            }
                            if let Some(limit) = mass_limit {
                                // volume() requires a single solid and at most one visible placement.
                                let current = before.document.scene.bodies[0].id;
                                let trial = after.document.scene.bodies[0].id;
                                let (comparison, reading) = limit.compare(current, trial, a, b);
                                mass = reading;
                                lines.splice(1..1, comparison);
                            }
                            lines.push(format!("Volume (mm³)   {} → {}", mm(a), mm(b)));
                        } else if after.document.scene.bodies.len() > 1 {
                            if let Some(check) = placed_gap(&copy, &after) {
                                lines.splice(1..1, check.readout());
                                if op == "solid_edit_move_copy" {
                                    contact = Some(check);
                                }
                            } else {
                                lines.push("Pair gap unverified · Measure on a copy.".into());
                            }
                        }
                        let trial_strip = margin(&copy, &after);
                        if let (Some(a), Some(b)) = (original.1, trial_strip) {
                            let (from, to, diameter) = (a.width, b.width, b.diameter);
                            lines.push(format!(
                                "Bore to nearest side (mm)   {} → {}",
                                mm(from),
                                mm(to)
                            ));
                            if mm(from) != mm(to) && !matches!(reading, Rebuild::Passage { .. }) {
                                reading = Rebuild::Margin { from, to, diameter };
                            }
                        }
                        if let Some(goal) = hole {
                            reading = gap_comparison(goal, &before, &after, &mut lines);
                        }
                        let posts = post.and_then(|goal| {
                            post_comparison(goal, &before, &after, &mut lines, &mut reading)
                        });
                        if !after.document.scene.bodies.is_empty()
                            && after.document.scene.bodies.iter().all(|b| {
                                !b.mesh.positions.is_empty() && b.display_warnings.is_empty()
                            })
                        {
                            let band = print_intent::trial_check(&copy, &mut lines);
                            let _ = retained.set(Arc::new(Comparison {
                                after,
                                contact,
                                band,
                                mass,
                                posts,
                                original_strip: original.1,
                                trial_strip,
                            }));
                        }
                    } else {
                        lines.push("Solids rebuilt. Check the joint solution.".into());
                        lines.push("Check the mounting faces in Assembly.".into());
                    }
                    json!({"rebuilt":true,"solved":solved,"lines":lines,"reading":reading})
                }
                Err(why) => {
                    let cause = if why == editing::MISSED_HOLE {
                        Rebuild::MissedHole
                    } else if why == editing::EMPTY_HOLE {
                        Rebuild::EmptyHole
                    } else {
                        Rebuild::Stopped
                    };
                    let retry = if cause == Rebuild::MissedHole {
                        "Choose Hide trial to return to your offsets."
                    } else {
                        "Check the first failing step or try a smaller change."
                    };
                    json!({"rebuilt":false,"reading":cause,"lines":["Trial stopped · Nothing applied",why,retry]})
                }
            };
            Ok(super::super::NativeMutationResult {
                context: receipt.owner,
                engine_revision: receipt.revision,
                value,
            })
        },
        move |world, services, outcome| {
            let result = outcome?;
            with_receipt(
                &services.bridge,
                &services.engine,
                &result.context,
                |current| {
                    world.resource_scope(|world, mut state: bevy::prelude::Mut<NativeFeature>| {
                        let Some(editor) = state.editor.as_mut().filter(|e| {
                            e.id == form_id
                                && e.snapshot.receipt == current
                                && current.revision == result.engine_revision
                                && e.preview_revision
                                    == native_viewport::interface_preview_revision(world)
                                && e.form.edit_generation() == generation
                                && !e.form.is_busy()
                        }) else {
                            return Ok(json!({"retired":true}));
                        };
                        owns_preview(world, editor)?;
                        let lines = serde_json::from_value(result.value["lines"].clone())
                            .map_err(|e| e.to_string())?;
                        let reading = serde_json::from_value(result.value["reading"].clone())
                            .map_err(|e| e.to_string())?;
                        editor.trial = Some(Trial {
                            generation,
                            lines,
                            reading,
                            result: result_view.get().cloned(),
                            showing: View::Input,
                        });
                        Ok(result.value)
                    })
                },
            )
        },
    )
}
