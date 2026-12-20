//! Look along a measured normal without moving the body or changing its dimensions.
use super::*;
use native_viewport::ViewportCamera;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum View {
    Square,
    Tilt,
    Map,
    Link,
    Plan,
    Profile,
    TryLip,
    MatchRise,
    Turn,
}

/// A triangle in the picked occurrence, independent of the XYZ readout
/// frame. Keep the higher end on the right in both views and pick orders.
#[derive(Clone, Copy)]
pub(super) struct Step {
    pub(super) low: Vec3,
    pub(super) corner: Vec3,
    pub(super) high: Vec3,
    pub(super) across: f64,
    pub(super) rise: f64,
    pub(super) lip: Option<f64>,
}

pub(super) fn offers_step(state: &State) -> bool {
    state
        .planes
        .is_some_and(|p| p.same_facing && p.diagonal() && p.spacing > 1e-6)
        && state
            .report
            .as_ref()
            .and_then(|r| r.closest_points)
            .is_some()
        && ordinary_pick(state)
}

// The kernel returns both endpoints in world space, even across different
// occurrences. A plan is always global XY, independent of the delta selector.
pub(super) fn link(state: &State) -> Option<Step> {
    point_pair(&state.selections, state.report.as_ref()?)
}

pub(super) fn point_pair(
    picks: &[MeasurementSelection],
    report: &MeasurementReport,
) -> Option<Step> {
    if picks.len() != 2
        || !picks.iter().all(|s| {
            matches!(
                s.target,
                MeasurementTarget::Vertex { .. } | MeasurementTarget::Center { .. }
            )
        })
    {
        return None;
    }
    let [a, b] = report.closest_points?.map(DVec3::from_array);
    let (low, high) = if a.z <= b.z { (a, b) } else { (b, a) };
    let length = report.distance?;
    if !length.is_finite()
        || length <= 1e-7
        || !a.is_finite()
        || !b.is_finite()
        || (a.distance(b) - length).abs() > 1e-7 * length.max(1.)
    {
        return None;
    }
    let corner = DVec3::new(low.x, low.y, high.z);
    Some(Step {
        low: low.as_vec3(),
        high: high.as_vec3(),
        corner: corner.as_vec3(),
        across: high.distance(corner),
        rise: high.z - low.z,
        lip: None,
    })
}

fn link_camera(
    world: &World,
    state: &State,
    original: ViewportCamera,
    view: View,
) -> Option<(ViewportCamera, Step)> {
    let span = link(state)?;
    if state.selections.iter().any(|pick| {
        !native_viewport::interface_visible_occurrences(world, pick.body_id.0)
            .contains(&pick.occurrence_id)
    }) {
        return None;
    }
    let center = (span.high + span.low) * 0.5;
    let right = (span.high - span.corner).try_normalize().unwrap_or(Vec3::X);
    let (normal, up) = if view == View::Map {
        (Vec3::Z, Vec3::Y)
    } else {
        (right.cross(Vec3::Z), Vec3::Z)
    };
    let distance = 1.2 * span.low.distance(span.high)
        / (original.vertical_fov_degrees.to_radians() * 0.5).tan();
    if !distance.is_finite() || distance <= 0. || !center.is_finite() {
        return None;
    }
    Some((
        ViewportCamera {
            position: (center + normal * distance).to_array(),
            target: center.to_array(),
            up: up.to_array(),
            ..original
        },
        span,
    ))
}

