//! A through-all setting is a direction and an extent, not proof of two openings.
//! Require both complete feature history and exact outer-shell rings in the
//! rendered document. A buried start still gives a cylinder of the right size.
use super::*;
use limo_cad_core::EdgeId;
use limo_cad_solid::SolidSceneDto;

pub(super) const DIAMETERS: [f64; 3] = [6., 6.3, 6.6];
const X: [f64; 3] = [8., 24., 40.];
fn near(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-6
}

pub(super) fn history(model: &serde_json::Map<String, Value>, body: u64, bounds: [f64; 4]) -> bool {
    let Some(holes) = model.get("holes").and_then(Value::as_array) else {
        return false;
    };
    let features = &model["document"]["history"]["features"];
    bounds
        .into_iter()
        .zip([0., 0., 48., 18.])
        .all(|(a, b)| near(a, b))
        && holes.len() == 3
        && holes.iter().enumerate().all(|(i, h)| {
            let step = &features[i + 2];
            step["kind"] == "hole"
                && step["id"].is_u64()
                && h["feature_id"] == step["id"]
                && h["body_id"] == body
                && h["extent"]["type"] == "through_all"
                && h["style"] == "simple"
                && h["thread"].is_null()
                && h["diameter"]
                    .as_f64()
                    .is_some_and(|d| near(d, DIAMETERS[i]))
        })
}

pub(in super::super) fn mouths(scene: &SolidSceneDto, body: u64, z: f64) -> Option<[EdgeId; 3]> {
    let [plate] = scene.bodies.as_slice() else {
        return None;
    };
    if !scene.errors.is_empty()
        || plate.id.0 != body
        || plate.faces.len() != 9
        || plate.edges.len() != 21
    {
        return None;
    }
    let end = |height, direction| {
        plate.faces.iter().find(|f| {
            f.outer_shell == Some(true)
                && f.planar_inner_ring_edge_keys.len() == 3
                && f.plane
                    .is_some_and(|p| near(p.origin[2], height) && near(p.normal[2], direction))
        })
    };
    let bottom = end(0., -1.)?;
    let top = end(z, 1.)?;
    let opening = |i: usize| {
        let on_axis = |x, y, r| near(x, X[i]) && near(y, 9.) && near(2. * r, DIAMETERS[i]);
        let wall = plate.faces.iter().find(|f| {
            f.outer_shell == Some(true)
                && f.cylinder.as_ref().is_some_and(|c| {
                    near(c.axis.z.abs(), 1.) && on_axis(c.origin.x, c.origin.y, c.radius)
                })
        })?;
        let ring = |keys: &[String], height| {
            plate
                .edges
                .iter()
                .find(|edge| {
                    keys.contains(&edge.key)
                        && wall.edge_keys.contains(&edge.key)
                        && edge.circle.as_ref().is_some_and(|c| {
                            c.closed
                                && near(c.center.z, height)
                                && near(c.normal.z.abs(), 1.)
                                && on_axis(c.center.x, c.center.y, c.radius)
                        })
                })
                .map(|e| e.id)
        };
        ring(&bottom.planar_inner_ring_edge_keys, 0.)?;
        ring(&top.planar_inner_ring_edge_keys, z)
    };
    Some([opening(0)?, opening(1)?, opening(2)?])
}

pub(in super::super) fn openings(
    world: &World,
    receipt: &DocumentReceipt,
    body: u64,
    depth: f64,
) -> Option<[EdgeId; 3]> {
    if native_viewport::interface_view(world).0 != receipt.owner.document_id
        || !annie_live::installed(world, receipt)
        || native_viewport::interface_transient(world)
    {
        return None;
    }
    mouths(
        native_viewport::interface_geometry(world).scene,
        body,
        depth,
    )
}

fn pending(world: &World, receipt: &DocumentReceipt) -> Option<f64> {
    let progress @ (a, phase) = active(world, &receipt.owner)?;
    let Task::Ladder { target_mm, .. } = a.plan().task else {
        return None;
    };
    (matches!(phase, Phase::Edit | Phase::Sample(_))
        && annie::visible_step(world, receipt, progress) == Some(Step::Inspect))
    .then_some(target_mm)
}

pub(in super::super) fn pick(
    world: &World,
    receipt: &DocumentReceipt,
    body: u64,
    index: usize,
) -> Option<EdgeId> {
    openings(world, receipt, body, pending(world, receipt)?)?
        .get(index)
        .copied()
}

pub(in super::super) fn measured(
    world: &mut World,
    receipt: &DocumentReceipt,
    body: u64,
    edge: EdgeId,
    radius: f64,
) {
    let Some(depth) = pending(world, receipt) else {
        return;
    };
    let Some(ids) = openings(world, receipt, body, depth) else {
        return;
    };
    let Some(i) = ids.iter().position(|id| *id == edge) else {
        return;
    };
    if near(2. * radius, DIAMETERS[i]) {
        let mut l = world.resource_mut::<Lesson>();
        l.phase = if i == 1 {
            Phase::Observed
        } else {
            Phase::Sample(i)
        };
        l.evidence = Some(receipt.clone());
    }
}

pub(in super::super) fn repair(activity: Activity) -> annie::Finding {
    let Task::Ladder { repair, .. } = &activity.plan().task else {
        unreachable!()
    };
    annie::Finding {
        title: repair.title.clone(),
        observation: repair.observation.clone(),
        action: repair.action.clone(),
        body_id: None,
        lesson: None,
    }
}
