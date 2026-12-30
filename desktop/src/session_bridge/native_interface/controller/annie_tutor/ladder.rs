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
    through(scene, body, z, 9., X, DIAMETERS)
}

// Reuse the same geometric standard for a restored single opening and an
// uncut plate paused immediately before Hole. Never trust a feature count alone.
fn through<const N: usize>(
    scene: &SolidSceneDto,
    body: u64,
    z: f64,
    cy: f64,
    xs: [f64; N],
    diameters: [f64; N],
) -> Option<[EdgeId; N]> {
    let [plate] = scene.bodies.as_slice() else {
        return None;
    };
    if !scene.errors.is_empty()
        || plate.id.0 != body
        || plate.faces.len() != 6 + N
        || plate.edges.len() != 12 + 3 * N
    {
        return None;
    }
    let end = |height, direction| {
        plate.faces.iter().find(|f| {
            f.outer_shell == Some(true)
                && f.planar_inner_ring_edge_keys.len() == N
                && f.plane
                    .is_some_and(|p| near(p.origin[2], height) && near(p.normal[2], direction))
        })
    };
    let bottom = end(0., -1.)?;
    let top = end(z, 1.)?;
    let opening = |i: usize| {
        let on_axis = |x, y, r| near(x, xs[i]) && near(y, cy) && near(2. * r, diameters[i]);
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
    let mut edges = [EdgeId(0); N];
    for (i, edge) in edges.iter_mut().enumerate() {
        *edge = opening(i)?;
    }
    Some(edges)
}

fn installed<'a>(world: &'a World, receipt: &DocumentReceipt) -> Option<&'a SolidSceneDto> {
    (native_viewport::interface_view(world).0 == receipt.owner.document_id
        && annie_live::installed(world, receipt)
        && !native_viewport::interface_transient(world))
    .then(|| native_viewport::interface_geometry(world).scene.as_ref())
}

pub(in super::super) fn verified(
    world: &World,
    receipt: &DocumentReceipt,
    activity: Activity,
    part: Evidence,
) -> bool {
    let Some(scene) = installed(world, receipt) else {
        return false;
    };
    match activity.plan().task {
        Task::Bore { .. } => through(scene, part.body, 8., 10., [15.], [part.actual]).is_some(),
        Task::Pins { .. } => pins::matches(scene, part.actual),
        Task::Pose { .. } => part.pose.is_some_and(|p| p.matches(scene, part.body)),
        Task::Restore { .. } if part.actual == 2. => {
            through(scene, part.body, 8., 10., [], []).is_some()
        }
        Task::Restore { .. } => restored(scene, part.body).is_some(),
        Task::Ladder { .. } => mouths(scene, part.body, part.actual).is_some(),
        _ => false,
    }
}

pub(in super::super) fn coupon(
    world: &World,
    receipt: &DocumentReceipt,
    body: u64,
    bore: u16,
) -> bool {
    installed(world, receipt)
        .and_then(|scene| through(scene, body, 8., 10., [15.], [f64::from(bore) / 100.]))
        .is_some()
}

fn restored(scene: &SolidSceneDto, body: u64) -> Option<EdgeId> {
    let [edge] = through(scene, body, 8., 10., [15.], [6.])?;
    Some(edge)
}

pub(in super::super) fn demonstration(
    world: &World,
    receipt: &DocumentReceipt,
    body: u64,
    diameter: f64,
) -> Option<EdgeId> {
    let progress = active(world, &receipt.owner)?;
    if !progress.0.fit_coupon() || annie::visible_step(world, receipt, progress).is_none() {
        return None;
    }
    let [edge] = through(installed(world, receipt)?, body, 8., 10., [15.], [diameter])?;
    Some(edge)
}

enum Target {
    Bore(EdgeId, f64),
    Guide([EdgeId; 3]),
    Restored(EdgeId),
}

fn pending(world: &World, receipt: &DocumentReceipt, body: u64) -> Option<Target> {
    let (a, phase) = active(world, &receipt.owner)?;
    if !matches!(phase, Phase::Edit | Phase::Sample(_))
        || annie::has_rejection(world, &receipt.owner, receipt.revision)
    {
        return None;
    }
    match a.plan().task {
        Task::Bore { pin_mm, gap_mm, .. } => {
            let d = pin_mm + 2. * gap_mm;
            let [edge] = through(installed(world, receipt)?, body, 8., 10., [15.], [d])?;
            Some(Target::Bore(edge, d))
        }
        Task::Ladder { target_mm, .. } => {
            mouths(installed(world, receipt)?, body, target_mm).map(Target::Guide)
        }
        Task::Restore { .. } => restored(installed(world, receipt)?, body).map(Target::Restored),
        _ => None,
    }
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
    match pending(world, receipt, body)? {
        Target::Guide(ids) => ids.get(index).copied(),
        Target::Restored(id) | Target::Bore(id, _) => (index == 0).then_some(id),
    }
}

pub(in super::super) fn measured(
    world: &mut World,
    receipt: &DocumentReceipt,
    body: u64,
    edge: EdgeId,
    radius: f64,
) {
    let phase = match pending(world, receipt, body) {
        Some(Target::Bore(id, d)) if edge == id && near(2. * radius, d) => Phase::Observed,
        Some(Target::Restored(id)) if edge == id && near(radius, 3.) => Phase::Observed,
        Some(Target::Guide(ids)) => {
            let Some(i) = ids.iter().position(|id| *id == edge) else {
                return;
            };
            if !near(2. * radius, DIAMETERS[i]) {
                return;
            }
            if i == 1 {
                Phase::Observed
            } else {
                Phase::Sample(i)
            }
        }
        _ => return,
    };
    let mut lesson = world.resource_mut::<Lesson>();
    lesson.phase = phase;
    lesson.evidence = Some(receipt.clone());
}

