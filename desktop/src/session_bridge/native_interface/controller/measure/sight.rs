//! Look along a measured normal without moving the body or changing its dimensions.
use super::*;
use native_viewport::ViewportCamera;

#[derive(Clone, Copy)]
pub(super) struct Comparison {
    pub(super) before: ViewportCamera,
    shown: ViewportCamera,
    pub(super) tilted: bool,
}

impl Comparison {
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
    tilt: Option<bool>,
) -> Result<Value, String> {
    let state = world.resource::<State>();
    let last = state.angle.filter(|v| v.current(world));
    let (shown, next) = if let Some(tilt) = tilt {
        if !offered(world, state) {
            return Err("Pick one flat face or a complete circular edge".into());
        }
        let before = last.map_or_else(|| native_viewport::interface_view(world).1, |v| v.before);
        let shown = pick_camera(world, &state.selections[0], before, tilt)
            .ok_or("Pick the face or rim again")?;
        (
            shown,
            Some(Comparison {
                before,
                shown,
                tilted: tilt,
            }),
        )
    } else {
        (last.ok_or("The camera already moved")?.before, None)
    };
    native_viewport::apply_interface_view(world, &owner.document_id, Some(shown), None)?;
    let mut state = world.resource_mut::<State>();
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