fn step_camera(
    world: &World,
    state: &State,
    original: ViewportCamera,
    view: View,
) -> Option<(ViewportCamera, Step)> {
    let pair = state.planes.filter(|_| offers_step(state))?;
    let [a, b] = state
        .report
        .as_ref()?
        .closest_points?
        .map(DVec3::from_array);
    let [first, second] = state.selections.as_slice() else {
        return None;
    };
    let body_id = first.body_id.0;
    if !native_viewport::interface_visible_occurrences(world, body_id)
        .contains(&first.occurrence_id)
    {
        return None;
    }
    let body = native_viewport::interface_geometry(world)
        .scene
        .bodies
        .iter()
        .find(|b| b.id == first.body_id)?;
    let (ca, axis, _) = basis(body, &first.target)?;
    let (cb, _, _) = basis(body, &second.target)?;
    let pose = native_viewport::interface_body_transform(world, body_id, first.occurrence_id);
    // Measure returns witness points in world coordinates. Only transform
    // the local direction and the camera target, never the witnesses again.
    let normal = (pose.rotation * axis).as_dvec3().try_normalize()?;
    let signed = (b - a).dot(normal);
    let (low, high) = if signed > 0. { (a, b) } else { (b, a) };
    if (signed.abs() - pair.spacing).abs() > 1e-6 * pair.minimum.max(1.) {
        return None;
    }
    let corner = low + normal * signed.abs();
    let right = (high - corner).try_normalize()?;
    let front = right.cross(normal).try_normalize()?.as_vec3();
    let lip = match view {
        View::TryLip => Some(
            state
                .proposed_lip
                .filter(|n| (*n - pair.spacing).abs() > 1e-6)
                .unwrap_or(pair.minimum),
        ),
        View::MatchRise => Some(pair.spacing),
        _ => None,
    };
    let (direction, up) = if view != View::Plan {
        (front, normal.as_vec3())
    } else {
        (normal.as_vec3(), -front)
    };
    let mut camera = frame(body, (ca + cb) * 0.5, pose, direction, up, None, original)?;
    if let Some(depth) = lip {
        // Keep a long proposed lip in frame even on a very small part.
        let target = Vec3::from_array(camera.target);
        let distance = target.distance(Vec3::from_array(camera.position));
        let top = low + normal * (depth.max(pair.spacing) + 2.);
        let reach = (top - right * 4.).as_vec3().distance(target).max(
            (top + right * (pair.across() + 4.))
                .as_vec3()
                .distance(target),
        );
        let extent = 1.35 * reach / (original.vertical_fov_degrees.to_radians() * 0.5).tan();
        if !extent.is_finite() {
            return None;
        }
        camera.position = (target + direction * distance.max(extent)).to_array();
    }
    Some((
        camera,
        Step {
            low: low.as_vec3(),
            corner: corner.as_vec3(),
            high: high.as_vec3(),
            across: pair.across(),
            rise: pair.spacing,
            lip,
        },
    ))
}

#[derive(Clone, Copy)]
pub(super) struct Comparison {
    pub(super) before: ViewportCamera,
    shown: ViewportCamera,
    pub(super) view: View,
    generation: u64,
    step: Option<Step>,
}

impl Comparison {
    pub(super) fn step(self, state: &State) -> Option<Step> {
        self.step
            .filter(|_| self.generation == state.selection_generation)
    }
    pub(super) fn current(self, world: &World) -> bool {
        self.shown == native_viewport::interface_view(world).1
    }
}

fn basis(
    body: &limo_cad_solid::BodyDto,
    target: &MeasurementTarget,
) -> Option<(Vec3, Vec3, Option<f32>)> {
    if !body.display_warnings.is_empty() {
        return None;
    }
    match *target {
        MeasurementTarget::Edge { edge_id } => {
            let circle = body
                .edges
                .iter()
                .find(|e| e.id == edge_id)?
                .circle
                .filter(|c| c.closed && c.radius.is_finite() && c.radius > 0.)?;
            let c = circle.center;
            let n = circle.normal;
            Some((
                Vec3::new(c.x as f32, c.y as f32, c.z as f32),
                Vec3::new(n.x as f32, n.y as f32, n.z as f32),
                Some(circle.radius as f32),
            ))
        }
        MeasurementTarget::Face { face_id } => {
            let face = body.faces.iter().find(|f| f.id == face_id)?;
            let c = &face.signature.as_ref()?.centroid;
            Some((
                Vec3::new(c.x as f32, c.y as f32, c.z as f32),
                DVec3::from_array(face.plane?.normal).as_vec3(),
                None,
            ))
        }
        _ => None,
    }
}

/// Project the actual measured witnesses into an orthographic drawing.
/// The minimum can have several solutions. Keep the segment returned
/// by Measure instead of picking different points for each direction.
#[derive(Clone, Copy)]
pub(in super::super) struct DrawingSpan {
    pub(in super::super) rim: bool,
    pub(in super::super) fraction: f64,
    real: f64,
    units: UnitSystem,
}

