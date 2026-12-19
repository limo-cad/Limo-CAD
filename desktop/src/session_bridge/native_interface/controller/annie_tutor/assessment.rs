//! Convert completed feature history into a decision. Never score by matching a heading.
use super::*;
use content::{Card, Task, COURSE};
use limo_cad_session_publication::annie::finding::{
    plate_through_hole, rectangular_profile_bounds, workshop_width_profile,
};

const EPS: f64 = 1e-6;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(in super::super) struct Evidence {
    pub(in super::super) body: u64,
    pub(in super::super) actual: f64,
    pub(super) pose: Option<pose::Pose>,
    start: f64,
    target: f64,
}

fn evidence(model: &serde_json::Map<String, Value>, task: &Task) -> Option<Evidence> {
    if matches!(task, Task::Pins { .. }) {
        return Some(Evidence {
            pose: None,
            body: 3,
            actual: pins::depth(model)?,
            start: 4.,
            target: 2.,
        });
    }
    if matches!(task, Task::Pose { .. }) {
        let (body, depth) = checked_extrusion(model, 2, 4)?;
        let bounds = rectangular_profile_bounds(&model.get("sketches")?[0]["snapshot"])?;
        if (depth - 8.).abs() > EPS
            || bounds
                .into_iter()
                .zip([0., 0., 30., 20.])
                .any(|(a, b)| (a - b).abs() > EPS)
        {
            return None;
        }
        let pose = pose::Pose::read(model, body)?;
        return Some(Evidence {
            body,
            actual: pose.angle(),
            pose: Some(pose),
            start: 0.,
            target: 90.,
        });
    }
    if matches!(task, Task::Restore { .. }) {
        return history_plate(model);
    }
    if let Task::Rim {
        start_mm,
        minimum_rim_mm,
        ..
    } = task
    {
        // The position editor uses the support face's U and V coordinates.
        // Never prescribe a signed U edit for a flipped or translated frame.
        let plate = plate_through_hole(model)?;
        let basis = &model.get("holes")?[0]["face_basis"];
        for (name, expected) in [
            ("origin", [30., 20., 6.]),
            ("u", [1., 0., 0.]),
            ("v", [0., 1., 0.]),
        ] {
            for (index, value) in expected.into_iter().enumerate() {
                if (basis[name][index].as_f64()? - value).abs() > EPS {
                    return None;
                }
            }
        }
        if plate
            .size
            .into_iter()
            .zip([60., 40., 6.])
            .any(|(a, b)| (a - b).abs() > EPS)
            || (plate.diameter - 10.).abs() > EPS
            || (plate.center[1] - 20.).abs() > EPS
            || plate.center[0] >= 55.
            || plate.center[0] <= 5.
        {
            return None;
        }
        return Some(Evidence {
            pose: None,
            body: plate.body_id,
            actual: plate.center[0],
            start: *start_mm,
            target: 5. + minimum_rim_mm,
        });
    }
    let dimensions = match task {
        Task::Bore {
            start_mm,
            pin_mm,
            gap_mm,
            ..
        } => Some((*start_mm, pin_mm + 2. * gap_mm)),
        Task::Diameter {
            start_mm,
            target_mm,
        } => Some((*start_mm, *target_mm)),
        _ => None,
    };
    if let Some((start, target)) = dimensions {
        let plate = plate_through_hole(model)?;
        if !plate
            .size
            .iter()
            .zip([30., 20., 8.])
            .all(|(a, b)| (a - b).abs() <= EPS)
            || !plate
                .center
                .iter()
                .zip([15., 10.])
                .all(|(a, b)| (a - b).abs() <= EPS)
        {
            return None;
        }
        return Some(Evidence {
            pose: None,
            body: plate.body_id,
            actual: plate.diameter,
            start,
            target,
        });
    }
    let holes = if matches!(task, Task::Ladder { .. }) {
        3
    } else {
        0
    };
    let (body, depth) = checked_extrusion(model, holes, 2 + holes)?;
    let sketch = &model.get("sketches")?[0]["snapshot"];
    if let Task::Width {
        linked,
        start_mm,
        target_mm,
        ..
    } = task
    {
        let [x0, y0, x1, y1] = workshop_width_profile(sketch, *linked)?;
        if x0.abs() > EPS
            || y0.abs() > EPS
            || (depth - 10.).abs() > EPS
            || (!linked && (y1 - start_mm).abs() > EPS)
        {
            return None;
        }
        return Some(Evidence {
            pose: None,
            body,
            actual: x1 - x0,
            start: *start_mm,
            target: *target_mm,
        });
    }
    let bounds = rectangular_profile_bounds(sketch)?;
    if let Task::Ladder {
        start_mm,
        target_mm,
        ..
    } = task
    {
        if !ladder::history(model, body, bounds) || depth <= EPS {
            return None;
        }
        return Some(Evidence {
            pose: None,
            body,
            actual: depth,
            start: *start_mm,
            target: *target_mm,
        });
    }
    if bounds
        .iter()
        .zip([0., 0., 30., 20.])
        .any(|(actual, expected)| (actual - expected).abs() > EPS)
    {
        return None;
    }
    let target = if let Task::Depth { target_mm } = task {
        *target_mm
    } else {
        if (depth - 8.).abs() > EPS {
            return None;
        }
        8.
    };
    Some(Evidence {
        pose: None,
        body,
        actual: depth,
        start: 8.,
        target,
    })
}

