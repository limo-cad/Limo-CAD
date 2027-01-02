//! Inspect the engine's ordering constraints without editing or rolling back.
//! Only the explicit "Find step" action moves the selection in Design History.
use super::*;
use limo_cad_core::{BodyId, FeatureId, FeatureStatus};
use limo_cad_sketch::{HistoryLinks, HistorySetting};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Action {
    Open(u64),
    CompareTrial,
    Follow(u64),
    CheckPull(u64),
    CheckRim(u64),
    MeasureRim(u64),
    Page(bool),
    Back,
    Find,
}

pub(super) struct Trace {
    links: HistoryLinks,
    cursor: FeatureId,
    page: usize,
    trail: Vec<(FeatureId, usize)>,
    body: bool,
    comparison: Option<Comparison>,
    rim_check: Option<RimCheck>,
    pub(super) section: Option<section_review::EndTrace>,
    copies: Option<CopyUse>,
}

/// A feature link and a physical placement are different kinds of use.
/// Keep the body association only at its current active writer.
struct CopyUse {
    body: BodyId,
    ids: Vec<u64>,
}

impl CopyUse {
    fn label(&self) -> String {
        let body = self.body.0;
        let n = self.ids.len();
        let list = self
            .ids
            .iter()
            .take(4)
            .map(u64::to_string)
            .collect::<Vec<_>>()
            .join(", ");
        match self.ids.as_slice() {
            [id] => format!("B{body}   ·   1 placement   ·   Copy {id}"),
            _ if n > 4 || list.len() > 20 => format!("B{body}   ·   {n} copies share this body"),
            _ => format!("B{body}   ·   {n} copies   ·   {list}"),
        }
    }
}

fn snapshot(
    engine: &AppState,
    bridge: &SessionBridgeState,
    receipt: &DocumentReceipt,
    body: Option<BodyId>,
    step: Option<FeatureId>,
) -> Result<(HistoryLinks, Option<CopyUse>), String> {
    bridge.with_native_document_receipt(engine, &receipt.owner, |current| {
        if current != receipt.revision {
            return Err("The design changed. Choose a feature again.".into());
        }
        let links = engine.history_links();
        let frame = engine.viewport_frame();
        let copies = body
            .or_else(|| {
                let mut writers = links
                    .last_active_writer
                    .iter()
                    .filter(|(_, writer)| Some(**writer) == step);
                let (&id, _) = writers.next()?;
                writers.next().is_none().then_some(id)
            })
            .and_then(|body| {
                if frame.instance_body_poses.len() < 2 || !frame.document.scene.errors.is_empty() {
                    return None;
                }
                // Hidden copies and copies excluded from the current order still
                // use this body. Do not reduce this set to the current selection.
                let mut ids = frame
                    .instance_body_poses
                    .iter()
                    .filter(|pose| pose.body_id == body)
                    .map(|pose| pose.occurrence_id.0)
                    .collect::<Vec<_>>();
                ids.sort_unstable();
                ids.dedup();
                (!ids.is_empty()).then_some(CopyUse { body, ids })
            });
        Ok((links, copies))
    })
}

// Ask for a check before giving away the result. A through-all setting can
// start inside a thicker part. Match the physical entrance on either end.
#[derive(Clone, Copy)]
enum RimCheck {
    Unclear,
    Found {
        body: BodyId,
        edge: limo_cad_core::EdgeId,
        near: bool,
        diameter: f64,
        wall: passage::Channel,
    },
}

impl RimCheck {
    fn read(world: &World, trace: &Trace, tree: &FeatureTree) -> Option<Self> {
        use limo_cad_occt::measurement::{MeasurementSelection, MeasurementTarget};
        let HistorySetting::Hole {
            body: body_id,
            saved_start: Some((_, direction)),
            explicit_center: Some(center),
            ..
        } = *trace.links.settings.get(&trace.cursor)?
        else {
            return None;
        };
        let occurrences = native_viewport::interface_visible_occurrences(world, body_id.0);
        let [instance] = occurrences.as_slice() else {
            return None;
        };
        let body = native_viewport::interface_geometry(world)
            .scene
            .bodies
            .iter()
            .find(|b| b.id == body_id)?;
        let mut hits = body.edges.iter().filter_map(|e| {
            let circle = e.circle.filter(|c| c.closed)?;
            let distance = passage::along_bore(
                [circle.center.x, circle.center.y, circle.center.z],
                [circle.normal.x, circle.normal.y, circle.normal.z],
                center,
                direction,
            )?;
            let pick = MeasurementSelection {
                body_id,
                occurrence_id: *instance,
                target: MeasurementTarget::Edge { edge_id: e.id },
            };
            if matching_hole(world, tree, &trace.links, &pick) != Some(trace.cursor) {
                return None;
            }
            Some((
                distance,
                e.id,
                2. * circle.radius,
                passage::channel(body, e)?,
            ))
        });
        let (offset, edge, diameter, wall) = hits.next()?;
        let near = offset <= 1e-6;
        let mut found = Self::Found {
            body: body_id,
            edge,
            near,
            diameter,
            wall,
        };
        if let Some((distance, e, d, w)) = hits.next() {
            // A saved start may be in the air above the solid. Prefer the
            // closer lip when both edges bound the same straight passage.
            if hits.next().is_some()
                || !matches!((wall,w),(passage::Channel::Exit(a),passage::Channel::Exit(b)) if (a-b).abs()<=1e-6 && ((offset-distance).abs()-a).abs()<=1e-6)
            {
                return None;
            }
            if distance < offset {
                found = Self::Found {
                    body: body_id,
                    edge: e,
                    near: distance <= 1e-6,
                    diameter: d,
                    wall: w,
                };
            }
        }
        Some(found)
    }