impl DrawingSpan {
    pub(in super::super) fn lengths(self) -> [String; 2] {
        [self.real, self.real * self.fraction].map(|mm| {
            let (scale, unit) = readout::scale(self.units);
            let label = readout::trial_length(mm, self.units);
            if label.len() > 13 {
                format!("{:.4e} {unit}", mm / scale)
            } else {
                label
            }
        })
    }
}

pub(in super::super) fn drawing_span(world: &World, look: Vec3) -> Option<DrawingSpan> {
    let state = world.get_resource::<State>()?;
    let report = state.report.as_ref()?;
    let doc =
        world.get_resource::<crate::session_bridge::native_interface::NativeRenderedDocument>()?;
    if state.owner.as_ref() != Some(&doc.owner) || state.revision != doc.revision {
        return None;
    }
    if state.fit.is_some()
        || state.turn.is_some()
        || state.cam.is_some()
        || state.gate.is_some()
        || state.rim_trace.is_some()
    {
        return None;
    }
    visible_measurement(world, state)?;
    let scene = native_viewport::interface_geometry(world).scene;
    if !scene.errors.is_empty()
        || state.selections.iter().any(|s| {
            !native_viewport::interface_visible_occurrences(world, s.body_id.0)
                .contains(&s.occurrence_id)
        })
    {
        return None;
    }
    let normal = look.as_dvec3().try_normalize()?;
    let (rim, real, fraction) = match state.selections.as_slice() {
        [item] => {
            let body = scene.bodies.iter().find(|b| b.id == item.body_id)?;
            let (_, axis, Some(_)) = basis(body, &item.target)? else {
                return None;
            };
            let radius = report.selections.first()?.radius?;
            let pose = native_viewport::interface_body_transform(
                world,
                item.body_id.0,
                item.occurrence_id,
            );
            let axis = (pose.rotation * axis).as_dvec3().try_normalize()?;
            (true, 2. * radius, axis.dot(normal).abs())
        }
        [_, _] => {
            // Both witnesses are already in the common model frame.
            let [a, b] = report.closest_points?.map(DVec3::from_array);
            let delta = b - a;
            let distance = report.distance?;
            if (delta.length() - distance).abs() > 1e-7 * distance.max(1.) {
                return None;
            }
            (
                false,
                distance,
                delta.try_normalize()?.cross(normal).length(),
            )
        }
        _ => return None,
    };
    (real > 0. && real.is_finite() && fraction.is_finite()).then_some(DrawingSpan {
        rim,
        real,
        fraction: fraction.min(1.),
        units: state.units,
    })
}

pub(super) fn offered(world: &World, state: &State) -> bool {
    let [pick] = state.selections.as_slice() else {
        return false;
    };
    if state.owner.is_none()
        || state.report.is_none()
        || state.rim_trace.is_some()
        || state.fit.is_some()
        || state.cam.is_some()
    {
        return false;
    }
    comparable(native_viewport::interface_geometry(world).scene, pick)
}

pub(super) fn comparable(
    scene: &limo_cad_solid::SolidSceneDto,
    pick: &MeasurementSelection,
) -> bool {
    scene.errors.is_empty()
        && scene
            .bodies
            .iter()
            .find(|b| b.id == pick.body_id)
            .and_then(|b| basis(b, &pick.target))
            .is_some()
}

