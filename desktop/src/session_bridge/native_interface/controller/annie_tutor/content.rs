//! Authored material is embedded once. Neither ordering nor scoring looks at display text.
use super::*;
use limo_cad_mcp::lessons::Id;
use serde::Deserialize;
use std::sync::LazyLock;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(in super::super) struct Card {
    pub title: String,
    pub observation: String,
    pub action: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Question {
    pub prompt: Card,
    pub retry: Card,
    pub options: [String; 2],
    pub answer: usize,
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum Task {
    Top {
        reset: Card,
    },
    Measure {
        reset: Card,
        inspect: Card,
        partial: Card,
        face: Card,
        edge: Card,
    },
    Depth {
        target_mm: f64,
    },
    Width {
        linked: bool,
        start_mm: f64,
        target_mm: f64,
        adjust: Card,
        repair: Card,
    },
    Rim {
        start_mm: f64,
        minimum_rim_mm: f64,
        bore_changed: Card,
        adjust: Card,
        repair: Card,
    },
    Restore {
        reset: Card,
        early: Card,
        repair: Card,
        inspect: Card,
        restored: Card,
    },
    Pins {
        repair: Card,
        restore: Card,
        adjust: Card,
        thin: Card,
        edit: Card,
        reading: Box<Question>,
    },
    Pose {
        repair: Card,
        changed: Card,
        spin: Card,
        tilt: Card,
        edge: Card,
        side: Card,
    },
    Ladder {
        start_mm: f64,
        target_mm: f64,
        repair: Card,
        adjust: Card,
        inspect: Card,
        retry: Card,
    },
    Diameter {
        start_mm: f64,
        target_mm: f64,
    },
    Bore {
        start_mm: f64,
        pin_mm: f64,
        gap_mm: f64,
        half_gap: Option<Card>,
        repair: Card,
        inspect: Card,
        reading: Box<Question>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(in super::super) enum Demonstration {
    TopView,
    MeasureRim,
    #[serde(skip)]
    GuideEnd {
        bottom: bool,
    },
    RimPractice,
    HistoryPractice,
    PinInspector,
    PosePractice,
    #[serde(untagged)]
    Example(Id),
}

impl Demonstration {
    pub(in super::super) fn command(self) -> NativeCommand {
        let preview = match self {
            Self::GuideEnd { bottom } => {
                return NativeCommand::Orient(if bottom {
                    ViewDirection::Bottom
                } else {
                    ViewDirection::Top
                })
            }
            Self::PinInspector => return NativeCommand::Annie(annie::Command::ShowPins),
            Self::PosePractice => {
                return NativeCommand::File(files::FileCommand::OpenExample(
                    "annie-pose-show".into(),
                ))
            }
            Self::HistoryPractice => {
                return NativeCommand::File(files::FileCommand::OpenExample(
                    "annie-history-show".into(),
                ))
            }
            Self::RimPractice => {
                return NativeCommand::File(files::FileCommand::OpenExample(
                    "hole-edge-clearance".into(),
                ))
            }
            Self::MeasureRim => return NativeCommand::Annie(annie::Command::ShowRim),
            Self::TopView => return NativeCommand::Annie(annie::Command::ShowTop),
            Self::Example(Id::Extrude) => files::TutorPreviewAction::Extrude,
            Self::Example(id) => files::TutorPreviewAction::Lesson(id),
        };
        NativeCommand::File(files::FileCommand::ScriptPreview(preview))
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Plan {
    pub id: String,
    pub recipe: String,
    pub goal: String,
    pub concept: String,
    pub show: Demonstration,
    pub task: Task,
    pub prediction: Question,
    pub practice: Card,
    pub transfer: Question,
    pub transfer_copy: Option<String>,
    pub complete: Card,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Concept {
    help_id: String,
    query: String,
    pub why: Card,
    pub ask: Questions,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Questions {
    pub part: Card,
    pub hands: Card,
    pub wonder: Card,
    pub challenge: Card,
    pub compare: Card,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Conversation {
    pub menu: Card,
    pub interference: Card,
    pub measured: Card,
    pub partial: Card,
    pub face: Card,
    pub edge: Card,
    pub whole: Card,
}

static CONCEPTS: LazyLock<std::collections::HashMap<String, Concept>> = LazyLock::new(|| {
    serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../assets/annie/learning/concepts.json"
    )))
    .expect("validated Annie concepts")
});

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Recovery {
    pub extrude: Card,
    pub hole: Card,
    pub lost_face: Card,
    pub edge: Card,
    pub combine: Card,
    pub solid: Card,
    pub assembly: Card,
    pub snap: Card,
    pub circle: Card,
    pub box_placement: Card,
    pub sketch: Card,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Trace {
    pub radius: String,
    pub diameter: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Course {
    pub rim_trace: Trace,
    pub open_stock: Card,
    pub capped_stock: Card,
    pub rejection: Recovery,
    pub lessons: Vec<Plan>,
    pub conversation: Conversation,
    pub recover: Card,
    pub open_practice: Card,
    pub baseline: Card,
    pub less: Card,
    pub more: Card,
    pub less_height: Card,
    pub more_height: Card,
}

pub(super) static COURSE: LazyLock<Course> = LazyLock::new(|| {
    let course: Course = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../assets/annie/learning/course.json"
    )))
    .expect("validated Annie course");
    assert!(!course.lessons.is_empty());
    course
});

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in super::super) struct Activity(usize);

pub(in super::super) fn recipes() -> impl Iterator<Item = &'static str> {
    COURSE.lessons.iter().map(|p| p.recipe.as_str())
}

impl Activity {
    pub(in super::super) fn for_recipe(id: &str) -> Option<Self> {
        recipes().position(|r| r == id).map(Self)
    }
    pub(super) fn plan(self) -> &'static Plan {
        &COURSE.lessons[self.0]
    }
    pub(in super::super) fn recipe(self) -> &'static str {
        &self.plan().recipe
    }
    pub(in super::super) fn transfer_copy(self, step: Step) -> Option<&'static str> {
        match step {
            Step::Transfer | Step::Complete => self.plan().transfer_copy.as_deref(),
            _ => None,
        }
    }
    pub(in super::super) fn next(self) -> Option<Self> {
        COURSE.lessons.get(self.0 + 1).map(|_| Self(self.0 + 1))
    }
    pub(in super::super) fn needs_measurement(self) -> bool {
        matches!(
            self.plan().task,
            Task::Pins { .. }
                | Task::Measure { .. }
                | Task::Ladder { .. }
                | Task::Restore { .. }
                | Task::Bore { .. }
        )
    }
    pub(in super::super) fn restore(self) -> bool {
        matches!(self.plan().task, Task::Restore { .. })
    }
    pub(in super::super) fn fit_coupon(self) -> bool {
        matches!(self.plan().task, Task::Bore { .. })
    }
    pub(in super::super) fn pins(self) -> bool {
        matches!(self.plan().task, Task::Pins { .. })
    }
    pub(in super::super) fn pose(self) -> bool {
        matches!(self.plan().task, Task::Pose { .. })
    }
    pub(in super::super) fn ladder(self) -> bool {
        matches!(self.plan().task, Task::Ladder { .. })
    }
    pub(super) fn concept(self) -> &'static Concept {
        &CONCEPTS[&self.plan().concept]
    }
    pub(in super::super) fn wonder(self) -> &'static str {
        &self.concept().ask.wonder.title
    }
    pub(in super::super) fn help_id(self) -> &'static str {
        &self.concept().help_id
    }
    pub(in super::super) fn help_query(self) -> &'static str {
        &self.concept().query
    }
    pub(in super::super) fn demonstration(self, step: Option<Step>) -> Demonstration {
        match (&self.plan().task, step) {
            (Task::Bore { .. }, Some(Step::Repair)) => Demonstration::Example(Id::Hole),
            (
                Task::Measure { .. } | Task::Ladder { .. },
                Some(Step::Inspect | Step::Transfer | Step::Complete),
            ) => Demonstration::Example(Id::Measure),
            _ => self.plan().show,
        }
    }
    pub(super) fn question(self, step: Step) -> Option<&'static Question> {
        match step {
            Step::Predict => Some(&self.plan().prediction),
            Step::Reading => match &self.plan().task {
                Task::Bore { reading, .. } | Task::Pins { reading, .. } => Some(reading),
                _ => None,
            },
            Step::Transfer => Some(&self.plan().transfer),
            _ => None,
        }
    }
    pub(in super::super) fn choices(self, step: Step) -> Option<[&'static str; 2]> {
        Some(self.question(step)?.options.each_ref().map(String::as_str))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn annie_concepts_resolve_in_local_cad_help() {
        for (key, concept) in CONCEPTS.iter() {
            assert!(COURSE.lessons.iter().any(|plan| plan.concept == *key));
            let page = limo_cad_mcp::help_page(&concept.help_id).unwrap();
            assert_eq!(page["id"], concept.help_id);
            assert!(!page["body"].as_str().unwrap().is_empty());
        }
    }

    #[test]
    fn annie_course_is_addressable_and_questions_are_scored_by_position() {
        let mut ids = HashSet::new();
        let mut scripts = HashSet::new();
        let mut positions = HashSet::new();
        let catalog = limo_cad_mcp::script_examples();
        for (i, p) in COURSE.lessons.iter().enumerate() {
            positions.insert((p.prediction.answer, p.transfer.answer));
            assert!(ids.insert(&p.id) && scripts.insert(&p.recipe));
            assert!(
                catalog
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|v| v["id"] == p.recipe),
                "{}",
                p.recipe
            );
            assert_eq!(
                matches!(p.task, Task::Top { .. }),
                p.show == Demonstration::TopView
            );
            let activity = Activity::for_recipe(&p.recipe).unwrap();
            assert_eq!(activity.0, i);
            assert_eq!(activity.next().map(|a| a.recipe()), recipes().nth(i + 1));
            assert!(!p.goal.is_empty() && !activity.help_query().is_empty());
            for card in [&p.practice, &p.complete, &activity.concept().why] {
                assert!(!card.title.is_empty() && card.title.chars().count() <= 40);
                for line in [&card.observation, &card.action] {
                    assert!(!line.is_empty() && line.chars().count() <= 110, "{}", p.id);
                }
            }
            for q in [&p.prediction, &p.transfer]
                .into_iter()
                .chain(activity.question(Step::Reading))
            {
                assert!(q.answer < 2 && q.options[0] != q.options[1]);
                assert!(q
                    .options
                    .iter()
                    .all(|s| !s.is_empty() && s.chars().count() <= 12));
                for card in [&q.prompt, &q.retry] {
                    assert!(
                        card.title.chars().count() <= 40 && card.observation.chars().count() <= 110
                    );
                    assert!(
                        card.action.chars().count()
                            + q.options.iter().map(|v| v.chars().count()).sum::<usize>()
                            + 6
                            <= 110,
                        "{} {}",
                        p.id,
                        card.title
                    );
                }
            }
            let (start, target) = match &p.task {
                Task::Depth { target_mm } => (8., *target_mm),
                Task::Rim {
                    start_mm,
                    minimum_rim_mm,
                    ..
                } => (*start_mm, minimum_rim_mm + 5.),
                Task::Ladder {
                    start_mm,
                    target_mm,
                    ..
                }
                | Task::Width {
                    start_mm,
                    target_mm,
                    ..
                }
                | Task::Diameter {
                    start_mm,
                    target_mm,
                } => (*start_mm, *target_mm),
                Task::Bore {
                    start_mm,
                    pin_mm,
                    gap_mm,
                    half_gap,
                    reading,
                    ..
                } => {
                    assert_eq!(p.show, Demonstration::MeasureRim);
                    let diameter = pin_mm + 2. * gap_mm;
                    let choices = reading
                        .options
                        .each_ref()
                        .map(|s| s.trim_end_matches(" mm").parse::<f64>().unwrap());
                    assert!(choices.iter().any(|x| (x - diameter).abs() < 1e-6));
                    assert!(choices.iter().any(|x| (x - diameter / 2.).abs() < 1e-6));
                    assert!(*gap_mm >= 0. && half_gap.is_some() == (*gap_mm > 0.));
                    (*start_mm, pin_mm + 2. * gap_mm)
                }
                _ => continue,
            };
            assert!(start > 0. && target > start && target.is_finite());
        }
        assert_eq!(positions.len(), 4, "Avoid a repeatable button strategy");
    }
}