fn pose_response<'a>(task: &'a Task, part: &Evidence) -> Option<(Step, &'a Card)> {
    let Task::Pose {
        changed,
        spin,
        tilt,
        edge,
        side,
        ..
    } = task
    else {
        return None;
    };
    use pose::Position::*;
    let current = part.pose?;
    if (current.diameter - pose::TEST_DIAMETER).abs() > EPS {
        return Some((Step::Repair, changed));
    }
    match current.position() {
        Flat => None,
        Spin => Some((Step::Adjust, spin)),
        Tilt => Some((Step::Adjust, tilt)),
        OtherEdge => Some((Step::Adjust, edge)),
        LongEdge => Some((Step::Transfer, side)),
    }
}

fn choose<'a>(
    task: &'a Task,
    phase: Phase,
    part: Option<&Evidence>,
    practice: &'a Card,
) -> (Step, &'a Card) {
    let Some(part) = part else {
        return (
            Step::Repair,
            match task {
                Task::Pins { repair, .. }
                | Task::Bore { repair, .. }
                | Task::Pose { repair, .. }
                | Task::Width { repair, .. }
                | Task::Rim { repair, .. }
                | Task::Restore { repair, .. }
                | Task::Ladder { repair, .. } => repair,
                _ => &COURSE.recover,
            },
        );
    };
    let pose = pose_response(task, part);
    if let Some((Step::Repair, card)) = pose {
        return (Step::Repair, card);
    }
    let at_start = pose.is_none() && (part.actual - part.start).abs() <= EPS;
    if matches!(phase, Phase::Predict | Phase::RetryPrediction) {
        if !at_start {
            if let Task::Restore { reset, .. } = task {
                return (Step::Repair, reset);
            }
            return (Step::Repair, &COURSE.baseline);
        }
        return (Step::Predict, practice);
    }
    if let Some((Step::Adjust, card)) = pose {
        return (Step::Adjust, card);
    }
    match (task, phase) {
        (Task::Top { reset } | Task::Measure { reset, .. }, Phase::Reset) => {
            return (Step::Practice, reset)
        }
        (Task::Measure { face, .. }, Phase::Face) => return (Step::Practice, face),
        (Task::Measure { edge, .. }, Phase::Edge) => return (Step::Practice, edge),
        (Task::Measure { partial, .. }, Phase::Partial) => return (Step::Practice, partial),
        (Task::Measure { inspect, .. }, Phase::Inspect(id)) if id == part.body => {
            return (Step::Inspect, inspect)
        }
        (
            Task::Top { .. } | Task::Measure { .. },
            Phase::Observed | Phase::RetryTransfer | Phase::Complete | Phase::Explain,
        ) => (),
        (Task::Top { .. } | Task::Measure { .. }, _) => return (Step::Practice, practice),
        (
            Task::Pins {
                restore,
                reading,
                edit,
                thin,
                adjust,
                ..
            },
            _,
        ) => {
            return match phase {
                Phase::Edit if at_start => (Step::Inspect, practice),
                Phase::Observed | Phase::RetryReading if at_start => {
                    (Step::Reading, &reading.prompt)
                }
                Phase::Edit | Phase::Observed | Phase::RetryReading => (Step::Adjust, restore),
                Phase::ReadPins if at_start => (Step::Practice, edit),
                _ if (part.actual - part.target).abs() > EPS => (Step::Adjust, adjust),
                Phase::ReadPins => (Step::Inspect, thin),
                Phase::Complete | Phase::Explain => (Step::Complete, practice),
                Phase::PinsChecked | Phase::RetryTransfer => (Step::Transfer, practice),
                _ => (Step::Repair, restore),
            };
        }
        _ if at_start => return (Step::Practice, practice),
        // The mounting worksheet specifies a minimum left strip. A wider
        // strip with an intact bore also satisfies the customer's order.
        (Task::Rim { .. }, _) if part.actual >= part.target - EPS => (),
        _ if (part.actual - part.target).abs() > EPS => {
            let small = part.actual < part.target;
            let card = match task {
                Task::Bore {
                    pin_mm,
                    gap_mm,
                    half_gap: Some(card),
                    ..
                } if (part.actual - pin_mm - gap_mm).abs() <= EPS => card,
                Task::Width { adjust, .. }
                | Task::Rim { adjust, .. }
                | Task::Ladder { adjust, .. } => adjust,
                Task::Depth { .. } if small => &COURSE.less_height,
                Task::Depth { .. } => &COURSE.more_height,
                _ if small => &COURSE.less,
                _ => &COURSE.more,
            };
            return (Step::Adjust, card);
        }
        (Task::Bore { inspect, .. }, Phase::Edit) => return (Step::Inspect, inspect),
        (Task::Bore { reading, .. }, Phase::Observed | Phase::RetryReading) => {
            return (Step::Reading, &reading.prompt)
        }
        (Task::Ladder { retry, .. }, Phase::Sample(_)) => return (Step::Inspect, retry),
        (Task::Restore { inspect, .. } | Task::Ladder { inspect, .. }, Phase::Edit) => {
            return (Step::Inspect, inspect)
        }
        _ => (),
    }
    (
        if matches!(phase, Phase::Complete | Phase::Explain) {
            Step::Complete
        } else {
            Step::Transfer
        },
        practice,
    )
}