    fn explain(self) -> String {
        let Self::Found {
            near,
            diameter,
            wall,
            ..
        } = self
        else {
            return "No unique straight opening here. Close and pick a rim in Measure or check a section.".into();
        };
        let end = if near {
            "At the start"
        } else {
            "Away from the start"
        };
        let (what, depth) = match wall {
            passage::Channel::Floor(d) => ("Floor", d),
            passage::Channel::Exit(d) => ("Exit", d),
        };
        format!(
            "{end} · Ø{} mm\n{what} at {} mm. Try Measure → Pin gap.",
            measure::gate_number(diameter),
            measure::gate_number(depth)
        )
    }
}

struct Comparison {
    line: String,
    planes: Option<measure::PlanePair>,
    shoulder: Option<passage::Shoulder>,
    candidate: Option<FeatureId>,
    hole_plan: bool,
    pulls: Option<[FeatureId; 2]>,
    boundary: bool,
}

// A pull ending at the picked level is a lead, not proof that its
// profile made that face. Offer the pair only for unique, outward,
// single-body ends measured from the part's own origin planes.
pub(in super::super) fn level_pulls(
    tree: &FeatureTree,
    links: &HistoryLinks,
    body: BodyId,
    pair: measure::PlanePair,
) -> Option<[FeatureId; 2]> {
    use limo_cad_solid::ExtrudeOperation;
    let (axis, levels) = pair.levels?;
    if !pair.same_facing || !pair.diagonal() || pair.spacing <= 1e-6 {
        return None;
    }
    let index = ["X", "Y", "Z"].iter().position(|a| *a == axis)?;
    let mut ends = [None; 2];
    for f in tree
        .features
        .iter()
        .take(tree.rollback_index)
        .filter(|f| !f.suppressed)
    {
        if f.status != FeatureStatus::Ok {
            return None;
        }
        let Some(
            setting @ HistorySetting::Extrude {
                operation: ExtrudeOperation::NewBody | ExtrudeOperation::Join,
                single_body: Some(id),
                ..
            },
        ) = links.settings.get(&f.id).copied()
        else {
            continue;
        };
        if id != body {
            continue;
        }
        let Some(delta) = setting.origin_travel() else {
            continue;
        };
        let z = delta[index];
        if z == 0. || z.is_sign_positive() != pair.positive {
            continue;
        }
        for (i, value) in levels.iter().enumerate() {
            if (z - value).abs() <= 1e-6 && ends[i].replace(f.id).is_some() {
                return None;
            }
        }
    }
    let [Some(a), Some(b)] = ends else {
        return None;
    };
    (a != b).then_some([a, b])
}

// A saved hole can explain a rim without being the last operation on a body.
// Never claim authorship. Require a straight inner wall and one active, explicit
// hole on this body that agrees in size, axis, direction and reach.
pub(in super::super) fn matching_hole(
    world: &World,
    tree: &FeatureTree,
    links: &HistoryLinks,
    pick: &limo_cad_occt::measurement::MeasurementSelection,
) -> Option<FeatureId> {
    use limo_cad_occt::measurement::MeasurementTarget;
    use limo_cad_solid::HoleExtent;
    let MeasurementTarget::Edge { edge_id } = pick.target else {
        return None;
    };
    let scene = native_viewport::interface_geometry(world).scene;
    let body = scene.bodies.iter().find(|b| b.id == pick.body_id)?;
    if !scene.errors.is_empty() || !body.display_warnings.is_empty() {
        return None;
    }
    let edge = body.edges.iter().find(|e| e.id == edge_id)?;
    passage::channel(body, edge)?;
    let c = edge
        .circle
        .filter(|c| c.closed && c.radius.is_finite() && c.radius > 0.)?;
    let mut candidates = tree
        .features
        .iter()
        .take(tree.rollback_index)
        .filter(|f| !f.suppressed && f.status == FeatureStatus::Ok)
        .filter_map(|f| {
            let HistorySetting::Hole {
                body,
                diameter,
                extent,
                saved_start: Some((_, direction)),
                explicit_center: Some(center),
                ..
            } = *links.settings.get(&f.id)?
            else {
                return None;
            };
            if body != pick.body_id
                || !diameter.is_finite()
                || (2. * c.radius - diameter).abs() > 1e-6
            {
                return None;
            }
            let distance = passage::along_bore(
                [c.center.x, c.center.y, c.center.z],
                [c.normal.x, c.normal.y, c.normal.z],
                center,
                direction,
            )?;
            match extent {
                HoleExtent::Distance { depth } if distance > depth + 1e-6 => None,
                _ => Some(f.id),
            }
        });
    let first = candidates.next()?;
    candidates.next().is_none().then_some(first)
}

pub(in super::super) fn traced_hole(
    world: &World,
    receipt: &DocumentReceipt,
    pick: &limo_cad_occt::measurement::MeasurementSelection,
    id: u64,
) -> bool {
    let Some(history) = world.get_resource::<History>() else {
        return false;
    };
    let Some((owner, tree)) = &history.snapshot else {
        return false;
    };
    let Some(trace) = &history.trace else {
        return false;
    };
    owner == receipt
        && trace.cursor.0 == id
        && matching_hole(world, tree, &trace.links, pick) == Some(trace.cursor)
}

fn open(
    world: &mut World,
    receipt: DocumentReceipt,
    links: HistoryLinks,
    cursor: FeatureId,
    body: Option<BodyId>,
    copies: Option<CopyUse>,
) -> Result<Value, String> {
    let state = world
        .get_resource::<History>()
        .ok_or("Wait for Design History")?;
    let (_, tree) = state
        .snapshot
        .as_ref()
        .filter(|(source, _)| *source == receipt)
        .ok_or("Design History is refreshing")?;
    let comparison = body
        .and_then(|id| measure::history_pick(world, &receipt, id))
        .map(|pick| Comparison {
            candidate: matching_hole(world, tree, &links, &pick.selection),
            hole_plan: measure::has_hole_plan(world, &receipt),
            pulls: pick
                .planes
                .and_then(|pair| level_pulls(tree, &links, pick.selection.body_id, pair)),
            shoulder: pick.shoulder,
            planes: pick.planes,
            boundary: matches!(
                pick.selection.target,
                limo_cad_occt::measurement::MeasurementTarget::Face { .. }
            ),
            line: pick.line,
        });
    let candidate = comparison.as_ref().and_then(|c| c.candidate);
    if body.is_some() && measure::has_hole_plan(world, &receipt) && candidate.is_none() {
        return Ok(
            json!({"status_message":"No unique Hole step matches this rim. Check the opening in Measure."}),
        );
    }
    let cursor = candidate.unwrap_or(cursor);
    feature(tree, cursor.0)?;
    let mut state = world.resource_mut::<History>();
    state.menu = Some(Target {
        receipt,
        id: cursor.0,
        anchor: [0., 0.],
    });
    state.trace = Some(Trace {
        links,
        cursor,
        page: 0,
        trail: Vec::new(),
        body: body.is_some(),
        comparison,
        rim_check: None,
        section: None,
        copies,
    });
    state.error = None;
    Ok(json!({"inspecting_feature":cursor.0}))
}

