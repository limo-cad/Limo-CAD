use super::*;
use serde::Deserialize;
use std::{
    f32::consts::{FRAC_PI_2, TAU},
    time::Instant,
};

const MODEL: &[u8] = include_bytes!("../../../../assets/annie/studio/3d/annie.glb");

#[derive(Resource, Default)]
pub(super) struct Presence {
    observed: Option<[u32; 3]>,
    walk: Option<Walk>,
}

#[derive(Clone, Copy, PartialEq)]
struct Layout {
    center: Vec2,
    radius: f32,
    floor: f32,
    scale: f32,
    focus: Vec2,
}

struct Walk {
    layout: Layout,
    session: String,
    start: f32,
    turn: f32,
    started: Instant,
}

impl Walk {
    fn angle(&self, now: Instant) -> (f32, f32) {
        let t = (now.duration_since(self.started).as_secs_f32() / 1.5).min(1.0);
        let eased = t * t * (3.0 - 2.0 * t);
        (self.start + self.turn * eased, t)
    }

    fn pose(&self, now: Instant) -> Transform {
        let (angle, t) = self.angle(now);
        let radial = Vec2::from_angle(angle);
        let foot = self.layout.center + radial * self.layout.radius;
        let focus = self.layout.focus - foot;
        let envelope = (t * (1.0 - t) * 4.0).clamp(0.0, 1.0);
        let step = (t * TAU * 4.0).sin() * envelope;
        let yaw = focus.to_angle() + FRAC_PI_2;
        Transform::from_translation(
            foot.extend(self.layout.floor + step.abs() * self.layout.scale * 0.004),
        )
        .with_rotation(
            Quat::from_rotation_z(yaw)
                * Quat::from_rotation_x(FRAC_PI_2)
                * Quat::from_rotation_z(step * 0.065),
        )
        .with_scale(Vec3::splat(self.layout.scale))
    }
}

pub(super) fn pose(world: &mut World, observed: [u32; 3]) -> Option<Transform> {
    let now = Instant::now();
    world.resource_scope(|world, mut presence: Mut<Presence>| {
        if presence.observed != Some(observed) {
            presence.observed = Some(observed);
            let model = world.resource::<ModelResource>();
            let view = world.resource::<PresentationResource>();
            let layout = if view.0.mode == ViewportMode::Solid
                && !model.transient_model
                && !section_view::active(world)
            {
                layout(world, model, &view.0)
            } else {
                None
            };
            let previous = presence.walk.take();
            presence.walk = layout.map(|layout| {
                if let Some(walk) = &previous {
                    if walk.session == model.session_id && walk.layout == layout {
                        return previous.unwrap();
                    }
                }
                let camera = world.resource::<CameraResource>().camera;
                let direction = Vec3::from_array(camera.position).truncate() - layout.center;
                let front = direction.try_normalize().unwrap_or(Vec2::NEG_Y);
                let toward_part = (layout.focus - layout.center)
                    .try_normalize()
                    .unwrap_or(front);
                let approach = (front + toward_part * 0.85).to_angle() + 0.24;
                let start = previous
                    .filter(|walk| {
                        walk.session == model.session_id
                            && walk.layout.center == layout.center
                            && walk.layout.radius == layout.radius
                    })
                    .map_or(approach - 0.65, |walk| walk.angle(now).0);
                let turn = (approach - start + std::f32::consts::PI).rem_euclid(TAU)
                    - std::f32::consts::PI;
                Walk {
                    layout,
                    session: model.session_id.clone(),
                    start,
                    turn,
                    started: now,
                }
            });
        }
        presence.walk.as_ref().map(|walk| walk.pose(now))
    })
}

fn layout(world: &World, model: &ModelResource, view: &ViewportPresentation) -> Option<Layout> {
    let cache = world.get::<ModelEdgeCache>(model.cache_entity?)?;
    let mut min = Vec3::splat(f32::INFINITY);
    let mut max = Vec3::splat(f32::NEG_INFINITY);
    let mut focus = None;
    for body in &model.document.scene.bodies {
        if view.hidden_body_ids.contains(&body.id.0) || view.ghosted_body_ids.contains(&body.id.0) {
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
            if focus.is_none()
                && view.selected_body_ids.contains(&body.id.0)
                && view
                    .selected_occurrence_id
                    .is_none_or(|id| Some(id) == occurrence)
            {
                focus = Some(
                    selection_point(view, body, &transform, center, extent)
                        .unwrap_or(center)
                        .truncate(),
                );
            }
        }
    }
    let span = (max - min).length();
    if !span.is_finite() || span <= 0.0 {
        return None;
    }
    let center = ((min + max) * 0.5).truncate();
    let scale = span * 3.0;
    Some(Layout {
        center,
        radius: (max - min).truncate().length() * 0.5 + scale * 0.078,
        floor: min.z,
        scale,
        focus: focus.unwrap_or(center),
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
    meshes: Vec<GlbMesh>,
    accessors: Vec<Accessor>,
    buffer_views: Vec<BufferView>,
    materials: Vec<Material>,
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

/// The bundled studio export consists of unindexed position/normal triangles.
/// Import only that asset shape without adding a loader for user-provided files.
fn mesh_parts() -> Option<Vec<(Mesh, StandardMaterial)>> {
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
    let mut parts = Vec::new();
    for primitive in &asset.meshes.first()?.primitives {
        if primitive.mode != 4 || primitive.indices.is_some() {
            return None;
        }
        let mut positions = vectors(&asset, bin, primitive.attributes.position)?;
        let normals = vectors(&asset, bin, primitive.attributes.normal)?;
        if positions.is_empty() || positions.len() != normals.len() || positions.len() % 3 != 0 {
            return None;
        }
        // The studio mesh rests with its shoe soles at y = -0.45 mm.
        for vertex in &mut positions {
            vertex[1] += 0.000_450_217_2;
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
    Some(parts)
}

pub(super) fn apply(world: &mut World, pose: Option<Transform>, root: &mut Option<Entity>) {
    if let Some(root) = *root {
        let mut entity = world.entity_mut(root);
        if let Some(pose) = pose {
            entity.insert((pose, Visibility::Inherited));
        } else {
            entity.insert(Visibility::Hidden);
        }
    } else if let Some(pose) = pose {
        let Some(parts) = mesh_parts() else {
            eprintln!("Could not load the bundled Annie 3D asset");
            return;
        };
        let entity = world
            .spawn((Name::new("Annie the Anvil"), pose, Visibility::Inherited))
            .id();
        for (mesh, material) in parts {
            let mesh = world.resource_mut::<Assets<Mesh>>().add(mesh);
            let material = world
                .resource_mut::<Assets<StandardMaterial>>()
                .add(material);
            world.spawn((
                Mesh3d(mesh),
                MeshMaterial3d(material),
                ChildOf(entity),
                NotShadowCaster,
            ));
        }
        *root = Some(entity);
    }
}
