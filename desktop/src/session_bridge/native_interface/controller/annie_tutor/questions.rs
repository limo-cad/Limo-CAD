//! Short local questions. A draft exists only in the native textbox. Keep only
//! a known intent or an explicit test size, never a learner transcript.
use super::{
    annie,
    assessment::{discuss, mm},
    content::{Card, Task},
    ladder, Activity, Evidence, Phase, Progress, Topic,
};
use serde::Deserialize;
use std::{collections::HashMap, sync::LazyLock};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Route {
    intent: String,
    phrases: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Rethink {
    prediction: Card,
    reading: Option<Card>,
    transfer: Card,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct EndNotes {
    capped: String,
    open: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Book {
    entrance: EndNotes,
    rethink: HashMap<String, Rethink>,
    open: HashMap<String, String>,
    routes: Vec<Route>,
    cards: HashMap<String, Card>,
    tools: HashMap<String, Card>,
}

static BOOK: LazyLock<Book> = LazyLock::new(|| {
    serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../assets/annie/learning/questions.json"
    )))
    .expect("validated local questions")
});

#[derive(Clone, Copy, Debug, PartialEq)]
pub(in super::super) enum Query {
    Lesson(&'static str),
    Size(Size, f64),
    Reading { diameter: bool, mm: f64 },
    RotationX(Option<u8>),
    SliderTime(f64),
    Shelf(super::super::shelf::Order),
    WorkshopShelf(Option<&'static super::super::shelf::Cupboard>),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(in super::super) enum Size {
    Lid,
    Pin,
    Hole,
    Width,
    Height,
    Center,
    Cupboard,
    Book,
    Coupon,
    CoverStep,
}

impl Default for Query {
    fn default() -> Self {
        Self::Lesson("unknown")
    }
}

impl Query {
    pub(in super::super) fn read(text: &str) -> Self {
        if text.len() > 512 {
            return Self::default();
        }
        let lower = text.trim().to_lowercase().replace(['’', '\''], "");
        if lower
            .split(|c: char| !c.is_alphanumeric())
            .any(|word| word != "body1" && word.chars().any(char::is_numeric))
        {
            // Parse the original string so signs, quotes and units cannot disappear.
            let original = text.trim().to_lowercase();
            if original.contains("degree") || original.contains('°') {
                return Self::RotationX(rotation_x(&original));
            }
            return reading(&original)
                .or_else(|| size(&original))
                .unwrap_or(Self::Lesson("units"));
        }
        let words: Vec<_> = lower
            .split(|c: char| !c.is_alphanumeric())
            .filter(|s| !s.is_empty())
            .collect();
        if words == ["why"] {
            return Self::Lesson("why");
        }
        let sentence = format!(" {} ", words.join(" "));
        BOOK.routes
            .iter()
            .flat_map(|r| r.phrases.iter().map(move |p| (r, p)))
            .filter(|(_, p)| sentence.contains(&format!(" {p} ")))
            .max_by_key(|(_, p)| (p.split_whitespace().count(), p.len()))
            .map(|(r, _)| Self::Lesson(&r.intent))
            .unwrap_or_default()
    }
}

// A single absolute X setting. Never reinterpret a delta, another axis or
// a second measurement as a proposed rotation of this test block.
fn rotation_x(text: &str) -> Option<u8> {
    let text = text.trim_end_matches(['?', '!', '.']);
    let value = text
        .strip_suffix(" degrees")
        .or_else(|| text.strip_suffix(" degree"))
        .or_else(|| text.strip_suffix('°'))?
        .trim_end();
    let (prompt, angle) = value.rsplit_once(' ')?;
    if !matches!(
        prompt,
        "x" | "rotation x"
            | "set x to"
            | "what if i set x to"
            | "what if i set rotation x to"
            | "what if x is"
            | "what if we set x to"
            | "what if i turn x to"
            | "what if i tilt it to"
    ) || !angle.bytes().all(|b| b.is_ascii_digit())
    {
        return None;
    }
    angle.parse::<u8>().ok().filter(|n| *n <= 90)
}

// Accept an absolute dimension, never an increment, a conversion or two
// simultaneous changes. Reject unrecognized words in numerical questions.
pub(in super::super) fn magnitude(number: &str) -> Option<f64> {
    if !number.bytes().all(|b| b.is_ascii_digit() || b == b'.')
        || number
            .split_once('.')
            .is_some_and(|(_, f)| f.len() > 3 || f.is_empty())
    {
        return None;
    }
    let n = number.parse::<f64>().ok()?;
    if !(0.001..=999.).contains(&n) {
        return None;
    }
    Some(n)
}

// A proposed reading is a question about the current circle, never an edit.
fn reading(text: &str) -> Option<Query> {
    let rest = text.trim_end_matches(['?', '!', '.']).strip_prefix("is ")?;
    for (diameter, name) in [(false, "radius"), (true, "diameter")] {
        for article in ["the ", "my ", ""] {
            let Some(measure) = rest
                .strip_prefix(&format!("{article}{name} "))
                .or_else(|| rest.strip_suffix(&format!(" {article}{name}")))
            else {
                continue;
            };
            let number = measure.strip_suffix("mm")?.trim_end();
            return Some(Query::Reading {
                diameter,
                mm: magnitude(number)?,
            });
        }
    }
    None
}

fn size(text: &str) -> Option<Query> {
    use Size::*;
    let mut subject = None;
    let sentence = text.trim_end_matches(['?', '!', '.']);
    let left = sentence.strip_suffix(" from the left");
    let mut words = left.unwrap_or(sentence).split_whitespace();
    let mut value = None;
    while let Some(word) = words.next() {
        let kind = match word {
            "center" | "centre" => Center,
            "lid" | "thick" | "thickness" => Lid,
            "hole" | "bore" | "opening" => Hole,
            "axle" | "pin" | "rod" | "peg" => Pin,
            "width" | "wide" | "widen" => Width,
            "height" | "depth" | "deep" | "tall" | "extrude" | "pull" | "high" => Height,
            "what" | "if" | "i" | "we" | "my" | "the" | "this" | "would" | "will" | "could"
            | "can" | "a" | "an" | "fit" | "use" | "were" | "is" | "was" | "it" | "make" | "to"
            | "set" | "change" | "at" | "try" | "be" | "of" | "have" | "had" | "instead"
            | "work" | "slide" | "through" | "in" | "for" | "about" => continue,
            _ => {
                if value.is_some() {
                    return None;
                }
                let number = if let Some(raw) = word.strip_suffix("mm") {
                    raw
                } else if matches!(words.next(), Some("mm" | "millimeters" | "millimetres")) {
                    word
                } else {
                    return None;
                };
                let n = magnitude(number)?;
                value = Some(n);
                continue;
            }
        };
        if subject.replace(kind).is_some_and(|s| s != kind) {
            return None;
        }
    }
    if left.is_some() && subject != Some(Center) {
        return None;
    }
    Some(Query::Size(subject?, value?))
}

fn key(activity: Activity) -> &'static str {
    match activity.plan().task {
        Task::Pins { .. } => "pins",
        Task::Top { .. } => "top",
        Task::Measure { .. } => "measure",
        Task::Depth { .. } => "depth",
        Task::Width { .. } => "width",
        Task::Diameter { .. } => "diameter",
        Task::Bore { .. } => "bore",
        Task::Rim { .. } => "rim",
        Task::Ladder { .. } => "ladder",
        Task::Pose { .. } => "pose",
        Task::Restore { .. } => "restore",
    }
}

// Use the same arithmetic whether the guide is complete or needs repair.
// Never infer a through path from a measurable entrance.
fn rim_card(
    query: Query,
    actual: f64,
    pin_mm: f64,
    vars: &mut Vec<(&'static str, String)>,
) -> Option<&'static Card> {
    let radius = actual / 2.;
    let key = match query {
        Query::Lesson("around") => {
            vars.push(("{loop}", format!("{:.3}", std::f64::consts::PI * actual)));
            "measured_loop"
        }
        Query::Lesson("two_radii") => {
            vars.push(("{pin_r}", mm(pin_mm / 2.)));
            "halves"
        }
        Query::Lesson("diameter") => "live_rim",
        Query::Reading { diameter, mm: n } => {
            let (name, other, value, opposite) = if diameter {
                ("diameter", "radius", actual, radius)
            } else {
                ("radius", "diameter", radius, actual)
            };
            vars.extend([
                ("{name}", name.into()),
                ("{other}", other.into()),
                ("{value}", mm(value)),
                ("{new}", mm(n)),
            ]);
            if (n - value).abs() < 1e-6 {
                "right_rim"
            } else if (n - opposite).abs() < 1e-6 {
                "switch_rim"
            } else {
                "other_rim"
            }
        }
        _ => return None,
    };
    vars.extend([("{radius}", mm(radius)), ("{diameter}", mm(actual))]);
    Some(&BOOK.cards[key])
}

impl ladder::Entrance {
    pub(in super::super) fn answer(
        self,
        activity: Activity,
        query: Query,
        body_id: Option<u64>,
    ) -> Option<annie::Finding> {
        let Task::Bore { pin_mm, .. } = &activity.plan().task else {
            return None;
        };
        let mut vars = Vec::new();
        let card = match query {
            Query::Size(Size::Pin, n) => &BOOK.cards[compare(self.diameter, n, &mut vars)],
            Query::Size(Size::Hole, n) => &BOOK.cards[compare(n, *pin_mm, &mut vars)],
            _ => rim_card(query, self.diameter, *pin_mm, &mut vars)?,
        };
        let end = if self.capped {
            &BOOK.entrance.capped
        } else {
            &BOOK.entrance.open
        };
        let mut answer = render(card, &vars, body_id);
        answer.action = end.replace("{depth}", &mm(self.depth));
        Some(answer)
    }
}

pub(in super::super) fn reply(
    progress: Progress,
    part: Option<Evidence>,
    query: Query,
) -> annie::Finding {
    let activity = progress.0;
    let goal = key(activity);
    let mut vars = vec![("{example}", BOOK.open[goal].clone())];
    let card = match query {
        Query::Lesson("picked" | "why")
            if matches!(activity.plan().task, Task::Measure { .. })
                && matches!(
                    progress.1,
                    Phase::Face | Phase::Edge | Phase::Partial | Phase::Inspect(_)
                ) =>
        {
            return discuss(progress, part, Topic::Part)
        }
        Query::Lesson("orientation") if activity.pose() => {
            return discuss(progress, part, Topic::Part)
        }
        Query::Lesson("picked") => &BOOK.cards["browser"],
        Query::Lesson("history" | "missing") if activity.restore() => {
            return discuss(progress, part, Topic::Part)
        }
        Query::Lesson("ruler") if matches!(activity.plan().task, Task::Rim { .. }) => {
            return discuss(progress, part, Topic::Wonder)
        }
        Query::Reading { .. } | Query::Lesson("diameter" | "around" | "two_radii")
            if activity.fit_coupon() =>
        {
            let (Some(p), Task::Bore { pin_mm, .. }) = (part, &activity.plan().task) else {
                return discuss(progress, part, Topic::Part);
            };
            rim_card(query, p.actual, *pin_mm, &mut vars).unwrap_or(&BOOK.cards["unsupported"])
        }
        Query::Reading { .. }
        | Query::SliderTime(_)
        | Query::Shelf(_)
        | Query::WorkshopShelf(_) => &BOOK.cards["unsupported"],
        Query::Lesson("tool") => &BOOK.tools[goal],
        Query::Lesson("why") => match progress.1 {
            Phase::RetryPrediction => &BOOK.rethink[&activity.plan().id].prediction,
            Phase::RetryReading => BOOK.rethink[&activity.plan().id]
                .reading
                .as_ref()
                .unwrap_or(&activity.concept().why),
            Phase::RetryTransfer => &BOOK.rethink[&activity.plan().id].transfer,
            _ => &activity.concept().why,
        },
        Query::Lesson("wonder") if matches!(activity.plan().task, Task::Width { .. }) => {
            return discuss(progress, part, Topic::Part)
        }
        Query::Lesson("wonder") => return discuss(progress, part, Topic::Wonder),
        Query::Lesson("hands") => return discuss(progress, part, Topic::Hands),
        Query::Lesson("harder") => return discuss(progress, part, Topic::Challenge),
        Query::Lesson("part") => return discuss(progress, part, Topic::Part),
        Query::Lesson(name) => &BOOK.cards[name],
        Query::RotationX(_) if !activity.pose() => &BOOK.cards["unsupported"],
        Query::RotationX(_) if part.is_none() => return discuss(progress, part, Topic::Part),
        Query::RotationX(None) => &BOOK.cards["angle_units"],
        Query::RotationX(Some(90)) => &BOOK.cards["turn_level"],
        Query::RotationX(Some(angle)) => {
            let rise = 8. * f64::from(angle).to_radians().cos();
            vars.extend([("{angle}", angle.to_string()), ("{rise}", mm(rise))]);
            &BOOK.cards["turn_gap"]
        }
        Query::Size(size, n) => {
            let Some(p) = part else {
                return discuss(progress, part, Topic::Part);
            };
            vars.extend([("{actual}", mm(p.actual)), ("{new}", mm(n))]);
            let name = match (&activity.plan().task, size) {
                (Task::Width { linked: true, .. }, Size::Width) => "linked",
                (Task::Width { linked: false, .. }, Size::Width) => "free",
                (Task::Ladder { .. }, Size::Pin) => {
                    for (name, diameter) in ["{a}", "{b}", "{c}"].into_iter().zip(ladder::DIAMETERS)
                    {
                        vars.push((name, mm(diameter - n)));
                    }
                    "ladder_pin"
                }
                (Task::Pins { .. }, Size::Lid) => "pins_need",
                (Task::Ladder { .. }, Size::Height) => "guide",
                (Task::Depth { .. }, Size::Height) => "pull",
                (Task::Rim { .. }, Size::Center) if n <= 5. || n >= 55. => "cross",
                (Task::Rim { .. }, Size::Center) => {
                    vars.extend([("{u}", mm(n - 30.)), ("{strip}", mm(n - 5.))]);
                    "shift"
                }
                (Task::Pose { .. }, Size::Pin) => {
                    let Some(pose) = p.pose else {
                        return discuss(progress, part, Topic::Part);
                    };
                    compare(pose.diameter, n, &mut vars)
                }
                (Task::Rim { .. }, Size::Pin) => compare(10., n, &mut vars),
                (Task::Diameter { .. } | Task::Bore { .. }, Size::Hole) if n >= 20. => {
                    vars.push(("{radius}", mm(n / 2.)));
                    "wall"
                }
                (Task::Diameter { .. }, Size::Hole) => {
                    vars.extend([("{radius}", mm(n / 2.)), ("{rim}", mm(10. - n / 2.))]);
                    "rim"
                }
                (Task::Diameter { .. } | Task::Bore { .. }, Size::Pin) => {
                    compare(p.actual, n, &mut vars)
                }
                (Task::Bore { pin_mm, .. }, Size::Hole) => compare(n, *pin_mm, &mut vars),
                _ => "unsupported",
            };
            &BOOK.cards[name]
        }
    };
    render(card, &vars, part.map(|p| p.body))
}

fn render(card: &Card, vars: &[(&str, String)], body_id: Option<u64>) -> annie::Finding {
    let render = |s: &str| {
        vars.iter()
            .fold(s.to_owned(), |line, (key, v)| line.replace(key, v))
    };
    annie::Finding {
        title: card.title.clone(),
        observation: render(&card.observation),
        action: render(&card.action),
        body_id,
        lesson: None,
    }
}

pub(super) fn pin_card(key: &str) -> annie::Finding {
    render(&BOOK.cards[key], &[], Some(3))
}

fn compare(hole: f64, pin: f64, vars: &mut Vec<(&'static str, String)>) -> &'static str {
    let spare = hole - pin;
    vars.extend([
        ("{hole}", mm(hole)),
        ("{pin}", mm(pin)),
        ("{difference}", mm(spare.abs())),
        ("{side}", mm(spare / 2.)),
    ]);
    if spare.abs() <= 1e-6 {
        "equal"
    } else if spare < 0. {
        "clash"
    } else {
        "space"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn annie_parses_words_and_absolute_sizes_without_guessing_units() {
        for (words, intent) in [
            (
                "What’s the difference between a body and a face?",
                "browser",
            ),
            ("Why can’t I see the height?", "height"),
            ("Where is Body1?", "browser"),
            ("Why is Body1 lit up?", "picked"),
            ("What did I pick?", "picked"),
            ("Did I select the whole thing?", "picked"),
            ("Why did people invent CAD?", "origin"),
            ("Why did both sides change?", "wonder"),
            ("how big is the hol", "part"),
            ("Why was I wrong?", "why"),
            ("What tool do I need?", "tool"),
            ("Do we print it sideways?", "orientation"),
            ("Did I turn the block?", "orientation"),
            ("Where is the roof?", "orientation"),
            ("What is design history?", "history"),
            ("What is a radius?", "diameter"),
            ("Will the rim be strong enough?", "load"),
            ("Can a butterfly sleep?", "unknown"),
            ("Why is the sky blue?", "unknown"),
            ("outfit imprint window", "unknown"),
            ("", "unknown"),
        ] {
            assert_eq!(Query::read(words), Query::Lesson(intent), "{words}")
        }
        for words in [
            "6 pin",
            "pin 6 cm",
            "6 in pin",
            "6.1\" pin",
            "pin 3/4 mm",
            "-6 mm pin",
            "−6 mm pin",
            "0 mm pin",
            "6,1 mm pin",
            "height 3e2 mm",
            "pin 6..1 mm",
            "width 1000 mm",
            "width 2.1259 mm",
            "width 2 mm more",
            "add 4 mm width",
            "Hole 7 mm pin 6 mm",
            "6 mm pin and axle 8 mm",
            "6 mm gap",
            "pin 6 mm radius",
            "6 mm",
            "hole 6 mm deep",
        ] {
            assert_eq!(Query::read(words), Query::Lesson("units"), "{words}")
        }
        assert_eq!(
            Query::read("Would a 6.1mm pin fit?"),
            Query::Size(Size::Pin, 6.1)
        );
        assert_eq!(
            Query::read("What if I set the width to 29 mm?"),
            Query::Size(Size::Width, 29.)
        );
        for bad in [
            "Is the radius 2?",
            "Is the diameter 3 cm?",
            "Is -3 mm the radius?",
            "Is my radius 2 mm or 3 mm?",
            "Is the diameter 3.0001 mm?",
        ] {
            assert_eq!(Query::read(bad), Query::Lesson("units"), "{bad}");
        }
        assert_eq!(Query::read("pin .015 mm"), Query::Size(Size::Pin, 0.015));
    }

    #[test]
    fn annie_only_predicts_single_absolute_x_turns() {
        for (line, want) in [
            ("X 0°", 0),
            ("What if I set X to 60 degrees?", 60),
            ("Rotation X 90°", 90),
        ] {
            assert_eq!(Query::read(line), Query::RotationX(Some(want)));
        }
        for line in [
            "x -30°",
            "y 45°",
            "x 91°",
            "x 45° more",
            "x 20° and y 90°",
            "x 3.5°",
            "x 40 mm 20 degrees",
            "60 degrees",
        ] {
            assert_eq!(Query::read(line), Query::RotationX(None), "{line}");
        }
    }

    #[test]
    fn annie_entrance_answers_keep_the_measurement_and_the_obstruction_separate() {
        let job = Activity::for_recipe("annie-wheel").unwrap();
        let mut guide = ladder::Entrance {
            diameter: 8.3,
            depth: 10.5,
            capped: true,
        };
        for (question, want) in [
            ("What is a radius?", "4.15 mm"),
            ("Is my radius 4.15 mm?", "Yes, 4.15 mm"),
            ("Is my radius 8.3 mm?", "belongs to the diameter"),
            ("Is my radius 3.15 mm?", "4.15 mm for the radius"),
            ("What if I use a 9 mm axle?", "0.7 mm narrower"),
            ("Would an 8 mm axle fit?", "0.3 mm across"),
            ("Why is Length so big?", "26.075 mm"),
            ("Can I use two radii?", "pin radius of 4 mm"),
        ] {
            let a = guide
                .answer(job, Query::read(question), Some(7))
                .expect(question);
            assert!(
                a.observation.contains(want),
                "{question}: {}",
                a.observation
            );
            assert!(!a.observation.contains('{') && !a.observation.contains("8 mm into"));
            assert!(a.action.contains("10.5 mm plate has a solid top"));
            assert_eq!(a.body_id, Some(7));
        }
        guide.depth = 7.25;
        guide.capped = false;
        let a = guide
            .answer(job, Query::read("Is my diameter 8.3 mm?"), Some(7))
            .unwrap();
        assert!(a.observation.contains("Yes, 8.3 mm"));
        assert!(a.action.contains("open") && a.action.contains("7.25 mm"));
        assert!(guide
            .answer(job, Query::read("Is my radius 4 cm?"), Some(7))
            .is_none());
    }

    #[test]
    fn annie_examples_and_second_hints_work_in_every_lesson() {
        use super::super::content::recipes;
        for id in recipes() {
            let a = Activity::for_recipe(id).unwrap();
            let example = &BOOK.open[key(a)];
            assert!(
                !matches!(Query::read(example), Query::Lesson("unknown" | "units")),
                "{example}"
            );
            if a.fit_coupon() || a.pins() {
                let clue = reply((a, Phase::RetryReading), None, Query::read("why?"));
                assert_eq!(
                    clue.title,
                    BOOK.rethink[&a.plan().id].reading.as_ref().unwrap().title
                );
            }
            for phase in [Phase::Predict, Phase::RetryPrediction, Phase::RetryTransfer] {
                let explain = reply((a, phase), None, Query::read("why?"));
                for s in [explain.observation, explain.action] {
                    assert!(!s.contains('{') && s.chars().count() <= 110, "{s}");
                }
            }
            for r in &BOOK.routes {
                let answer = reply((a, Phase::Edit), None, Query::Lesson(&r.intent));
                assert!(!answer.observation.contains('{'), "{}", answer.observation);
            }
            for k in ["write", "unknown", "units", "unsupported"] {
                let intro = reply((a, Phase::Edit), None, Query::Lesson(k));
                assert!(
                    !intro.observation.contains('{') && intro.observation.chars().count() <= 110,
                    "{}",
                    intro.observation
                );
            }
        }
    }
}
