//! Convert completed feature history into a decision. Never score by matching a heading.
use super::*;
use content::{Card, Task, COURSE};
use limo_cad_session_publication::annie::finding::{
    plate_through_hole, rectangular_profile_bounds,
};

const EPS: f64 = 1e-6;

struct Evidence {
    body: u64,
    actual: f64,
    start: f64,
    target: f64,
}

fn evidence(model: &serde_json::Map<String, Value>, task: &Task) -> Option<Evidence> {
    if let Task::Bore {
        start_mm,
        pin_mm,
        gap_mm,
        ..
    } = task
    {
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
            body: plate.body_id,
            actual: plate.diameter,
            start: *start_mm,
            target: pin_mm + 2. * gap_mm,
        });
    }
    let (body, depth) = checked_tile(model)?;
    let target = if let Task::Depth { target_mm } = task {
        *target_mm
    } else {
        if (depth - 8.).abs() > EPS {
            return None;
        }
        8.
    };
    Some(Evidence {
        body,
        actual: depth,
        start: 8.,
        target,
    })
}

fn choose<'a>(
    task: &'a Task,
    phase: Phase,
    part: Option<&Evidence>,
    practice: &'a Card,
) -> (Step, &'a Card) {
    let Some(part) = part else {
        return (Step::Repair, &COURSE.recover);
    };
    let at_start = (part.actual - part.start).abs() <= EPS;
    if matches!(phase, Phase::Predict | Phase::RetryPrediction) {
        if !at_start {
            return (Step::Repair, &COURSE.baseline);
        }
        return (Step::Predict, practice);
    }
    match (task, phase) {
        (Task::Top { reset } | Task::Measure { reset, .. }, Phase::Reset) => {
            return (Step::Practice, reset)
        }
        (Task::Measure { partial, .. }, Phase::Partial) => return (Step::Practice, partial),
        (Task::Measure { inspect, .. }, Phase::Inspect(id)) if id == part.body => {
            return (Step::Inspect, inspect)
        }
        (
            Task::Top { .. } | Task::Measure { .. },
            Phase::Observed | Phase::RetryTransfer | Phase::Complete | Phase::Explain,
        ) => (),
        (Task::Top { .. } | Task::Measure { .. }, _) => return (Step::Practice, practice),
        _ if at_start => return (Step::Practice, practice),
        _ if (part.actual - part.target).abs() > EPS => {
            let small = part.actual < part.target;
            let card = match task {
                Task::Bore {
                    pin_mm,
                    gap_mm,
                    half_gap: Some(card),
                    ..
                } if (part.actual - pin_mm - gap_mm).abs() <= EPS => card,
                Task::Depth { .. } if small => &COURSE.less_height,
                Task::Depth { .. } => &COURSE.more_height,
                _ if small => &COURSE.less,
                _ => &COURSE.more,
            };
            return (Step::Adjust, card);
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

fn mm(value: f64) -> String {
    format!("{value:.6}")
        .trim_end_matches('0')
        .trim_end_matches('.')
        .into()
}

pub(in super::super) fn feedback(
    model: &serde_json::Map<String, Value>,
    (activity, phase): Progress,
) -> (annie::Finding, Step) {
    let plan = activity.plan();
    let part = evidence(model, &plan.task);
    let (step, card) = choose(&plan.task, phase, part.as_ref(), &plan.practice);
    let question = activity.question(step);
    let card = if let Some(q) = question {
        if matches!(phase, Phase::RetryPrediction | Phase::RetryTransfer) {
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
        Some(p) if step == Step::Adjust => s
            .replace("{actual}", &mm(p.actual))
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
    )
}

fn checked_tile(model: &serde_json::Map<String, Value>) -> Option<(u64, f64)> {
    let [sketch] = model.get("sketches")?.as_array()?.as_slice() else {
        return None;
    };
    let [extrude] = model.get("extrudes")?.as_array()?.as_slice() else {
        return None;
    };
    let history = &model.get("document")?["history"];
    let [shape_step, solid_step] = history["features"].as_array()?.as_slice() else {
        return None;
    };
    if history["rollback_index"] != 2
        || shape_step["kind"] != "sketch"
        || solid_step["kind"] != "extrude"
        || shape_step["id"].as_u64().is_none()
        || shape_step["id"] != sketch["feature_id"]
        || solid_step["id"].as_u64().is_none()
        || solid_step["id"] != extrude["feature_id"]
        || [shape_step, solid_step]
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
    let bounds = rectangular_profile_bounds(&sketch["snapshot"])?;
    if bounds
        .iter()
        .zip([0., 0., 30., 20.])
        .any(|(actual, expected)| (actual - expected).abs() > 1e-6)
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
            assert_eq!(grade(8., Phase::Edit), Step::Practice);
            if matches!(p.task, Task::Top { .. } | Task::Measure { .. }) {
                assert_eq!(grade(8., Phase::Observed), Step::Transfer);
                continue;
            }
            assert_eq!(grade(8.3, Phase::Predict), Step::Repair);
            assert_eq!(grade(8.15, Phase::Complete), Step::Adjust);
            assert_eq!(grade(8.3, Phase::Edit), Step::Transfer);
            assert_eq!(grade(8.3, Phase::RetryTransfer), Step::Transfer);
            assert_eq!(grade(8.3, Phase::Complete), Step::Complete);
            assert_eq!(grade(8.3, Phase::Explain), Step::Complete);
            assert_eq!(grade(8.15, Phase::Explain), Step::Adjust);
        }
    }
}
