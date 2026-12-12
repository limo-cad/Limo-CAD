use super::*;
use serde::Deserialize;
use std::{
    f32::consts::{FRAC_PI_2, PI},
    time::{Duration, Instant},
};

const MODEL: &[u8] = include_bytes!("../../../../assets/annie/studio/3d/annie.glb");
const JOINTS: [&str; 11] = [
    "Body",
    "LeftLeg",
    "RightLeg",
    "LeftArm",
    "RightArm",
    "LeftPupil",
    "RightPupil",
    "LeftShin",
    "RightShin",
    "LeftBrow",
    "RightBrow",
];
const BODY: usize = 0;
const FEET: usize = 1;
const ARMS: usize = 3;
const PUPILS: usize = 5;
const SHINS: usize = 7;
const BROWS: usize = 9;

#[derive(Resource, Default)]
pub(super) struct Presence {
    observed: Option<[u32; 3]>,
    target: Option<u64>,
    owner: String,
    layout: Option<Layout>,
    view: Option<(ViewportCamera, UVec2)>,
    walk: Option<Walk>,
    last: Option<(CameraProjectionBasis, Pose)>,
    docked: Option<Docked>,
    quiet_at: Option<Instant>,
    navigating: bool,
    wake: QuietWake,
}

#[derive(Clone, Copy, PartialEq)]
struct Layout {
    min: Vec3,
    max: Vec3,
    focus: Vec3,
    requested: bool,
}

#[derive(Clone, Copy)]
struct Parking {
    foot: Vec3,
    rotation: Quat,
    scale: f32,
    side: f32,
}

#[derive(Clone, Copy, PartialEq)]
pub(super) struct Pose {
    root: Transform,
    joints: [Transform; JOINTS.len()],
}

struct Walk {
    start: Vec3,
    parking: Parking,
    from_focus: Vec3,
    focus: Vec3,
    first: usize,
    steps: usize,
    started: Instant,
}

impl Walk {
    fn new(parking: Parking, start: Vec3, from_focus: Vec3, focus: Vec3, now: Instant) -> Self {
        let direction = parking.rotation.inverse() * (parking.foot - start);
        let distance = direction.length() / parking.scale;
        let steps = if distance < 0.004 {
            0
        } else {
            (distance / 0.022).ceil() as usize
        };
        Self {
            start,
            parking,
            from_focus,
            focus,
            first: usize::from(direction.x > 0.0),
            steps: if steps > 0 { steps.max(2) } else { 0 },
            started: now,
        }
    }

    fn moving(&self, now: Instant) -> bool {
        self.steps > 0
            && now.saturating_duration_since(self.started).as_secs_f32() < self.steps as f32 * 0.24
    }