pub(in super::super) fn body_history(
    world: &mut World,
    engine: &AppState,
    bridge: &SessionBridgeState,
    receipt: DocumentReceipt,
    body: u64,
) -> Result<Value, String> {
    let (links, copies) = snapshot(engine, bridge, &receipt, Some(BodyId(body)), None)?;
    let Some(&cursor) = links.last_active_writer.get(&BodyId(body)) else {
        return Ok(
            json!({"status_message":"No active history step was found for this body. Inspect the build cursor and failed steps in Design History."}),
        );
    };
    open(world, receipt, links, cursor, Some(BodyId(body)), copies)
}

fn relation(links: &HistoryLinks, cursor: FeatureId, other: FeatureId) -> Option<&'static str> {
    if links
        .inputs
        .get(&cursor)
        .is_some_and(|set| set.contains(&other))
    {
        Some("Needs")
    } else if links
        .inputs
        .get(&other)
        .is_some_and(|set| set.contains(&cursor))
    {
        Some("Used by")
    } else {
        None
    }
}

pub(super) fn act(
    world: &mut World,
    engine: &AppState,
    bridge: &SessionBridgeState,
    receipt: DocumentReceipt,
    action: Action,
) -> Result<Value, String> {
    if action == Action::CompareTrial {
        let (links, _) = snapshot(engine, bridge, &receipt, None, None)?;
        let (_, tree) = world
            .resource::<History>()
            .snapshot
            .as_ref()
            .filter(|(r, _)| *r == receipt)
            .ok_or("Wait for Design History.")?;
        let difference = saved::trial_change(world, &receipt, tree, &links)?;
        let opened = open(
            world,
            receipt.clone(),
            links,
            FeatureId(difference.feature),
            None,
            None,
        )?;
        saved::show_trial(world, receipt, difference);
        return Ok(opened);
    }
    if let Action::Open(id) = action {
        let (links, copies) = snapshot(engine, bridge, &receipt, None, Some(FeatureId(id)))?;
        return open(world, receipt, links, FeatureId(id), None, copies);
    }
    if let Action::CheckRim(id) | Action::MeasureRim(id) = action {
        let history = world.resource::<History>();
        let trace = history
            .trace
            .as_ref()
            .filter(|t| t.cursor.0 == id && !t.body && t.section.is_none() && t.trail.is_empty())
            .ok_or("Return to the hole step.")?;
        let (_, tree) = history
            .snapshot
            .as_ref()
            .filter(|(r, _)| *r == receipt)
            .ok_or("Open the current hole step again.")?;
        let check = RimCheck::read(world, trace, tree).unwrap_or(RimCheck::Unclear);
        if matches!(action, Action::MeasureRim(_)) {
            if let (Some(RimCheck::Found { edge: old, .. }), RimCheck::Found { body, edge, .. }) =
                (trace.rim_check, check)
            {
                if old == edge && measure::available(world) && !measure::active(world) {
                    let result =
                        measure::inspect_edge(world, engine, bridge, &receipt.owner, body.0, edge)?;
                    escape(world);
                    return Ok(result);
                }
            }
            return Err("The opening changed. Close and check the rim again.".into());
        }
        world
            .resource_mut::<History>()
            .trace
            .as_mut()
            .unwrap()
            .rim_check = Some(check);
        return Ok(json!({"checked_rim":id}));
    }
    let mut state = world.resource_mut::<History>();
    let History {
        trace,
        snapshot,
        selected,
        scroll,
        ..
    } = &mut *state;
    let trace = trace.as_mut().ok_or("Open Trace dependencies again")?;
    let (_, tree) = snapshot
        .as_ref()
        .filter(|(source, _)| *source == receipt)
        .ok_or("Design History is refreshing")?;
    match action {
        Action::CompareTrial | Action::Open(_) | Action::CheckRim(_) | Action::MeasureRim(_) => {
            unreachable!()
        }
        Action::Follow(id) | Action::CheckPull(id) => {
            let next = FeatureId(id);
            if matches!(action, Action::CheckPull(_)) {
                if !trace
                    .comparison
                    .as_ref()
                    .and_then(|c| c.pulls)
                    .is_some_and(|ends| ends.contains(&next))
                {
                    return Err("Measure the two levels again".into());
                }
                if next == trace.cursor {
                    return Ok(json!({"inspecting_feature":id}));
                }
            } else {
                relation(&trace.links, trace.cursor, next).ok_or("Choose a linked history step")?;
            }
            feature(tree, id)?;
            if let Some(index) = trace.trail.iter().position(|(node, _)| *node == next) {
                trace.page = trace.trail[index].1;
                trace.trail.truncate(index);
            } else {
                trace.trail.push((trace.cursor, trace.page));
                trace.page = 0;
            }
            trace.cursor = next;
        }
        Action::Page(next) => {
            trace.page = if next {
                trace.page.saturating_add(1)
            } else {
                trace.page.saturating_sub(1)
            };
        }
        Action::Back => {
            (trace.cursor, trace.page) = trace.trail.pop().ok_or("Already at the first step")?;
        }
        Action::Find => {
            let index = tree
                .features
                .iter()
                .position(|f| f.id == trace.cursor)
                .ok_or("The step is no longer present")?;
            *selected = Some(trace.cursor.0);
            *scroll = index;
            escape(world);
            return Ok(json!({"history_step":index+1}));
        }
    }
    Ok(json!({"inspecting_feature":trace.cursor.0}))
}

