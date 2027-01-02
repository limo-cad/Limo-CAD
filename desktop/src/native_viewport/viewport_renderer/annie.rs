//! Annie occupies the free strip at the side of the model. Stage her in
//! camera space and send her behind the part whenever they could overlap.
use super::*;
use std::{
    f32::consts::PI,
    time::{Duration, Instant},
};

#[path = "annie_acting.rs"]
mod acting;
#[path = "annie_material.rs"]
mod material;
#[path = "annie_sculpt.rs"]
mod sculpt;
pub(super) fn install(app: &mut App) {
    material::install(app);
}

const BODY: usize = 0;
const FEET: usize = 1;
const SHINS: usize = 3;
const ARMS: usize = 5;
const ELBOWS: usize = 7;
const HANDS: usize = 9;
const PUPILS: usize = 11;
const LIDS: usize = 13;
const BROWS: usize = 15;
const MOUTH: usize = 17;
const FINGER: usize = MOUTH + 1;
const COUNT: usize = FINGER + 1;

fn sign(i: usize) -> f32 {
    if i == 0 {
        -1.
    } else {
        1.
    }
}
fn ease(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

#[derive(Resource, Default)]
pub(super) struct Presence {
    observed: Option<[u32; 3]>,
    answering_edit: bool,
    target: Option<u64>,
    owner: String,
    layout: Option<Layout>,
    view: Option<(ViewportCamera, UVec2)>,
    quiet_at: Option<Instant>,
    navigating: bool,
    wake: QuietWake,
    last: Option<Staging>,
    acting: acting::Director,
}

#[derive(Clone, Copy, PartialEq)]
struct Layout {
    min: Vec3,
    max: Vec3,
    focus: Vec3,
    requested: bool,
}

#[derive(Clone, Copy, PartialEq)]
pub(super) struct Pose {
    pub(super) portrait: Option<Rect>,
    root: Transform,
    joints: [Transform; COUNT],
}

#[derive(Clone, Copy)]
struct Staging {
    // Horizontal and vertical anchor in NDC. Width in units of viewport height.
    center: Vec2,
    width: f32,
    joints: [Transform; COUNT],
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

fn frame(
    camera: &CameraProjectionBasis,
    layout: Layout,
    size: Vec2,
    teaching: bool,
) -> (Vec2, f32) {
    let space = projected_bounds(camera, layout.min, layout.max)
        .map_or(0., |b| ((b.min.x + 1.) * 0.5 * size.x).max(0.));
    let preferred = if teaching { 223. } else { 119. };
    // The head alone can fit while the extended hand crosses the model.
    // Budget the complete gesture before deciding whether the rig can
    // stand in front of the grid. Behind a panned part keep it legible.
    let px = ((space - 24.) * 0.78)
        .clamp(94., preferred)
        .min(size.x * 0.27)
        .min(size.y * 0.32);
    // With an enlarged editor the arm can swing into Annie's brow. Leave
    // headroom for the gesture, while keeping both feet above the camera bar.
    let crowded = space < px + 36. && size.x < 600.;
    let (px, y) = if crowded {
        (px.min(size.x * 0.22).min(size.y * 0.26), -0.43)
    } else {
        (px, -0.37)
    };
    // When a question leaves a narrow canvas, use the measured gap
    // beside the part. A fixed inset can hide half the face behind it.
    let (px, center_x) = if size.x < 400. && crowded {
        let px = px.min((space - 10.).max(36.));
        (px, 5. + 0.5 * px)
    } else {
        (px, 18. + 0.445 * px)
    };
    (Vec2::new(-1. + 2. * center_x / size.x, y), px / size.y)
}

impl Staging {
    fn place(self, camera: &CameraProjectionBasis, layout: Layout) -> Pose {
        let center = layout.min.midpoint(layout.max);
        let half = (layout.max - layout.min) * 0.5;
        let back = (center - camera.origin).dot(camera.forward) + half.dot(camera.forward.abs());
        // The articulated envelope is inside a sphere of radius 105 mm.
        // The depth margin also scales with camera FOV and the chosen size.
        let per_depth = 2. * self.width * camera.tangent / 140.;
        let ray = camera.forward
            + camera.tangent
                * (camera.right * self.center.x * camera.aspect + camera.up * self.center.y);
        let camera_rotation =
            Quat::from_mat3(&Mat3::from_cols(camera.right, camera.up, -camera.forward));
        let facing = Quat::from_rotation_arc(-camera.forward, -ray.normalize()) * camera_rotation;
        let rotation = facing * Quat::from_rotation_x(0.164) * Quat::from_rotation_y(0.315);
        // Project a conservative box including the extended pointer. Use a
        // unit depth to avoid cancellation on distant assembly instances.
        let mut safe_edge = f32::NEG_INFINITY;
        for y in [-50., 54.] {
            for z in [-27., 34.] {
                let edge = ray + rotation * Vec3::new(86., y, z) * per_depth;
                safe_edge = safe_edge.max(
                    edge.dot(camera.right)
                        / (edge.dot(camera.forward) * camera.aspect * camera.tangent),
                );
            }
        }
        // Only move in front of the grid when all visible bodies project
        // beyond the entire gesture. Crossing that boundary changes depth
        // without changing apparent size or pose.
        let depth = if projected_bounds(camera, layout.min, layout.max)
            .is_some_and(|b| b.min.x > safe_edge)
        {
            (center - camera.origin).dot(camera.forward) * 0.43
        } else {
            (back + half.length() * 0.02).max(half.length() * 0.4)
                / (1. - 105. * per_depth).max(0.25)
        };
        let scale = per_depth * depth;
        let foot = camera.origin + ray * depth - rotation * Vec3::Y * (46. * scale);
        Pose {
            portrait: None,
            root: Transform::from_translation(foot)
                .with_rotation(rotation)
                .with_scale(Vec3::splat(scale)),
            joints: self.joints,
        }
    }
}

pub(super) fn pose(world: &mut World, observed: [u32; 3], size: UVec2) -> Option<Pose> {
    let now = Instant::now();
    world.resource_scope(|world, mut state: Mut<Presence>| {
        let model = world.resource::<ModelResource>();
        let cue = world
            .get_resource::<AnnieTarget>()
            .filter(|cue| cue.document == model.session_id);
        let target = cue.and_then(|cue| cue.body_id);
        let teaching = cue.is_some_and(|cue| cue.teaching || cue.viseme.is_some());
        let expression = cue.map_or(AnnieExpression::Rest, |cue| cue.expression);
        let viseme = cue.and_then(|cue| cue.viseme);
        if state.owner != model.session_id {
            *state = Presence {
                owner: model.session_id.clone(),
                ..default()
            };
        }
        if let Some(bounds) = cue.and_then(|c| c.portrait) {
            state.last = None;
            // Isolated on its own layer. The same articulated model, lighting
            // and interruptible performance can now face the paper from the
            // sidebar even when a large assembly fills the entire viewport.
            let view = world.resource::<CameraResource>().camera;
            let camera = camera_projection(view, (size.x as f32, size.y as f32))?;
            let (joints, active) = state.acting.sample(
                now,
                acting::Cue {
                    expression,
                    viseme,
                    gaze: Vec2::new(1., -0.23),
                    tracking: true,
                },
            );
            if active {
                world.resource::<NativeInterfaceHandle>().request_redraw();
            }
            let center = camera.origin + camera.forward * 300.;
            let mut pose = Staging {
                center: Vec2::ZERO,
                width: portrait_height(size) / size.y as f32 * 1.15,
                joints,
            }
            .place(
                &camera,
                Layout {
                    min: center,
                    max: center,
                    focus: center,
                    requested: false,
                },
            );
            pose.portrait = Some(bounds);
            return Some(pose);
        }
        // Show the character only for an explicit, current editor question.
        // The rolled-back input is never a target for automatic coaching.
        let edit = cue.is_some_and(|c| c.answering_edit);
        if state.observed != Some(observed)
            || state.target != target
            || state.answering_edit != edit
        {
            state.answering_edit = edit;
            state.observed = Some(observed);
            state.target = target;
            let view = &world.resource::<PresentationResource>().0;
            state.layout = if view.mode == ViewportMode::Solid
                && (!model.transient_model || edit)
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
        let Some(layout) = state.layout else {
            state.last = None;
            state.acting = default();
            return None;
        };
        let view = world.resource::<CameraResource>().camera;
        let camera = camera_projection(view, (size.x as f32, size.y as f32))?;
        let changed = state
            .view
            .replace((view, size))
            .is_some_and(|old| old != (view, size));
        let navigating =
            crate::session_bridge::native_interface::controller::camera_motion_active(world);
        let handle = world.resource::<NativeInterfaceHandle>();
        let navigation_changed = std::mem::replace(&mut state.navigating, navigating) != navigating;
        if changed || navigation_changed {
            let deadline = now + CAMERA_QUIET;
            state.quiet_at = Some(deadline);
            state.wake.arm(deadline, handle.clone());
        }
        if navigating || state.quiet_at.is_some_and(|deadline| now < deadline) {
            return state.last.map(|p| p.place(&camera, layout));
        }
        state.quiet_at = None;
        let viewport = world.resource::<ViewportSizeResource>();
        let logical = Vec2::new(viewport.logical_width, viewport.logical_height);
        if logical.x < 240. || logical.y < 160. {
            return None;
        }
        // During a Move/Copy answer the editor steps aside, but the rotation
        // rings remain at the pivot. Allow for the handles as well as the part.
        let preview = &world.resource::<PreviewResource>().value;
        let moving = edit
            && matches!(preview.arrows.as_slice(), [x, y, z]
                if x.start == y.start && y.start == z.start);
        let (center, width) = if moving {
            // A large UI scale can put the ring just inside the first
            // position. Try the space below it before giving up the gesture.
            let spot = [(0.19, 0.76), (0.17, 0.79), (0.15, 0.81)]
                .into_iter()
                .find_map(|(height, down)| {
                    let px = (logical.y * height).min(74.);
                    let x = 8. + px * 0.5;
                    let y = logical.y * down;
                    let occupied = preview.lines.iter().any(|line| {
                        line.segments.as_chunks::<3>().0.iter().any(|&p| {
                            project(&camera, Vec3::from_array(p)).is_some_and(|(q, _)| {
                                let at = (Vec2::ONE + q * Vec2::new(1., -1.)) * 0.5 * logical;
                                (at - Vec2::new(x, y)).abs().max_element() < px * 0.58 + 6.
                            })
                        })
                    });
                    (!occupied).then_some((
                        Vec2::new(2. * x / logical.x - 1., 1. - 2. * y / logical.y),
                        px / logical.y,
                    ))
                });
            let Some(spot) = spot else {
                state.last = None;
                return None;
            };
            spot
        } else {
            frame(&camera, layout, logical, teaching)
        };
        // A changed flag or question can redirect the eyes without
        // changing the selection or invalidating the cached body bounds.
        let reading = cue
            .and_then(|c| c.measure_focus)
            .and_then(|p| project(&camera, p))
            .map(|p| p.0)
            .filter(|p| p.abs().max_element() <= 1.);
        let focus = reading
            .or_else(|| project(&camera, layout.focus).map(|p| p.0))
            .unwrap_or_default();
        let gaze = ((focus - center) * Vec2::new(camera.aspect, 1.)).normalize_or_zero();
        let cue = acting::Cue {
            expression,
            viseme,
            gaze,
            tracking: reading.is_some() || layout.requested,
        };
        let (joints, active) = state.acting.sample(now, cue);
        if active {
            handle.request_redraw();
        }
        let stage = Staging {
            center,
            width,
            joints,
        };
        state.last = Some(stage);
        Some(stage.place(&camera, layout))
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

// The main and transient views use layers 0 and 1. Workshop examples use 2.
const PORTRAIT: usize = 3;

pub(super) fn portrait_height(size: UVec2) -> f32 {
    size.min_element() as f32 * 0.24
}

pub(super) fn set_portrait(world: &mut World, enabled: bool) {
    let mut cameras =
        world.query_filtered::<(Entity, Has<NativeCadCamera>), With<NativeViewportCamera>>();
    let ids: Vec<_> = cameras.iter(world).collect();
    for (camera, main) in ids {
        let layer = match (enabled, main) {
            (true, true) => RenderLayers::layer(PORTRAIT),
            (true, false) => RenderLayers::none(),
            (false, true) => RenderLayers::default(),
            (false, false) => RenderLayers::layer(1),
        };
        world.entity_mut(camera).insert(layer);
    }
}

pub(super) struct Rig {
    root: Entity,
    joints: [(Entity, Vec3); COUNT],
}

fn spawn_rig(world: &mut World) -> Rig {
    let root = world
        .spawn((
            Name::new("Annie the Anvil"),
            Transform::IDENTITY,
            Visibility::Hidden,
        ))
        .id();
    let mut joints = [(root, Vec3::ZERO); COUNT];
    let finish = world
        .resource_mut::<Assets<material::Forged>>()
        .add(material::Forged {
            studio: Vec4::new(0.43, 1.13, 0.92, 0.),
        });
    for part in sculpt::model() {
        let parent = part.parent.map_or(root, |i| joints[i].0);
        let mesh = world.resource_mut::<Assets<Mesh>>().add(part.mesh);
        let entity = world
            .spawn((
                Mesh3d(mesh),
                RenderLayers::default().with(PORTRAIT),
                MeshMaterial3d(finish.clone()),
                ChildOf(parent),
                Transform::from_translation(part.pivot),
                NotShadowCaster,
                bevy::picking::Pickable::IGNORE,
            ))
            .id();
        joints[part.joint] = (entity, part.pivot);
    }
    let shadow = world.resource_mut::<Assets<Mesh>>().add(sculpt::shadow());
    let ink = world
        .resource_mut::<Assets<StandardMaterial>>()
        .add(StandardMaterial {
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            cull_mode: None,
            ..default()
        });
    world.spawn((
        Mesh3d(shadow),
        RenderLayers::default().with(PORTRAIT),
        MeshMaterial3d(ink),
        ChildOf(root),
        NotShadowCaster,
        bevy::picking::Pickable::IGNORE,
    ));
    Rig { root, joints }
}

pub(super) fn apply(world: &mut World, pose: Option<Pose>, rig: &mut Option<Rig>) {
    let Some(pose) = pose else {
        if let Some(rig) = rig {
            world.entity_mut(rig.root).insert(Visibility::Hidden);
        }
        return;
    };
    let rig = rig.get_or_insert_with(|| spawn_rig(world));
    world
        .entity_mut(rig.root)
        .insert((pose.root, Visibility::Inherited));
    for ((entity, rest), mut offset) in rig.joints.iter().zip(pose.joints) {
        offset.translation += *rest;
        world.entity_mut(*entity).insert(offset);
    }
}

#[cfg(test)]
#[path = "annie_tests.rs"]
mod tests;