    fn pose(&self, now: Instant) -> Pose {
        let elapsed = now.saturating_duration_since(self.started).as_secs_f32();
        let focus = self
            .from_focus
            .lerp(self.focus, ease((elapsed / 0.28).min(1.0)));
        let (foot, phase) = if self.steps == 0 {
            (self.parking.foot, 0.0)
        } else {
            let phase = (elapsed / 0.24).min(self.steps as f32);
            let foot = self
                .start
                .lerp(self.parking.foot, phase / self.steps as f32);
            (foot, phase)
        };
        let rotation = self.parking.rotation;
        let scale = self.parking.scale;
        let local_focus = rotation.inverse() * (focus - (foot + Vec3::Z * (0.056 * scale)));
        let gaze = gaze(local_focus);

        let mut joints = [Transform::IDENTITY; JOINTS.len()];
        joints[PUPILS].translation = gaze;
        joints[PUPILS + 1].translation = gaze;
        if phase < self.steps as f32 {
            let step = phase.floor() as usize;
            let fraction = phase.fract();
            let swinging = self.first ^ (step % 2);
            let rise = (PI * fraction).sin().powi(2);
            let weight = if swinging == 0 { -1.0 } else { 1.0 };
            joints[BODY].rotation = Quat::from_rotation_z(weight * rise * 0.13);
            joints[BODY].translation = Vec3::new(-weight * 0.0024 * rise, 0.0018 * rise, 0.0);

            for leg in 0..2 {
                // A contact remains at its last landing in world space until
                // that leg's next swing. The soles share the same floor.
                let landing = |index: isize| {
                    ((index as f32 + 1.0) / (self.steps as f32 - 1.0)).clamp(0.0, 1.0)
                };
                let previous = step as isize - if leg == swinging { 2 } else { 1 };
                let mut progress = landing(previous);
                if leg == swinging {
                    progress += (landing(step as isize) - progress) * ease(fraction);
                }
                let contact = self.start.lerp(self.parking.foot, progress);
                let lift = if leg == swinging { 0.010 * rise } else { 0.0 };
                joints[FEET + leg].translation =
                    rotation.inverse() * (contact - foot) / scale + Vec3::Y * lift;
                joints[ARMS + leg].rotation =
                    Quat::from_rotation_x(if leg == swinging {
                        -0.42 * rise
                    } else {
                        0.30 * rise
                    }) * Quat::from_rotation_z(if leg == 0 { -0.12 * rise } else { 0.12 * rise });
            }
        }
        for leg in 0..2 {
            let ankle = joints[FEET + leg].translation;
            let shin = Vec3::Y * 0.016 + joints[BODY].translation - ankle;
            joints[SHINS + leg] = Transform::from_translation(ankle)
                .with_rotation(Quat::from_rotation_arc(Vec3::Y, shin.normalize_or_zero()))
                .with_scale(Vec3::new(1.0, shin.length() / 0.016, 1.0));
        }
        Pose {
            root: Transform::from_translation(foot)
                .with_rotation(rotation)
                .with_scale(Vec3::splat(scale)),
            joints,
        }
    }
}