pub(super) fn change(
    world: &mut World,
    owner: &DocumentContext,
    view: Option<View>,
) -> Result<Value, String> {
    let state = world.resource::<State>();
    let last = state.angle.filter(|v| v.current(world));
    let (shown, next) = if let Some(view) = view {
        let before = last.map_or_else(|| native_viewport::interface_view(world).1, |v| v.before);
        let (shown, step) = match view {
            View::Map | View::Link => {
                let (camera, step) = link_camera(world, state, before, view)
                    .ok_or("Pick two different visible points")?;
                (camera, Some(step))
            }
            View::Plan | View::Profile | View::TryLip | View::MatchRise => {
                let (camera, step) = step_camera(world, state, before, view)
                    .ok_or("Measure two staggered, parallel pad tops on one part")?;
                (camera, Some(step))
            }
            View::Turn => {
                let turn = state.turn.ok_or("Pick two rims first.")?;
                (
                    turn.camera(world, state, before)
                        .ok_or("Pick the two visible rims again.")?,
                    None,
                )
            }
            View::Square | View::Tilt => {
                if !offered(world, state) {
                    return Err("Pick one flat face or a complete circular edge".into());
                }
                let camera = pick_camera(world, &state.selections[0], before, view == View::Tilt)
                    .ok_or("Pick the face or rim again")?;
                (camera, None)
            }
        };
        (
            shown,
            Some(Comparison {
                before,
                shown,
                view,
                generation: state.selection_generation,
                step,
            }),
        )
    } else {
        (last.ok_or("The camera already moved")?.before, None)
    };
    native_viewport::apply_interface_view(world, &owner.document_id, Some(shown), None)?;
    let mut state = world.resource_mut::<State>();
    // A right-side dock used to pick the left pad can hide the other
    // pad in profile. Treat this as a separate view. Back still uses
    // the original dock, and a move during the comparison still wins.
    if last.is_none() && next.is_some_and(|a| a.step.is_some()) {
        state.panel_moved = false;
    }
    if state.message == KEPT_PAIR {
        state.message.clear();
    }
    if matches!(view, Some(View::Map | View::Link)) {
        state.scroll = 0;
    }
    state.angle = next;
    state.hover_points.clear();
    state.generation = state.generation.saturating_add(1);
    Ok(json!({"view_only":true}))
}

// Use the picked occurrence pose, just as Measure does. Swing the eye
// about a diameter while keeping the same center and camera distance.
pub(in super::super) fn pick_camera(
    world: &World,
    selection: &MeasurementSelection,
    original: native_viewport::ViewportCamera,
    tilt: bool,
) -> Option<native_viewport::ViewportCamera> {
    let scene = native_viewport::interface_geometry(world).scene;
    if !scene.errors.is_empty()
        || !native_viewport::interface_visible_occurrences(world, selection.body_id.0)
            .contains(&selection.occurrence_id)
    {
        return None;
    }
    let body = scene.bodies.iter().find(|b| b.id == selection.body_id)?;
    let (local_center, axis, radius) = basis(body, &selection.target)?;
    let pose = native_viewport::interface_body_transform(world, body.id.0, selection.occurrence_id);
    let center = pose.transform_point(local_center);
    let mut normal = (pose.rotation * axis).try_normalize()?;
    if normal.dot(Vec3::from_array(original.position) - center) < 0. {
        normal = -normal;
    }
    let up = Vec3::from_array(original.up);
    let up = (up - normal * up.dot(normal))
        .try_normalize()
        .unwrap_or_else(|| normal.any_orthonormal_vector());
    let direction = if tilt {
        Quat::from_axis_angle(up, std::f32::consts::FRAC_PI_3) * normal
    } else {
        normal
    };
    frame(body, local_center, pose, direction, up, radius, original)
}

fn frame(
    body: &limo_cad_solid::BodyDto,
    local_center: Vec3,
    pose: Transform,
    direction: Vec3,
    up: Vec3,
    radius: Option<f32>,
    original: ViewportCamera,
) -> Option<ViewportCamera> {
    let center = pose.transform_point(local_center);
    // Use the same framing for both views. A small hole needs some of the
    // plate around it, while a large outer rim can fill more of the canvas.
    // Tessellation guides only the camera. The diameter comes from the curve.
    let reach = body
        .mesh
        .positions
        .as_chunks::<3>()
        .0
        .iter()
        .map(|&p| local_center.distance_squared(Vec3::from_array(p)))
        .fold(0_f32, f32::max)
        .sqrt();
    let half_height = radius.map_or(reach * 1.6, |r| (reach * 1.2).clamp(2.8 * r, 7. * r));
    let distance = half_height / (original.vertical_fov_degrees.to_radians() * 0.5).tan();
    if !center.is_finite() || !distance.is_finite() || distance <= 0. {
        return None;
    }
    Some(native_viewport::ViewportCamera {
        position: (center + direction * distance).to_array(),
        target: center.to_array(),
        up: up.to_array(),
        ..original
    })
}
