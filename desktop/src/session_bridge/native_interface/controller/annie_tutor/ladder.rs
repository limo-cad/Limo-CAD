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
    let (a, phase) = active(world, &receipt.owner)?;
    let Task::Ladder { target_mm, .. } = a.plan().task else {
        return None;
    };
    (matches!(phase, Phase::Edit | Phase::Sample(_))
        && !annie::has_rejection(world, &receipt.owner, receipt.revision))
    .then_some(target_mm)
}

pub(in super::super) fn pick(
    world: &World,
    receipt: &DocumentReceipt,
    body: u64,
    index: usize,
) -> Option<EdgeId> {
    // Opening Measure hides the lesson panel. Check its command here only.
    // The async report has its own revision, target and geometry checks.
    if annie::visible_step(world, receipt, active(world, &receipt.owner)?) != Some(Step::Inspect) {
        return None;
    }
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

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn annie_ladder_archives_need_every_healthy_feature_and_a_new_measurement() {
        let a = Activity::for_recipe("annie-ladder").unwrap();
        let archives = [
            (
                include_bytes!(concat!(
                    env!("CARGO_MANIFEST_DIR"),
                    "/../examples/annie/pin-fit-ladder.limo"
                ))
                .as_slice(),
                Step::Practice,
            ),
            (
                include_bytes!(concat!(
                    env!("CARGO_MANIFEST_DIR"),
                    "/../examples/annie/deep-pin-fit-ladder.limo"
                ))
                .as_slice(),
                Step::Inspect,
            ),
        ];
        for (data, step) in archives {
            let archive = limo_cad_project_file::ProjectArchive::decode(data.to_vec()).unwrap();
            let model: serde_json::Map<String, Value> =
                serde_json::from_str(archive.model_json()).unwrap();
            let grade = |m: &serde_json::Map<String, Value>, p| feedback(m, (a, p)).1;
            assert_eq!(grade(&model, Phase::Edit), step);
            for hole in 0..3 {
                let h = &model["holes"][hole];
                assert_eq!(h["face_basis"]["origin"][2], 0.);
                assert_eq!(h["face_basis"]["normal"][2], -1.);
                let mut bad = model.clone();
                bad.get_mut("holes").unwrap()[hole]["diameter"] = json!(6.1);
                assert_eq!(grade(&bad, Phase::Complete), Step::Repair);
                let mut off = model.clone();
                off.get_mut("document").unwrap()["history"]["features"][hole + 2]["suppressed"] =
                    json!(true);
                assert_eq!(grade(&off, Phase::Observed), Step::Repair);
            }
            if step == Step::Inspect {
                for (index, expected) in [(0, "0 mm extra"), (2, "0.6 mm extra")] {
                    let (hint, step, _) = feedback(&model, (a, Phase::Sample(index)));
                    assert_eq!(step, Step::Inspect);
                    assert!(hint.observation.contains(expected), "{}", hint.observation);
                }
                assert_eq!(grade(&model, Phase::Observed), Step::Transfer);
            }
        }
    }
}