pub(in super::super) fn repair(activity: Activity) -> annie::Finding {
    let (Task::Pins { repair, .. }
    | Task::Bore { repair, .. }
    | Task::Pose { repair, .. }
    | Task::Ladder { repair, .. }
    | Task::Restore { repair, .. }) = &activity.plan().task
    else {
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

// A Through All cut can start inside a thicker plate. This is evidence
// for a repair only. Never pass it to the grading or proposal paths.
#[derive(Clone, Copy, PartialEq)]
pub(in super::super) struct ChangedStock {
    body: u64,
    depth: f64,
    diameter: f64,
}

// Width at the entrance is still observable during repair. Keep these
// facts separate from the Evidence that can unlock grading and Creative.
#[derive(Clone, Copy)]
pub(in super::super) struct Entrance {
    pub(super) diameter: f64,
    pub(super) depth: f64,
    pub(super) capped: bool,
}

impl ChangedStock {
    pub(in super::super) fn read(model: &serde_json::Map<String, Value>) -> Option<Self> {
        let (body, depth) = assessment::checked_extrusion(model, 1, 3)?;
        if depth <= 0. || near(depth, 8.) {
            return None;
        }
        let bounds = limo_cad_session_publication::annie::finding::rectangular_profile_bounds(
            &model.get("sketches")?[0]["snapshot"],
        )?;
        let [h] = model.get("holes")?.as_array()?.as_slice() else {
            return None;
        };
        let steps = &model["document"]["history"]["features"];
        let step = &steps[2];
        let plane = &h["face_basis"];
        if !bounds
            .into_iter()
            .zip([0., 0., 30., 20.])
            .all(|(a, b)| near(a, b))
            || steps[1]["name"] != "Extrude1"
            || step["name"] != "Hole1"
            || step["kind"] != "hole"
            || !step["id"].is_u64()
            || step["id"] != h["feature_id"]
            || h["body_id"] != body
            || h["style"] != "simple"
            || h["extent"]["type"] != "through_all"
            || !h["thread"].is_null()
            || h["flip"] != false
            || !near(plane["origin"][2].as_f64()?, 8.)
            || !near(plane["normal"][2].as_f64()?, 1.)
        {
            return None;
        }
        Some(Self {
            body,
            depth,
            diameter: h["diameter"].as_f64()?,
        })
    }

    // Both boundary circles must belong to the same centered wall.
    // The upper one here bounds a disk inside the stock, not an exit.
    fn capped(self, scene: &SolidSceneDto) -> bool {
        let [plate] = scene.bodies.as_slice() else {
            return false;
        };
        if !scene.errors.is_empty()
            || plate.id.0 != self.body
            || plate.edges.len() != 15
            || plate.faces.len() != 8
        {
            return false;
        }
        let plane = |z, normal| {
            plate.faces.iter().find(|f| {
                f.outer_shell == Some(true)
                    && f.plane
                        .is_some_and(|p| near(p.origin[2], z) && near(p.normal[2], normal))
            })
        };
        let (Some(bottom), Some(top)) = (plane(0., -1.), plane(self.depth, 1.)) else {
            return false;
        };
        let [entry] = bottom.planar_inner_ring_edge_keys.as_slice() else {
            return false;
        };
        if !top.planar_inner_ring_edge_keys.is_empty() {
            return false;
        }
        let Some(wall) = plate.faces.iter().find(|f| {
            f.outer_shell == Some(true)
                && f.edge_keys.contains(entry)
                && f.cylinder.as_ref().is_some_and(|c| {
                    near(c.axis.z.abs(), 1.)
                        && near(c.origin.x, 15.)
                        && near(c.origin.y, 10.)
                        && near(2. * c.radius, self.diameter)
                })
        }) else {
            return false;
        };
        let ring = |key: &str, z| {
            plate.edges.iter().any(|e| {
                e.key == key
                    && e.circle.is_some_and(|c| {
                        c.closed
                            && near(c.normal.z.abs(), 1.)
                            && near(c.center.x, 15.)
                            && near(c.center.y, 10.)
                            && near(c.center.z, z)
                            && near(c.radius * 2., self.diameter)
                    })
            })
        };
        ring(entry, 0.)
            && plate.faces.iter().any(|f| {
                let [edge] = f.edge_keys.as_slice() else {
                    return false;
                };
                f.outer_shell == Some(true)
                    && wall.edge_keys.contains(edge)
                    && f.plane.is_some_and(|p| {
                        near(p.normal[2], -1.)
                            && p.origin[2] > 0.
                            && p.origin[2] < self.depth
                            && ring(edge, p.origin[2])
                    })
            })
    }

    pub(in super::super) fn diagnosis(
        self,
        world: &World,
        receipt: &DocumentReceipt,
    ) -> Option<(annie::Finding, Entrance)> {
        let scene = installed(world, receipt)?;
        let (card, capped) =
            if through(scene, self.body, self.depth, 10., [15.], [self.diameter]).is_some() {
                (&content::COURSE.open_stock, false)
            } else if self.depth > 8. && self.capped(scene) {
                (&content::COURSE.capped_stock, true)
            } else {
                return None;
            };
        let entrance = Entrance {
            diameter: self.diameter,
            depth: self.depth,
            capped,
        };
        Some((
            annie::Finding {
                title: card.title.clone(),
                observation: card
                    .observation
                    .replace("{depth}", &assessment::mm(self.depth)),
                action: card.action.clone(),
                body_id: Some(self.body),
                lesson: None,
            },
            entrance,
        ))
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