fn status(tree: &FeatureTree, index: usize) -> &'static str {
    let step = &tree.features[index];
    if index >= tree.rollback_index {
        "rolled back"
    } else if step.suppressed {
        "suppressed"
    } else if matches!(step.status, FeatureStatus::Error { .. }) {
        "failed"
    } else {
        "active"
    }
}

fn short(name: &str, limit: usize) -> String {
    let one_line = name.split_whitespace().collect::<Vec<_>>().join(" ");
    if one_line.chars().count() <= limit {
        one_line
    } else {
        format!("{}…", one_line.chars().take(limit - 1).collect::<String>())
    }
}

// A matching distance is a lead. A later join can start on the
// original sketch plane or on a face, and its direction can be reversed.
fn shoulder_note(pin: passage::Shoulder, setting: HistorySetting) -> Option<&'static str> {
    use limo_cad_solid::{ExtrudeExtent, ExtrudeOperation};
    let HistorySetting::Extrude {
        operation: ExtrudeOperation::NewBody | ExtrudeOperation::Join,
        extent: ExtrudeExtent::Distance { distance },
        ..
    } = setting
    else {
        return None;
    };
    let [stem, head, overall] =
        [pin.stem, pin.head, pin.stem + pin.head].map(|d| (distance.abs() - d).abs() <= 1e-6);
    Some(match (stem, head, overall) {
        (false, false, true) => "This distance matches the whole pin. Follow Needs to the head. Do the two steps go the same way?",
        (false, true, false) => "This matches the head. Which end would move if it grew thicker? Follow Used by to compare directions.",
        (true, false, false) => "This matches the stem. Follow Needs to the head. Do they grow apart from a shared plane?",
        (true, true, _) => "Head and stem have the same length. Follow Needs. Which profile is wider?",
        _ => return None,
    })
}

fn support(plane: limo_cad_core::PlaneRef) -> &'static str {
    use limo_cad_core::{OriginPlane, PlaneRef};
    match plane {
        PlaneRef::OriginPlane { plane } => match plane {
            OriginPlane::Xy => "XY",
            OriginPlane::Xz => "XZ",
            OriginPlane::Yz => "YZ",
        },
        PlaneRef::PlanarFace { .. } => "Body face",
        PlaneRef::DatumPlane { .. } => "Datum plane",
    }
}

fn setting_text(setting: HistorySetting) -> String {
    use limo_cad_solid::{ExtrudeExtent, ExtrudeOperation, HoleExtent};
    let value = match setting {
        HistorySetting::OffsetPlane {
            reference,
            distance,
        } => format!("Offset {distance} mm from {}", support(reference)),
        HistorySetting::Sketch {
            entities,
            constraints,
            equal,
            formulas,
            references,
            plane,
        } => {
            let s = support(plane);
            format!("{s} · Entities {entities} · Constraints {constraints}\nEqual {equal} · Formulas {formulas} · Ref {references}")
        }
        HistorySetting::Hole {
            diameter,
            extent,
            saved_start,
            ..
        } => {
            let mut value = match extent {
                HoleExtent::ThroughAll => format!("Ø{diameter} mm · Through all"),
                HoleExtent::Distance { depth } => format!("Ø{diameter} mm · Depth {depth} mm"),
            };
            if let Some(start) = saved_start.and_then(|(origin, direction)| {
                crate::native_forms::SolidForm::hole_start_text(origin, direction)
            }) {
                value.push_str(&format!("\nSaved start · {start}"));
            }
            value
        }
        HistorySetting::Extrude {
            operation,
            extent,
            plane,
            ..
        } => {
            let op = match operation {
                ExtrudeOperation::NewBody => "New body",
                ExtrudeOperation::Join => "Join",
                ExtrudeOperation::Cut => "Cut",
                ExtrudeOperation::Intersect => "Intersect",
            };
            let length = match extent {
                ExtrudeExtent::Distance { distance } => format!("{distance} mm"),
                ExtrudeExtent::TwoSides {
                    distance,
                    second_distance,
                } => format!("Two sides · {distance} and {second_distance} mm"),
                ExtrudeExtent::Symmetric { distance } => format!("Symmetric {distance} mm"),
                ExtrudeExtent::ThroughAll => "Through all".into(),
                ExtrudeExtent::ToFace { .. } => "To face".into(),
            };
            let mut value = format!("{op} · {length}");
            if let Some(plane) = plane.filter(|_| value.chars().count() <= 29) {
                let start = support(plane);
                if let Some(travel) = setting.origin_travel() {
                    if let Some(i) = travel.iter().position(|v| *v != 0.) {
                        let axis = ["X", "Y", "Z"][i];
                        let to = travel[i];
                        value.push_str(&format!("\nFrom {start} · {axis} 0 → {to} mm"));
                    }
                } else {
                    value.push_str(&format!("\nSketch on {start}"));
                }
            }
            value
        }
        HistorySetting::MoveCopy {
            copy,
            translation,
            rotated,
        } => {
            let kind = if copy { "Copy" } else { "Move" };
            let mut shifts = Vec::new();
            for (axis, d) in ["X", "Y", "Z"].into_iter().zip(translation) {
                if d != 0. {
                    shifts.push(format!("{axis} {}", measure::gate_number(d)));
                }
            }
            let mut label = format!(
                "{kind} · {} mm",
                if shifts.is_empty() {
                    "0".into()
                } else {
                    shifts.join("  ")
                }
            );
            if rotated {
                label.push_str(" + turn");
            }
            label
        }
        HistorySetting::Revolve { degrees } => format!("Turn {degrees}°"),
        HistorySetting::Fillet { radius } => format!("Radius {radius} mm"),
        HistorySetting::Chamfer { distance } => format!("Distance {distance} mm"),
    };
    format!("Setting · {value}")
}

