//! Local review in the same completed lesson. The first responses survive
//! a retry. A new prompt carries no grade or inferred learner identity.
use super::*;
use serde::Deserialize;
use std::{collections::BTreeMap, sync::LazyLock};

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Page {
    Prediction,
    Reading,
    FollowUp,
    Case,
    Compare,
}

#[derive(Deserialize)]
struct Case {
    before: String,
    read: Option<String>,
    after: String,
    setup: String,
    ask: String,
    check: String,
    stretch: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Notes {
    prediction: String,
    reading: String,
    transfer: String,
    picked: String,
    same: String,
    changed: String,
    support: [String; 4],
    fresh_title: String,
    check_title: String,
    fresh: BTreeMap<String, Case>,
}

static NOTES: LazyLock<Notes> = LazyLock::new(|| {
    serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../assets/annie/learning/first-choices.json"
    )))
    .expect("guided lesson review")
});

pub(in super::super) fn note(
    world: &World,
    owner: &DocumentContext,
    revision: u64,
    page: Page,
) -> Option<annie::Finding> {
    let lesson = world.get_resource::<Lesson>()?;
    let receipt = lesson.evidence.as_ref()?;
    if receipt.owner != *owner
        || receipt.revision != revision
        || !matches!(lesson.phase, Phase::Complete | Phase::Explain)
    {
        return None;
    }
    let make = |label: &str, observation: String, action: String| annie::Finding {
        title: format!("{} · {label}", lesson.activity.plan().id),
        observation,
        action,
        body_id: None,
        lesson: None,
    };
    let case = NOTES.fresh.get(&lesson.activity.plan().id)?;
    let (label, step, attempt, prompt) = match page {
        Page::Prediction => (
            &NOTES.prediction,
            Step::Predict,
            lesson.first_prediction?,
            &case.before,
        ),
        Page::Reading => (
            &NOTES.reading,
            Step::Reading,
            lesson.first_reading?,
            case.read.as_ref()?,
        ),
        Page::FollowUp => (
            &NOTES.transfer,
            Step::Transfer,
            lesson.first_transfer?,
            &case.after,
        ),
        Page::Case | Page::Compare => {
            return Some(if page == Page::Case {
                make(&NOTES.fresh_title, case.setup.clone(), case.ask.clone())
            } else {
                make(&NOTES.check_title, case.check.clone(), case.stretch.clone())
            });
        }
    };
    let question = lesson.activity.question(step)?;
    let pick = question.options.get(attempt.option)?;
    let mut observation = NOTES
        .picked
        .replace("{prompt}", prompt)
        .replace("{pick}", pick);
    let support = usize::from(attempt.support.question_requested)
        + 2 * usize::from(attempt.support.show_me_requested);
    if support != 0 {
        observation.push_str(". ");
        observation.push_str(&NOTES.support[support]);
    }
    let action = if attempt.correct {
        NOTES.same.clone()
    } else {
        NOTES
            .changed
            .replace("{other}", &question.options[question.answer])
    };
    Some(make(label, observation, action))
}