fn ease(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

#[derive(Clone, Copy)]
struct ScreenBounds {
    min: Vec2,
    max: Vec2,
}

fn project(camera: &CameraProjectionBasis, point: Vec3) -> Option<(Vec2, f32)> {
    let delta = point - camera.origin;
    let depth = delta.dot(camera.forward);
    if depth <= 0.0 || !depth.is_finite() {
        return None;
    }
    let half_height = depth * camera.tangent;
    let screen = Vec2::new(
        delta.dot(camera.right) / (camera.aspect * half_height),
        delta.dot(camera.up) / half_height,
    );
    screen.is_finite().then_some((screen, depth))
}

fn projected_bounds(camera: &CameraProjectionBasis, min: Vec3, max: Vec3) -> Option<ScreenBounds> {
    let mut bounds = ScreenBounds {
        min: Vec2::splat(f32::INFINITY),
        max: Vec2::splat(f32::NEG_INFINITY),
    };
    for x in [min.x, max.x] {
        for y in [min.y, max.y] {
            for z in [min.z, max.z] {
                let (screen, _) = project(camera, Vec3::new(x, y, z))?;
                bounds.min = bounds.min.min(screen);
                bounds.max = bounds.max.max(screen);
            }
        }
    }
    Some(bounds)
}

fn clear_at(
    camera: &CameraProjectionBasis,
    occupied: ScreenBounds,
    foot: Vec3,
    scale: f32,
    side: f32,
) -> bool {
    // A conservative envelope for the horn, articulated feet and arm swing.
    let radius = 0.084 * scale;
    let min = foot - Vec3::new(radius, radius, 0.0);
    let max = foot + Vec3::new(radius, radius, 0.079 * scale);
    projected_bounds(camera, min, max).is_some_and(|body| {
        body.min.cmpge(Vec2::new(-0.95, -0.90)).all()
            && body.max.cmple(Vec2::new(0.95, 0.80)).all()
            && if side > 0.0 {
                body.min.x > occupied.max.x + 0.025
            } else {
                body.max.x < occupied.min.x - 0.025
            }
    })
}

fn park(
    camera: &CameraProjectionBasis,
    occupied: ScreenBounds,
    layout: Layout,
    preferred_side: f32,
) -> Option<Parking> {
    let (focus, _) = project(camera, layout.focus)?;
    let preferred_y = (focus.y * 0.45 - 0.32).clamp(-0.71, 0.38);
    for side in [preferred_side, -preferred_side] {
        let facing = (-camera.forward.truncate() - camera.right.truncate() * (0.90 * side))
            .try_normalize()?;
        let rotation =
            Quat::from_rotation_z(facing.to_angle() + FRAC_PI_2) * Quat::from_rotation_x(FRAC_PI_2);
        for y in [preferred_y, -0.58, -0.72, -0.40, -0.24, 0.0, 0.22] {
            for size_factor in [2.55, 2.2, 1.8, 1.4] {
                for x in [0.76, 0.83, 0.68, 0.60] {
                    let ray = camera.forward
                        + camera.right * (x * side * camera.aspect * camera.tangent)
                        + camera.up * (y * camera.tangent);
                    if ray.z >= -0.015 {
                        continue;
                    }
                    let depth = (layout.min.z - camera.origin.z) / ray.z;
                    if depth <= 0.0 {
                        continue;
                    }
                    let foot = camera.origin + ray * depth;
                    let screen_height = depth * camera.tangent;
                    let scale =
                        (screen_height * size_factor).min((layout.max - layout.min).length() * 2.6);
                    if scale >= screen_height * 0.9 && clear_at(camera, occupied, foot, scale, side)
                    {
                        return Some(Parking {
                            foot,
                            rotation,
                            scale,
                            side,
                        });
                    }
                }
            }
        }
    }
    None
}

const CAMERA_QUIET: Duration = Duration::from_millis(450);

/// One pending wake per viewport. A later camera sample postpones the same
/// wake, so an idle view neither polls nor redraws to wait for Annie.
#[derive(Default)]
struct QuietWake(Arc<Mutex<Option<Instant>>>);

impl QuietWake {
    fn arm(&self, deadline: Instant, handle: NativeInterfaceHandle) {
        let start = self.0.lock().unwrap().replace(deadline).is_none();
        if !start {
            return;
        }
        let next = Arc::clone(&self.0);
        let result = std::thread::Builder::new()
            .name("annie-camera-settle".into())
            .spawn(move || loop {
                let wait = {
                    let mut next = next.lock().unwrap();
                    let Some(deadline) = *next else { return };
                    let wait = deadline.saturating_duration_since(Instant::now());
                    if wait.is_zero() {
                        *next = None;
                    }
                    wait
                };
                if wait.is_zero() {
                    handle.request_redraw();
                    return;
                }
                std::thread::sleep(wait);
            });
        if result.is_err() {
            *self.0.lock().unwrap() = None;
        }
    }
}

/// A camera-relative resting pose. Keep the same screen anchor and
/// apparent size while the model moves underneath the viewport.
#[derive(Clone, Copy)]
struct Docked {
    screen: Vec2,
    scale_per_half_height: f32,
    rotation: Quat,
    pupils: Vec3,
}

fn camera_rotation(camera: &CameraProjectionBasis) -> Quat {
    Quat::from_mat3(&Mat3::from_cols(camera.right, camera.up, -camera.forward))
}

impl Docked {
    fn capture(camera: &CameraProjectionBasis, pose: Pose) -> Option<Self> {
        let (screen, depth) = project(camera, pose.root.translation)?;
        Some(Self {
            screen,
            scale_per_half_height: pose.root.scale.x / (depth * camera.tangent),
            rotation: camera_rotation(camera).inverse() * pose.root.rotation,
            pupils: pose.joints[PUPILS].translation,
        })
    }

    fn fallback() -> Self {
        Self {
            screen: Vec2::new(-0.76, -0.35),
            scale_per_half_height: 1.4,
            rotation: Quat::from_rotation_y(0.48),
            pupils: Vec3::ZERO,
        }
    }

    fn pose(self, camera: &CameraProjectionBasis, layout: Layout, inspect: bool) -> Pose {
        let center = layout.min.midpoint(layout.max);
        let half = (layout.max - layout.min) * 0.5;
        let span = half.length() * 2.0;
        let back = (center - camera.origin).dot(camera.forward) + half.dot(camera.forward.abs());
        // Put the held rig behind the visible solids. If a designer pans
        // geometry into this spot it can occlude Annie, never the reverse.
        let per_depth = self.scale_per_half_height * camera.tangent;
        let clearance = (1.0 - 0.12 * per_depth).max(0.5);
        let depth = (back + span * 0.02).max(span * 0.2) / clearance;
        let half_height = depth * camera.tangent;
        let foot = camera.origin
            + camera.forward * depth
            + camera.right * (self.screen.x * camera.aspect * half_height)
            + camera.up * (self.screen.y * half_height);
        let scale = per_depth * depth;
        let rotation = camera_rotation(camera) * self.rotation;
        let mut joints = [Transform::IDENTITY; JOINTS.len()];
        let pupils = if inspect {
            gaze(rotation.inverse() * (layout.focus - foot) - Vec3::Y * (0.056 * scale))
        } else {
            self.pupils
        };
        joints[PUPILS].translation = pupils;
        joints[PUPILS + 1].translation = pupils;
        Pose {
            root: Transform::from_translation(foot)
                .with_rotation(rotation)
                .with_scale(Vec3::splat(scale)),
            joints,
        }
    }
}

fn gaze(local_focus: Vec3) -> Vec3 {
    let direction = local_focus.normalize_or_zero();
    Vec3::new(
        direction.x * 0.0023,
        direction.y * 0.0021,
        -direction.xy().length_squared() * 0.0005,
    )
}

pub(super) fn pose(world: &mut World, observed: [u32; 3], size: UVec2) -> Option<Pose> {
    let now = Instant::now();
    world.resource_scope(|world, mut presence: Mut<Presence>| {
        let model = world.resource::<ModelResource>();
        let cue = world
            .get_resource::<AnnieTarget>()
            .filter(|target| target.document == model.session_id);
        let expression = cue.map_or(AnnieExpression::Rest, |target| target.expression);
        let target = cue.map(|target| target.body_id);
        let express = |mut pose: Pose| {
            match expression {
                AnnieExpression::Rest => {}
                AnnieExpression::Question => {
                    pose.joints[BROWS].translation.y += 0.0021;
                    pose.joints[BROWS + 1].translation.y += 0.0009;
                    pose.joints[ARMS].rotation *= Quat::from_rotation_z(-0.24);
                }
                AnnieExpression::Curious => {
                    pose.joints[BROWS + 1].translation.y += 0.0025;
                    pose.joints[BROWS].translation.y -= 0.0005;
                    pose.joints[ARMS + 1].rotation *= Quat::from_rotation_z(0.17);
                }
                AnnieExpression::Encourage => {
                    for side in 0..2 {
                        pose.joints[BROWS + side].translation.y += 0.0014;
                    }
                    pose.joints[ARMS + 1].rotation *= Quat::from_rotation_z(0.35);
                }
            }
            pose
        };
        let owner_changed = presence.owner != model.session_id;
        if owner_changed {
            presence.owner.clone_from(&model.session_id);
            presence.walk = None;
            presence.last = None;
            presence.docked = None;
            presence.quiet_at = None;
        }

        let changed =
            owner_changed || presence.observed != Some(observed) || presence.target != target;
        let previous_layout = presence.layout;
        if changed {
            presence.observed = Some(observed);
            presence.target = target;
            let view = &world.resource::<PresentationResource>().0;
            presence.layout = if view.mode == ViewportMode::Solid
                && !model.transient_model
                && !section_view::active(world)
            {
                layout(world, model, view, target).or_else(|| {
                    model.document.scene.bodies.is_empty().then_some(Layout {
                        min: -Vec3::splat(0.01),
                        max: Vec3::splat(0.01),
                        focus: Vec3::ZERO,
                        requested: false,
                    })
                })
            } else {
                None
            };
        }

        let view = world.resource::<CameraResource>().camera;
        let changing_view = presence
            .view
            .replace((view, size))
            .is_some_and(|old| old != (view, size));
        let navigating =
            crate::session_bridge::native_interface::controller::camera_motion_active(world);
        let navigation_changed =
            std::mem::replace(&mut presence.navigating, navigating) != navigating;
        // Capture in the previous camera before updating it. No new parking
        // search or joint animation is driven by a camera sample.
        if !owner_changed && (changing_view || navigation_changed) {
            if presence.quiet_at.is_none() {
                presence.docked = presence
                    .last
                    .and_then(|(camera, pose)| Docked::capture(&camera, pose));
                presence.walk = None;
            }
            let deadline = now + CAMERA_QUIET;
            presence.quiet_at = Some(deadline);
            presence
                .wake
                .arm(deadline, world.resource::<NativeInterfaceHandle>().clone());
        }

        let Some(layout) = presence.layout else {
            presence.last = None;
            presence.walk = None;
            presence.docked = None;
            return None;
        };
        let camera = camera_projection(view, (size.x as f32, size.y as f32))?;
        let camera_busy = navigating || presence.quiet_at.is_some_and(|deadline| now < deadline);
        if camera_busy {
            let pose = presence.docked.map(|docked| {
                let mut pose = docked.pose(&camera, layout, false);
                if let Some((_, previous)) = presence.last {
                    pose.joints[BROWS..].copy_from_slice(&previous.joints[BROWS..]);
                    pose.joints[ARMS..PUPILS].copy_from_slice(&previous.joints[ARMS..PUPILS]);
                }
                pose
            });
            return pose;
        }
        let settled = presence.quiet_at.take().is_some();

        let retarget = layout.requested
            && previous_layout.is_some_and(|old| old.focus != layout.focus || !old.requested);
        if let Some(docked) = presence.docked.filter(|_| !retarget || settled) {
            let pose = express(docked.pose(&camera, layout, true));
            presence.last = Some((camera, pose));
            return Some(pose);
        }
        if previous_layout == Some(layout) && !settled {
            if let Some(walk) = &presence.walk {
                if walk.moving(now) {
                    world.resource::<NativeInterfaceHandle>().request_redraw();
                }
                let pose = express(walk.pose(now));
                presence.last = Some((camera, pose));
                return Some(pose);
            }
        }

        let occupied = projected_bounds(&camera, layout.min, layout.max);
        let side = presence.walk.as_ref().map_or(-1., |walk| walk.parking.side);
        let Some((parking, occupied)) = occupied.and_then(|bounds| {
            park(&camera, bounds, layout, side).map(|parking| (parking, bounds))
        }) else {
            let docked = presence
                .docked
                .take()
                .or_else(|| {
                    presence
                        .last
                        .and_then(|(camera, pose)| Docked::capture(&camera, pose))
                })
                .unwrap_or_else(Docked::fallback);
            let pose = express(docked.pose(&camera, layout, true));
            presence.docked = Some(docked);
            presence.walk = None;
            presence.last = Some((camera, pose));
            return Some(pose);
        };

        let previous = presence.walk.take();
        let start = previous
            .as_ref()
            .filter(|walk| {
                walk.parking.side == parking.side
                    && previous_layout
                        .is_some_and(|old| old.min == layout.min && old.max == layout.max)
            })
            .map(|walk| walk.pose(now).root.translation)
            .filter(|start| {
                retarget
                    && (0.004..=0.26).contains(&(start.distance(parking.foot) / parking.scale))
                    && clear_at(&camera, occupied, *start, parking.scale, parking.side)
            })
            .or_else(|| {
                if !layout.requested
                    || (!retarget
                        && !owner_changed
                        && previous_layout.is_some_and(|old| old.requested))
                {
                    return None;
                }
                // Take a short approach within the same clear peripheral strip.
                // A camera-only change reuses the docked pose above.
                let outward = camera.right.with_z(0.0).try_normalize()? * parking.side;
                let point = parking.foot + outward * (parking.scale * 0.044);
                [0., 0.25, 0.5, 0.75, 1.]
                    .into_iter()
                    .all(|t| {
                        clear_at(
                            &camera,
                            occupied,
                            point.lerp(parking.foot, t),
                            parking.scale,
                            parking.side,
                        )
                    })
                    .then_some(point)
            })
            .unwrap_or(parking.foot);
        let from_focus = previous.as_ref().map_or(layout.focus, |walk| walk.focus);
        let walk = Walk::new(parking, start, from_focus, layout.focus, now);
        if walk.moving(now) {
            world.resource::<NativeInterfaceHandle>().request_redraw();
        }
        let pose = express(walk.pose(now));
        presence.docked = None;
        presence.walk = Some(walk);
        presence.last = Some((camera, pose));
        Some(pose)
    })
}

fn layout(
    world: &World,
    model: &ModelResource,
    view: &ViewportPresentation,
    target: Option<u64>,
) -> Option<Layout> {
    let cache = world.get::<ModelEdgeCache>(model.cache_entity?)?;
    let mut min = Vec3::splat(f32::INFINITY);
    let mut max = Vec3::splat(f32::NEG_INFINITY);
    let mut focus = None;
    let mut review_focus = None;
    for body in &model.document.scene.bodies {
        if view.hidden_body_ids.contains(&body.id.0) {
            continue;
        }
        let Some((local_min, local_max)) = cache
            .bodies
            .get(&body.id.0)
            .and_then(|meta| meta.local_aabb)
        else {
            continue;
        };
        for occurrence in visible_body_occurrences(model, body.id.0) {
            let transform = instance_body_pose_transform(
                &model.instance_body_poses,
                &model.body_poses,
                body.id.0,
                occurrence,
            );
            let center = transform.transform_point((local_min + local_max) * 0.5);
            let half = (local_max - local_min) * 0.5;
            let extent = (transform.rotation * Vec3::X).abs() * half.x
                + (transform.rotation * Vec3::Y).abs() * half.y
                + (transform.rotation * Vec3::Z).abs() * half.z;
            min = min.min(center - extent);
            max = max.max(center + extent);
            if review_focus.is_none()
                && target == Some(body.id.0)
                && !view.ghosted_body_ids.contains(&body.id.0)
            {
                review_focus = Some(center);
            }
            if focus.is_none()
                && !view.ghosted_body_ids.contains(&body.id.0)
                && view.selected_body_ids.contains(&body.id.0)
                && view
                    .selected_occurrence_id
                    .is_none_or(|id| Some(id) == occurrence)
            {
                focus =
                    Some(selection_point(view, body, &transform, center, extent).unwrap_or(center));
            }
        }
    }
    let span = (max - min).length();
    if !span.is_finite() || span <= 0.0 {
        return None;
    }
    Some(Layout {
        requested: focus.is_some() || review_focus.is_some(),
        min,
        max,
        focus: focus.or(review_focus).unwrap_or((min + max) * 0.5),
    })
}

fn selection_point(
    view: &ViewportPresentation,
    body: &limo_cad_solid::BodyDto,
    transform: &Transform,
    center: Vec3,
    extent: Vec3,
) -> Option<Vec3> {
    let point = |p: &limo_cad_solid::Point3Dto| Vec3::new(p.x as f32, p.y as f32, p.z as f32);
    // The native picker publishes a world-space point for an ordinary face
    // click. Require a matching face and reject points outside its current
    // body's placement, which can happen during an occurrence move.
    if view.selected_edge_ids.is_empty() {
        let [face] = view.selected_face_ids.as_slice() else {
            return None;
        };
        let hit = point(view.selected_surface_point.as_ref()?);
        let tolerance = extent.max_element() * 1.0e-5 + 1.0e-5;
        return (body.faces.iter().any(|candidate| candidate.id.0 == *face)
            && hit.is_finite()
            && (hit - center)
                .abs()
                .cmple(extent + Vec3::splat(tolerance))
                .all())
        .then_some(hit);
    }
    view.selected_edge_ids.iter().rev().find_map(|id| {
        let edge = body.edges.iter().find(|edge| edge.id.0 == *id)?;
        let last = edge.points.len().checked_sub(1)?;
        let midpoint =
            point(&edge.points[last / 2]).midpoint(point(&edge.points[last.div_ceil(2)]));
        let hit = transform.transform_point(midpoint);
        hit.is_finite().then_some(hit)
    })
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Glb {
    nodes: Vec<GlbNode>,
    meshes: Vec<GlbMesh>,
    accessors: Vec<Accessor>,
    buffer_views: Vec<BufferView>,
    materials: Vec<Material>,
}

#[derive(Deserialize)]
struct GlbNode {
    name: String,
    mesh: Option<usize>,
    #[serde(default)]
    translation: [f32; 3],
}

#[derive(Deserialize)]
struct GlbMesh {
    primitives: Vec<Primitive>,
}

#[derive(Deserialize)]
struct Primitive {
    attributes: Attributes,
    material: usize,
    mode: u32,
    indices: Option<usize>,
}

#[derive(Deserialize)]
#[serde(rename_all = "UPPERCASE")]
struct Attributes {
    position: usize,
    normal: usize,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Accessor {
    buffer_view: usize,
    #[serde(default)]
    byte_offset: usize,
    count: usize,
    component_type: u32,
    #[serde(rename = "type")]
    shape: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct BufferView {
    byte_offset: usize,
    byte_length: usize,
    byte_stride: Option<usize>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Material {
    pbr_metallic_roughness: Pbr,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Pbr {
    base_color_factor: [f32; 4],
    metallic_factor: f32,
    roughness_factor: f32,
}

fn vectors(asset: &Glb, bin: &[u8], index: usize) -> Option<Vec<[f32; 3]>> {
    let accessor = asset.accessors.get(index)?;
    let view = asset.buffer_views.get(accessor.buffer_view)?;
    if accessor.component_type != 5126 || accessor.shape != "VEC3" || view.byte_stride.is_some() {
        return None;
    }
    let data = bin.get(view.byte_offset..view.byte_offset.checked_add(view.byte_length)?)?;
    let end = accessor
        .byte_offset
        .checked_add(accessor.count.checked_mul(12)?)?;
    let data = data.get(accessor.byte_offset..end)?;
    Some(
        data.as_chunks::<12>()
            .0
            .iter()
            .map(|vector| {
                std::array::from_fn(|i| {
                    f32::from_le_bytes(vector[i * 4..i * 4 + 4].try_into().unwrap())
                })
            })
            .collect(),
    )
}

struct Joint {
    rest: Vec3,
    parts: Vec<(Mesh, StandardMaterial)>,
}

pub(super) struct Rig {
    root: Entity,
    joints: [(Entity, Vec3); JOINTS.len()],
}

/// Import the named rigid joints and unindexed triangles of the bundled
/// studio export. Other GLB files are not accepted by this loader.
fn mesh_parts() -> Option<[Joint; JOINTS.len()]> {
    let length = u32::from_le_bytes(MODEL.get(12..16)?.try_into().ok()?) as usize;
    let end = 20 + length;
    if MODEL.get(..4)? != b"glTF"
        || MODEL.get(16..20)? != b"JSON"
        || MODEL.get(end + 4..end + 8)? != b"BIN\0"
    {
        return None;
    }
    let asset: Glb = serde_json::from_slice(MODEL.get(20..end)?).ok()?;
    let bin = MODEL.get(end + 8..)?;
    let mut joints = Vec::with_capacity(JOINTS.len());
    for name in JOINTS {
        let node = asset.nodes.iter().find(|node| node.name == name)?;
        let mut parts = Vec::new();
        for primitive in &asset.meshes.get(node.mesh?)?.primitives {
            if primitive.mode != 4 || primitive.indices.is_some() {
                return None;
            }
            let positions = vectors(&asset, bin, primitive.attributes.position)?;
            let normals = vectors(&asset, bin, primitive.attributes.normal)?;
            if positions.is_empty() || positions.len() != normals.len() || positions.len() % 3 != 0
            {
                return None;
            }
            let mut mesh = Mesh::new(
                PrimitiveTopology::TriangleList,
                RenderAssetUsages::RENDER_WORLD,
            );
            mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
            mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
            let pbr = &asset
                .materials
                .get(primitive.material)?
                .pbr_metallic_roughness;
            let [r, g, b, a] = pbr.base_color_factor;
            let material = StandardMaterial {
                base_color: Color::linear_rgba(r, g, b, a),
                metallic: pbr.metallic_factor,
                perceptual_roughness: pbr.roughness_factor,
                cull_mode: None,
                ..default()
            };
            parts.push((mesh, material));
        }
        joints.push(Joint {
            rest: Vec3::from_array(node.translation),
            parts,
        });
    }
    joints.try_into().ok()
}

fn spawn_rig(world: &mut World) -> Option<Rig> {
    let parts = mesh_parts()?;
    let root = world
        .spawn((
            Name::new("Annie the Anvil"),
            Transform::IDENTITY,
            Visibility::Hidden,
        ))
        .id();
    let mut joints = [(root, Vec3::ZERO); JOINTS.len()];
    for (index, joint) in parts.into_iter().enumerate() {
        let parent = if (ARMS..SHINS).contains(&index) || index >= BROWS {
            joints[BODY].0
        } else {
            root
        };
        let entity = world
            .spawn((
                Name::new(JOINTS[index]),
                Transform::from_translation(joint.rest),
                Visibility::Inherited,
                ChildOf(parent),
            ))
            .id();
        for (mesh, material) in joint.parts {
            let mesh = world.resource_mut::<Assets<Mesh>>().add(mesh);
            let material = world
                .resource_mut::<Assets<StandardMaterial>>()
                .add(material);
            world.spawn((
                Mesh3d(mesh),
                MeshMaterial3d(material),
                ChildOf(entity),
                NotShadowCaster,
                bevy::picking::Pickable::IGNORE,
            ));
        }
        joints[index] = (entity, joint.rest);
    }
    Some(Rig { root, joints })
}

pub(super) fn apply(world: &mut World, pose: Option<Pose>, rig: &mut Option<Rig>) {
    let Some(pose) = pose else {
        if let Some(rig) = rig {
            world.entity_mut(rig.root).insert(Visibility::Hidden);
        }
        return;
    };
    if rig.is_none() {
        *rig = spawn_rig(world);
    }
    let Some(rig) = rig else {
        eprintln!("Could not load the bundled Annie 3D asset");
        return;
    };
    world
        .entity_mut(rig.root)
        .insert((pose.root, Visibility::Inherited));
    for ((entity, rest), mut offset) in rig.joints.iter().zip(pose.joints) {
        offset.translation += *rest;
        world.entity_mut(*entity).insert(offset);
    }
}