fn prediction(setting: Option<&HistorySetting>) -> &'static str {
    use limo_cad_solid::{ExtrudeOperation as Op, HoleExtent};
    match setting{
        Some(HistorySetting::Extrude{operation:Op::NewBody,..})=> {
            "How many solids will you see under Bodies? Predict the count, then check for a new eye."
        },
        Some(HistorySetting::Extrude{operation:Op::Join,..})=> {
            "Will the added material have its own eye? Count the bodies after the join. Which face grew?"
        },
        Some(HistorySetting::Extrude{operation:Op::Cut,..})=> {
            "Where will material disappear? Point to the far face. Will the cut reach it?"
        },
        Some(HistorySetting::Extrude{operation:Op::Intersect,..})=> {
            "Which part belongs to both shapes? Point to the overlap you expect to keep."
        },
        Some(HistorySetting::Hole{extent:HoleExtent::ThroughAll,..})=> {
            "Point to the exit you expect. Through all cuts in one direction from the start. Check both faces."
        },
        Some(HistorySetting::Hole{..})=> {
            "Floor or exit? Compare the depth with the material ahead of the start. Check both ends."
        },
        Some(HistorySetting::Sketch{..})=> {
            "Will the outline alone add material? Look for a step under Used by."
        },
        Some(HistorySetting::OffsetPlane{..})=> {
            "Where will this plane land? Follow Used by to see which sketch will move with it."
        },
        Some(HistorySetting::MoveCopy{copy:true,..})=> {
            "Which shape will stay where it is? Check the new position and the body count."
        },
        Some(HistorySetting::MoveCopy{..})=> {
            "Which point will move? Try to predict its new position before checking the part."
        },
        Some(HistorySetting::Fillet{..}|HistorySetting::Chamfer{..})=> {
            "Which edges will change? Predict whether the outside size will change too. Then measure it."
        },
        _=> {
            "Point to what you expect to change. Which earlier steps could affect that result?"
        },
    }
}