pub(in super::super) fn mm(value: f64) -> String {
    format!("{value:.6}")
        .trim_end_matches('0')
        .trim_end_matches('.')
        .into()
}

pub(in super::super) fn feedback(
    model: &serde_json::Map<String, Value>,
    (activity, phase): Progress,
) -> (annie::Finding, Step, Option<Evidence>) {
    let plan = activity.plan();
    let part = evidence(model, &plan.task);
    if part.is_none() {
        if let Some(error) = limo_cad_session_publication::annie::finding::for_model(model, false)
            .filter(|c| c.id() == "first_rebuild_error")
        {
            return (error.into_finding(), Step::Repair, None);
        }
        if let Task::Restore { early, .. } = &plan.task {
            if let Some(n) = before_stock(model) {
                return (
                    annie::Finding {
                        title: early.title.clone(),
                        observation: early.observation.replace("{position}", &n.to_string()),
                        action: early.action.clone(),
                        body_id: None,
                        lesson: None,
                    },
                    Step::Repair,
                    None,
                );
            }
        }
    }
    let (step, card) = choose(&plan.task, phase, part.as_ref(), &plan.practice);
    // A correct strip made by shrinking the bore breaks a second requirement.
    // Explain that specific result, but withhold credit and numeric scenarios.
    if let Task::Rim { bore_changed, .. } = &plan.task {
        if let Some(hole) = plate_through_hole(model).filter(|h| {
            (h.diameter - 10.).abs() > EPS
                && h.size
                    .into_iter()
                    .zip([60., 40., 6.])
                    .all(|(a, b)| (a - b).abs() <= EPS)
                && (h.center[1] - 20.).abs() <= EPS
                && h.center[0] > h.diameter / 2.
        }) {
            return (
                annie::Finding {
                    title: bore_changed.title.clone(),
                    observation: bore_changed
                        .observation
                        .replace("{strip}", &mm(hole.center[0] - hole.diameter / 2.))
                        .replace("{diameter}", &mm(hole.diameter)),
                    action: bore_changed.action.clone(),
                    body_id: Some(hole.body_id),
                    lesson: None,
                },
                Step::Repair,
                None,
            );
        }
    }
    let question = activity.question(step);
    let card = if let Some(q) = question {
        if matches!(
            phase,
            Phase::RetryPrediction | Phase::RetryReading | Phase::RetryTransfer
        ) {
            &q.retry
        } else {
            &q.prompt
        }
    } else if step == Step::Complete && phase == Phase::Explain {
        &activity.concept().why
    } else if step == Step::Complete {
        &plan.complete
    } else {
        card
    };
    let render = |s: &str| match &part {
        Some(Evidence {
            pose: Some(pose),
            actual,
            ..
        }) => s
            .replace("{diameter}", &mm(pose.diameter))
            .replace("{actual}", &mm(*actual)),
        Some(_) if matches!(plan.task, Task::Ladder { .. }) && step == Step::Inspect => {
            if let Phase::Sample(index) = phase {
                let diameter = ladder::DIAMETERS[index];
                s.replace("{bore}", &mm(diameter))
                    .replace("{gap}", &mm(diameter - 6.))
            } else {
                s.to_string()
            }
        }
        Some(p) if step == Step::Adjust || matches!(plan.task, Task::Rim { .. }) => s
            .replace("{actual}", &mm(p.actual))
            .replace("{strip}", &mm(p.actual - 5.))
            .replace("{difference}", &mm((p.actual - p.target).abs())),
        _ => s.to_string(),
    };
    let mut action = render(&card.action);
    if let Some(question) = question {
        let [left, right] = &question.options;
        action.push_str(&format!(" {left} or {right}?"));
    }
    (
        annie::Finding {
            title: card.title.clone(),
            observation: render(&card.observation),
            action,
            body_id: part.map(|p| p.body),
            lesson: None,
        },
        step,
        part,
    )
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Topic {
    Recap(recap::Page),
    Menu,
    Write,
    Order,
    Quote,
    Reply,
    Part,
    Hands,
    Wonder,
    Challenge,
    Compare,
}

// A learner may interrupt a prediction, a correction or a transfer. This
// operation reads the same evidence as the grader and cannot change a grade.
pub(in super::super) fn discuss(
    (activity, phase): Progress,
    part: Option<Evidence>,
    topic: Topic,
) -> annie::Finding {
    let dialogue = &COURSE.conversation;
    let questions = &activity.concept().ask;
    let task = &activity.plan().task;
    let pin = match task {
        Task::Bore { pin_mm, .. } => Some(*pin_mm),
        _ => None,
    };
    let card = match topic {
        Topic::Order | Topic::Quote | Topic::Write | Topic::Reply => {
            return super::questions::reply((activity, phase), part, Query::Lesson("write"))
        }
        Topic::Menu | Topic::Recap(_) => &dialogue.menu,
        Topic::Hands => &questions.hands,
        Topic::Wonder => &questions.wonder,
        Topic::Challenge => &questions.challenge,
        Topic::Compare => &questions.compare,
        Topic::Part => match (task, part) {
            (
                Task::Pins { repair, .. }
                | Task::Bore { repair, .. }
                | Task::Pose { repair, .. }
                | Task::Width { repair, .. }
                | Task::Rim { repair, .. }
                | Task::Ladder { repair, .. }
                | Task::Restore { repair, .. },
                None,
            ) => repair,
            (Task::Pose { .. }, Some(p)) => {
                pose_response(task, &p).map_or(&questions.part, |(_, card)| card)
            }
            (Task::Restore { restored, .. }, Some(p)) if p.actual == 3. => restored,
            (_, None) => &COURSE.recover,
            (Task::Measure { .. }, _) if phase == Phase::Partial => &dialogue.partial,
            (Task::Measure { .. }, _) if phase == Phase::Face => &dialogue.face,
            (Task::Measure { .. }, _) if phase == Phase::Edge => &dialogue.edge,
            (Task::Measure { .. }, Some(p)) if phase == Phase::Inspect(p.body) => &dialogue.whole,
            (Task::Measure { .. }, _)
                if matches!(
                    phase,
                    Phase::Observed | Phase::RetryTransfer | Phase::Complete | Phase::Explain
                ) =>
            {
                &dialogue.measured
            }
            (_, Some(p)) if pin.is_some_and(|d| d > p.actual + EPS) => &dialogue.interference,
            _ => &questions.part,
        },
    };
    let render = |line: &str| {
        let Some(p) = part else {
            return line.to_owned();
        };
        let mut text = line.replace("{actual}", &mm(p.actual));
        if let Some(pose) = p.pose {
            text = text.replace("{diameter}", &mm(pose.diameter));
        }
        if let Some(pin) = pin {
            let spare = p.actual - pin;
            text = text
                .replace("{pin}", &mm(pin))
                .replace("{total}", &mm(spare.max(0.)))
                .replace("{side}", &mm(spare.max(0.) / 2.))
                .replace("{overlap}", &mm((-spare).max(0.)));
        }
        if matches!(task, Task::Rim { .. }) {
            text = text
                .replace("{u}", &mm(p.actual - 30.))
                .replace("{strip}", &mm(p.actual - 5.));
        }
        if matches!(task, Task::Diameter { .. }) {
            // The validated 30 by 20 plate puts the center at (15,10).
            text = text.replace("{rim}", &mm(10. - p.actual / 2.));
        }
        text
    };
    annie::Finding {
        title: card.title.clone(),
        observation: render(&card.observation),
        action: render(&card.action),
        body_id: part.map(|p| p.body),
        lesson: None,
    }
}

fn before_stock(model: &serde_json::Map<String, Value>) -> Option<u64> {
    let history = &model.get("document")?["history"];
    let n = history["rollback_index"].as_u64()?;
    let features = history["features"].as_array()?;
    (n <= 1
        && features.len() == 3
        && features
            .iter()
            .zip(["sketch", "extrude", "hole"])
            .all(|(f, kind)| {
                f["kind"] == kind && f["suppressed"] == false && f["status"]["state"] == "ok"
            }))
    .then_some(n)
}

// Hole1 is still saved beyond the marker. A paused definition is not
// evidence of an opening. Only the completed branch can claim that.
fn history_plate(model: &serde_json::Map<String, Value>) -> Option<Evidence> {
    let history = &model.get("document")?["history"];
    let position = history["rollback_index"].as_u64()?;
    let body = match position {
        2 => {
            let (body, depth) = checked_extrusion(model, 1, 2)?;
            let [hole] = model.get("holes")?.as_array()?.as_slice() else {
                return None;
            };
            let step = &history["features"][2];
            let bounds = rectangular_profile_bounds(&model.get("sketches")?[0]["snapshot"])?;
            if (depth - 8.).abs() > EPS
                || bounds
                    .into_iter()
                    .zip([0., 0., 30., 20.])
                    .any(|(a, b)| (a - b).abs() > EPS)
                || step["kind"] != "hole"
                || !step["id"].is_u64()
                || step["id"] != hole["feature_id"]
                || hole["body_id"] != body
                || hole["style"] != "simple"
                || hole["extent"]["type"] != "through_all"
                || (hole["diameter"].as_f64()? - 6.).abs() > EPS
            {
                return None;
            }
            body
        }
        3 => {
            let plate = plate_through_hole(model)?;
            if plate
                .size
                .into_iter()
                .zip([30., 20., 8.])
                .any(|(a, b)| (a - b).abs() > EPS)
                || plate
                    .center
                    .into_iter()
                    .zip([15., 10.])
                    .any(|(a, b)| (a - b).abs() > EPS)
                || (plate.diameter - 6.).abs() > EPS
            {
                return None;
            }
            plate.body_id
        }
        _ => return None,
    };
    Some(Evidence {
        pose: None,
        body,
        actual: position as f64,
        start: 2.,
        target: 3.,
    })
}

pub(in super::super) fn checked_extrusion(
    model: &serde_json::Map<String, Value>,
    hole_count: usize,
    active: usize,
) -> Option<(u64, f64)> {
    let [sketch] = model.get("sketches")?.as_array()?.as_slice() else {
        return None;
    };
    let [extrude] = model.get("extrudes")?.as_array()?.as_slice() else {
        return None;
    };
    let history = &model.get("document")?["history"];
    let features = history["features"].as_array()?;
    let [shape_step, solid_step, holes @ ..] = features.as_slice() else {
        return None;
    };
    if holes.len() != hole_count
        || history["rollback_index"] != active
        || shape_step["kind"] != "sketch"
        || solid_step["kind"] != "extrude"
        || shape_step["id"].as_u64().is_none()
        || shape_step["id"] != sketch["feature_id"]
        || solid_step["id"].as_u64().is_none()
        || solid_step["id"] != extrude["feature_id"]
        || features
            .iter()
            .any(|step| step["status"]["state"] != "ok" || step["suppressed"] == true)
        || sketch["name"].as_str()?.is_empty()
        || sketch["plane"] != json!({"type":"origin_plane","plane":"xy"})
        || extrude["sketch_name"] != sketch["name"]
        || extrude["profile_indices"] != json!([0])
        || extrude["operation"] != "new_body"
        || !extrude["source_face"].is_null()
        || extrude["flip"] != false
        || extrude["taper_angle_deg"].as_f64()? != 0.
        || extrude["extent"]["type"] != "distance"
    {
        return None;
    }
    let [body] = extrude["new_body_ids"].as_array()?.as_slice() else {
        return None;
    };
    Some((body.as_u64()?, extrude["extent"]["distance"].as_f64()?))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn annie_recovery_distinguishes_paused_suppressed_failed_and_deleted() {
        let archive = limo_cad_project_file::ProjectArchive::decode(
            include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../examples/annie/print-fit.limo"
            ))
            .to_vec(),
        )
        .unwrap();
        let mut m: serde_json::Map<String, Value> =
            serde_json::from_str(archive.model_json()).unwrap();
        let a = Activity::for_recipe("annie-history").unwrap();
        let run = |m: &serde_json::Map<String, Value>, phase| feedback(m, (a, phase));
        m.get_mut("holes").unwrap()[0]["diameter"] = json!(6.);
        let set = |m: &mut serde_json::Map<String, Value>, i| {
            m.get_mut("document").unwrap()["history"]["rollback_index"] = json!(i)
        };
        set(&mut m, 2);
        assert_eq!(run(&m, Phase::Predict).1, Step::Predict);
        assert_eq!(run(&m, Phase::Complete).1, Step::Practice);
        for n in [0, 1] {
            set(&mut m, n);
            let (hint, step, part) = run(&m, Phase::Edit);
            assert_eq!(step, Step::Repair);
            assert!(part.is_none() && hint.observation.contains(&format!("{n} of 3")));
        }
        set(&mut m, 3);
        assert_eq!(run(&m, Phase::Predict).1, Step::Repair);
        assert_eq!(run(&m, Phase::Edit).1, Step::Inspect);
        assert_eq!(run(&m, Phase::Observed).1, Step::Transfer);
        m.get_mut("document").unwrap()["history"]["features"][2]["suppressed"] = json!(true);
        assert_eq!(run(&m, Phase::Complete).1, Step::Repair);
        let last = &mut m.get_mut("document").unwrap()["history"]["features"][2];
        last["suppressed"] = json!(false);
        last["status"] = json!({"state":"error","message":"hole target body is missing"});
        let (finding, step, _) = run(&m, Phase::Complete);
        assert_eq!(step, Step::Repair);
        assert!(finding.observation.contains("target body is missing"));
        m.get_mut("document").unwrap()["history"]["features"]
            .as_array_mut()
            .unwrap()
            .pop();
        set(&mut m, 2);
        assert_eq!(run(&m, Phase::Edit).1, Step::Repair);
    }
    #[test]
    fn annie_mount_checks_the_mating_size_the_frame_and_completed_history() {
        let bytes = include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../examples/annie/mount.limo"
        ));
        let archive = limo_cad_project_file::ProjectArchive::decode(bytes.to_vec()).unwrap();
        let saved: serde_json::Map<String, Value> =
            serde_json::from_str(archive.model_json()).unwrap();
        let a = Activity::for_recipe("annie-rim").unwrap();
        let run = |m: &serde_json::Map<String, Value>| feedback(m, (a, Phase::Edit));
        let (_, step, part) = run(&saved);
        assert_eq!(step, Step::Transfer);
        let numbers = discuss((a, Phase::Edit), part, Topic::Part);
        assert!(numbers.observation.contains("U reads -22 mm"));
        assert!(numbers.action.contains("3 mm"));
        let change = |u: f64, v: f64, d: f64| {
            let mut m = saved.clone();
            let h = &mut m.get_mut("holes").unwrap()[0];
            h["position"] = json!({"x":u,"y":v});
            h["positions"][0]["position"] = h["position"].clone();
            h["diameter"] = json!(d);
            m
        };
        let trick = change(-24., 0., 6.);
        let (hint, step, part) = run(&trick);
        assert!(hint
            .observation
            .contains("3 mm at the left by using a 6 mm opening"));
        assert_eq!(step, Step::Repair);
        assert!(part.is_none());
        assert_eq!(run(&change(-24., 0., 10.)).1, Step::Practice);
        assert_eq!(run(&change(-23., 0., 10.)).1, Step::Adjust);
        let extra = change(-21., 0., 10.);
        assert_eq!(run(&extra).1, Step::Transfer);
        let (msg, step, _) = feedback(&extra, (a, Phase::Complete));
        assert_eq!(step, Step::Complete);
        assert!(msg
            .observation
            .contains("9 mm from the left, leaving a 4 mm strip"));
        assert_eq!(run(&change(-22.001, 0., 10.)).1, Step::Adjust);
        assert_eq!(run(&change(-22., 1., 10.)).1, Step::Repair);
        let mut mirrored = change(22., 0., 10.);
        mirrored.get_mut("holes").unwrap()[0]["face_basis"]["u"] = json!([-1., 0., 0.]);
        assert_eq!(run(&mirrored).1, Step::Repair);
        let mut rolled = saved;
        rolled.get_mut("document").unwrap()["history"]["rollback_index"] = json!(1);
        assert_eq!(run(&rolled).1, Step::Repair);
    }

    #[test]
    fn annie_two_squares_need_different_rules_and_driving_sizes() {
        let linked = include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../examples/annie/square-lid.limo"
        ));
        let separate = include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../examples/annie/independent-square.limo"
        ));
        for (raw, recipe, other) in [
            (linked.as_slice(), "annie-lid", "annie-shelf"),
            (separate.as_slice(), "annie-shelf", "annie-lid"),
        ] {
            let archive = limo_cad_project_file::ProjectArchive::decode(raw.to_vec()).unwrap();
            let mut model: serde_json::Map<String, Value> =
                serde_json::from_str(archive.model_json()).unwrap();
            let task = &Activity::for_recipe(recipe).unwrap().plan().task;
            let other = &Activity::for_recipe(other).unwrap().plan().task;
            assert_eq!(evidence(&model, task).unwrap().actual, 25.);
            assert!(evidence(&model, other).is_none());
            let original = model.clone();
            for mode in model.get_mut("sketches").unwrap()[0]["snapshot"]["dim_modes"]
                .as_object_mut()
                .unwrap()
                .values_mut()
            {
                *mode = json!("reference");
            }
            assert!(evidence(&model, task).is_none());
            let mut rolled = original;
            rolled.get_mut("document").unwrap()["history"]["rollback_index"] = json!(1);
            assert!(evidence(&rolled, task).is_none());
        }
    }
    fn sample(actual: f64) -> Option<Evidence> {
        Some(Evidence {
            pose: None,
            body: 1,
            actual,
            start: 8.,
            target: 8.3,
        })
    }

    #[test]
    fn annie_numeric_questions_are_predictions_not_edits_or_grades() {
        for (recipe, actual, ask, expected) in [
            (
                "annie-lid",
                26.,
                "What if I change the width to 29 mm?",
                "neighboring side to 29 mm",
            ),
            (
                "annie-shelf",
                26.,
                "What if I change the width to 29 mm?",
                "stay 25 mm",
            ),
            (
                "annie-first-design",
                12.,
                "What if I extrude to 13 mm?",
                "13 mm would keep the 30 by 20",
            ),
            ("annie-hole-size", 5., "7 mm hole", "6.5 mm rim"),
            (
                "annie-rim",
                6.,
                "What if the center is 9 mm from the left?",
                "U would read -21 mm",
            ),
            ("annie-rim", 6., "center 55 mm", "reach or cross"),
            (
                "annie-hole-size",
                5.,
                "21 mm hole",
                "10.5 mm from the center",
            ),
            (
                "annie-print-fit",
                6.15,
                "Would a 6.1 mm pin fit?",
                "0.025 mm per side",
            ),
            (
                "annie-print-fit",
                6.3,
                "Would a 6.1 mm pin fit?",
                "0.1 mm per side",
            ),
            ("annie-print-fit", 6.15, "What is a radius?", "3.075 mm"),
            ("annie-print-fit", 6.3, "Why is Length so big?", "19.792 mm"),
            (
                "annie-wheel",
                8.3,
                "Can I use two radii?",
                "pin radius of 4 mm",
            ),
            ("annie-wheel", 8.3, "What is circumference?", "26.075 mm"),
            (
                "annie-print-fit",
                6.3,
                "Is 3.15 mm the diameter?",
                "belongs to the radius",
            ),
            ("annie-print-fit", 6.3, "Is the diameter 6.15 mm?", "6.3 mm"),
            ("annie-wheel", 8.3, "Is my radius 4.15mm?", "Yes, 4.15 mm"),
            (
                "annie-wheel",
                8.3,
                "Is 8.3 mm the radius?",
                "belongs to the diameter",
            ),
            ("annie-print-fit", 6.1, "6.1 mm pin", "no spare width"),
            ("annie-print-fit", 6., "6.1 mm pin", "0.1 mm narrower"),
            (
                "annie-wheel",
                8.3,
                "what about a 8.1 mm bore?",
                "0.05 mm per side",
            ),
            ("annie-wheel", 8.3, "9 mm wide", "can’t test"),
            (
                "annie-ladder",
                4.,
                "Would a 6.1 mm pin fit?",
                "-0.1, 0.2 and 0.5",
            ),
            ("annie-ladder", 8., "12 mm deep", "travel 12 mm"),
        ] {
            let progress = (Activity::for_recipe(recipe).unwrap(), Phase::Edit);
            let query = Query::read(ask);
            let answer = reply(progress, sample(actual), query);
            assert!(
                answer.observation.contains(expected),
                "{ask} => {}",
                answer.observation
            );
            assert!(!answer.action.contains('{'));
            let absent = reply(progress, None, query);
            assert_eq!(absent.body_id, None);
            assert!(!absent.observation.contains(expected));
        }
    }

    #[test]
    fn annie_same_question_follows_the_pick_and_never_grants_measurement() {
        let a = Activity::for_recipe("annie-select").unwrap();
        let p = sample(8.).unwrap();
        for (phase, step, card) in [
            (Phase::Edge, Step::Practice, &COURSE.conversation.edge),
            (Phase::Face, Step::Practice, &COURSE.conversation.face),
            (Phase::Partial, Step::Practice, &COURSE.conversation.partial),
            (
                Phase::Inspect(p.body),
                Step::Inspect,
                &COURSE.conversation.whole,
            ),
        ] {
            let question = Query::read("What did I pick?");
            assert_eq!(reply((a, phase), Some(p), question).title, card.title);
            assert_eq!(
                reply((a, phase), None, question).title,
                COURSE.recover.title
            );
            assert_eq!(
                choose(&a.plan().task, phase, Some(&p), &a.plan().practice).0,
                step
            );
        }
    }

    #[test]
    fn annie_interruption_checks_the_actual_part_and_respects_missing_evidence() {
        let ask = |recipe, actual: Option<f64>| {
            discuss(
                (Activity::for_recipe(recipe).unwrap(), Phase::Edit),
                actual.and_then(sample),
                Topic::Part,
            )
            .observation
        };
        let answer = ask("annie-wheel", Some(8.15));
        for size in ["8.15 mm", "0.15 mm", "0.075 mm"] {
            assert!(answer.contains(size), "{answer}");
        }
        assert!(!answer.contains("8.3 mm"));
        assert!(ask("annie-wheel", Some(7.87)).contains("smaller than the 8 mm rod by 0.13 mm"));
        assert!(ask("annie-wheel", None).contains("round path"));
        assert!(ask("annie-first-design", Some(13.)).contains("13 mm tall"));
        assert!(ask("annie-hole-size", Some(5.)).contains("5 mm across"));
        let a = Activity::for_recipe("annie-select").unwrap();
        assert_eq!(
            discuss((a, Phase::Partial), sample(8.), Topic::Part).title,
            COURSE.conversation.partial.title
        );
        assert_eq!(
            discuss((a, Phase::Observed), sample(8.), Topic::Part).title,
            COURSE.conversation.measured.title
        );
    }

    #[test]
    fn annie_learner_questions_have_complete_spoken_turns() {
        for recipe in content::recipes() {
            let a = Activity::for_recipe(recipe).unwrap();
            for topic in [
                Topic::Menu,
                Topic::Part,
                Topic::Wonder,
                Topic::Hands,
                Topic::Challenge,
                Topic::Compare,
            ] {
                let reply = discuss((a, Phase::Edit), sample(8.375), topic);
                assert!(
                    !reply.title.is_empty() && reply.title.chars().count() <= 40,
                    "{}",
                    reply.title
                );
                for s in [reply.observation, reply.action] {
                    assert!(
                        !s.is_empty() && !s.contains(['{', '}']) && s.chars().count() <= 110,
                        "{s}"
                    );
                }
            }
        }
    }

    #[test]
    fn annie_grading_survives_rewording_and_rejects_early_or_stale_edits() {
        let mut course: content::Course = serde_json::from_str(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../assets/annie/learning/course.json"
        )))
        .unwrap();
        for p in &mut course.lessons {
            // A heading is never a credential for passing an assessment.
            p.practice.title = p.complete.title.clone();
            let grade = |actual, phase| {
                let evidence = Evidence {
                    pose: None,
                    body: 1,
                    actual,
                    start: 8.,
                    target: 8.3,
                };
                choose(&p.task, phase, Some(&evidence), &p.practice).0
            };
            assert_eq!(
                choose(&p.task, Phase::Complete, None, &p.practice).0,
                Step::Repair
            );
            assert_eq!(grade(8., Phase::Predict), Step::Predict);
            if matches!(p.task, Task::Pins { .. }) {
                assert_eq!(grade(8., Phase::Edit), Step::Inspect);
                assert_eq!(grade(8.3, Phase::Edit), Step::Adjust);
                assert_eq!(grade(8., Phase::Observed), Step::Reading);
                assert_eq!(grade(8., Phase::ReadPins), Step::Practice);
                assert_eq!(grade(8.3, Phase::ReadPins), Step::Inspect);
                assert_eq!(grade(8.3, Phase::PinsChecked), Step::Transfer);
                assert_eq!(grade(8.15, Phase::Complete), Step::Adjust);
                assert_eq!(grade(8.3, Phase::Complete), Step::Complete);
                continue;
            }
            assert_eq!(grade(8., Phase::Edit), Step::Practice);
            if matches!(p.task, Task::Top { .. } | Task::Measure { .. }) {
                assert_eq!(grade(8., Phase::Observed), Step::Transfer);
                continue;
            }
            assert_eq!(grade(8.3, Phase::Predict), Step::Repair);
            assert_eq!(grade(8.15, Phase::Complete), Step::Adjust);
            if matches!(p.task, Task::Bore { .. }) {
                assert_eq!(grade(8.3, Phase::Edit), Step::Inspect);
                assert_eq!(grade(8.3, Phase::Observed), Step::Reading);
                assert_eq!(grade(8.3, Phase::RetryReading), Step::Reading);
                assert_eq!(grade(8.3, Phase::ReadRim), Step::Transfer);
            } else if matches!(p.task, Task::Restore { .. } | Task::Ladder { .. }) {
                assert_eq!(grade(8.3, Phase::Edit), Step::Inspect);
                if matches!(p.task, Task::Ladder { .. }) {
                    assert_eq!(grade(8.3, Phase::Sample(0)), Step::Inspect);
                }
                assert_eq!(grade(8.3, Phase::Observed), Step::Transfer);
            } else {
                assert_eq!(grade(8.3, Phase::Edit), Step::Transfer);
            }
            assert_eq!(grade(8.3, Phase::RetryTransfer), Step::Transfer);
            assert_eq!(grade(8.3, Phase::Complete), Step::Complete);
            assert_eq!(grade(8.3, Phase::Explain), Step::Complete);
            assert_eq!(grade(8.15, Phase::Explain), Step::Adjust);
        }
    }
}