pub(super) fn paint(
    world: &mut World,
    camera: Entity,
    state: &mut History,
    tree: &FeatureTree,
    width: f32,
    height: f32,
) -> Result<(), String> {
    let trace = state.trace.as_mut().ok_or("Open a trace first")?;
    let i = tree
        .features
        .iter()
        .position(|f| f.id == trace.cursor)
        .ok_or("Feature changed")?;
    let focus = &tree.features[i];
    let linked = tree
        .features
        .iter()
        .enumerate()
        .filter_map(|(j, f)| relation(&trace.links, focus.id, f.id).map(|kind| (j, f, kind)))
        .collect::<Vec<_>>();
    let inputs = linked
        .iter()
        .filter(|(_, _, kind)| *kind == "Needs")
        .count();
    let users = linked.len() - inputs;
    // Use the Browser side so the part and build marker remain visible together.
    let w = (width * 0.40).clamp(312., 388.).min(width - 16.);
    let x = 8.;
    let post = trace.body && measure::post_in_view(world);
    let bore = trace.body && measure::cam_bore_in_view(world);
    let setting = trace.links.settings.get(&focus.id).copied().map(|s| {
        if post || bore {
            if let HistorySetting::Hole {
                explicit_center: Some([x, y, _]),
                face_position: Some([u, v]),
                ..
            } = s
            {
                let coordinate = |v: f64| {
                    if v != 0. && v.abs() < 1e-9 {
                        "≈0".to_owned()
                    } else {
                        measure::gate_number(v)
                    }
                };
                return format!(
                    "Face U {}   V {} mm\nPart start X {}   Y {}",
                    measure::gate_number(u),
                    measure::gate_number(v),
                    coordinate(x),
                    coordinate(y)
                );
            }
        }
        setting_text(s)
    });
    let insertion = measure::depth_in_view(world).filter(|_| trace.body);
    let from_depth = insertion.is_some();
    let copies = trace
        .copies
        .as_ref()
        .filter(|_| trace.trail.is_empty() && !from_depth);
    let saved = state
        .snapshot
        .as_ref()
        .and_then(|(receipt, _)| saved::reading(world, &receipt.owner, receipt.revision))
        .filter(|d| !trace.body && trace.section.is_none() && d.feature == focus.id.0)
        .map(|d| {
            if focus.kind == FeatureKind::Sketch {
                let (first, second) = if d.trial {
                    ("Start", "Trial")
                } else {
                    ("Disk", "At open")
                };
                let limit = if w < 350. { 16 } else { 24 };
                format!(
                    "{first} · {}   {}\n{second} · {}   {}",
                    d.field,
                    short(&d.before, limit),
                    d.field,
                    short(&d.after, limit)
                )
            } else if d.trial {
                format!(
                    "{} at start   {}\nTrial now   {}",
                    d.field, d.before, d.after
                )
            } else {
                format!(
                    "{} on disk   {}\nWorking tab at open   {}",
                    d.field, d.before, d.after
                )
            }
        });
    let measured = trace.comparison.as_ref();
    let hole_plan = measured.is_some_and(|c| c.hole_plan);
    let next = i == tree.rollback_index;
    let advance = next && trace.trail.is_empty() && !trace.body && trace.section.is_none();
    let failure = match &focus.status {
        FeatureStatus::Error { message } if i < tree.rollback_index && !focus.suppressed => {
            Some(message)
        }
        _ => None,
    };
    let problem = if advance {
        state.error.as_ref()
    } else {
        failure
    };
    let missing = failure.and_then(|_| missing_input(focus));
    let comparison = problem
        .map(|s| match missing {
            Some(MissingInput::Projection) => "A projected curve lost its source.".to_owned(),
            Some(MissingInput::Region) => "The saved profile is missing.".to_owned(),
            None => short(s, if w < 350. { 65 } else { 79 }),
        })
        .or_else(|| {
            insertion
                .as_ref()
                .map(|r| {
                    let end = if r.floor { "Floor" } else { "Exit" };
                    format!("{end} at {} mm   ·   Goal {} mm", r.end, r.wanted)
                })
                .or_else(|| measured.map(|c| c.line.clone()))
                .or_else(|| trace.section.as_ref().map(|s| s.line.clone()))
                .or_else(|| saved.clone())
                .or_else(|| copies.map(CopyUse::label))
        });
    let settings_h = setting.as_ref().map_or(0., |line| {
        if line.contains('\n') || line.chars().count() > 38 {
            36.
        } else {
            21.
        }
    });
    let extra = settings_h
        + comparison.as_ref().map_or(0., |s| {
            if s.contains('\n') || s.chars().count() > 37 {
                36.
            } else {
                21.
            }
        });
    let pulls = measured.and_then(|c| c.pulls);
    let pull_height = if pulls.is_some() { 32. } else { 0. };
    let rows = ((height - 258. - extra - pull_height) / 32.).clamp(1., 5.) as usize;
    let pages = linked.len().div_ceil(rows).max(1);
    trace.page = trace.page.min(pages - 1);
    let h = 164.
        + extra
        + pull_height
        + 32. * linked.len().min(rows) as f32
        + if pages > 1 { 32. } else { 0. };
    let y = (height - h - 54.).max(4.);
    let widgets = &mut state.widgets;
    let theme = native_viewport::ui::theme(world);
    let scope = "history-menu";
    widgets.backdrop(
        (world, camera),
        "history-backdrop",
        scope,
        NativeCommand::History(HistoryCommand::Cancel),
        rect(0., 0., width, height),
        59,
    )?;
    let mut bounds = rect(x, y, w, h);
    bounds.border = UiRect::all(px(1.));
    widgets.panel(
        world,
        camera,
        "trace-panel",
        bounds,
        theme.panel.with_alpha(1.),
        60,
    );
    let matching = measured.is_some_and(|c| c.candidate == Some(focus.id));
    let source = if next {
        "Next · step"
    } else if failure.is_some() {
        "Failed · step"
    } else if matching {
        "Rim match · step"
    } else if trace.body && trace.trail.is_empty() {
        "Last on body · step"
    } else {
        "Step"
    };
    let caption = format!(
        "{source} {} · {}",
        i + 1,
        short(
            &focus.name,
            if (trace.body && trace.trail.is_empty()) || next || failure.is_some() {
                13
            } else {
                22
            }
        )
    );
    widgets.text(
        world,
        camera,
        "trace-name",
        rect(x + 14., y + 10., w - 28., 22.),
        &caption,
        14.,
        61,
    );
    let summary = format!(
        "{:?} · {}    Needs {inputs}    Used by {users} {}",
        focus.kind,
        status(tree, i),
        if users == 1 { "step" } else { "steps" }
    );
    widgets.text(
        world,
        camera,
        "trace-count",
        rect(x + 14., y + 34., w - 28., 18.),
        &summary,
        12.,
        61,
    );
    if let Some(setting) = &setting {
        widgets.text(
            world,
            camera,
            "trace-setting",
            rect(x + 14., y + 55., w - 28., settings_h),
            setting,
            12.,
            61,
        );
    }
    if let Some(line) = &comparison {
        widgets.colored_text(
            world,
            camera,
            "trace-goal",
            rect(x + 14., y + 55. + settings_h, w - 28., extra - settings_h),
            line,
            12.,
            61,
            theme.ink,
        );
    }
    let floor = insertion.as_ref().is_some_and(|r| r.floor);
    let shoulder = measured.and_then(|c| c.shoulder);
    let hint = shoulder.and_then(|pin| shoulder_note(pin, *trace.links.settings.get(&focus.id)?));
    let direct = trace.trail.is_empty()
        && !trace.body
        && trace.section.is_none()
        && focus.kind == FeatureKind::Hole
        && i < tree.rollback_index
        && !focus.suppressed
        && focus.status == FeatureStatus::Ok
        && measure::available(world)
        && !measure::active(world);
    let result_note = trace.rim_check.filter(|_| direct).map(RimCheck::explain);
    let direction;
    let note = if let Some(note) = result_note.as_deref() {
        note
    } else if next && problem.is_some() {
        "The marker did not advance. Check the inputs under Needs. Close to inspect the last good shape."
    } else if next && focus.suppressed {
        "This step is skipped. Moving the marker past it will leave its work out. What will the next step need?"
    } else if next {
        prediction(trace.links.settings.get(&focus.id))
    } else if i >= tree.rollback_index {
        "This step is past the marker. Find it, then roll forward before deciding whether to replace it."
    } else if focus.suppressed {
        "This step is skipped. Its saved links can still constrain the order."
    } else if missing == Some(MissingInput::Projection) {
        "Check the earlier curve under Needs. A redraw has a new link. Edit the sketch and review Project. Check Used by after repair."
    } else if missing == Some(MissingInput::Region) {
        "A closed outline can have a new profile. Edit, clear the old pick and click inside the intended region. Try rebuild first."
    } else if matches!(focus.status, FeatureStatus::Error { .. }) {
        if inputs == 0 {
            "Check the saved setting and its support on a copy. After a repair, inspect the later steps too."
        } else {
            "Follow Needs. Which input changed or disappeared? Check it before editing this step. Then recheck Used by."
        }
    } else if hole_plan {
        if matching {
            "Check the opening. In Edit, use the size from Measure or try your own. Choose Try rebuild before OK."
        } else {
            "This step does not match the measured rim. Go back to the matching Hole step to try the plan."
        }
    } else if saved.is_some() {
        match focus.kind {
            FeatureKind::Sketch => "Find this size in Edit sketch. Does a rule set it? Before changing a second size, predict which edge will move. Finish and measure.",
            FeatureKind::Hole if direct => "Predict the depth. Choose Check rim, then Measure. Could a later step have changed the opening?",
            FeatureKind::Extrude => "Choose Find step. Check the start and end faces in each tab. Would the overall thickness change by the same amount?",
            _ => "Choose Find step. Pick an edge or face that would let you check this change on each finished part."
        }
    } else if let Some(section) = &trace.section {
        if !section.hit {
            "This line missed the body. Return to Section and find a line through both parts before editing."
        } else if let Some(pull) = trace
            .links
            .settings
            .get(&focus.id)
            .and_then(|s| s.origin_travel())
            .and_then(|v| v.iter().position(|d| *d != 0.))
        {
            let axis = ["X", "Y", "Z"][pull];
            if axis == section.axis {
                "The pull and the probe run along the same axis. Which end would move? Edit a copy and recheck."
            } else {
                direction = format!("The pull runs along {axis}. You measured along {}. Follow Needs. Which sketch edge sets that end?",section.axis);
                &direction
            }
        } else if trace.trail.is_empty() {
            "Latest step on this body. Follow Needs to find what sets the end before editing."
        } else {
            "Which dimension sets this end? Edit a copy. Open Section Analysis and choose Recheck."
        }
    } else if floor
        && matches!(
            trace.links.settings.get(&focus.id),
            Some(HistorySetting::Hole {
                extent: limo_cad_solid::HoleExtent::ThroughAll,
                ..
            })
        )
    {
        "Through all cuts from a start in one direction. Is material behind it? Check the rim and follow Needs."
    } else if floor && focus.kind == FeatureKind::Extrude && !trace.trail.is_empty() {
        "Did the solid grow past the start of the cut? Compare that start with the face before editing."
    } else if measured.is_some()
        && trace
            .copies
            .as_ref()
            .is_some_and(|usage| usage.ids.len() > 1)
    {
        "Several copies use this body. An edit here can change them all. Check the step on a spare file first."
    } else if post && focus.kind == FeatureKind::MoveCopy {
        "A move can shift a hole without resizing it. Follow Needs. Where was its center before this step?"
    } else if post && focus.kind == FeatureKind::Hole {
        "U and V start on the face. A later move or placement can shift the rim. Measure it after rebuilding."
    } else if let Some(pair) = pulls.filter(|p| p.contains(&focus.id)) {
        if pair[0] == focus.id {
            "This pull ends at pick 1’s level. Does it reach that face? Check its sketch under Needs. Test an edit on a copy."
        } else {
            "This pull ends at pick 2’s level. Does it reach that face? Check its sketch under Needs. Test an edit on a copy."
        }
    } else if pulls.is_some() && trace.trail.is_empty() {
        "The last step can leave both tops alone. Compare the two pulls below. Which outline reaches your pick?"
    } else if let Some(pair) = measured.and_then(|m| m.planes) {
        match trace.links.settings.get(&focus.id) {
            _ if pair.diagonal() && pair.spacing < 1e-7 => "The faces share a plane. Follow Needs to the outlines. Which side sets the space between these edges?",
            _ if pair.diagonal() && trace.trail.is_empty() => "The closest points lie diagonally apart. Check both outlines before changing the depth.",
            Some(HistorySetting::OffsetPlane{..})=>"This locates the plane. Try a small offset change on a copy. Do both faces move together?",
            Some(HistorySetting::Sketch{plane:limo_cad_core::PlaneRef::DatumPlane{..},..})=>"The outline sits on a construction plane. Follow Needs to see what sets its position.",
            Some(HistorySetting::Sketch{..})=>"Does a sketch dimension control this spacing? Check the outline and the plane it sits on.",
            Some(HistorySetting::Extrude{extent:limo_cad_solid::ExtrudeExtent::Distance{distance},..}) if (distance.abs()-pair.spacing).abs()<1e-6 && pair.spacing>1e-6 => "The pull matches the spacing. Coincidence? Follow Needs to the start plane. Try a different pull on a copy.",
            Some(HistorySetting::Extrude{..})=>"Check the pull direction. These faces could be sides. Follow Needs to the sketch before changing depth.",
            Some(HistorySetting::Fillet{..})=>"This radius rounds a corner. Did it move either flat? Follow Needs to find the step that made the solid.",
            _=>"Follow Needs to find the outline and pull. Compare both plane positions after an edit on a copy."
        }
    } else if bore && matching {
        "The bore matches. On a copy, change its position. Measure from the disk center again. Did the rise change twice as much?"
    } else if bore && trace.trail.is_empty() {
        "No unique hole match. Follow Needs to the circles. Which dimension places the bore relative to the outside?"
    } else if matching {
        "The size and axis match. Try Edit on a copy. Check both ends of this hole and any hole that should stay the same."
    } else if let Some(hint) = hint {
        hint
    } else if shoulder.is_some() && focus.kind == FeatureKind::Sketch {
        "Check which circle sets the width. Follow Used by to find the step that gives it length."
    } else if let Some(HistorySetting::Sketch {
        formulas,
        equal,
        references,
        ..
    }) = trace.links.settings.get(&focus.id)
    {
        if *formulas > 0 {
            "A formula can move a second edge. Choose Edit and click the side dimension. Which size does it read?"
        } else if *equal > 0 {
            "Equal links sizes. Choose Edit and click a dimension. Check which other edge lights up before changing it."
        } else if *references > 0 {
            "A reference dimension reports a size. Choose Edit and look for a driving dimension before changing the shape."
        } else {
            "Matching sizes can change separately. Choose Edit to check the dimensions. Follow Used by to see what to measure."
        }
    } else if let Some(check) = measured.filter(|_| trace.trail.is_empty()) {
        if check.boundary {
            "A face can change at several steps. Follow Needs. Which step sets its outline and which removes material?"
        } else {
            "This step last changed the body. It may leave your pick untouched. Follow Needs to check earlier settings."
        }
    } else if copies.is_some_and(|usage| usage.ids.len() > 1) {
        "Editing this body changes its copies together. A saved print order can pick one copy, but it still uses this shape."
    } else if copies.is_some() {
        "This body occurs once. A similar part may have its own source. Check its step and any links before you edit."
    } else if linked.is_empty() {
        "No direct order links found. This alone cannot establish that moving or deleting the step is safe."
    } else if inputs == 0 {
        "Which step would you check after an edit here? Follow Used by to see what takes this step as an input."
    } else if focus.kind == FeatureKind::Hole {
        if direct {
            "Will the opening reach the far side? Predict a floor or exit. Choose Check rim to test the finished wall."
        } else {
            "Does the hole reach the far side? Check both ends. Follow Needs to see what made the solid."
        }
    } else if focus.kind == FeatureKind::Extrude {
        "Which size comes from the sketch? Follow Needs for the profile. Use Edit to inspect the extent."
    } else {
        "Follow Needs to see which inputs come first. Used by shows what to check after a change."
    };
    widgets.text(
        world,
        camera,
        "trace-note",
        rect(x + 14., y + 57. + extra, w - 28., 54.),
        note,
        12.,
        61,
    );
    let mut top = y + 115. + extra;
    let locked = idle(world).is_err();
    let advance_locked = locked || worker::busy(world) || measure::active(world);
    let mut button = |key: &str,
                      label: &str,
                      caption: &str,
                      cmd: HistoryCommand,
                      disabled: bool,
                      bounds: Node|
     -> Result<(), String> {
        let mut target = control(label, Some(scope), disabled);
        if let HistoryCommand::Trace(Action::CheckPull(id)) = &cmd {
            target.selected = Some(*id == focus.id.0);
        }
        widgets.button(
            world,
            camera,
            key,
            target,
            Some(caption),
            NativeCommand::History(cmd),
            bounds,
            None,
            61,
        )?;
        Ok(())
    };
    if let Some(ids) = pulls {
        let half = (w - 30.) * 0.5;
        for (slot, id) in ids.into_iter().enumerate() {
            let pick = slot + 1;
            let step = tree
                .features
                .iter()
                .position(|f| f.id == id)
                .ok_or("Check the measured faces again")?
                + 1;
            let name = &tree.features[step - 1].name;
            button(
                &format!("trace-pull-{pick}"),
                &format!("Check pick {pick} against step {step}, {name}"),
                &format!("Pick {pick} · step {step}"),
                HistoryCommand::Trace(Action::CheckPull(id.0)),
                false,
                rect(x + 12. + slot as f32 * (half + 6.), top, half, 28.),
            )?;
        }
        top += 32.;
    }
    for (j, f, kind) in linked.iter().skip(trace.page * rows).take(rows) {
        let step = j + 1;
        let label = format!(
            "{kind} step {step}, {}, {:?}, {}",
            f.name,
            f.kind,
            status(tree, *j)
        );
        let caption = format!(
            "{kind}  ·  {step}  {}  ·  {}",
            short(&f.name, if w < 350. { 12 } else { 18 }),
            status(tree, *j)
        );
        button(
            &format!("trace-{}", f.id.0),
            &label,
            &caption,
            HistoryCommand::Trace(Action::Follow(f.id.0)),
            false,
            rect(x + 12., top, w - 24., 28.),
        )?;
        top += 32.;
    }
    if pages > 1 {
        let half = (w - 30.) / 2.;
        button(
            "trace-prev",
            "Previous links",
            "Previous links",
            HistoryCommand::Trace(Action::Page(false)),
            trace.page == 0,
            rect(x + 12., top, half, 28.),
        )?;
        button(
            "trace-next",
            "Next links",
            &format!("More · {} / {pages}", trace.page + 1),
            HistoryCommand::Trace(Action::Page(true)),
            trace.page + 1 == pages,
            rect(x + 18. + half, top, half, 28.),
        )?;
        top += 32.;
    }
    let editable = (!hole_plan || matching)
        && i < tree.rollback_index
        && !focus.suppressed
        && (focus.kind == FeatureKind::Sketch
            || feature::SolidFormKind::from_feature_kind(focus.kind).is_some());
    let count = if editable { 4. } else { 3. };
    let slot = (w - 18.) / count;
    let footer = |col: f32| rect(x + 12. + slot * col, top, slot - 6., 30.);
    if advance {
        button(
            "trace-advance",
            &format!("Move marker past {}", focus.name),
            if focus.suppressed {
                "Skip step"
            } else {
                "Advance"
            },
            HistoryCommand::Rollback(i + 1),
            advance_locked,
            footer(0.),
        )?;
    } else if direct {
        if matches!(trace.rim_check, Some(RimCheck::Found { .. })) {
            button(
                "trace-rim-measure",
                "Measure this hole rim",
                "Measure",
                HistoryCommand::Trace(Action::MeasureRim(focus.id.0)),
                locked,
                footer(0.),
            )?;
        } else {
            button(
                "trace-rim-check",
                "Check hole rim on the finished part",
                "Check rim",
                HistoryCommand::Trace(Action::CheckRim(focus.id.0)),
                locked,
                footer(0.),
            )?;
        }
    } else {
        button(
            "trace-back",
            "Back to previous step",
            "Back",
            HistoryCommand::Trace(Action::Back),
            trace.trail.is_empty(),
            footer(0.),
        )?;
    }
    button(
        "trace-find",
        &format!("Find {} in Design History", focus.name),
        "Find step",
        HistoryCommand::Trace(Action::Find),
        false,
        footer(1.),
    )?;
    if editable {
        button(
            "trace-edit",
            &format!("Edit {} from dependency trace", focus.name),
            "Edit",
            HistoryCommand::Edit(focus.id.0),
            locked,
            footer(2.),
        )?;
    }
    button(
        "trace-close",
        if from_depth {
            "Return to insertion depth"
        } else if measured.is_some() {
            "Return to Measure"
        } else if trace.section.is_some() {
            "Return to section ends"
        } else {
            "Close dependency trace"
        },
        if from_depth {
            "Depth"
        } else if measured.is_some() {
            "Measure"
        } else if trace.section.is_some() {
            "Section"
        } else {
            "Close"
        },
        HistoryCommand::Cancel,
        false,
        footer(count - 1.),
    )?;
    Ok(())
}
