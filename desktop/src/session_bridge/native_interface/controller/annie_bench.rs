//! Explicit, local questions on an ordinary document. Resolve a pick once on
//! request. Revoke it on tool, selection, history, settings or model changes.
use super::super::passage::{channel, Channel};
use super::*;
use annie_tutor::{mm, Query, Size};
use limo_cad_core::{FeatureStatus, FeatureTree};
use limo_cad_occt::measurement::{MeasurementReport, MeasurementSelection, MeasurementTarget};
use std::{collections::BTreeMap, sync::LazyLock};
use workspace::DocumentReceipt;

#[path = "annie_intent.rs"]
mod intent;
#[path = "annie_plate.rs"]
mod plate;
#[path = "annie_rim.rs"]
mod rim;
#[path = "annie_rounds.rs"]
mod rounds;
#[path = "annie_slider.rs"]
mod slider;
pub(super) use intent::{observe, Pending};
pub(in super::super) use intent::{shelf_depths, WidthPlan};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Turn {
    CompareShelves,
    BuildShelves,
    Cover,
    BuildCovers,
    BuildLinks,
    CheckBores,
    Bores {
        separate: bool,
    },
    PlanArms,
    Pair {
        proposal: Option<Local>,
        digits: bool,
        review: measure::Revisit,
    },
    Pin {
        compare: bool,
    },
    BuildPins,
    PlanCoupon,
    Coupons,
    Mass,
    Rim {
        width: bool,
    },
    Band,
    Widen,
    Cams,
    BuildCams,
    Angles,
    Rounds {
        trace: bool,
    },
    Trial(&'static str),
    Gap,
    Trace,
    ExplainReading,
    Offer,
    Choose,
    Track,
    BlockOffer {
        trace: bool,
    },
    BlockChoice(BlockAim),
    BlockCheck {
        next: BlockAim,
        edit: Option<&'static str>,
    },
    Edit(&'static str),
    Check,
}

#[derive(Clone)]
pub(super) struct Response {
    pub(super) text: Finding,
    pub(super) cue: AnnieExpression,
}
#[derive(serde::Deserialize)]
#[serde(rename_all = "snake_case")]
enum Cue {
    Rest,
    Question,
    Curious,
    Encourage,
    Explain,
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Book {
    cupboard: Vec<String>,
    book_depth: Vec<String>,
    shelf: BTreeMap<String, String>,
    coupon: Vec<String>,
    cover_step: Vec<String>,
    slider: Vec<String>,
    cues: BTreeMap<String, Cue>,
    routes: BTreeMap<String, Vec<String>>,
    cards: BTreeMap<String, annie_tutor::Card>,
}
static BOOK: LazyLock<Book> = LazyLock::new(|| {
    serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../assets/annie/learning/bench.json"
    )))
    .expect("validated local workbench questions")
});

fn card(key: &str, body_id: Option<u64>, vars: &[(&str, String)]) -> Response {
    let c = &BOOK.cards[key];
    let render = |s: &str| {
        vars.iter()
            .fold(s.to_owned(), |line, (key, v)| line.replace(key, v))
    };
    let text = Finding {
        title: render(&c.title),
        observation: render(&c.observation),
        action: render(&c.action),
        body_id,
        lesson: None,
    };
    let cue = match BOOK.cues.get(key) {
        Some(Cue::Question) => AnnieExpression::Question,
        Some(Cue::Curious) => AnnieExpression::Curious,
        Some(Cue::Encourage) => AnnieExpression::Encourage,
        Some(Cue::Rest) => AnnieExpression::Rest,
        _ => AnnieExpression::Explain,
    };
    Response { text, cue }
}
pub(in super::super) fn hinge_copy(along: bool) -> (&'static str, &'static str, &'static str) {
    let c = &BOOK.cards[if along { "hinge_pin" } else { "hinge_side" }];
    (&c.title, &c.observation, &c.action)
}

fn simple(key: &str) -> Response {
    card(key, None, &[])
}

pub(super) fn parse(input: &str) -> Query {
    // Share the lesson reader's strict size and unit rules. Never save a
    // sentence, or reinterpret a malformed numerical request as a valid one.
    if input.len() > 512 {
        return Query::default();
    }
    if let Some(intent) = slider::question(input) {
        return intent;
    }
    if input.chars().any(char::is_numeric) {
        let lower = input.trim().to_lowercase();
        let sentence = lower.trim_end_matches(['?', '!', '.']);
        if let Some(query) = intent::shelf_question(sentence) {
            return query;
        }
        for (category, patterns) in [
            (Size::Cupboard, &BOOK.cupboard),
            (Size::Book, &BOOK.book_depth),
            (Size::Coupon, &BOOK.coupon),
            (Size::CoverStep, &BOOK.cover_step),
        ] {
            for pattern in patterns {
                let Some((prefix, suffix)) = pattern.split_once("{room}") else {
                    continue;
                };
                if let Some(n) = sentence
                    .strip_prefix(prefix)
                    .and_then(|s| s.strip_suffix(suffix))
                    .and_then(|s| s.strip_suffix("mm"))
                    .and_then(|s| annie_tutor::magnitude(s.trim_end()))
                {
                    return Query::Size(category, n);
                }
            }
        }
        return Query::read(input);
    }
    let words = input.to_lowercase().replace(['’', '\''], "");
    // Match a complete question. Keep a qualifier, a different unit or
    // two competing orders out of the single-cupboard decision.
    let order = words.trim().trim_end_matches(['?', '!', '.']).trim_end();
    let plans = &crate::session_bridge::native_interface::controller::shelf::PLANS;
    if plans.both.iter().any(|p| p == order) {
        return Query::WorkshopShelf(None);
    }
    for cupboard in &plans.cupboards {
        let name = cupboard.name.to_lowercase();
        if order.contains(&name)
            && plans
                .ask
                .iter()
                .any(|p| p.replace("{name}", &name) == order)
        {
            return Query::WorkshopShelf(Some(cupboard));
        }
    }
    let phrase = format!(
        " {} ",
        words
            .split(|c: char| !c.is_alphanumeric())
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join(" ")
    );
    BOOK.routes
        .iter()
        .flat_map(|(k, v)| v.iter().map(move |p| (k, p)))
        .filter(|(_, p)| phrase.contains(&format!(" {p} ")))
        .max_by_key(|(_, p)| (p.split_whitespace().count(), p.len()))
        .map(|(key, _)| Query::Lesson(key))
        .unwrap_or_else(|| Query::read(input))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Local {
    CompareShelves,
    BuildShelves,
    Open,
    ExplainIdeas,
    Pick,
    Report,
    Cover,
    UseMinimum,
    UseSpacing,
    PlanCovers,
    BuildCovers,
    PlanLinks,
    MatchBores,
    BuildLinks,
    ExplainReading,
    LastCut,
    Sweep,
    FitResult,
    FitLimits,
    FitNext,
    BeforeFlag,
    TripResult,
    HowLong,
    PlanDrives,
    TryCut,
    Sight,
    Band,
    Widen,
    PlanCams,
    BuildCams,
    PlanPins,
    BuildPins,
    PlanCoupon,
    BuildCoupons,
    Square,
    Tilt,
    Profile,
    Gap,
    History,
    Block(BlockAim, Guess),
    Trace,
    Measure,
    Pair,
    Pin,
    Mass,
    Predict,
    Both,
    Only,
    Track,
    Edit,
    Compare,
    Forget,
    Close,
}
#[derive(Resource)]
pub(super) struct Session {
    receipt: DocumentReceipt,
    focus: annie_live::Focus,
    page: Local,
    setback: Option<Response>,
    answers: Arc<Answers>,
    cam: Option<annie_creative::order::Cam>,
    pins: Option<annie_creative::pins::Plan>,
    // The camera belongs to this short comparison, never to another tab.
    angle: Option<(
        native_viewport::ViewportCamera,
        native_viewport::ViewportCamera,
    )>,
}
/// A prediction is a conversation, never a score. Opening the real editor
/// is a separate choice, guarded by the original workbench receipt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BlockAim {
    Height,
    Reach,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Guess {
    Ask,
    Sketch,
    Pull,
}

#[derive(Clone)]
struct Decision {
    question: Response,
    sketch: Response,
    pull: Response,
    source: Guess,
    step: u64,
}
impl Decision {
    fn answer(&self, guess: Guess) -> &Response {
        match guess {
            Guess::Ask => &self.question,
            Guess::Sketch => &self.sketch,
            Guess::Pull => &self.pull,
        }
    }
}

#[derive(Clone)]
struct BlockStudy {
    height: Decision,
    reach: Decision,
}
impl BlockStudy {
    fn read(world: &World) -> Option<Self> {
        use limo_cad_core::OriginPlane;
        let (plane, shape) = browser::locate(world, false, 1)?.block(world)?;
        let shape = shape?;
        let (name, axis, view) = match plane {
            OriginPlane::Xy => ("XY", "Z", "Top"),
            OriginPlane::Xz => ("XZ", "Y", "Front"),
            OriginPlane::Yz => ("YZ", "X", "Right"),
        };
        let [x, y, z] = shape.size().map(feature::trial_number);
        let [low, high] = shape.bounds[2].map(feature::trial_number);
        let [start, end] = shape.bounds[0].map(feature::trial_number);
        let vars = [
            ("{x}", x),
            ("{y}", y),
            ("{z}", z),
            ("{low}", low),
            ("{high}", high),
            ("{start}", start),
            ("{end}", end),
            ("{plane}", name.into()),
            ("{axis}", axis.into()),
            ("{view}", view.into()),
        ];
        let say = |key| card(key, Some(shape.body), &vars);
        // A size perpendicular to the sketch is set by the extrusion.
        // Either in-plane span belongs to the profile.
        let decision =
            |normal: bool, question, in_plane, outside, wrong_sketch, wrong_pull| Decision {
                question: say(question),
                sketch: say(if normal { wrong_sketch } else { in_plane }),
                pull: say(if normal { outside } else { wrong_pull }),
                source: if normal { Guess::Pull } else { Guess::Sketch },
                step: if normal { shape.pull } else { shape.sketch },
            };
        Some(Self {
            height: decision(
                plane == OriginPlane::Xy,
                "taller",
                "rise_side",
                "rise_xy",
                "rise_foot",
                "rise_across",
            ),
            reach: decision(
                plane == OriginPlane::Yz,
                "reach",
                "reach_side",
                "reach_end",
                "reach_face",
                "reach_away",
            ),
        })
    }
    fn goal(&self, aim: BlockAim) -> &Decision {
        match aim {
            BlockAim::Height => &self.height,
            BlockAim::Reach => &self.reach,
        }
    }
}

#[derive(Clone)]
pub(super) struct Answers {
    block: Option<BlockStudy>,
    study: intent::Study,
    slider: Option<(f64, Response)>,
    pick: Response,
    report: Response,
    stem: Option<Response>,
    head_change: Option<(u64, Response)>,
    measured_pair: Option<Response>,
    planes: Option<measure::PlanePair>,
    revisit: Option<measure::Revisit>,
    link: Option<annie_creative::links::Plan>,
    display: Option<Response>,
    coupon: Option<(Response, Option<annie_creative::coupons::Plan>)>,
    checked_holes: Option<measure::FitRange>,
    travel: Option<measure::TravelCheck>,
    history: Response,
    whereabouts: Option<Response>,
    rounds: Option<rounds::Rounds>,
    trace: Option<u64>,
    cut_end: Option<(u64, Response)>,
    rim_step: Option<(u64, Response)>,
    pub(super) cut: Option<Response>,
    pub(super) sweep: Option<[Response; 4]>,
    pub(super) fit: Option<FitAdvice>,
    order: Option<(u64, bool, bool)>,
    paper: Option<workbench::drawing_editor::PaperCheck>,
    ordinate: Option<workbench::drawing_authoring::OrdinateReading>,
    mate: Option<workbench::drawing_authoring::Mate>,
    cam: Option<workbench::cam::CamQuestion>,
    edit: Option<feature::EditReading>,
    sketch_size: Option<(u64, crate::native_editor::SizeReading)>,
    projection: Option<crate::native_editor::LinkQuestion>,
    joint: Option<assembly::joint::PoseQuestion>,
    placement: Option<assembly::PlacementReading>,
    returned: Option<body_appearance::received::Reading>,
    saved: Option<history::saved::Difference>,
    pub(super) plan: Option<(&'static str, Response)>,
    gap: Response,
    trial: Option<section_review::Trial>,
    pub(super) selection: Option<MeasurementSelection>,
    circle: Option<Circle>,
    rim: Option<rim::Rim>,
}
#[derive(Clone, Copy)]
struct Circle {
    radius: f64,
    center: [f64; 3],
    normal: [f64; 3],
    channel: Option<Channel>,
}
impl Circle {
    // Compare in part coordinates, even when looking at a rotated occurrence.
    // An equal diameter on a neighbouring axis is a different opening.
    fn on_axis(self, center: [f64; 3], direction: [f64; 3]) -> bool {
        super::super::passage::along_bore(self.center, self.normal, center, direction).is_some()
    }

    fn answer(self, id: u64, q: Query) -> Response {
        let r = self.radius;
        let width = 2. * r;
        let mut vars = vec![("{diameter}", mm(width)), ("{radius}", mm(r))];
        let end = self.channel.map(|path| {
            let (key, depth) = match path {
                Channel::Floor(d) => ("floor", d),
                Channel::Exit(d) => ("exit", d),
            };
            vars.push((
                "{depth}",
                if depth >= 0.001 {
                    mm((depth * 1000.).round() / 1000.)
                } else {
                    mm(depth)
                },
            ));
            key
        });
        let key = match q {
            Query::Lesson("passage") => end.unwrap_or("uncertain"),
            Query::Lesson("diameter" | "two_radii") => "diameter",
            Query::Lesson("around") => {
                vars.push(("{around}", format!("{:.3}", width * std::f64::consts::PI)));
                "around"
            }
            Query::Reading { diameter, mm: n } => {
                let (name, span, other, second) = if diameter {
                    ("diameter", width, "radius", r)
                } else {
                    ("radius", r, "diameter", width)
                };
                vars.extend([
                    ("{name}", name.into()),
                    ("{span}", mm(span)),
                    ("{other}", other.into()),
                    ("{second}", mm(second)),
                ]);
                if (n - span).abs() < 1e-6 {
                    "right"
                } else if (n - second).abs() < 1e-6 {
                    "swap"
                } else {
                    "wrong"
                }
            }
            Query::Size(Size::Pin, n) if end.is_some() => {
                let diff = width - n;
                vars.extend([
                    ("{pin}", mm(n)),
                    ("{gap}", mm(diff.abs())),
                    ("{side}", mm(diff.abs() / 2.)),
                ]);
                if diff.abs() < 1e-6 {
                    "zero"
                } else if diff < 0. {
                    "negative"
                } else {
                    "positive"
                }
            }
            Query::Size(Size::Pin, _) => "unknown_bore",
            _ if end.is_some() => "ring",
            _ => "circle",
        };
        let mut answer = card(key, Some(id), &vars);
        if let Some(key) = end.filter(|_| matches!(key, "positive" | "zero" | "ring")) {
            let end = card(key, Some(id), &vars);
            answer.text.action = end.text.observation;
            if key == "floor" {
                answer.cue = end.cue;
            }
        }
        answer
    }
}
impl Answers {
    fn rim_plan(&self) -> Option<annie_creative::links::Plan> {
        Some(self.link?.with_rims(self.travel.as_ref()?))
    }

    fn pins(&self, query: Query) -> Option<annie_creative::pins::Plan> {
        let Query::Size(Size::Pin, diameter) = query else {
            return None;
        };
        let circle = self.circle?;
        annie_creative::pins::Plan::from_rim(2. * circle.radius, circle.channel?, diameter)
    }
    fn cam(
        &self,
        page: Local,
        topic: Option<Topic>,
        query: Query,
    ) -> Option<annie_creative::order::Cam> {
        let r = self.rim?;
        let bore = match (page, topic, query) {
            (Local::Widen, None, _) => r.inner * 2. + 1.,
            (_, Some(Topic::Reply), Query::Size(Size::Hole, diameter)) => diameter,
            _ => return None,
        };
        annie_creative::order::Cam::plan(r, bore)
    }
    pub(super) fn turn(&self, page: Local, topic: Option<Topic>, query: Query) -> Option<Turn> {
        if let (Some(Topic::Reply), Query::WorkshopShelf(order)) = (topic, query) {
            if self
                .study
                .block
                .and_then(intent::Block::shelf_plan)
                .is_some()
            {
                return Some(if order.is_some() {
                    Turn::CompareShelves
                } else {
                    Turn::BuildShelves
                });
            }
        }
        let turn = self.study.turn(page, topic, query);
        if let Some(block) = &self.block {
            match (page, topic) {
                (_, Some(Topic::Reply)) if query == Query::Lesson("taller") => {
                    return Some(Turn::BlockChoice(BlockAim::Height))
                }
                (_, Some(Topic::Reply)) if query == Query::Lesson("reach") => {
                    return Some(Turn::BlockChoice(BlockAim::Reach))
                }
                (Local::Block(aim, Guess::Ask), None) => return Some(Turn::BlockChoice(aim)),
                (Local::Block(aim, guess), None) => {
                    let edit =
                        (block.goal(aim).source == guess).then_some(if guess == Guess::Sketch {
                            "Open sketch"
                        } else {
                            "Open Extrude"
                        });
                    let next = match (aim, edit) {
                        (BlockAim::Height, Some(_)) => BlockAim::Reach,
                        (BlockAim::Reach, Some(_)) => BlockAim::Height,
                        _ => aim,
                    };
                    return Some(Turn::BlockCheck { next, edit });
                }
                (Local::History, None) => {
                    return Some(Turn::BlockOffer {
                        trace: self.trace.is_some(),
                    })
                }
                (Local::Pick, None) if self.selection.is_none() && turn.is_none() => {
                    return Some(Turn::BlockOffer { trace: false })
                }
                _ => {}
            }
        }
        if self.rounds.is_some() {
            if topic.is_none() && page == Local::Profile {
                return Some(Turn::Trace);
            }
            if topic == Some(Topic::Reply) && query == Query::Lesson("rounds")
                || topic.is_none()
                    && (page == Local::History
                        || page == Local::Pick && self.selection.is_none() && turn.is_none())
            {
                return Some(Turn::Rounds {
                    trace: page == Local::History && topic.is_none(),
                });
            }
        }
        if topic.is_none() {
            match page {
                Local::Cover if self.planes.is_some_and(measure::PlanePair::offers_cover) => {
                    return Some(Turn::Cover)
                }
                Local::PlanCovers => return self.cover_plan().map(|_| Turn::BuildCovers),
                Local::PlanLinks if self.rim_plan().is_some() => return Some(Turn::CheckBores),
                Local::MatchBores => {
                    return Some(Turn::Bores {
                        separate: self.rim_plan()?.separate(),
                    })
                }
                Local::PlanLinks => return self.link.map(|_| Turn::BuildLinks),
                Local::FitResult | Local::FitLimits | Local::FitNext
                    if self.travel.is_some() && self.link.is_some() =>
                {
                    return Some(Turn::PlanArms)
                }
                Local::FitResult | Local::FitLimits | Local::FitNext
                    if self.checked_holes.is_some() =>
                {
                    return Some(Turn::PlanCoupon)
                }
                Local::ExplainReading if self.coupon.is_some() => return Some(Turn::PlanCoupon),
                Local::PlanCoupon => return self.coupon.as_ref()?.1.map(|_| Turn::Coupons),
                _ => {}
            }
        }
        if let (Some(Topic::Reply), Query::Size(Size::Coupon, pin)) = (topic, query) {
            return annie_creative::coupons::Plan::new(pin).map(|_| Turn::Coupons);
        }
        if topic == Some(Topic::Reply)
            && matches!(query, Query::Size(Size::Pin, _))
            && self.circle.is_some_and(|c| c.channel.is_some())
        {
            return Some(Turn::Pin {
                compare: self.pins(query).is_some(),
            });
        }
        if topic.is_none() && page == Local::PlanPins {
            return Some(Turn::BuildPins);
        }
        if self.solid().is_some()
            && ((topic == Some(Topic::Reply)
                && matches!(query, Query::Lesson("mass" | "print_mass")))
                || (topic.is_none() && page == Local::Pick && turn.is_none()))
        {
            return Some(Turn::Mass);
        }
        if self.rim.is_some() && turn.is_none() {
            if page == Local::PlanCams && topic.is_none() {
                return Some(Turn::BuildCams);
            }
            if self.cam(page, topic, query).is_some() {
                return Some(Turn::Cams);
            }
            if (topic.is_none() && page == Local::Band)
                || (topic == Some(Topic::Reply) && query == Query::Lesson("rim_width"))
            {
                return Some(Turn::Widen);
            }
            if (topic.is_none()
                && (page == Local::Widen || (page == Local::Pick && self.circle.is_none())))
                || (topic == Some(Topic::Reply) && matches!(query, Query::Size(Size::Hole, _)))
            {
                return Some(Turn::Band);
            }
        }
        if self.circle.is_some() && turn.is_none() {
            if topic.is_none() && matches!(page, Local::Sight | Local::Square | Local::Tilt) {
                return Some(Turn::Angles);
            }
            if (topic.is_none() && page == Local::Pick)
                || (topic == Some(Topic::Reply) && matches!(query, Query::Lesson("rim_angle")))
            {
                return Some(Turn::Rim {
                    width: self.rim.is_some(),
                });
            }
        }
        if (page == Local::Gap && topic.is_none())
            || (topic == Some(Topic::Reply) && matches!(query, Query::Lesson("gap")))
        {
            return self.trial.map(|trial| {
                Turn::Trial(match trial {
                    section_review::Trial::Center(_) => "Try the center",
                    section_review::Trial::OffCenter(_) => "Try off center",
                    section_review::Trial::Depth(_) => "Try halfway down",
                    section_review::Trial::Compare => "Compare lines",
                })
            });
        }
        if self.cut.is_some()
            && ((page == Local::LastCut && topic.is_none())
                || (topic == Some(Topic::Reply) && matches!(query, Query::Lesson("section"))))
        {
            return Some(
                if matches!(self.trial, Some(section_review::Trial::Compare)) {
                    Turn::Trial("Compare lines")
                } else {
                    Turn::Gap
                },
            );
        }
        if topic == Some(Topic::Reply)
            && match query {
                Query::Lesson("measured_step") => {
                    self.selection.is_none() && self.rim_step.is_some()
                }
                Query::Lesson("rim_step") => self.rim_step.is_some(),
                Query::Lesson("cut_end") => self.cut_end.is_some(),
                Query::Lesson("head_change") => self.head_change.is_some(),
                Query::Lesson("history" | "missing") => self.trace.is_some(),
                _ => false,
            }
        {
            return Some(Turn::Trace);
        }
        if page == Local::History && topic.is_none() && self.trace.is_some() {
            return Some(Turn::Trace);
        }
        if self.revisit.is_some()
            && turn != Some(Turn::Check)
            && ((matches!(page, Local::Report | Local::UseMinimum | Local::UseSpacing)
                && topic.is_none())
                || (topic == Some(Topic::Reply)
                    && (matches!(query, Query::Lesson("last"))
                        || self.planes.is_some()
                            && matches!(
                                query,
                                Query::Lesson("cover_step") | Query::Size(Size::CoverStep, _)
                            )
                        || self.revisit == Some(measure::Revisit::Rim)
                            && self.selection.is_none()
                            && matches!(query, Query::Lesson("rim_angle"))
                        || self.measured_pair.is_some()
                            && matches!(query, Query::Lesson("pin_spacing")))))
        {
            return Some(Turn::Pair {
                review: self.revisit?,
                proposal: self
                    .planes
                    .filter(|p| p.offers_cover())
                    .map(|p| {
                        let matches_rise = match (topic, query) {
                            (Some(Topic::Reply), Query::Size(Size::CoverStep, step)) => {
                                (p.spacing - step).abs() <= 1e-6
                            }
                            (None, _) => page == Local::UseSpacing,
                            _ => false,
                        };
                        if matches_rise && self.cover_plan().is_some() {
                            Local::PlanCovers
                        } else {
                            Local::Cover
                        }
                    })
                    .or(self.link.map(|_| Local::PlanLinks)),
                digits: self.display.is_some(),
            });
        }
        if page == Local::Report
            && topic.is_none()
            && self.display.is_some()
            && turn != Some(Turn::Check)
        {
            return Some(Turn::ExplainReading);
        }
        turn
    }
    fn cover_plan(&self) -> Option<annie_creative::covers::Plan> {
        self.planes.and_then(annie_creative::covers::Plan::new)
    }

    fn solid(&self) -> Option<u64> {
        self.selection
            .as_ref()
            .filter(|s| matches!(s.target, MeasurementTarget::Body))
            .map(|s| s.body_id.0)
    }

    pub(super) fn reply(&self, q: Query) -> Response {
        match q {
            Query::Size(Size::CoverStep, step) => self
                .planes
                .map(|p| p.cover(Some(step)))
                .unwrap_or_else(|| simple("need_pads")),
            Query::Lesson("cover_step") => self
                .planes
                .map(|p| p.cover(None))
                .unwrap_or_else(|| simple("need_pads")),
            Query::Size(Size::Coupon, pin) => match annie_creative::coupons::Plan::new(pin) {
                Some(plan) => card("coupon_pair", None, &plan.dimensions()),
                None => simple("coupon_range"),
            },
            Query::Lesson("coupon") => simple("coupon"),
            Query::Size(Size::Width, n) => self
                .study
                .block
                .map(|b| b.answer(Some(n)))
                .unwrap_or_else(|| simple("need_block")),
            Query::WorkshopShelf(order) => self
                .study
                .block
                .map(|b| b.workshop_shelf(order))
                .unwrap_or_else(|| simple("need_shelf")),
            Query::Shelf(order) => self
                .study
                .block
                .map(|b| b.shelf(order))
                .unwrap_or_else(|| simple("need_block")),
            Query::Lesson("shelf_order") => simple("shelf_order"),
            Query::Size(Size::Book, needed) => self
                .study
                .block
                .map(|b| b.book(needed))
                .unwrap_or_else(|| simple("need_block")),
            Query::Size(Size::Cupboard, room) => self
                .study
                .block
                .map(|b| b.fence(room))
                .unwrap_or_else(|| simple("need_block")),
            Query::Lesson("why") => self
                .study
                .block
                .map(|b| b.answer(None))
                .unwrap_or_else(|| self.pick.clone()),
            Query::Lesson(key @ ("taller" | "reach")) => self
                .block
                .as_ref()
                .map(|b| {
                    if key == "taller" {
                        b.height.question.clone()
                    } else {
                        b.reach.question.clone()
                    }
                })
                .unwrap_or_else(|| simple("need_rise")),
            Query::Lesson("intent") => self
                .study
                .block
                .map(|b| b.answer(None))
                .unwrap_or_else(|| simple("need_block")),
            Query::SliderTime(time) => self
                .slider
                .as_ref()
                .filter(|(t, _)| *t == time)
                .map(|(_, answer)| answer.clone())
                .unwrap_or_else(|| simple("wait_slider")),
            Query::Lesson(key @ ("time_needed" | "contact_time")) => simple(key),
            Query::Lesson("picked" | "part" | "browser") => self.pick.clone(),
            Query::Lesson("last") => self.report.clone(),
            Query::Lesson("stem") => self.stem.clone().unwrap_or_else(|| simple("need_stem")),
            Query::Lesson("head_change") => self
                .head_change
                .as_ref()
                .map(|(_, answer)| answer.clone())
                .unwrap_or_else(|| {
                    simple(if self.stem.is_some() {
                        "head_unknown"
                    } else {
                        "need_stem"
                    })
                }),
            Query::Lesson("pin_spacing") => self
                .measured_pair
                .clone()
                .unwrap_or_else(|| simple("need_pair")),
            Query::Lesson(key @ ("mass" | "print_mass")) => self
                .solid()
                .map(|body| card(key, Some(body), &[("{body}", body.to_string())]))
                .unwrap_or_else(|| simple("mass_pick")),
            Query::Lesson("rounds") => self
                .rounds
                .as_ref()
                .map(|r| r.answer.clone())
                .unwrap_or_else(|| simple("need_rounds")),
            Query::Lesson("rim_width") => self
                .rim
                .map(rim::Rim::width)
                .unwrap_or_else(|| simple("need_rim")),
            Query::Size(Size::Hole, diameter) => self
                .rim
                .map(|r| r.try_hole(Some(diameter)))
                .unwrap_or_else(|| simple("need_rim")),
            Query::Lesson("rim_angle")
                if self.circle.is_none()
                    && self.selection.is_none()
                    && self.revisit == Some(measure::Revisit::Rim) =>
            {
                card(
                    "report_angle",
                    None,
                    &[("{reading}", self.report.text.observation.clone())],
                )
            }
            Query::Lesson("rim_angle") => simple(if self.circle.is_some() {
                "rim_predict"
            } else {
                "need_circle"
            }),
            Query::Lesson("gap") => self.gap.clone(),
            Query::Lesson("section") => self.cut.clone().unwrap_or_else(|| simple("try_section")),
            Query::Lesson("precision") => self
                .display
                .clone()
                .unwrap_or_else(|| simple("try_precision")),
            Query::Lesson("cut_end") => self
                .cut_end
                .as_ref()
                .map(|(_, answer)| answer.clone())
                .unwrap_or_else(|| simple("cut_caution")),
            Query::Lesson("rim_mistake") => simple("rim_mistake"),
            Query::Lesson("measured_step") if self.selection.is_some() => simple("rim_current"),
            Query::Lesson("rim_step" | "measured_step") => self
                .rim_step
                .as_ref()
                .map(|(_, response)| response.clone())
                .unwrap_or_else(|| simple("rim_step_unknown")),
            Query::Lesson("whereabouts") => self
                .whereabouts
                .clone()
                .unwrap_or_else(|| simple("part_unknown")),
            Query::Lesson("history" | "missing") => self.history.clone(),
            Query::Reading { .. }
            | Query::Size(Size::Pin, _)
            | Query::Lesson("diameter" | "around" | "two_radii" | "passage") => {
                match self.circle.zip(self.pick.text.body_id) {
                    Some((c, id)) => c.answer(id, q),
                    None if matches!(q, Query::Size(..)) => simple("unknown_bore"),
                    None => simple("need_circle"),
                }
            }
            Query::Lesson("units") if self.planes.is_some_and(measure::PlanePair::offers_cover) => {
                simple("cover_units")
            }
            Query::Lesson("units") | Query::Size(..) => simple("units"),
            _ => simple("unknown"),
        }
    }
    pub(super) fn aside(&self, topic: Topic, q: Query) -> Option<Response> {
        match topic {
            Topic::Write if self.study.block.is_some() => Some(simple("write_board")),
            Topic::Write => Some(simple("write")),
            Topic::Reply => Some(self.reply(q)),
            _ => None,
        }
    }
}

// Never reach past an unrelated current selection to an earlier measurement.
fn rim_in_history(
    world: &World,
    receipt: &DocumentReceipt,
    tree: &FeatureTree,
    links: &limo_cad_sketch::HistoryLinks,
    answers: &Answers,
) -> Option<(u64, Response)> {
    let pick = if let Some(p) = answers.selection.as_ref() {
        p
    } else {
        let (_, _, view, _) = native_viewport::interface_view(world);
        if answers.revisit != Some(measure::Revisit::Rim)
            || !view.selected_body_ids.is_empty()
            || !view.selected_edge_ids.is_empty()
            || !view.selected_face_ids.is_empty()
            || !view.selected_sketch_entity_ids.is_empty()
        {
            return None;
        }
        let ([p], _) = annie_live::last_report(world, receipt)? else {
            return None;
        };
        p
    };
    let id = history::matching_hole(world, tree, links, pick)?;
    let i = tree.features.iter().position(|f| f.id == id)?;
    let limo_cad_sketch::HistorySetting::Hole { diameter, .. } = *links.settings.get(&id)? else {
        return None;
    };
    let key = if answers.selection.is_some() {
        "rim_pick_step"
    } else {
        "rim_read_step"
    };
    let response = card(
        key,
        None,
        &[
            ("{step}", (i + 1).to_string()),
            ("{diameter}", mm(diameter)),
        ],
    );
    Some((id.0, response))
}

// Only predict for two straight extrusions whose signed travel agrees
// with the measured back, shoulder and tip. A matching length alone can
// belong to a different feature, a different plane or even another body.
fn thicker_head(
    world: &World,
    receipt: &DocumentReceipt,
    tree: &FeatureTree,
    links: &limo_cad_sketch::HistoryLinks,
    answers: &Answers,
) -> Option<(u64, Response)> {
    use bevy::math::DVec3;
    use limo_cad_sketch::HistorySetting;
    use limo_cad_solid::ExtrudeOperation::{Join, NewBody};
    answers.stem.as_ref()?;
    let pick = if let Some(selection) = &answers.selection {
        selection
    } else {
        let ([p], _) = annie_live::last_report(world, receipt)? else {
            return None;
        };
        p
    };
    let pin = super::super::passage::Shoulder::read(
        native_viewport::interface_geometry(world).scene,
        pick,
    )?;
    let join = *links.last_active_writer.get(&pick.body_id)?;
    let travel = |id, op| {
        let setting = *links.settings.get(&id)?;
        let HistorySetting::Extrude { operation, .. } = setting else {
            return None;
        };
        let f = tree.features.iter().find(|f| f.id == id)?;
        (operation == op && !f.suppressed && f.status == FeatureStatus::Ok)
            .then(|| setting.origin_travel().map(DVec3::from_array))?
    };
    let stem_move = travel(join, Join)?;
    let mut sources = links
        .inputs
        .get(&join)?
        .iter()
        .filter_map(|&id| travel(id, NewBody).map(|v| (id, v)));
    let (first, head_move) = sources.next()?;
    if sources.next().is_some() {
        return None;
    }
    let [[seat, tip], _, [back, _]] = pin.spans();
    let axis = (tip - seat).try_normalize()?;
    let end = axis * tip.dot(axis);
    let shoulder = axis * seat.dot(axis);
    let base = axis * back.dot(axis);
    let same = |a: DVec3, b: DVec3| a.distance(b) <= 1e-6;
    if !same(stem_move, end) {
        return None;
    }
    let key = if same(base, DVec3::ZERO) && same(head_move, shoulder) {
        "head_together"
    } else if same(shoulder, DVec3::ZERO) && same(head_move, base) {
        "head_apart"
    } else {
        return None;
    };
    let step = tree.features.iter().position(|f| f.id == first)? + 1;
    let vars = [
        ("{step}", step.to_string()),
        ("{head}", mm(pin.head)),
        ("{stem}", mm(pin.stem)),
        ("{overall}", mm(pin.head + pin.stem)),
    ];
    Some((first.0, card(key, answers.pick.text.body_id, &vars)))
}

// Ask here uses only the engine's direct order links. A feature can depend
// on a body and still leave a particular dimension of that body unchanged.
fn trace_history(
    world: &World,
    engine: &AppState,
    bridge: &SessionBridgeState,
    receipt: &DocumentReceipt,
    answers: &mut Answers,
) -> Result<(), String> {
    let Some((tree, selected)) = history::for_annie(world, receipt) else {
        return Ok(());
    };
    let links = bridge.with_native_document_receipt(engine, &receipt.owner, |revision| {
        if revision != receipt.revision {
            return Err("Choose Ask here again on the updated model".into());
        }
        Ok(engine.history_links())
    })?;
    let writer = answers
        .selection
        .as_ref()
        .and_then(|s| links.last_active_writer.get(&s.body_id))
        .copied();
    // Compare two independent facts about the same body. Matching the
    // diameter never proves which operation authored the selected edge.
    if let (Some(id), Some(circle)) = (writer, answers.circle) {
        if let Some(limo_cad_sketch::HistorySetting::Hole {
            diameter,
            extent,
            saved_start,
            explicit_center,
            ..
        }) = links.settings.get(&id)
        {
            if let Some(path) = circle
                .channel
                .filter(|_| (*diameter - circle.radius * 2.).abs() <= 1e-6)
            {
                use limo_cad_solid::HoleExtent;
                let (key, distance) = match (extent, path) {
                    (HoleExtent::ThroughAll, Channel::Floor(d)) => ("through_floor", d),
                    (HoleExtent::ThroughAll, Channel::Exit(d)) => ("through_exit", d),
                    (HoleExtent::Distance { .. }, Channel::Floor(d)) => ("depth_floor", d),
                    (HoleExtent::Distance { .. }, Channel::Exit(d)) => ("depth_exit", d),
                };
                let travel = if distance >= 0.001 {
                    (distance * 1000.).round() / 1000.
                } else {
                    distance
                };
                let mut vars = vec![("{travel}", mm(travel))];
                let mut key = key;
                let aligned = saved_start
                    .zip(*explicit_center)
                    .filter(|((_, direction), center)| circle.on_axis(*center, *direction));
                if let Some(((origin, direction), _)) = aligned {
                    if let (HoleExtent::ThroughAll, Some(start)) = (
                        extent,
                        crate::native_forms::SolidForm::hole_start_text(origin, direction),
                    ) {
                        key = match path {
                            Channel::Floor(_) => "floor_start",
                            Channel::Exit(_) => "exit_start",
                        };
                        vars.push(("{start}", start));
                    }
                } else {
                    key = match path {
                        Channel::Floor(_) => "unlinked_floor",
                        Channel::Exit(_) => "unlinked_exit",
                    };
                }
                if let HoleExtent::Distance { depth } = extent {
                    vars.push(("{request}", mm(*depth)));
                }
                answers.cut_end = Some((id.0, card(key, answers.pick.text.body_id, &vars)));
            }
        }
    }
    let active = || {
        tree.features
            .iter()
            .take(tree.rollback_index)
            .filter(|f| !f.suppressed)
    };
    let failed = active().find(|f| matches!(f.status, FeatureStatus::Error { .. }));
    let chosen = selected.and_then(|id| tree.features.iter().find(|f| f.id.0 == id));
    let stopped = tree.features.get(tree.rollback_index);
    if failed.is_none() && stopped.is_none() {
        answers.rounds = rounds::read(world, receipt, tree, &links, answers.selection.as_ref());
        if let Some(rounds) = &answers.rounds {
            if answers.selection.is_none() {
                answers.pick = rounds.question.clone();
            }
        }
        // Preserve an explicit history choice or a different pick. Otherwise
        // compare both measured levels, not just the last change to the body.
        if chosen.is_none() && answers.selection.is_none() {
            if let Some((ids, levels)) = answers.planes.and_then(|pair| {
                let (picks, _) = annie_live::last_report(world, receipt)?;
                let body = picks.first()?.body_id;
                let ids = history::level_pulls(tree, &links, body, pair)?;
                Some((ids, pair.levels?.1))
            }) {
                let [first, second] = ids.map(|id| {
                    tree.features
                        .iter()
                        .position(|f| f.id == id)
                        .map(|i| (i + 1).to_string())
                });
                if let (Some(a), Some(b)) = (first, second) {
                    answers.history = card(
                        "compare_pulls",
                        None,
                        &[
                            ("{one}", a),
                            ("{two}", b),
                            ("{a}", mm(levels[0])),
                            ("{b}", mm(levels[1])),
                        ],
                    );
                    return Ok(());
                }
            }
        }
        answers.head_change = thicker_head(world, receipt, tree, &links, answers);
        answers.rim_step = rim_in_history(world, receipt, tree, &links, answers);
        if let Some((id, answer)) = answers.rim_step.as_ref().filter(|_| chosen.is_none()) {
            answers.trace = Some(*id);
            answers.history = card(
                "rim_marker",
                None,
                &[
                    ("{at}", tree.rollback_index.to_string()),
                    ("{total}", tree.features.len().to_string()),
                    ("{reading}", answer.text.observation.clone()),
                ],
            );
            return Ok(());
        }
    }
    let Some(step) = failed
        .or(chosen)
        .or(stopped)
        .or_else(|| tree.features.iter().find(|f| Some(f.id) == writer))
        .or_else(|| active().next_back())
    else {
        return Ok(());
    };
    answers.trace = Some(step.id.0);
    let inputs = links.inputs.get(&step.id);
    let describe = |i: usize| format!("{:?} at step {}", tree.features[i].kind, i + 1);
    let first_input = tree
        .features
        .iter()
        .position(|f| inputs.is_some_and(|set| set.contains(&f.id)));
    let first_user = tree.features.iter().position(|f| {
        links
            .inputs
            .get(&f.id)
            .is_some_and(|set| set.contains(&step.id))
    });
    let mut vars = Vec::new();
    let key = match (first_input, first_user) {
        (Some(before), Some(after)) => {
            vars.push(("{before}", describe(before)));
            vars.push(("{after}", describe(after)));
            "links_both"
        }
        (Some(before), None) => {
            vars.push(("{before}", describe(before)));
            "links_before"
        }
        (None, Some(after)) => {
            vars.push(("{after}", describe(after)));
            "links_after"
        }
        (None, None) => "links_none",
    };
    let details = card(key, None, &vars);
    let i = tree.features.iter().position(|f| f.id == step.id).unwrap();
    if chosen.is_none() && failed.is_none() && stopped.is_none() && writer == Some(step.id) {
        answers.history = card(
            "links_body",
            None,
            &[
                ("{step}", describe(i)),
                ("{at}", tree.rollback_index.to_string()),
                ("{total}", tree.features.len().to_string()),
            ],
        );
    }
    answers.history.text.observation.push(' ');
    answers
        .history
        .text
        .observation
        .push_str(&details.text.observation);
    if i < tree.rollback_index && !step.suppressed && failed.is_none() {
        answers.history.text.action = details.text.action;
    }
    Ok(())
}

fn history_answer(tree: &FeatureTree, selected: Option<u64>) -> Response {
    let at = tree.rollback_index;
    let total = tree.features.len();
    if at > total || total == 0 {
        return simple("no_history");
    }
    let mut active = tree
        .features
        .iter()
        .take(at)
        .enumerate()
        .filter(|(_, f)| !f.suppressed);
    let failed = active
        .clone()
        .find(|(_, f)| matches!(f.status, FeatureStatus::Error { .. }));
    let mut vars = vec![("{at}", at.to_string()), ("{total}", total.to_string())];
    let (key, (i, f)) = if let Some(f) = failed {
        let key = match history::missing_input(f.1) {
            Some(history::MissingInput::Projection) => "lost_projection",
            Some(history::MissingInput::Region) => "lost_region",
            None => "error",
        };
        (key, f)
    } else if let Some((i, f)) = tree
        .features
        .iter()
        .enumerate()
        .find(|(_, f)| Some(f.id.0) == selected)
    {
        (
            if f.suppressed {
                "suppressed"
            } else if i >= at {
                "rollback"
            } else {
                "selected"
            },
            (i, f),
        )
    } else if let Some(f) = tree.features.get(at) {
        ("rollback", (at, f))
    } else if let Some(f) = active.next_back() {
        ("history", f)
    } else {
        return card("buried", None, &vars);
    };
    vars.extend([
        ("{index}", (i + 1).to_string()),
        ("{kind}", format!("{:?}", f.kind)),
    ]);
    card(key, None, &vars)
}

fn stem_answer(world: &World, pick: &MeasurementSelection, current: bool) -> Option<Response> {
    let step = super::super::passage::Shoulder::read(
        native_viewport::interface_geometry(world).scene,
        pick,
    )?;
    let mut vars = vec![
        ("{head}", mm(step.head)),
        ("{stem}", mm(step.stem)),
        ("{overall}", mm(step.stem + step.head)),
    ];
    let key = if let MeasurementTarget::Edge { edge_id } = pick.target {
        let body = native_viewport::interface_geometry(world)
            .scene
            .bodies
            .iter()
            .find(|b| b.id == pick.body_id)?;
        let circle = body.edges.iter().find(|e| e.id == edge_id)?.circle?;
        vars.push(("{diameter}", mm(2. * circle.radius)));
        "post_circle"
    } else {
        "stem"
    };
    Some(card(key, current.then_some(pick.body_id.0), &vars))
}

impl measure::PlanePair {
    fn offers_cover(self) -> bool {
        self.same_facing && self.diagonal() && self.spacing > 1e-6
    }

    // Only compare first contact on the two chosen planes. The proposed
    // rigid cover moves along their common normal with its lip over the
    // lower pad. Neither pick order nor the current camera defines "up".
    fn cover(self, step: Option<f64>) -> Response {
        let mut vars = vec![("{rise}", mm(self.spacing)), ("{min}", mm(self.minimum))];
        let key = if !self.same_facing {
            "opposite_pads"
        } else if self.spacing <= 1e-6 {
            if let Some(n) = step {
                vars.push(("{step}", mm(n)));
                "step_equal_level"
            } else {
                "same_pads"
            }
        } else if !self.diagonal() {
            "step_straight"
        } else if let Some(n) = step {
            let difference = n - self.spacing;
            vars.extend([("{step}", mm(n)), ("{gap}", mm(difference.abs()))]);
            if difference.abs() <= 1e-6 {
                "step_both"
            } else if difference > 0. {
                "step_deep"
            } else {
                "step_shallow"
            }
        } else {
            "step_use"
        };
        card(key, None, &vars)
    }

    fn cover_page(self, page: Local) -> Response {
        match page {
            Local::UseMinimum => self.cover(Some(self.minimum)),
            Local::UseSpacing => self.cover(Some(self.spacing)),
            _ => card(
                "step_ask",
                None,
                &[("{rise}", mm(self.spacing)), ("{min}", mm(self.minimum))],
            ),
        }
    }
}

fn measured(
    world: &World,
    planes: Option<measure::PlanePair>,
    targets: &[MeasurementSelection],
    report: &MeasurementReport,
    revisit: Option<measure::Revisit>,
) -> Response {
    if targets.len() == 2 && report.selections.len() == 2 {
        if let Some(d) = report.distance.filter(|d| d.is_finite()) {
            let scene = native_viewport::interface_geometry(world).scene;
            if let Some((plan, rise)) = measure::link_spans(targets, report) {
                let key = if rise == 0. {
                    "link_level"
                } else if mm(plan) == mm(d) {
                    "link_close"
                } else if plan == 0. {
                    "link_vertical"
                } else {
                    "link_slope"
                };
                return card(
                    key,
                    None,
                    &[
                        ("{plan}", mm(plan)),
                        ("{rise}", mm(rise)),
                        ("{direct}", mm(d)),
                    ],
                );
            }
            if let Some((slot, radius)) = super::super::passage::strip(scene, targets) {
                let which = match targets[slot].target {
                    MeasurementTarget::Vertex { .. } => Some(("strip_point", None)),
                    MeasurementTarget::Center { .. } if d >= radius => {
                        Some(("strip_center", Some(d - radius)))
                    }
                    MeasurementTarget::Edge { .. } => Some(("strip_rim", Some(d + radius))),
                    _ => None,
                };
                if let Some((key, prediction)) = which {
                    let mut vars = vec![("{distance}", mm(d)), ("{radius}", mm(radius))];
                    if let Some(value) = prediction {
                        vars.push(("{other}", mm(value)));
                    }
                    return card(key, None, &vars);
                }
            }
            if let Some(pair) = planes {
                let mut vars = vec![("{distance}", mm(d)), ("{spacing}", mm(pair.spacing))];
                let key = if pair.diagonal() && pair.spacing < 1e-7 {
                    "planes_level"
                } else if pair.diagonal() {
                    "planes_diagonal"
                } else if let Some((axis, [first, second])) = pair.levels {
                    vars.extend([
                        ("{axis}", axis.to_string()),
                        ("{first}", mm(first)),
                        ("{second}", mm(second)),
                    ]);
                    "planes_levels"
                } else {
                    "planes_parallel"
                };
                return card(key, None, &vars);
            }
            return card("report_pair", None, &[("{distance}", mm(d))]);
        }
    }
    let ([target], [v]) = (targets, report.selections.as_slice()) else {
        return simple("other_report");
    };
    let id = target.body_id.0;
    let mut vars = vec![("{body}", id.to_string())];
    let key = match (&target.target, v.size, v.area, v.length) {
        (MeasurementTarget::Vertex { .. } | MeasurementTarget::Center { .. }, ..) => {
            let full_circle =
                measure::circle_snap(native_viewport::interface_geometry(world).scene, target)
                    .is_some();
            match (&target.target, full_circle) {
                (MeasurementTarget::Vertex { .. }, true) => "report_seam",
                (MeasurementTarget::Vertex { .. }, false) => "report_vertex",
                (_, true) => "report_center",
                _ => "report_arc_center",
            }
        }
        (MeasurementTarget::Body, Some([x, y, z]), _, _) => {
            vars.extend([("{x}", mm(x)), ("{y}", mm(y)), ("{z}", mm(z))]);
            "report_body"
        }
        (MeasurementTarget::Face { .. }, _, Some(area), _) => {
            vars.push(("{area}", mm(area)));
            if revisit == Some(measure::Revisit::Plane) {
                if let Some(border) = v
                    .loop_length
                    .and_then(|n| measure::face_border(world, target, n))
                {
                    let near = |v: f64| {
                        mm(if v < 0.001 {
                            v
                        } else {
                            (v * 1000.).round() / 1000.
                        })
                    };
                    vars.extend([
                        ("{outer}", near(border.outside)),
                        ("{inner}", near(border.inside)),
                    ]);
                    "report_border"
                } else {
                    "report_flat"
                }
            } else {
                "report_face"
            }
        }
        (MeasurementTarget::Edge { .. }, _, _, Some(length)) => {
            if let Some(r) = v.radius {
                vars.push(("{length}", format!("{length:.3}")));
                vars.extend([("{radius}", mm(r)), ("{diameter}", mm(2. * r))]);
                if revisit == Some(measure::Revisit::Rim) {
                    "report_full"
                } else {
                    "report_circle"
                }
            } else {
                vars.push(("{length}", mm(length)));
                "report_edge"
            }
        }
        _ => return simple("other_report"),
    };
    // Do not pull the gaze away from a new pick to a previous one.
    card(key, None, &vars)
}

fn describe(world: &World, selection: &MeasurementSelection) -> Option<(Response, Option<Circle>)> {
    let id = selection.body_id.0;
    let scene = native_viewport::interface_geometry(world).scene;
    let b = scene.bodies.iter().find(|b| b.id.0 == id)?;
    let mut vars = vec![("{body}", id.to_string())];
    let key = match selection.target {
        MeasurementTarget::Body => {
            vars.extend([
                ("{faces}", b.faces.len().to_string()),
                ("{edges}", b.edges.len().to_string()),
            ]);
            "body"
        }
        MeasurementTarget::Face { face_id } => {
            let face = b.faces.iter().find(|f| f.id == face_id)?;
            if let Some(c) = &face.cylinder {
                vars.push(("{radius}", mm(c.radius)));
                "cylinder"
            } else if face.plane.is_some() {
                "plane"
            } else {
                "surface"
            }
        }
        MeasurementTarget::Edge { edge_id } => {
            let edge = b.edges.iter().find(|e| e.id == edge_id)?;
            if let Some(c) = edge
                .circle
                .as_ref()
                .filter(|c| c.radius > 0. && c.radius.is_finite())
            {
                if c.closed {
                    let circle = Circle {
                        radius: c.radius,
                        center: [c.center.x, c.center.y, c.center.z],
                        normal: [c.normal.x, c.normal.y, c.normal.z],
                        channel: if scene.errors.is_empty() {
                            channel(b, edge)
                        } else {
                            None
                        },
                    };
                    return Some((circle.answer(id, Query::default()), Some(circle)));
                }
                vars.push(("{radius}", mm(c.radius)));
                "arc"
            } else {
                "edge"
            }
        }
        _ => return None,
    };
    Some((card(key, Some(id), &vars), None))
}
// Compare a sampled material gap with an independently measured circular edge.
// Position and direction come from source topology. Only the scalar radius
// crosses from Measure, so a placed occurrence cannot rotate the section axes.
fn compare_rim(
    world: &World,
    receipt: &DocumentReceipt,
    trial: &mut Option<section_review::Trial>,
) -> Response {
    use limo_cad_occt::section_review::SectionPlane;
    use section_review::Trial;
    const EPS: f64 = 1e-6;
    let Some(cut) = section_review::last_cut(world, receipt) else {
        return simple("try_section");
    };
    let Some((request, spans)) = cut.single_probe() else {
        *trial = Some(Trial::Compare);
        return simple("gap_several");
    };
    let Some(([target], report)) = annie_live::last_report(world, receipt) else {
        return simple("gap_pick");
    };
    if target.body_id != request.body_id {
        return simple("gap_other");
    }
    let (MeasurementTarget::Edge { edge_id }, [properties]) =
        (&target.target, report.selections.as_slice())
    else {
        return simple("gap_pick");
    };
    let scene = native_viewport::interface_geometry(world).scene;
    if !scene.errors.is_empty()
        || history::annie_has_failure(world, &receipt.owner, receipt.revision)
    {
        return simple("failed");
    }
    let Some(body) = scene.bodies.iter().find(|b| b.id == target.body_id) else {
        return simple("gap_other");
    };
    let Some(edge) = body.edges.iter().find(|e| e.id == *edge_id) else {
        return simple("gap_pick");
    };
    let (Some(rim), Some(radius)) = (&edge.circle, properties.radius) else {
        return simple("gap_pick");
    };
    let Some(depth) = channel(body, edge) else {
        return simple("gap_unknown");
    };
    if !radius.is_finite() || radius <= EPS || (radius - rim.radius).abs() > EPS {
        return simple("gap_unknown");
    }

    let (u, v, n) = match request.plane {
        SectionPlane::Xy => (0, 1, 2),
        SectionPlane::Xz => (0, 2, 1),
        SectionPlane::Yz => (1, 2, 0),
    };
    let direction = [rim.normal.x, rim.normal.y, rim.normal.z];
    if direction[u].hypot(direction[v]) > EPS {
        return simple("gap_tilt");
    }
    let Some(plane) = body
        .faces
        .iter()
        .find(|face| {
            face.outer_shell == Some(true) && face.planar_inner_ring_edge_keys.contains(&edge.key)
        })
        .and_then(|face| face.plane)
    else {
        return simple("gap_unknown");
    };
    let center = [rim.center.x, rim.center.y, rim.center.z];
    let travel = (center[n] - request.offset_mm) * plane.normal[n].signum();
    let (depth, end) = match depth {
        Channel::Floor(d) => (d, "floor"),
        Channel::Exit(d) => (d, "exit"),
    };
    let [_, vertical, normal] = request.plane.labels();
    let shift = (request.probe_mm.unwrap() - center[v]).abs();
    let middle = center[n] - plane.normal[n].signum() * depth * 0.5;
    let mut vars = vec![
        ("{diameter}", mm(2. * radius)),
        ("{radius}", mm(radius)),
        ("{axis}", vertical.to_string()),
        ("{center}", mm(center[v])),
        ("{normal}", normal.to_string()),
        ("{middle}", mm(middle)),
        ("{shift}", mm(shift)),
        ("{end}", end.into()),
    ];
    if travel <= EPS || travel >= depth - EPS {
        *trial = Some(Trial::Depth(middle));
        return card("gap_depth", None, &vars);
    }
    *trial = Some(if shift <= EPS {
        Trial::OffCenter(center[v] + radius * 0.5)
    } else {
        Trial::Center(center[v])
    });
    if (shift - radius).abs() <= EPS {
        return card("gap_touch", None, &vars);
    }
    if shift > radius {
        return card("gap_miss", None, &vars);
    }
    let half = ((radius - shift) * (radius + shift)).sqrt();
    vars.push(("{chord}", format!("{:.3}", 2. * half)));
    // A multi-hole plate can have many gaps. Never attribute a different
    // gap elsewhere along the same probe to this particular rim.
    let Some(pair) = spans
        .windows(2)
        .find(|p| p[0].end_mm < center[u] && center[u] < p[1].start_mm)
    else {
        return card("gap_unresolved", None, &vars);
    };
    let sample = pair[1].start_mm - pair[0].end_mm;
    vars.push(("{sample}", format!("{sample:.3}")));
    let key = if shift <= EPS {
        "gap_center"
    } else if radius - shift < request.deflection_mm
        || (shift > 0.9 * radius && (sample - 2. * half).abs() > 2. * request.deflection_mm)
    {
        "gap_near"
    } else {
        "gap_chord"
    };
    card(key, None, &vars)
}

fn explain_display(reading: &measure::Reading) -> Response {
    let key = if reading.below_display {
        "below_display"
    } else if reading.finer.is_some() {
        "rounded_zero"
    } else if reading.secondary_finer.is_some() {
        "rounded_secondary"
    } else if reading.rounded {
        "rounded"
    } else {
        "display"
    };
    card(
        key,
        None,
        &[
            ("{label}", reading.label.into()),
            ("{shown}", reading.shown.clone()),
            (
                "{finer}",
                reading
                    .finer
                    .as_ref()
                    .or(reading.secondary_finer.as_ref())
                    .cloned()
                    .unwrap_or_default(),
            ),
            ("{metric}", reading.metric.clone()),
        ],
    )
}

#[derive(Clone)]
pub(super) struct FitAdvice {
    pub(super) labels: [&'static str; 3],
    cards: [Response; 3],
}

fn band_advice(reading: print_intent::Band) -> FitAdvice {
    use print_intent::Band;
    let n = measure::gate_number;
    let (here, check) = match reading {
        Band::Check(reason) => (
            card("band_fix", None, &[("{reason}", reason)]),
            simple("band_retry"),
        ),
        Band::Off => (simple("band_off"), simple("band_retry")),
        Band::Range {
            start,
            end,
            plate,
            top,
            walls,
            proposed,
        } => {
            let key = match top {
                _ if proposed => "band_proposal",
                None => "band_shared",
                Some(z) if (z - end).abs() < 1e-7 => "band_top",
                Some(_) => "band_inside",
            };
            let mut vars = vec![
                ("{start}", n(start)),
                ("{end}", n(end)),
                ("{depth}", n(end - start)),
                (
                    "{origin}",
                    if plate { "plate" } else { "group bottom" }.to_owned(),
                ),
                ("{mid}", n((start + end) * 0.5)),
            ];
            if let Some(z) = top {
                vars.push(("{gap}", n(z - end)));
            }
            let slice = if let Some(count) = walls {
                vars.push(("{count}", count.to_string()));
                "band_walls"
            } else {
                "band_paths"
            };
            (card(key, None, &vars), card(slice, None, &vars))
        }
    };
    FitAdvice {
        labels: ["This band", "Which way?", "Check slice"],
        cards: [here, simple("band_turn"), check],
    }
}

fn zone_advice(world: &World, reading: print_intent::Reading) -> FitAdvice {
    use print_intent::Reading;
    let (key, value, next) = match reading {
        Reading::Air(v) => ("zone_air", v, "zone_shift"),
        Reading::Cross(v) => ("zone_patch", v, "zone_ring_try"),
        Reading::Ring(v) => ("zone_ring", v, "zone_ring_try"),
        Reading::Touch => ("zone_touch", 0., "zone_shift"),
        Reading::Off => ("zone_off", 0., "zone_copies"),
        Reading::Unknown => ("zone_unknown", 0., "zone_copies"),
    };
    let vars = [("{distance}", measure::gate_number(value))];
    let slice = match (reading, print_intent::walls(world)) {
        (Reading::Off, _) => simple("zone_disabled"),
        (Reading::Air(_) | Reading::Touch, _) => simple("zone_misses"),
        (_, Some((walls, base))) => {
            let id = match base {
                Some(b) if b == u64::from(walls) => "zone_same",
                Some(b) if b > u64::from(walls) => "zone_less",
                Some(_) => "zone_more",
                None => "zone_base",
            };
            card(
                id,
                None,
                &[
                    ("{walls}", walls.to_string()),
                    ("{base}", base.unwrap_or_default().to_string()),
                ],
            )
        }
        _ => simple("zone_slice"),
    };
    FitAdvice {
        labels: ["This zone", "What if?", "Check slice"],
        cards: [card(key, None, &vars), card(next, None, &vars), slice],
    }
}

fn fit_advice(question: measure::FitQuestion) -> FitAdvice {
    match question {
        measure::FitQuestion::Guided(width, wall) => guided_wall(width, wall),
        measure::FitQuestion::Range(r) => {
            let n = measure::gate_number;
            let [small, big_pin, tight] = r.tight;
            let [big, small_pin, loose] = r.loose;
            let mut vars = vec![
                ("{small}", n(small)),
                ("{big_pin}", n(big_pin)),
                ("{tight}", n(tight)),
                ("{big}", n(big)),
                ("{small_pin}", n(small_pin)),
                ("{loose}", n(loose)),
                ("{span}", n(loose - tight)),
            ];
            let ask = if let Some([low, high]) = r.limits {
                vars.extend([
                    ("{least}", n(low)),
                    ("{most}", n(high)),
                    ("{allowed}", n(high - low)),
                ]);
                match r.misses {
                    _ if r.too_wide => "fit_spread",
                    (true, _) => "fit_tight",
                    (_, true) => "fit_loose",
                    _ if tight <= 0. => "fit_contact",
                    _ => "fit_inside",
                }
            } else if tight < 0. {
                "fit_overlap"
            } else if tight == 0. {
                "fit_contact"
            } else {
                "fit_need_rule"
            };
            let next = if r.hole_trial {
                "fit_hole"
            } else if r.limits.is_some() {
                "fit_hold"
            } else {
                "fit_test"
            };
            FitAdvice {
                labels: ["Which pair?", "What fails?", "Try next"],
                cards: ["fit_pairs", ask, next].map(|k| card(k, None, &vars)),
            }
        }
        measure::FitQuestion::Pin(p) => {
            let n = measure::gate_number;
            let vars = [
                ("{pin}", n(p.pin)),
                ("{gap}", n(p.gap)),
                ("{half}", n(p.gap / 2.)),
            ];
            let here = if p.at_wall { "pin_touch" } else { "pin_center" };
            let test = if p.blind { "pin_stop" } else { "pin_change" };
            FitAdvice {
                labels: [
                    "This gap",
                    "Why half?",
                    if p.blind { "How deep?" } else { "What if?" },
                ],
                cards: [here, "pin_split", test].map(|k| card(k, None, &vars)),
            }
        }
        measure::FitQuestion::Post(m) => {
            let n = measure::gate_number;
            let vars = [
                ("{shift}", n(m.offset)),
                ("{half}", n(m.centered.abs())),
                ("{near}", n(m.near.abs())),
                ("{tight}", n(m.tight)),
                ("{loose}", n(m.loose)),
            ];
            let outcome = if m.near < 0. {
                "post_short"
            } else if m.near > 0. {
                "post_room"
            } else {
                "post_touch"
            };
            let why = if m.centered < 0. {
                "post_wide"
            } else {
                "post_halve"
            };
            let range = if m.tight == m.loose {
                "post_fixed"
            } else {
                "post_range"
            };
            FitAdvice {
                labels: ["Will it line up?", "Why half?", "Try a change"],
                cards: [outcome, why, range].map(|k| card(k, None, &vars)),
            }
        }
        measure::FitQuestion::Target(c) => target_advice(c),
        measure::FitQuestion::Turn(t) => FitAdvice {
            labels: ["My turn", "Arc or chord?", "Will it hit anything?"],
            cards: turn_advice(t),
        },
        measure::FitQuestion::Oval(r) => {
            let n = measure::gate_number;
            let [x, y] = r.gaps;
            if let Some(gap) = r.slant {
                let key = if !r.checked {
                    "oval_slant_guess"
                } else if gap < 0. && x > 0. && y > 0. {
                    "oval_slant_hidden"
                } else if gap < 0. {
                    "oval_slant_catch"
                } else if gap == 0. {
                    "oval_slant_touch"
                } else {
                    "oval_slant_pass"
                };
                let vars = &[
                    ("{pair}", r.name.to_string()),
                    ("{gap}", n(gap.abs())),
                    ("{x}", n(x)),
                    ("{y}", n(y)),
                ];
                return FitAdvice {
                    labels: ["This pair", "Why slant?", "Real parts?"],
                    cards: [key, "oval_slant_why", "oval_real"].map(|k| card(k, None, vars)),
                };
            }
            let key = if !r.checked {
                "oval_guess"
            } else if x.min(y) < 0. {
                "oval_catch"
            } else if x.min(y) == 0. {
                "oval_touch"
            } else {
                "oval_pass"
            };
            let vars = &[("{pair}", r.name.to_string()), ("{x}", n(x)), ("{y}", n(y))];
            FitAdvice {
                labels: ["This pair", "Turn it?", "Real parts?"],
                cards: [key, "oval_turn", "oval_real"].map(|k| card(k, None, vars)),
            }
        }
        measure::FitQuestion::Swaps(table) => FitAdvice {
            labels: [
                if table.prediction.is_some() {
                    "My rule"
                } else {
                    "My pairs"
                },
                "Size limits",
                "What can we tell?",
            ],
            cards: swaps(table),
        },
        measure::FitQuestion::Bore([now, trial]) => {
            let n = measure::gate_number;
            let vars = &[
                ("{offset}", n(trial.offset)),
                ("{old}", n(2. * now.offset)),
                ("{rise}", n(2. * trial.offset)),
                ("{wall}", n(trial.wall)),
                ("{flat}", n(trial.margin.abs())),
            ];
            let cards = if trial.wall <= 1e-6 {
                ["bore_break", "bore_room", "bore_recover"]
            } else {
                [trial.result(), "bore_rise", "bore_edit"]
            };
            FitAdvice {
                labels: [
                    "This move",
                    "Wide card",
                    if trial.wall <= 1e-6 {
                        "Fix it?"
                    } else {
                        "Which edit?"
                    },
                ],
                cards: cards.map(|key| card(key, None, vars)),
            }
        }
        measure::FitQuestion::Foot(c) => {
            let gap = measure::gate_number;
            let vars = &[
                ("{angle}", c.angle.to_string()),
                ("{offset}", gap(c.reach)),
                ("{gap}", gap(c.allowance.abs())),
                ("{margin}", gap(c.limit.abs())),
                ("{need}", gap(2. * (c.reach + c.shift.abs()))),
            ];
            let how = if c.shift.abs() > 1e-6 {
                "foot_center"
            } else {
                "foot_compare"
            };
            FitAdvice {
                labels: ["Touch point", "Whole turn?", "What if?"],
                cards: [c.position(), c.full(), how].map(|key| card(key, None, vars)),
            }
        }
        measure::FitQuestion::Inside(turn) if turn.held.is_some() => {
            let gap = turn.room[0].min(turn.room[1]);
            let key = if gap > 1e-6 {
                "tilt_room"
            } else if gap < -1e-6 {
                "tilt_hit"
            } else {
                "tilt_touch"
            };
            let why = if turn.held == Some(true) {
                "tilt_search"
            } else {
                "tilt_sum"
            };
            let vars = &[
                ("{angle}", measure::gate_number(turn.angle.to_degrees())),
                ("{gap}", measure::gate_number(gap.abs())),
                ("{w}", measure::gate_number(turn.span[0])),
                ("{h}", measure::gate_number(turn.span[1])),
            ];
            FitAdvice {
                labels: ["Held still", "Why?", "Turn inside?"],
                cards: [key, why, "tilt_turn"].map(|key| card(key, None, vars)),
            }
        }
        measure::FitQuestion::Inside(turn) => {
            let [w, h] = turn.room;
            let here = w.min(h);
            let vars = &[
                ("{angle}", format!("{:.2}", turn.angle.to_degrees())),
                ("{gap}", measure::gate_number(here.abs())),
                ("{diagonal}", measure::gate_number(turn.diagonal)),
                ("{room}", measure::gate_number(turn.minimum.abs())),
            ];
            let position = if here > 1e-6 {
                "gate_inside_clear"
            } else if here < -1e-6 {
                "gate_inside_hit"
            } else {
                "gate_inside_touch"
            };
            let why = if turn.peak {
                "gate_inside_limit"
            } else {
                "gate_inside_try"
            };
            let all = if !turn.peak {
                "gate_inside_scope"
            } else if turn.minimum > 1e-6 {
                "gate_inside_all"
            } else {
                "gate_inside_stop"
            };
            FitAdvice {
                labels: ["This angle", "Between?", "Whole turn?"],
                cards: [position, why, all].map(|key| card(key, None, vars)),
            }
        }
        measure::FitQuestion::Best(order) => {
            let p = order.pass;
            let n = measure::gate_number;
            let vars = &[
                ("{axis}", p.along.to_string()),
                ("{width}", order.axes[0].to_string()),
                ("{height}", order.axes[1].to_string()),
                ("{gap}", n(p.limit().abs())),
                ("{ties}", order.ties.to_string()),
                (
                    "{span}",
                    n(if p.spare()[0] <= p.spare()[1] {
                        p.body[0]
                    } else {
                        p.body[1]
                    }),
                ),
                (
                    "{limit}",
                    n(if p.spare()[0] <= p.spare()[1] {
                        p.opening[0]
                    } else {
                        p.opening[1]
                    }),
                ),
                ("{w}", n(p.body[0])),
                ("{h}", n(p.body[1])),
            ];
            let best = if p.clears() {
                "routes_clear"
            } else if p.blocked() {
                "routes_miss"
            } else {
                "routes_touch"
            };
            let why = if order.ties > 1 && p.blocked() {
                "routes_tie_miss"
            } else if order.ties > 1 {
                "routes_tie"
            } else {
                "routes_one"
            };
            FitAdvice {
                labels: ["Which way?", "Why?", "What else?"],
                cards: [best, why, "routes_next"].map(|key| card(key, None, vars)),
            }
        }
        measure::FitQuestion::Gate(pass) => FitAdvice {
            labels: ["This pass", "Roll first?", "What else?"],
            cards: gate_advice(pass),
        },
        measure::FitQuestion::Depth(d) => FitAdvice {
            labels: ["The tip", "Across", "What should I try?"],
            cards: insertion(d),
        },
    }
}

fn target_advice(c: measure::TravelCheck) -> FitAdvice {
    if let Some(p) = c.partner {
        let other_inside = p.outcome == std::cmp::Ordering::Equal;
        let vars = [
            ("{fine}", p.finer.clone().unwrap_or_default()),
            ("{mark}", c.mark.to_string()),
            ("{arc}", c.arc),
            ("{other}", p.mark.to_string()),
            ("{arc2}", p.arc),
            ("{angle}", c.degrees.to_string()),
            ("{stop}", c.stop.map(|v| v.to_string()).unwrap_or_default()),
        ];
        let inside = c.outcome == std::cmp::Ordering::Equal;
        let now = match (inside, other_inside) {
            (true, true) => "jobs_both",
            (true, false) => "jobs_one",
            (false, true) => "jobs_other",
            (false, false) => "jobs_neither",
        };
        let next = if inside && other_inside {
            "jobs_margin"
        } else if c.stop.is_some() {
            "jobs_stop"
        } else if p.finer.is_some() {
            "jobs_fine"
        } else if p.common {
            "jobs_fraction"
        } else {
            "jobs_none"
        };
        return FitAdvice {
            labels: ["Both trips", "One turn?", "Why?"],
            cards: [now, next, "jobs_reason"].map(|key| card(key, None, &vars)),
        };
    }
    if let Some((near, gap)) = c.trial {
        let vars = [
            ("{mark}", c.mark.to_string()),
            ("{arm}", c.radius),
            ("{arc}", c.arc),
            ("{near}", near.to_string()),
            ("{gap}", mm(gap.abs())),
            ("{margin}", c.margin),
        ];
        let trip = match c.outcome {
            std::cmp::Ordering::Less => "radius_short",
            std::cmp::Ordering::Greater => "radius_long",
            std::cmp::Ordering::Equal => "radius_inside",
        };
        let room = if gap < -1e-9 {
            "radius_overlap"
        } else if gap <= 1e-9 {
            "radius_touch"
        } else {
            "radius_gap"
        };
        return FitAdvice {
            labels: ["Trial trip", "Room?", "What next?"],
            cards: [trip, room, "radius_next"].map(|key| card(key, None, &vars)),
        };
    }
    let vars = [
        ("{pivot}", c.pivot.to_string()),
        ("{mark}", c.mark.to_string()),
        ("{angle}", c.degrees.to_string()),
        ("{arc}", c.arc),
        ("{arm}", c.radius),
        ("{mid}", c.midpoint_radius),
        ("{stop}", c.stop.map(|n| n.to_string()).unwrap_or_default()),
        (
            "{prior}",
            c.prior_stop.map(|n| n.to_string()).unwrap_or_default(),
        ),
        ("{margin}", c.margin),
    ];
    let outcome = match c.outcome {
        std::cmp::Ordering::Less => "target_short",
        std::cmp::Ordering::Equal => "target_inside",
        std::cmp::Ordering::Greater => "target_over",
    };
    let (radius, angle) = if c.outcome == std::cmp::Ordering::Equal {
        ("target_keep", "target_angle")
    } else if c.prior_stop.is_some() {
        ("target_move", "target_restore")
    } else if c.stop.is_some() {
        ("target_move", "target_stop")
    } else {
        ("target_move", "target_no_stop")
    };
    FitAdvice {
        labels: ["In range?", "Hole position", "Keep the hole?"],
        cards: [outcome, radius, angle].map(|k| card(k, None, &vars)),
    }
}

fn turn_advice(t: measure::Travel) -> [Response; 3] {
    let mut vars = vec![
        ("{pivot}", t.pivot.to_string()),
        ("{mark}", t.moving.to_string()),
        ("{angle}", t.degrees.to_string()),
        ("{arm}", t.length(t.radius)),
        ("{arc}", t.length(t.arc)),
        ("{chord}", t.length(t.chord)),
    ];
    let first = if let Some((other, radius, arc)) = t.second {
        vars.extend([
            ("{other}", other.to_string()),
            ("{arm2}", t.length(radius)),
            ("{arc2}", t.length(arc)),
        ]);
        if t.degrees == 0 {
            "pivot_guess"
        } else if (radius - t.radius).abs() <= 1e-7 {
            "pivot_equal"
        } else {
            "pivot_compare"
        }
    } else if t.degrees == 0 {
        "pivot_pair"
    } else {
        "pivot_one"
    };
    let path = match t.degrees {
        0 => "pivot_start",
        360 => "pivot_return",
        _ => "pivot_chord",
    };
    [first, path, "pivot_scope"].map(|k| card(k, None, &vars))
}

fn gate_advice(pass: measure::Pass) -> [Response; 3] {
    let other = pass.rolled();
    let first = if pass.blocked() {
        "gate_miss"
    } else if pass.clears() {
        "gate_free"
    } else {
        "gate_touch"
    };
    let roll = if other.blocked() {
        "gate_roll_miss"
    } else if other.clears() {
        "gate_roll"
    } else {
        "gate_roll_touch"
    };
    let span =
        |[a, b]: [f64; 2]| format!("{} × {}", measure::gate_number(a), measure::gate_number(b));
    let side = |p: measure::Pass| {
        let [w, h] = p.spare();
        if w < h {
            "width".to_owned()
        } else {
            "height".to_owned()
        }
    };
    let vars = &[
        ("{path}", pass.along.to_owned()),
        ("{part}", span(pass.body)),
        ("{gate}", span(pass.opening)),
        ("{gap}", measure::gate_number(pass.limit().abs())),
        ("{side}", side(pass)),
        ("{swap}", span(other.body)),
        ("{short}", measure::gate_number(other.limit().abs())),
        ("{other}", side(other)),
    ];
    [first, roll, "gate_scope"].map(|key| card(key, None, vars))
}

fn insertion(d: measure::Insertion) -> [Response; 3] {
    let key = if d.blocked {
        "tip_wide"
    } else if d.delta < 0. {
        if d.floor {
            "tip_before_floor"
        } else {
            "tip_before_exit"
        }
    } else if d.delta == 0. {
        if d.floor {
            "tip_touches"
        } else {
            "tip_flush"
        }
    } else if d.floor {
        "tip_short"
    } else {
        "tip_out"
    };
    let next = if d.blocked {
        "tip_retry"
    } else if d.delta.abs() < 0.001 && d.delta != 0. {
        "tip_digits"
    } else if d.floor {
        "tip_floor_test"
    } else {
        "tip_change"
    };
    let limits = if d.can_bind { "tip_bind" } else { "tip_room" };
    let vars = &[
        ("{end}", d.end),
        ("{reach}", d.wanted),
        ("{distance}", d.distance),
        ("{gap}", d.across),
        ("{low}", d.tight),
    ];
    [key, limits, next].map(|k| card(k, None, vars))
}

fn swaps(table: measure::Comparison) -> [Response; 3] {
    let [gap, tight, loose] = table.gaps;
    let cells = table.outcomes;
    let known = cells.into_iter().flatten().count();
    let caught = cells.into_iter().filter(|v| *v == Some(false)).count();
    let source = if table.practice {
        "Practice"
    } else {
        "Your entries"
    };
    let next = match cells {
        [None, None, None, None] => "Which pair will you try first?",
        [Some(_), None, _, _] => "Keep A. What might guide 2 change?",
        [Some(_), _, None, _] => "Keep guide 1. What might B change?",
        [_, Some(_), _, None] => "Keep guide 2. What do you predict for B?",
        [None, _, Some(_), _] => "Keep guide 1. What do you predict for A?",
        [Some(_), Some(_), Some(_), Some(_)] => {
            "What’s the strongest clue against your first idea?"
        }
        _ => "Try a blank square next to one you know.",
    };
    let limit = if loose < 0. {
        "Even the loosest pair overlaps."
    } else if tight < 0. {
        "A tight pair can overlap."
    } else if tight == 0. {
        "A tight pair has no room."
    } else {
        "A ridge can still catch."
    };
    let vars = &[
        ("{source}", source.into()),
        ("{known}", known.to_string()),
        ("{caught}", caught.to_string()),
        ("{move}", next.into()),
        ("{gap}", mm(gap)),
        ("{tight}", mm(tight)),
        ("{loose}", mm(loose)),
        ("{limit}", limit.into()),
    ];
    let clue = match cells {
        [Some(a), Some(b), Some(c), Some(d)] if a == b && c == d && a != c => card(
            "swaps_pin",
            None,
            &[
                ("{source}", source.into()),
                ("{pin}", if a { "B" } else { "A" }.into()),
            ],
        ),
        [Some(a), Some(b), Some(c), Some(d)] if a == c && b == d && a != b => card(
            "swaps_guide",
            None,
            &[
                ("{source}", source.into()),
                ("{guide}", if a { "2" } else { "1" }.into()),
            ],
        ),
        _ if known < 4 => card("swaps_unknown", None, vars),
        _ => simple(
            [
                "swaps_pass",
                "swaps_one",
                "swaps_cross",
                "swaps_few",
                "swaps_all",
            ][caught],
        ),
    };
    let observation = if let Some(idea) = table.prediction {
        let key = if idea.sizes {
            if known == 4 && !idea.conflict {
                "swaps_size_match"
            } else {
                "swaps_size_check"
            }
        } else if idea.conflict {
            "swaps_rethink"
        } else if known == 4 {
            "swaps_agree"
        } else {
            "swaps_predict"
        };
        card(
            key,
            None,
            &[
                ("{claim}", idea.claim),
                ("{known}", known.to_string()),
                ("{evidence}", idea.evidence),
            ],
        )
    } else {
        card("swaps_observe", None, vars)
    };
    let limits = if table.fixed {
        "swaps_fixed"
    } else {
        "swaps_limits"
    };
    [observation, card(limits, None, vars), clue]
}

fn guided_wall(width: f64, channel: Channel) -> FitAdvice {
    let n = measure::gate_number;
    let mut vars = vec![("{width}", n(width))];
    let (wall, change, what, depth) = match channel {
        Channel::Floor(d) => {
            vars.push(("{wider}", n(width + 1.)));
            ("check_floor", "check_wider", "Wider?", d)
        }
        Channel::Exit(d) => {
            let pin = measure::example_pin(width);
            vars.extend([("{pin}", n(pin)), ("{gap}", n((width - pin) / 2.))]);
            ("check_exit", "check_smaller", "Slim pin?", d)
        }
    };
    vars.push(("{depth}", n(depth)));
    FitAdvice {
        labels: ["Both ends?", what, "My turn"],
        cards: [wall, change, "check_try"].map(|key| card(key, None, &vars)),
    }
}

fn read(world: &World, receipt: &DocumentReceipt) -> Answers {
    let (_, _, view, _) = native_viewport::interface_view(world);
    let scene = native_viewport::interface_geometry(world).scene;
    let last = annie_live::last_report(world, receipt);
    let measured_pair = last.and_then(|(targets, report)| {
        let distance = report.distance.filter(|d| d.is_finite())?;
        let pitch = measure::hole_spacing(world, targets)?;
        Some(card(
            "pin_spacing",
            None,
            &[("{distance}", mm(distance)), ("{pitch}", mm(pitch))],
        ))
    });
    let revisit = last.and_then(|(picks, report)| measure::revisit(world, picks, report));
    let planes = last.and_then(|(picks, report)| measure::PlanePair::read(world, picks, report));
    let last_stem = last.and_then(|(picks, _)| {
        let [pick] = picks else { return None };
        stem_answer(world, pick, false)
    });
    let report = measured_pair
        .clone()
        .or_else(|| last_stem.clone())
        .or_else(|| last.map(|(t, r)| measured(world, planes, t, r, revisit)))
        .unwrap_or_else(|| simple("empty_report"));
    let history = history::for_annie(world, receipt)
        .map(|(t, s)| history_answer(t, s))
        .unwrap_or_else(|| simple("no_history"));
    let mut trial = None;
    let question = measure::fit_question(world, &receipt.owner, receipt.revision);
    let range = match &question {
        Some(measure::FitQuestion::Range(r)) => Some(*r),
        _ => None,
    };
    let travel = match &question {
        Some(measure::FitQuestion::Target(t)) => Some(t.clone()),
        _ => None,
    };
    let mut result = Answers {
        block: None,
        checked_holes: None,
        study: default(),
        slider: None,
        pick: simple("none"),
        history,
        whereabouts: browser::locate(world, true, 0).map(|found| {
            card(
                found.case,
                None,
                &[
                    ("{hidden}", found.hidden.to_string()),
                    ("{at}", found.at.to_string()),
                    ("{total}", found.total.to_string()),
                ],
            )
        }),
        rounds: None,
        trace: None,
        cut_end: None,
        rim_step: None,
        measured_pair,
        planes,
        stem: None,
        head_change: None,
        revisit,
        link: if let Some(t) = &travel {
            annie_creative::links::Plan::for_travel(t)
        } else {
            last.filter(|_| revisit == Some(measure::Revisit::Points))
                .and_then(|(_, report)| annie_creative::links::Plan::new(report.distance?))
        },
        travel,
        report,
        gap: compare_rim(world, receipt, &mut trial),
        trial,
        sweep: assembly::sweep(world, &receipt.owner, receipt.revision).map(slider::sweep),
        order: None,
        paper: workbench::drawing_editor::on_paper(world, &receipt.owner, receipt.revision),
        cam: workbench::cam::cam_question(world, &receipt.owner, receipt.revision),
        mate: workbench::drawing_authoring::mate_question(world, &receipt.owner, receipt.revision),
        ordinate: workbench::drawing_authoring::ordinate_question(
            world,
            &receipt.owner,
            receipt.revision,
        ),
        edit: feature::edit_question(world, &receipt.owner, receipt.revision),
        sketch_size: crate::native_editor::size_question(world, &receipt.owner, receipt.revision),
        projection: crate::native_editor::projection_question(
            world,
            &receipt.owner,
            receipt.revision,
        ),
        joint: assembly::joint::question(world, &receipt.owner, receipt.revision),
        placement: assembly::placement_reading(world),
        returned: body_appearance::received::question(world, &receipt.owner, receipt.revision),
        saved: history::saved::reading(world, &receipt.owner, receipt.revision).cloned(),
        fit: question.map(fit_advice),
        plan: assembly::sweep(world, &receipt.owner, receipt.revision).and_then(|s| {
            if let annie_creative::Brief::Hinge(_) = annie_creative::motion_brief(&s)? {
                let flag = s.report.first_flag?;
                return Some((
                    "Plan layouts",
                    card(
                        "sweep_hinge",
                        None,
                        &[
                            ("{time}", format!("{:.4}", flag.time_seconds)),
                            ("{limit}", mm(s.limit)),
                        ],
                    ),
                ));
            }
            let p = s.report.previous_sample?;
            Some((
                "Plan two drives",
                card(
                    "sweep_plan",
                    None,
                    &[
                        ("{time}", format!("{:.4}", p.time_seconds)),
                        ("{gap}", mm(p.pair.minimum_clearance_mm)),
                        ("{limit}", mm(s.limit)),
                    ],
                ),
            ))
        }),
        cut: section_review::last_cut(world, receipt).map(|cut| Response {
            text: Finding {
                title: cut.title.clone(),
                observation: cut.observation.clone(),
                action: cut.action.clone(),
                body_id: None,
                lesson: None,
            },
            cue: AnnieExpression::Curious,
        }),
        display: annie_live::last_reading(world, receipt).map(explain_display),
        coupon: last.and_then(|(picks, report)| {
            let ([pick], [observed]) = (picks, report.selections.as_slice()) else {
                return None;
            };
            if revisit != Some(measure::Revisit::Rim) {
                return None;
            }
            // Take the diameter from the saved selection, not a rounded display
            // string or the unrelated object that may now be highlighted.
            let circle = describe(world, pick)?.1?;
            if (circle.radius - observed.radius?).abs() > 1e-6 {
                return None;
            }
            let size = 2. * circle.radius;
            if circle.channel.is_some() {
                return Some((card("coupon_opening", None, &[("{pin}", mm(size))]), None));
            }
            if let Some(step) = super::super::passage::Shoulder::read(scene, pick) {
                let stem = step.stem_diameter();
                if size > stem + 1e-6 {
                    return Some((
                        card(
                            "coupon_head",
                            None,
                            &[
                                ("{head}", mm(size)),
                                ("{pin}", mm(stem)),
                                ("{reach}", mm(step.stem)),
                            ],
                        ),
                        None,
                    ));
                }
            }
            let Some(plan) = annie_creative::coupons::Plan::new(size) else {
                return Some((simple("coupon_range"), None));
            };
            Some((
                card("coupon_measured", None, &plan.dimensions()),
                Some(plan),
            ))
        }),
        selection: None,
        circle: None,
        rim: None,
    };
    if let Some(band) = print_intent::band_question(world, &receipt.owner, receipt.revision) {
        result.fit = Some(band_advice(band));
        return result;
    }
    if let Some(reading) = print_intent::zone_question(world, &receipt.owner, receipt.revision) {
        result.fit = Some(zone_advice(world, reading));
        return result;
    }
    if let Some(link) = result.projection {
        result.fit = Some(link_advice(link));
        result.sweep = None;
        result.plan = None;
        return result;
    }
    if let Some((_, size)) = result.sketch_size {
        result.fit = Some(size_advice(size));
        result.sweep = None;
        result.plan = None;
        return result;
    }
    if let Some(edit) = result.edit {
        let mut advice = edit_advice(edit.rebuild);
        if let Some(check) = edit.contact {
            advice = move_advice(check, advice);
        }
        if let Some(band) = edit.band {
            use print_intent::BandChange;
            let n = measure::gate_number;
            advice.labels[1] = "Print band";
            advice.cards[1] = match band {
                BandChange::Review => simple("edit_band_review"),
                BandChange::Inside { start, end, top } => card(
                    "edit_band_fits",
                    None,
                    &[("{start}", n(start)), ("{end}", n(end)), ("{top}", n(top))],
                ),
                BandChange::Top {
                    start,
                    end,
                    top,
                    depth,
                    fits,
                } => {
                    let key = if top < depth {
                        "edit_band_short"
                    } else if fits {
                        "edit_band_inside"
                    } else {
                        "edit_band_out"
                    };
                    card(
                        key,
                        None,
                        &[
                            ("{start}", n(start)),
                            ("{end}", n(end)),
                            ("{top}", n(top)),
                            ("{depth}", n(depth)),
                            ("{new}", n(top - depth)),
                        ],
                    )
                }
            };
        }
        if let Some(mass) = edit.mass {
            let [a, b] = mass.margins();
            let mut values = vec![("{a}", a), ("{b}", b), ("{limit}", mass.limit.to_string())];
            let key = match edit.rebuild {
                feature::Rebuild::Margin { diameter, .. } => {
                    values.push(("{diameter}", feature::trial_number(diameter)));
                    "edit_mass_bore"
                }
                feature::Rebuild::Passage { to, open: true, .. } => {
                    values.push(("{depth}", feature::trial_number(to)));
                    "edit_mass_guide"
                }
                _ => "edit_mass",
            };
            advice.labels[2] = "Mass limit";
            advice.cards[2] = card(key, None, &values);
        }
        result.fit = Some(advice);
        result.sweep = None;
        result.plan = None;
        return result;
    }
    if let Some(d) = result
        .saved
        .as_ref()
        .filter(|_| result.fit.is_none() && result.selection.is_none() && result.edit.is_none())
    {
        let rule = d.before.starts_with("= ") || d.after.starts_with("= ");
        let vars = [
            ("{field}", d.field.clone()),
            ("{disk}", d.before.clone()),
            ("{work}", d.after.clone()),
        ];
        result.fit = Some(FitAdvice {
            labels: [
                if d.trial { "My edit?" } else { "Which tab?" },
                if rule { "Same size?" } else { "Same steps?" },
                "Keep both",
            ],
            cards: [
                card(
                    match (rule, d.trial) {
                        (true, true) => "trial_rule",
                        (true, false) => "disk_rule",
                        (false, true) => "trial_pair",
                        (false, false) => "disk_pair",
                    },
                    None,
                    &vars,
                ),
                card(if rule { "rule_check" } else { "disk_count" }, None, &vars),
                card(
                    if d.trial { "trial_keep" } else { "disk_keep" },
                    None,
                    &vars,
                ),
            ],
        });
        result.sweep = None;
        result.plan = None;
        return result;
    }
    if let Some(r) = result.returned {
        result.fit = Some(exchange_advice(r));
        result.sweep = None;
        result.plan = None;
        return result;
    }
    if let Some(r) = &result.placement {
        let vars = [
            ("{moved}", r.moved.to_string()),
            ("{item}", r.item.to_string()),
            ("{delta}", r.shift.clone()),
        ];
        let why = if r.origin {
            "place_frame"
        } else {
            "place_parent"
        };
        result.fit = Some(FitAdvice {
            labels: ["Who moves?", "Why?", "Check it"],
            cards: ["place_read", why, "place_try"].map(|key| card(key, None, &vars)),
        });
        result.sweep = None;
        result.plan = None;
        return result;
    }
    if let Some(joint) = &result.joint {
        result.fit = Some(joint_advice(joint));
        result.sweep = None;
        result.plan = None;
        return result;
    }
    use workbench::cam::CamQuestion;
    if let Some(CamQuestion::Tool(reading)) = result.cam {
        let gap = reading.across();
        let extra = reading.extra();
        let distance = |v: f64| {
            if v > 0. && v < 0.000001 {
                "less than 0.000001".into()
            } else {
                mm(v)
            }
        };
        let vars = [
            ("{bore}", distance(reading.bore)),
            ("{wall}", distance(reading.depth)),
            (
                "{end}",
                if reading.through { "exit" } else { "floor" }.to_owned(),
            ),
            ("{tool}", reading.diameter.map(distance).unwrap_or_default()),
            ("{flute}", reading.flute.map(distance).unwrap_or_default()),
            ("{gap}", gap.map(|n| distance(n.abs())).unwrap_or_default()),
            (
                "{side}",
                gap.map(|n| distance(n.abs() / 2.)).unwrap_or_default(),
            ),
            (
                "{length}",
                extra.map(|n| distance(n.abs())).unwrap_or_default(),
            ),
        ];
        let width = match gap {
            None => "bore_width",
            Some(n) if n < 0. => "bore_wide",
            Some(n) if n > 0. => "bore_gap",
            _ => "bore_equal",
        };
        let depth = match extra {
            None => "bore_depth",
            Some(n) if n < 0. => "bore_short",
            Some(n) if n > 0. => "bore_long",
            _ => "bore_match",
        };
        let check = match (gap, extra) {
            (Some(g), Some(e)) if g > 0. && e < 0. => "bore_conflict",
            (Some(g), Some(e)) if g > 0. && e >= 0. => "bore_limits",
            (Some(_), Some(_)) => "bore_change",
            _ => "bore_predict",
        };
        result.fit = Some(FitAdvice {
            labels: ["Across", "Depth", "Both checks"],
            cards: [width, depth, check].map(|k| card(k, None, &vars)),
        });
        return result;
    }
    if let Some(CamQuestion::Setup {
        stock,
        dirty,
        saved,
        part_point,
        stock_point,
        ..
    }) = result.cam
    {
        let xyz = |p: [f64; 3]| p.map(mm).join(", ");
        let (current, other) = if stock {
            (stock_point, part_point)
        } else {
            (part_point, stock_point)
        };
        let vars = [
            ("{saved}", xyz(saved)),
            ("{current}", xyz(current)),
            ("{which}", if stock { "stock" } else { "model" }.to_owned()),
            ("{other}", xyz(other)),
            (
                "{switch}",
                if stock {
                    "Model box point"
                } else {
                    "Stock box point"
                }
                .to_owned(),
            ),
            (
                "{shift}",
                xyz(std::array::from_fn(|i| other[i] - current[i])),
            ),
        ];
        result.fit = Some(FitAdvice {
            labels: ["Which zero?", "Other box", "Check it"],
            cards: [
                if dirty { "zero_draft" } else { "zero_design" },
                if current == other {
                    "zero_same"
                } else {
                    "zero_other"
                },
                "zero_compare",
            ]
            .map(|k| card(k, None, &vars)),
        });
        return result;
    }
    if let Some(CamQuestion::New(blank)) = result.cam {
        let vars = [
            ("{width}", mm(blank.part[0])),
            ("{left}", mm(blank.offsets[0])),
            ("{right}", mm(blank.offsets[1])),
            ("{stock}", mm(blank.size()[0])),
            ("{zero}", mm(blank.origin[0])),
            ("{y}", mm(blank.origin[1])),
            ("{top}", mm(blank.origin[2])),
        ];
        result.fit = Some(FitAdvice {
            labels: ["Stock size", "Zero corner", "Try a side"],
            cards: ["stock_size", "stock_corner", "stock_sides"].map(|k| card(k, None, &vars)),
        });
        return result;
    }
    if let Some(mate) = result.mate {
        let [sheet, draft] = mate.extremes;
        let vars = [
            ("{sheet}", sheet.to_string()),
            ("{draft}", draft.to_string()),
            ("{mate}", mate.size.to_string()),
            ("{unit}", mate.unit.to_owned()),
        ];
        let [a, b] = mate.extremes.map(|limit| {
            if mate.pin {
                limit - mate.size
            } else {
                mate.size - limit
            }
        });
        let answer = match (a > 0., b > 0.) {
            (true, true) => "mate_both",
            (true, false) => "mate_sheet",
            (false, true) => "mate_draft",
            (false, false) => "mate_neither",
        };
        let keys = [
            if mate.pin { "mate_pin" } else { "mate_cover" },
            if a == 0. || b == 0. {
                "mate_touch"
            } else {
                answer
            },
            if mate.pin { "mate_tilt" } else { "mate_center" },
        ];
        result.fit = Some(FitAdvice {
            labels: ["Which sizes?", "Any space?", "In real life?"],
            cards: keys.map(|k| card(k, None, &vars)),
        });
        return result;
    }
    if let Some(points) = result.ordinate {
        let vars = [
            ("{zero}", points.kind(0).to_owned()),
            ("{point}", points.kind(1).to_owned()),
            ("{pair}", points.pair()),
            (
                "{scale}",
                workbench::drawing_editor::paper_number(points.scale),
            ),
        ];
        let keys = [
            if points.reversed {
                "points_trial"
            } else {
                "points_pair"
            },
            if points.ends[1] {
                "points_center"
            } else {
                "points_end"
            },
            "points_scale",
        ];
        result.fit = Some(FitAdvice {
            labels: ["From zero", "Which point?", "Paper scale"],
            cards: keys.map(|k| card(k, None, &vars)),
        });
        return result;
    }
    if let Some(sheet) = result.paper {
        result.fit = Some(paper_advice(sheet));
        return result;
    }
    if let Some(order) = named_views::order(world, &receipt.owner, receipt.revision) {
        result.order = Some(order.stamp);
        result.fit = Some(plate::explain(&order));
        return result;
    }
    if !scene.errors.is_empty()
        || history::annie_has_failure(world, &receipt.owner, receipt.revision)
    {
        result.pick = simple("failed");
        return result;
    }
    if let Some(r) = range {
        let plan = annie_creative::coupons::Plan::from_range(r);
        let n = measure::gate_number;
        let answer = if plan.is_some() {
            let key = if r.hole_trial {
                "coupon_proposed"
            } else {
                "coupon_limits"
            };
            card(
                key,
                None,
                &[
                    ("{small}", n(r.tight[0])),
                    ("{center}", n(r.nominal_hole)),
                    ("{large}", n(r.loose[0])),
                    ("{big_pin}", n(r.tight[1])),
                ],
            )
        } else if r.tight[0] == r.loose[0] {
            simple("coupon_one_size")
        } else {
            simple("coupon_envelope")
        };
        result.checked_holes = Some(r);
        result.coupon = Some((answer, plan));
        return result;
    }
    if view.selected_body_ids.len() > 1
        || view.selected_edge_ids.len() + view.selected_face_ids.len() > 1
        || !view.selected_sketch_entity_ids.is_empty()
    {
        result.pick = simple("several");
        return result;
    }
    if annie_live::installed(world, receipt) {
        result.block = BlockStudy::read(world);
    }
    if view.selected_body_ids.is_empty()
        && view.selected_face_ids.is_empty()
        && view.selected_edge_ids.is_empty()
    {
        result.stem = last_stem;
        return result;
    }
    result.pick = simple("missing");
    let picks = measure::initial(view, scene);
    let [selection] = picks.as_slice() else {
        return result;
    };
    let id = selection.body_id.0;
    let occurrences = native_viewport::interface_visible_occurrences(world, id);
    if occurrences.as_slice() != [selection.occurrence_id]
        || !native_viewport::annie_review_visible(world, &receipt.owner.document_id, Some(id))
        || view.selected_body_ids.first().is_some_and(|b| *b != id)
        || matches!(selection.target, MeasurementTarget::Body)
            && (!view.selected_face_ids.is_empty() || !view.selected_edge_ids.is_empty())
    {
        return result;
    }
    if let Some((pick, circle)) = describe(world, selection) {
        result.stem = stem_answer(world, selection, true);
        result.pick = result.stem.clone().unwrap_or(pick);
        result.selection = Some(selection.clone());
        result.circle = circle;
        result.rim = scene
            .bodies
            .iter()
            .find(|b| b.id.0 == id)
            .and_then(|b| rim::Rim::read(b, &selection.target));
    }
    result
}

// Only Ask locally samples. Editing the question, painting and speech use
// the current session without running the solver.
pub(super) fn sample_requested(
    world: &mut World,
    engine: &AppState,
    bridge: &SessionBridgeState,
    receipt: &DocumentReceipt,
) {
    let Query::SliderTime(time) = world.resource::<Interaction>().query else {
        return;
    };
    let answer = slider::answer(world, engine, bridge, receipt, time);
    let mut session = world.resource_mut::<Session>();
    Arc::make_mut(&mut session.answers).slider = Some((time, answer));
}

pub(super) fn reviewing_measurement(world: &World) -> bool {
    world.get_resource::<Session>().is_some_and(|s| {
        matches!(
            s.page,
            Local::Report
                | Local::ExplainReading
                | Local::PlanCoupon
                | Local::Cover
                | Local::UseMinimum
                | Local::UseSpacing
                | Local::PlanCovers
                | Local::PlanLinks
                | Local::MatchBores
        ) || world.get_resource::<Interaction>().is_some_and(|i| {
            i.topic == Some(Topic::Reply)
                && matches!(
                    i.query,
                    Query::Lesson("last" | "cover_step") | Query::Size(Size::CoverStep, _)
                )
        })
    })
}

pub(super) fn answering_edit(world: &World) -> bool {
    world.get_resource::<Session>().is_some_and(|s| {
        s.answers.edit.is_some()
            || s.answers.sketch_size.is_some()
            || s.answers.projection.is_some()
    })
}

fn size_advice(reading: crate::native_editor::SizeReading) -> FitAdvice {
    use crate::native_editor::{SizeLink, SizeReading};
    let n = measure::gate_number;
    let mut vars = Vec::new();
    let (result, why, next) = match reading {
        SizeReading::Spans {
            before: [a, b],
            after: [x, y],
            link,
        } => {
            let dx = x - a;
            let dy = y - b;
            let hint = match link {
                Some(SizeLink::Dropped) => "size_drop",
                Some(SizeLink::Equal) => "size_equal",
                Some(SizeLink::Copy) => "size_copy",
                Some(SizeLink::Sum {
                    total,
                    input,
                    result,
                }) => {
                    vars.extend([
                        ("{total}", n(total)),
                        ("{input}", n(input)),
                        ("{result}", n(result)),
                    ]);
                    "size_sum"
                }
                None => match (dx.abs() > 1e-7, dy.abs() > 1e-7) {
                    (true, true) if dx.signum() != dy.signum() => "size_trade",
                    (true, true) => "size_pair",
                    (false, false) => "size_same",
                    _ => "size_one",
                },
            };
            (
                card(
                    "size_spans",
                    None,
                    &[("{a}", n(a)), ("{b}", n(b)), ("{x}", n(x)), ("{y}", n(y))],
                ),
                hint,
                "size_solid",
            )
        }
        SizeReading::Circles {
            diameters: [a, b],
            spacing,
        } => {
            let web = spacing - (a + b) * 0.5;
            vars.extend([
                ("{a}", n(a)),
                ("{b}", n(b)),
                ("{pitch}", n(spacing)),
                ("{web}", n(web.abs())),
            ]);
            let key = if web.abs() < 1e-8 {
                "size_tangent"
            } else if web < 0. {
                "size_cross"
            } else {
                "size_web"
            };
            (card("size_circles", None, &vars), key, "size_rims")
        }
        SizeReading::Slot(slot) => {
            vars.extend([
                ("{round}", n(slot.diameter)),
                ("{width}", n(slot.width)),
                ("{run}", n(slot.travel())),
            ]);
            let why = if slot.web() <= 1e-6 {
                "slot_overlap"
            } else {
                match slot.direction() {
                    "along" => "slot_along",
                    "across" => "slot_across",
                    _ => "slot_angled",
                }
            };
            (card("size_slot", None, &vars), why, "slot_check")
        }
        SizeReading::Cycle => (simple("size_loop"), "size_rule", "size_retry"),
        SizeReading::UnknownParameter => (simple("size_name"), "size_names", "size_retry"),
        SizeReading::ZeroDivisor => (simple("size_divide"), "size_shares", "size_retry"),
        SizeReading::Expression => (simple("size_expression"), "size_brackets", "size_retry"),
        SizeReading::Unsolved => (simple("size_stop"), "size_rule_stop", "size_retry"),
        SizeReading::Other => (simple("size_curve"), "size_same", "size_solid"),
    };
    FitAdvice {
        labels: ["My sketch", "Why?", "What next?"],
        cards: [result, card(why, None, &vars), simple(next)],
    }
}

fn link_advice(link: crate::native_editor::LinkQuestion) -> FitAdvice {
    use crate::native_editor::LinkReading as R;
    let mut vars = vec![
        ("{link}", link.id.to_string()),
        ("{count}", link.count.to_string()),
    ];
    let keys = match link.reading {
        R::Unavailable => ["link_missing", "link_identity", "link_earlier"],
        R::Profile => ["link_profile", "link_loop", "link_compare"],
        R::Dimension => ["link_dimension", "link_dimension_why", "link_earlier"],
        R::Contact {
            point,
            midpoint,
            ends,
            fixed,
            trial,
        } => {
            vars.push(("{point}", point.to_string()));
            let observation = if let Some([a, b]) = ends {
                vars.extend([
                    ("{a}", crate::native_editor::projection_number(a)),
                    ("{b}", crate::native_editor::projection_number(b)),
                ]);
                if midpoint {
                    "link_middle"
                } else {
                    "link_slide"
                }
            } else if midpoint {
                "link_mid_curve"
            } else {
                "link_contact"
            };
            let observation = if let Some(t) = trial {
                vars.extend([
                    ("{percent}", (t.quarter * 25).to_string()),
                    ("{x}", crate::native_editor::projection_number(t.target[0])),
                    ("{y}", crate::native_editor::projection_number(t.target[1])),
                    ("{others}", t.others.to_string()),
                ]);
                if let Some([x, y]) = t.grid {
                    vars.extend([
                        ("{gx}", crate::native_editor::projection_number(x)),
                        ("{gy}", crate::native_editor::projection_number(y)),
                    ]);
                }
                if !t.reached {
                    "slide_blocked"
                } else if t.already {
                    "slide_same"
                } else {
                    "slide_moved"
                }
            } else {
                observation
            };
            if midpoint {
                [observation, "link_mid_rule", "link_pull"]
            } else if let Some((other, same_y)) = fixed {
                vars.push(("{other}", other.to_string()));
                [
                    observation,
                    if same_y { "link_held_y" } else { "link_held_x" },
                    "link_keep",
                ]
            } else {
                [
                    observation,
                    "link_slide_rule",
                    if trial.is_some_and(|t| t.grid.is_some()) {
                        "slide_snap"
                    } else if trial.is_some() {
                        "slide_test"
                    } else {
                        "link_pull"
                    },
                ]
            }
        }
    };
    FitAdvice {
        labels: ["This link", "Why?", "What next?"],
        cards: keys.map(|key| card(key, None, &vars)),
    }
}

fn move_advice(check: feature::Contact, edit: FitAdvice) -> FitAdvice {
    use feature::Contact;
    let n = measure::fit_number;
    // Retain the original motion reading when there isn't a single seat to trace.
    let [movement, ..] = edit.cards;
    let (first, last) = match check {
        Contact::Overlap => (simple("move_overlap"), "move_back"),
        Contact::Apart(gap) => (
            card("move_apart", None, &[("{gap}", n(gap))]),
            "move_closer",
        ),
        Contact::Touch(None) => (simple("move_touch"), "move_look"),
        Contact::Touch(Some(0.)) => (simple("move_edge"), "move_slide"),
        Contact::Touch(Some(area)) => {
            (card("move_area", None, &[("{area}", n(area))]), "move_load")
        }
        Contact::Patch(seat) => {
            let (axis, [lo, hi], mid) = seat.section();
            let margin = (mid - lo).min(hi - mid);
            let key = if margin.abs() <= 1e-9 {
                "move_rim"
            } else if margin < 0. {
                "move_beyond"
            } else {
                "move_inside"
            };
            return FitAdvice {
                labels: ["Contact", "Middle?", "What next?"],
                cards: [
                    card("move_patch", None, &[("{area}", n(seat.area()))]),
                    card(
                        "move_middle",
                        None,
                        &[
                            ("{lo}", n(lo)),
                            ("{hi}", n(hi)),
                            ("{axis}", axis.to_string()),
                            ("{mid}", n(mid)),
                        ],
                    ),
                    simple(key),
                ],
            };
        }
    };
    FitAdvice {
        labels: ["Contact", "This edit", "What next?"],
        cards: [first, movement, simple(last)],
    }
}

fn edit_advice(edit: feature::Rebuild) -> FitAdvice {
    use feature::trial_number as reading;
    use feature::Rebuild as R;
    let mut vars = Vec::new();
    let keys = match edit {
        R::Predict => ["edit_predict", "edit_stage", "edit_try"],
        R::MissedHole => ["edit_miss", "edit_offsets", "edit_relocate"],
        R::Post {
            before,
            after,
            near,
            tight,
        } => {
            vars.extend([
                ("{from}", measure::fit_number(before)),
                ("{to}", measure::fit_number(after)),
                ("{margin}", measure::fit_number(near.abs())),
            ]);
            [
                if near < 0. {
                    "edit_post_short"
                } else if near == 0. {
                    "edit_post_touch"
                } else {
                    "edit_post_space"
                },
                "edit_post_offset",
                if tight <= 0. && near > 0. {
                    "edit_post_limit"
                } else {
                    "edit_post_test"
                },
            ]
        }
        R::GapUnknown => ["edit_fit_unknown", "edit_shape", "edit_verify"],
        R::GapRule {
            diameter,
            tight,
            loose,
            misses,
            through,
        } => {
            let n = measure::fit_number;
            vars.extend([
                ("{diameter}", n(diameter)),
                ("{tight}", n(tight)),
                ("{loose}", n(loose)),
            ]);
            let result = match misses {
                (true, true) => "edit_fit_both",
                (true, false) => "edit_fit_tight",
                (false, true) => "edit_fit_loose",
                _ => "edit_fit_met",
            };
            [
                result,
                "edit_fit_sizes",
                if through {
                    "edit_fit_real"
                } else {
                    "edit_fit_floor"
                },
            ]
        }
        R::PostUnknown => ["edit_post_unknown", "edit_offsets", "edit_relocate"],
        R::MovedBore {
            axis,
            from,
            to,
            diameter,
        } => {
            vars.extend([
                ("{axis}", axis.to_string()),
                ("{from}", reading(from)),
                ("{to}", reading(to)),
                ("{diameter}", reading(diameter)),
            ]);
            ["edit_slid", "edit_footprint", "edit_relocate"]
        }
        R::EmptyHole => ["edit_empty", "edit_cover", "edit_retry"],
        R::FixField | R::Stopped => ["edit_stopped", "edit_cause", "edit_retry"],
        R::Unsolved => ["edit_joint", "edit_stage", "edit_retry"],
        R::Unknown => ["edit_limits", "edit_shape", "edit_verify"],
        R::Same => ["edit_same", "edit_shape", "edit_verify"],
        R::Passage {
            from,
            to,
            diameter,
            was_open,
            open,
        } => {
            vars.extend([
                ("{from}", reading(from)),
                ("{to}", reading(to)),
                ("{diameter}", reading(diameter)),
            ]);
            match (was_open, open) {
                (true, false) => ["edit_capped", "edit_start", "edit_where"],
                (false, true) => ["edit_reopened", "edit_start", "edit_order"],
                (true, true) => ["edit_longer", "edit_direction", "edit_order"],
                (false, false) => ["edit_depth", "edit_start", "edit_where"],
            }
        }
        R::Margin { from, to, diameter } => {
            vars.extend([
                ("{from}", reading(from)),
                ("{to}", reading(to)),
                ("{diameter}", reading(diameter)),
            ]);
            ["edit_margin", "edit_pin", "edit_location"]
        }
        R::Material { from, to } => {
            vars.extend([("{from}", reading(from)), ("{to}", reading(to))]);
            ["edit_material", "edit_shape", "edit_verify"]
        }
        R::AddedBlock { body, spans } => {
            let [x, y, z] = spans.map(reading);
            vars.extend([
                ("{body}", body.to_string()),
                ("{x}", x),
                ("{y}", y),
                ("{z}", z),
            ]);
            ["edit_block", "edit_block_side", "edit_block_check"]
        }
        R::FaceLevels { axis, from, to } => {
            let old = from[1] - from[0];
            let new = to[1] - to[0];
            vars.extend([
                ("{axis}", axis.to_string()),
                ("{low}", reading(from[0])),
                ("{high}", reading(from[1])),
                ("{low_new}", reading(to[0])),
                ("{high_new}", reading(to[1])),
                ("{old}", reading(old)),
                ("{new}", reading(new)),
            ]);
            [
                "edit_planes",
                if reading(old) == reading(new) {
                    "edit_level_shift"
                } else {
                    "edit_level_span"
                },
                "edit_levels_check",
            ]
        }
        R::Shift { body, axis, delta } => {
            vars.extend([
                ("{body}", body.to_string()),
                ("{axis}", axis.to_string()),
                ("{delta}", reading(delta.abs())),
                (
                    "{way}",
                    if delta < 0. {
                        "decrease".into()
                    } else {
                        "increase".into()
                    },
                ),
            ]);
            ["edit_shift", "edit_follow", "edit_verify"]
        }
        R::Span {
            body,
            axis,
            from,
            to,
        } => {
            vars.extend([
                ("{body}", body.to_string()),
                ("{axis}", axis.to_string()),
                ("{from}", reading(from)),
                ("{to}", reading(to)),
            ]);
            ["edit_span", "edit_follow", "edit_verify"]
        }
    };
    FitAdvice {
        labels: ["This edit", "Why?", "What next?"],
        cards: keys.map(|key| card(key, None, &vars)),
    }
}

pub(super) fn answering_joint(world: &World) -> bool {
    world
        .get_resource::<Session>()
        .is_some_and(|s| s.answers.joint.is_some())
}

fn exchange_advice(r: body_appearance::received::Reading) -> FitAdvice {
    use body_appearance::received::Sample;
    let coord = |v: f64| {
        if v.abs() < 0.0000005 {
            "0".to_owned()
        } else {
            mm(v)
        }
    };
    let mut vars = vec![
        ("{index}", (r.index + 1).to_string()),
        ("{count}", r.count.to_string()),
    ];
    let (description, what, why) = match r.sample {
        Sample::Ends([a, b]) => {
            let delta = (b - a).abs();
            vars.extend([
                ("{span}", coord(a.distance(b))),
                ("{dx}", coord(delta.x)),
                ("{dy}", coord(delta.y)),
                ("{dz}", coord(delta.z)),
            ]);
            ("Point gap", "sent_edge", "sent_span")
        }
        Sample::Rim {
            centre, diameter, ..
        } => {
            vars.extend([
                ("{dia}", coord(diameter)),
                ("{x}", coord(centre.x)),
                ("{y}", coord(centre.y)),
                ("{z}", coord(centre.z)),
            ]);
            ("Which rim?", "sent_rim", "sent_size")
        }
        Sample::Other => ("This file", "sent_unknown", "sent_span"),
    };
    let check = if !r.sent {
        "sent_outside"
    } else if !r.unique {
        "sent_ambiguous"
    } else {
        why
    };
    let (description, what) = match r.wall {
        Some(passage::Channel::Floor(depth)) => {
            vars.push(("{depth}", coord(depth)));
            ("This side", "sent_floor")
        }
        Some(passage::Channel::Exit(depth)) => {
            vars.push(("{depth}", coord(depth)));
            ("This side", "sent_exit")
        }
        None => (description, what),
    };
    use section_review::Trace;
    let (middle_key, middle, scope) = match r.trace {
        Some(Trace::Block { axis, start, end }) => {
            vars.extend([
                ("{axis}", axis.to_string()),
                ("{low}", coord(start)),
                ("{high}", coord(end)),
                ("{thick}", coord(end - start)),
            ]);
            ("In the cut", "cut_block", "cut_limit")
        }
        Some(Trace::Clear) => ("In the cut", "cut_clear", "cut_limit"),
        Some(Trace::Several(n)) => {
            vars.push(("{pieces}", n.to_string()));
            ("In the cut", "cut_many", "cut_limit")
        }
        None => ("One row?", "sent_row", check),
    };
    FitAdvice {
        labels: [description, middle_key, "Enough?"],
        cards: [
            card(if r.unique { what } else { "sent_unknown" }, None, &vars),
            card(middle, None, &vars),
            card(scope, None, &vars),
        ],
    }
}

fn joint_advice(joint: &assembly::joint::PoseQuestion) -> FitAdvice {
    use assembly::joint::{reading, GapState};
    let mut vars = Vec::new();
    let why = if let Some(offset) = joint.slider {
        vars.push(("{offset}", reading(offset)));
        "pose_slider"
    } else if let Some(angle) = joint.angle {
        vars.push(("{angle}", reading(angle)));
        "pose_angle"
    } else {
        "pose_reference"
    };
    let (entry, next) = match joint.result {
        GapState::Disabled => ("pose_disabled", "pose_enable"),
        GapState::Invalid => ("pose_invalid", "pose_repair"),
        GapState::Waiting if joint.angle.is_some() => ("swing_predict", "pose_try"),
        GapState::Waiting => ("pose_predict", "pose_try"),
        GapState::Unavailable => ("pose_unavailable", "pose_repair"),
        GapState::Overlap(volume) => {
            vars.push(("{volume}", reading(volume)));
            if joint.angle.is_some() {
                ("swing_hit", "swing_move")
            } else {
                ("pose_overlap", "pose_retry")
            }
        }
        GapState::Touch => ("pose_touch", "pose_retry"),
        GapState::Clear(gap) => {
            vars.push(("{gap}", reading(gap)));
            match (joint.angle, joint.halfway) {
                (Some(angle), Some(mid)) if (mid - angle).abs() > 1e-8 => {
                    vars.push(("{mid}", reading(mid)));
                    ("swing_clear", "swing_half")
                }
                (Some(_), _) => ("swing_clear", "swing_between"),
                _ => ("pose_space", "pose_path"),
            }
        }
    };
    let entry = if let (GapState::Clear(_), Some(axis)) = (&joint.result, joint.axis) {
        vars.extend([
            ("{axis}", axis.name.to_string()),
            ("{low}", reading(axis.low)),
            ("{high}", reading(axis.high)),
        ]);
        if joint.angle.is_some() {
            "swing_axis"
        } else {
            "pose_axis"
        }
    } else {
        entry
    };
    let why = if matches!(joint.result, GapState::Disabled | GapState::Invalid) {
        "pose_reference"
    } else {
        why
    };
    FitAdvice {
        labels: [
            "This pose",
            if joint.angle.is_some() {
                "Why turn?"
            } else {
                "Why offset?"
            },
            "What next?",
        ],
        cards: [entry, why, next].map(|k| card(k, None, &vars)),
    }
}

pub(super) fn answering_cam(world: &World) -> bool {
    world
        .get_resource::<Session>()
        .is_some_and(|s| s.answers.cam.is_some())
}

pub(super) fn answering_paper(world: &World) -> bool {
    world.get_resource::<Session>().is_some_and(|s| {
        s.answers.paper.is_some() || s.answers.ordinate.is_some() || s.answers.mate.is_some()
    })
}

fn paper_advice(sheet: workbench::drawing_editor::PaperCheck) -> FitAdvice {
    use workbench::drawing_editor::{paper_number, paper_size};
    let mut vars = vec![
        ("{sheet}", sheet.sheet.to_string()),
        ("{total}", sheet.total.to_string()),
        ("{view}", (sheet.index + 1).to_string()),
        ("{paper}", paper_size(sheet.paper)),
    ];
    let (entry, reason) = if sheet.views == 0 {
        ("paper_blank", "paper_scope")
    } else if let (Some(span), Some(applied)) = (sheet.model, sheet.applied) {
        vars.extend([
            ("{part}", paper_size(span)),
            ("{page}", paper_size(applied.span)),
            ("{scale}", paper_number(applied.scale)),
        ]);
        if let Some(other) = sheet.overlap {
            vars.push(("{other}", (other + 1).to_string()));
        }
        let key = if sheet.invalid {
            "paper_invalid"
        } else if let Some(d) = sheet.draft {
            vars.push(("{draft}", paper_size(d.span)));
            if sheet.too_large(d) {
                "paper_huge"
            } else if d.outside {
                "paper_outside"
            } else if sheet.constrained {
                "paper_aligned"
            } else if sheet.overlap.is_some() {
                "paper_overlap"
            } else if let Some((axis, old, new)) = sheet.moved {
                vars.extend([
                    ("{axis}", ["X", "Y"][axis].into()),
                    ("{position}", paper_number(new)),
                    ("{old}", paper_number(old)),
                ]);
                "paper_position"
            } else if applied.outside {
                "paper_recovered"
            } else if sheet.linked {
                "paper_linked"
            } else {
                "paper_draft"
            }
        } else if sheet.too_large(applied) {
            "paper_oversize"
        } else if applied.outside {
            "paper_current_out"
        } else if sheet.overlap.is_some() {
            "paper_overlap"
        } else if sheet.oblique {
            "paper_oblique"
        } else {
            "paper_applied"
        };
        (key, "paper_size")
    } else {
        ("paper_unknown", "paper_scope")
    };
    let next = if sheet.moved.is_some() && entry == "paper_position" {
        "paper_slide_back"
    } else if sheet.slides.iter().any(Option::is_some) {
        let moves = match sheet.slides {
            [Some(_), Some(_)] => "Slide X or Slide Y",
            [Some(_), None] => "Slide X",
            _ => "Slide Y",
        };
        vars.push(("{moves}", moves.into()));
        "paper_slide"
    } else if sheet.invalid {
        "paper_fix"
    } else if sheet.pending {
        "paper_hold"
    } else {
        "paper_retry"
    };
    let (keys, labels) = if let Some(order) = sheet
        .order
        .filter(|_| !sheet.pending && sheet.applied.is_some())
    {
        let side = if order.top[1] < order.front[1] {
            "above"
        } else if order.top[1] > order.front[1] {
            "below"
        } else {
            "level with"
        };
        let need = if order.third { "above" } else { "below" };
        vars.extend([
            (
                "{method}",
                if order.third {
                    "third angle"
                } else {
                    "first angle"
                }
                .into(),
            ),
            ("{side}", side.into()),
            ("{need}", need.into()),
            ("{front_y}", paper_number(order.front[1])),
            ("{top_y}", paper_number(order.top[1])),
        ]);
        if order.preview {
            (
                ["paper_exchange", "paper_convention", "paper_trade"],
                ["What moved?", "Why there?", "Ready to send?"],
            )
        } else {
            let advice = if order.offer {
                "paper_reversed"
            } else if !order.stacked() {
                "paper_offset"
            } else if order.reversed() || order.front[1] == order.top[1] {
                "paper_reposition"
            } else {
                "paper_order"
            };
            (
                [entry, reason, advice],
                ["This view", "Why scale?", "View order"],
            )
        }
    } else if reason == "paper_scope" {
        (
            [
                entry,
                "paper_scope",
                if sheet.pending {
                    "paper_hold"
                } else {
                    "paper_zoom"
                },
            ],
            [
                "This sheet",
                "PDF export",
                if sheet.pending {
                    "What can I change?"
                } else {
                    "Zoom"
                },
            ],
        )
    } else {
        (
            [entry, reason, next],
            ["This view", "Why scale?", "What can I change?"],
        )
    };
    FitAdvice {
        labels,
        cards: keys.map(|k| card(k, None, &vars)),
    }
}

pub(super) fn answering_order(world: &World) -> bool {
    world
        .get_resource::<Session>()
        .is_some_and(|s| s.answers.order.is_some())
}

pub(super) fn offered(world: &World, owner: &DocumentContext) -> bool {
    annie_cloud::enabled(world)
        && annie_tutor::active(world, owner).is_none()
        && !body_appearance::comparing(world)
        && !presentation::lesson_running(world, owner)
        && !worker::busy(world)
        && world
            .get_resource::<NativeRenderedDocument>()
            .is_some_and(|d| {
                let placement = assembly::placement_reading(world).is_some();
                let joint = assembly::joint::question(world, owner, d.revision).is_some();
                if feature::edit_question(world, owner, d.revision).is_some()
                    || crate::native_editor::size_question(world, owner, d.revision).is_some()
                    || crate::native_editor::projection_question(world, owner, d.revision).is_some()
                {
                    return d.owner == *owner
                        && !has_rejection(world, owner, d.revision)
                        && native_viewport::interface_view(world).0 == owner.document_id;
                }
                d.owner == *owner
                    && native_viewport::annie_review_visible(world, &owner.document_id, None)
                    && (measure::available(world)
                        || ((joint
                            || placement
                            || print_intent::band_question(world, owner, d.revision).is_some()
                            || print_intent::zone_question(world, owner, d.revision).is_some()
                            || named_views::order(world, owner, d.revision).is_some()
                            || workbench::cam::cam_question(world, owner, d.revision).is_some()
                            || workbench::drawing_authoring::mate_question(
                                world, owner, d.revision,
                            )
                            .is_some()
                            || workbench::drawing_authoring::ordinate_question(
                                world, owner, d.revision,
                            )
                            .is_some()
                            || workbench::drawing_editor::on_paper(world, owner, d.revision)
                                .is_some())
                            && !history::annie_has_failure(world, owner, d.revision)
                            && native_viewport::interface_geometry(world)
                                .scene
                                .errors
                                .is_empty()))
                    && (!measure::active(world)
                        || measure::fit_question(world, owner, d.revision).is_some())
                    && !has_rejection(world, owner, d.revision)
                    && (!assembly::active(world)
                        || joint
                        || placement
                        || assembly::sweep(world, owner, d.revision).is_some())
            })
}

pub(super) fn valid(world: &World, receipt: &DocumentReceipt) -> bool {
    world.get_resource::<Session>().is_some_and(|s| {
        s.receipt == *receipt
            && offered(world, &receipt.owner)
            && s.answers.travel.as_ref().is_none_or(|saved| {
                matches!(measure::fit_question(world, &receipt.owner, receipt.revision),
                    Some(measure::FitQuestion::Target(now)) if &now == saved)
            })
            && s.answers.checked_holes.is_none_or(|saved| {
                matches!(measure::fit_question(world, &receipt.owner, receipt.revision),
                    Some(measure::FitQuestion::Range(now)) if now == saved)
            })
            && s.answers.edit == feature::edit_question(world, &receipt.owner, receipt.revision)
            && s.answers.projection
                == crate::native_editor::projection_question(
                    world,
                    &receipt.owner,
                    receipt.revision,
                )
            && s.answers.sketch_size
                == crate::native_editor::size_question(world, &receipt.owner, receipt.revision)
            && s.answers.placement == assembly::placement_reading(world)
            && s.answers.saved.as_ref()
                == history::saved::reading(world, &receipt.owner, receipt.revision)
            && s.answers.returned
                == body_appearance::received::question(world, &receipt.owner, receipt.revision)
            && s.answers.joint == assembly::joint::question(world, &receipt.owner, receipt.revision)
            && s.answers.cam
                == workbench::cam::cam_question(world, &receipt.owner, receipt.revision)
            && s.answers.mate
                == workbench::drawing_authoring::mate_question(
                    world,
                    &receipt.owner,
                    receipt.revision,
                )
            && s.answers.ordinate
                == workbench::drawing_authoring::ordinate_question(
                    world,
                    &receipt.owner,
                    receipt.revision,
                )
            && s.answers.paper
                == workbench::drawing_editor::on_paper(world, &receipt.owner, receipt.revision)
            && s.answers.order
                == named_views::order(world, &receipt.owner, receipt.revision).map(|o| o.stamp)
            && s.angle
                .is_none_or(|(_, shown)| native_viewport::interface_view(world).1 == shown)
            && annie_live::Focus::read(world, receipt).as_ref() == Some(&s.focus)
    })
}

pub(super) fn edit_target(world: &World, receipt: &DocumentReceipt) -> Result<u64, String> {
    if !valid(world, receipt) {
        return Err("The design changed. Select the body and ask again.".into());
    }
    let session = world.resource::<Session>();
    if let (Some(block), Local::Block(aim, guess)) = (&session.answers.block, session.page) {
        let decision = block.goal(aim);
        if guess == decision.source
            && world
                .get_resource::<Interaction>()
                .is_none_or(|i| i.topic.is_none())
        {
            return Ok(decision.step);
        }
    }
    let study = session.answers.study;
    if session.page != Local::Compare
        || world
            .get_resource::<Interaction>()
            .is_some_and(|i| i.topic.is_some())
        || !world.contains_resource::<Pending>()
    {
        return Err("Return to the prediction before editing".into());
    }
    study
        .edit()
        .map(|(_, id)| id)
        .ok_or_else(|| "Choose a width to test first".into())
}

/// Moving a trial pin changes no document revision. Refresh only an
/// already open explanation for this measurement, never start narration.
pub(in super::super) fn pin_moved(world: &mut World) {
    let Some(session) = world.get_resource::<Session>() else {
        return;
    };
    if !matches!(
        session.page,
        Local::FitResult | Local::FitLimits | Local::FitNext
    ) {
        return;
    }
    let receipt = &session.receipt;
    let Some(pin @ measure::FitQuestion::Pin(_)) =
        measure::fit_question(world, &receipt.owner, receipt.revision)
    else {
        return;
    };
    let mut session = world.resource_mut::<Session>();
    Arc::make_mut(&mut session.answers).fit = Some(fit_advice(pin));
    session.page = Local::FitResult;
    if let Some(mut interaction) = world.get_resource_mut::<Interaction>() {
        interaction.reset();
    }
}

pub(super) fn displayed(world: &World) -> Option<(Arc<Answers>, Response, Local)> {
    let s = world.get_resource::<Session>()?;
    if let Some(text) = s.answers.study.page(s.page) {
        return Some((s.answers.clone(), text, s.page));
    }
    if matches!(s.page, Local::Cover | Local::UseMinimum | Local::UseSpacing) {
        return Some((
            s.answers.clone(),
            s.answers.planes?.cover_page(s.page),
            s.page,
        ));
    }
    if matches!(
        s.page,
        Local::PlanCovers | Local::PlanLinks | Local::MatchBores
    ) {
        let text = match s.page {
            Local::MatchBores => s.answers.rim_plan()?.rim_question(),
            Local::PlanLinks => s.answers.link?.question(),
            _ => s.answers.cover_plan()?.question(),
        };
        return Some((
            s.answers.clone(),
            Response {
                text,
                cue: if s.page == Local::MatchBores && !s.answers.rim_plan()?.separate() {
                    AnnieExpression::Curious
                } else {
                    AnnieExpression::Question
                },
            },
            s.page,
        ));
    }
    if s.page == Local::PlanPins {
        let answer = Response {
            text: s.pins?.question(),
            cue: AnnieExpression::Question,
        };
        return Some((s.answers.clone(), answer, s.page));
    }
    if s.page == Local::PlanCams {
        let answer = Response {
            text: s.cam?.question(),
            cue: AnnieExpression::Question,
        };
        return Some((s.answers.clone(), answer, s.page));
    }
    if matches!(s.page, Local::Band | Local::Widen) {
        let rim = s.answers.rim?;
        let response = if s.page == Local::Band {
            rim.width()
        } else {
            rim.try_hole(None)
        };
        return Some((s.answers.clone(), response, s.page));
    }
    if matches!(s.page, Local::Sight | Local::Square | Local::Tilt) {
        let circle = s.answers.circle?;
        let key = match (s.page, circle.channel) {
            (Local::Square, _) => "rim_square",
            (Local::Tilt, Some(Channel::Exit(_))) => "rim_tilt",
            (Local::Tilt, Some(Channel::Floor(_))) => "rim_floor",
            (Local::Tilt, None) => "rim_edge",
            _ => "rim_predict",
        };
        let diameter = mm(2. * circle.radius);
        let answer = card(
            key,
            s.answers.pick.text.body_id,
            &[("{diameter}", diameter)],
        );
        return Some((s.answers.clone(), answer, s.page));
    }
    let answer = match s.page {
        Local::ExplainIdeas => s.setback.as_ref()?,
        Local::FitResult => &s.answers.fit.as_ref()?.cards[0],
        Local::FitLimits => &s.answers.fit.as_ref()?.cards[1],
        Local::FitNext => &s.answers.fit.as_ref()?.cards[2],
        Local::Report => &s.answers.report,
        Local::ExplainReading => s.answers.display.as_ref()?,
        Local::PlanCoupon => &s.answers.coupon.as_ref()?.0,
        Local::History => &s.answers.history,
        Local::Block(aim, guess) => s.answers.block.as_ref()?.goal(aim).answer(guess),
        Local::Profile => &s.answers.rounds.as_ref()?.answer,
        Local::LastCut => s.answers.cut.as_ref()?,
        Local::Sweep => &s.answers.sweep.as_ref()?[0],
        Local::BeforeFlag => &s.answers.sweep.as_ref()?[1],
        Local::TripResult => &s.answers.sweep.as_ref()?[2],
        Local::HowLong => &s.answers.sweep.as_ref()?[3],
        Local::PlanDrives => &s.answers.plan.as_ref()?.1,
        Local::Gap => &s.answers.gap,
        _ => &s.answers.pick,
    };
    Some((s.answers.clone(), answer.clone(), s.page))
}

fn compare_angle(
    world: &mut World,
    engine: &AppState,
    bridge: &SessionBridgeState,
    receipt: &DocumentReceipt,
    action: Local,
) -> Result<Value, String> {
    let session = world.resource::<Session>();
    let (topic, query) = world
        .get_resource::<Interaction>()
        .map(|i| (i.topic, i.query))
        .unwrap_or_default();
    match (session.answers.turn(session.page, topic, query), action) {
        (Some(Turn::Rim { .. }), Local::Sight) => {}
        (Some(Turn::Angles), Local::Square | Local::Tilt)
        | (Some(Turn::Rounds { .. }), Local::Profile) => {
            let original = session.angle.map_or_else(
                || native_viewport::interface_view(world).1,
                |(camera, _)| camera,
            );
            let shown = if action == Local::Profile {
                let mut upright = original;
                let side = &session
                    .answers
                    .rounds
                    .as_ref()
                    .ok_or("Ask about the finished fillet again")?
                    .side;
                let pose = native_viewport::interface_body_transform(
                    world,
                    side.body_id.0,
                    side.occurrence_id,
                );
                upright.up = (pose.rotation * Vec3::Z).to_array();
                let mut profile = measure::pick_camera(world, side, upright, false)
                    .ok_or("Ask about the finished fillet again")?;
                // The generic face view allows for the full depth of the solid.
                // This view is square to a wall. Leave room for the opposite
                // sharp edge, but bring the small rounds into view.
                let center = Vec3::from_array(profile.target);
                let eye = Vec3::from_array(profile.position);
                profile.position = center.lerp(eye, 0.55).to_array();
                profile
            } else {
                session
                    .answers
                    .selection
                    .as_ref()
                    .and_then(|s| measure::pick_camera(world, s, original, action == Local::Tilt))
                    .ok_or("Pick a closed circular edge again")?
            };
            bridge.with_native_document_receipt(engine, &receipt.owner, |revision| {
                if revision != receipt.revision {
                    return Err("The part changed. Pick the circle again.".into());
                }
                native_viewport::apply_interface_view(
                    world,
                    &receipt.owner.document_id,
                    Some(shown),
                    None,
                )
            })?;
            world.resource_mut::<Session>().angle = Some((original, shown));
        }
        _ => return Err("Choose Turn this rim on a circular edge first".into()),
    }
    world.resource_mut::<Session>().page = action;
    if let Some(mut interaction) = world.get_resource_mut::<Interaction>() {
        interaction.reset()
    }
    Ok(json!({"local":true,"open":true}))
}

pub(super) fn act(
    world: &mut World,
    engine: &AppState,
    bridge: &SessionBridgeState,
    receipt: DocumentReceipt,
    action: Local,
) -> Result<Value, String> {
    if matches!(action, Local::Open | Local::ExplainIdeas) {
        if !offered(world, &receipt.owner) {
            return Err("Finish the current tool before asking about a pick".into());
        }
        let focus =
            annie_live::Focus::read(world, &receipt).ok_or("Wait for the model to finish")?;
        let mut answers = read(world, &receipt);
        let page = if answers.fit.is_some() {
            Local::FitResult
        } else if answers.sweep.is_some() {
            Local::Sweep
        } else {
            trace_history(world, engine, bridge, &receipt, &mut answers)?;
            let block = answers
                .selection
                .as_ref()
                .and_then(|pick| intent::Block::read(world, engine, bridge, &receipt, pick));
            answers.study = intent::Study::open(world, &receipt, block);
            if block.is_none()
                && answers
                    .selection
                    .as_ref()
                    .is_some_and(|s| matches!(s.target, MeasurementTarget::Body))
                && world.remove_resource::<Pending>().is_some()
            {
                answers.pick = simple("different_block");
            }
            if answers.study.report().is_some() {
                Local::Compare
            } else {
                Local::Pick
            }
        };
        let setback = if action == Local::ExplainIdeas {
            let (_, reason) = annie_creative::setback(world, &receipt.owner)
                .filter(|(revision, _)| *revision == receipt.revision)
                .ok_or("The design changed. Review the current ideas again.")?;
            annie_creative::stop(world);
            Some(card(
                "creative_setback",
                None,
                &[("{reason}", reason.into())],
            ))
        } else {
            None
        };
        let answers = Arc::new(answers);
        world.insert_resource(Session {
            receipt,
            focus,
            answers,
            page: if setback.is_some() {
                Local::ExplainIdeas
            } else {
                page
            },
            setback,
            cam: None,
            pins: None,
            angle: None,
        });
    } else {
        if !valid(world, &receipt) {
            return Err("The workbench changed. Choose Ask here again.".into());
        }
        if matches!(
            action,
            Local::Sight | Local::Square | Local::Tilt | Local::Profile
        ) {
            return compare_angle(world, engine, bridge, &receipt, action);
        }
        if let Some((original, _)) = world.resource::<Session>().angle {
            native_viewport::apply_interface_view(
                world,
                &receipt.owner.document_id,
                Some(original),
                None,
            )?;
            world.resource_mut::<Session>().angle = None;
            world.resource_mut::<Session>().page = Local::Pick;
        }
        if matches!(action, Local::PlanCams | Local::BuildCams) {
            let session = world.resource::<Session>();
            let (topic, q) = world
                .get_resource::<Interaction>()
                .map(|i| (i.topic, i.query))
                .unwrap_or_default();
            let turn = session.answers.turn(session.page, topic, q);
            if action == Local::PlanCams {
                let plan = session
                    .answers
                    .cam(session.page, topic, q)
                    .filter(|_| turn == Some(Turn::Cams))
                    .ok_or("Try widening the hole on a disk with an offset bore first")?;
                let mut s = world.resource_mut::<Session>();
                s.cam = Some(plan);
                s.page = Local::PlanCams;
            } else {
                let plan = session
                    .cam
                    .filter(|_| turn == Some(Turn::BuildCams))
                    .ok_or("Review the two disk ideas first")?;
                world.remove_resource::<Session>();
                annie_creative::plan_cams(world, receipt, plan);
            }
            world.resource_mut::<Interaction>().reset();
            return Ok(json!({"local":true,"creative":action==Local::BuildCams}));
        }
        if action == Local::Pair {
            let session = world.resource::<Session>();
            let (topic, query) = world
                .get_resource::<Interaction>()
                .map(|i| (i.topic, i.query))
                .unwrap_or_default();
            let Some(Turn::Pair { review, .. }) = session.answers.turn(session.page, topic, query)
            else {
                return Err("Choose Last measure to review your picks".into());
            };
            let lip = match (session.page, topic, query) {
                (_, Some(Topic::Reply), Query::Size(Size::CoverStep, step)) => Some(step),
                (Local::UseSpacing, None, _) => session.answers.planes.map(|p| p.spacing),
                _ => None,
            };
            return measure::inspect_reading(world, engine, bridge, &receipt, review, lip);
        }
        if action == Local::BuildLinks {
            let session = world.resource::<Session>();
            let plan = session
                .answers
                .link
                .filter(|plan| {
                    matches!(session.page, Local::PlanLinks | Local::MatchBores)
                        && world
                            .get_resource::<Interaction>()
                            .is_some_and(|i| i.topic.is_none())
                        && if let Some(saved) = &session.answers.travel {
                            matches!(measure::fit_question(world, &receipt.owner,receipt.revision),
                                Some(measure::FitQuestion::Target(now)) if &now == saved
                                    && annie_creative::links::Plan::for_travel(&now) == Some(*plan))
                        } else {
                            annie_live::last_report(world, &receipt).is_some_and(
                                |(picks, report)| {
                                    measure::revisit(world, picks, report)
                                        == Some(measure::Revisit::Points)
                                        && report
                                            .distance
                                            .and_then(annie_creative::links::Plan::new)
                                            == Some(*plan)
                                },
                            )
                        }
                })
                .and_then(|plan| {
                    if session.page == Local::MatchBores {
                        session.answers.rim_plan().filter(|p| p.separate())
                    } else {
                        Some(plan)
                    }
                })
                .ok_or("Check the measurement again before building links")?;
            world.remove_resource::<Session>();
            world.resource_mut::<Interaction>().reset();
            annie_creative::plan_links(world, receipt, plan);
            return Ok(json!({"local":true,"creative":true}));
        }
        if action == Local::CompareShelves {
            let session = world.resource::<Session>();
            let current = world.resource::<Interaction>();
            if session
                .answers
                .turn(session.page, current.topic, current.query)
                != Some(Turn::CompareShelves)
            {
                return Err("Ask about Pocket or Atlas with the shelf selected.".into());
            }
            let mut current = world.resource_mut::<Interaction>();
            // Keep the selection review. Dropping it here makes the next
            // redraw treat this as a new pick and discard the question.
            current.job = None;
            current.status = "";
            current.page = 0;
            current.topic = Some(Topic::Reply);
            current.query = Query::WorkshopShelf(None);
            current.auto_read = true;
            return Ok(json!({"local":true,"open":true}));
        }
        if action == Local::BuildShelves {
            let plan = world
                .resource::<Session>()
                .answers
                .study
                .block
                .and_then(intent::Block::shelf_plan)
                .filter(|_| {
                    world.get_resource::<Interaction>().is_some_and(|i| {
                        matches!(
                            (i.topic, i.query),
                            (Some(Topic::Reply), Query::WorkshopShelf(None))
                        )
                    })
                })
                .ok_or("Pick the shelf and ask about both cupboards again.")?;
            world.remove_resource::<Session>();
            world.resource_mut::<Interaction>().reset();
            annie_creative::plan_shelves(world, receipt, plan);
            return Ok(json!({"local":true,"creative":true}));
        }
        if action == Local::BuildCovers {
            let session = world.resource::<Session>();
            let plan = session
                .answers
                .cover_plan()
                .filter(|_| {
                    session.page == Local::PlanCovers
                        && world
                            .get_resource::<Interaction>()
                            .is_some_and(|i| i.topic.is_none())
                })
                .ok_or("Review both cover ideas on this measurement first")?;
            world.remove_resource::<Session>();
            world.resource_mut::<Interaction>().reset();
            annie_creative::plan_covers(world, receipt, plan);
            return Ok(json!({"local":true,"creative":true}));
        }
        if action == Local::BuildCoupons {
            let session = world.resource::<Session>();
            let (topic, query) = world
                .get_resource::<Interaction>()
                .map(|i| (i.topic, i.query))
                .unwrap_or_default();
            let plan = match (topic, query) {
                (Some(Topic::Reply), Query::Size(Size::Coupon, pin)) => {
                    annie_creative::coupons::Plan::new(pin)
                }
                (None, _) if session.page == Local::PlanCoupon => {
                    session.answers.coupon.as_ref().and_then(|(_, plan)| *plan)
                }
                _ => None,
            }
            .ok_or("Check the pin diameter first")?;
            world.remove_resource::<Session>();
            world.resource_mut::<Interaction>().reset();
            annie_creative::plan_coupons(world, receipt, plan);
            return Ok(json!({"local":true,"creative":true}));
        }
        if action == Local::BuildPins {
            let session = world.resource::<Session>();
            let plan = session
                .pins
                .filter(|_| {
                    session.page == Local::PlanPins
                        && world
                            .get_resource::<Interaction>()
                            .is_some_and(|i| i.topic.is_none())
                })
                .ok_or("Compare the two pins first")?;
            world.remove_resource::<Session>();
            world.resource_mut::<Interaction>().reset();
            annie_creative::plan_pins(world, receipt, plan);
            return Ok(json!({"local":true,"creative":true}));
        }
        if matches!(action, Local::Pin | Local::PlanPins) {
            let session = world.resource::<Session>();
            let (topic, query) = world
                .get_resource::<Interaction>()
                .map(|i| (i.topic, i.query))
                .unwrap_or_default();
            let Query::Size(Size::Pin, pin) = query else {
                return Err("Ask about a pin diameter first".into());
            };
            if !matches!(
                session.answers.turn(session.page, topic, query),
                Some(Turn::Pin { .. })
            ) {
                return Err("Ask about this opening again".into());
            }
            if action == Local::PlanPins {
                let plan = session
                    .answers
                    .pins(query)
                    .ok_or("Choose a smaller pin and a hole with a visible wall")?;
                let mut s = world.resource_mut::<Session>();
                s.pins = Some(plan);
                s.page = Local::PlanPins;
                world.resource_mut::<Interaction>().reset();
                return Ok(json!({"local":true}));
            }
            let pick = session.answers.selection.clone().ok_or("Pick a rim")?;
            return measure::inspect_pin(world, engine, bridge, &receipt.owner, pick, pin);
        }
        if action == Local::Mass {
            let body = world
                .resource::<Session>()
                .answers
                .solid()
                .ok_or("Pick one body in Browser")?;
            let result = body_appearance::compare_pick(world, &receipt, body)?;
            world.remove_resource::<Session>();
            if let Some(mut state) = world.get_resource_mut::<Interaction>() {
                state.reset();
            }
            return Ok(result);
        }
        if action == Local::TryCut {
            let session = world.resource::<Session>();
            let (topic, query) = world
                .get_resource::<Interaction>()
                .map(|i| (i.topic, i.query))
                .unwrap_or_default();
            if !matches!(
                session.answers.turn(session.page, topic, query),
                Some(Turn::Trial(_))
            ) {
                return Err("Review the current section again".into());
            }
            let trial = session.answers.trial.ok_or("Review the section first")?;
            return bridge.with_native_document_receipt(engine, &receipt.owner, |current| {
                if current != receipt.revision {
                    return Err("The model changed. Check the section again.".into());
                }
                section_review::try_line(world, &receipt, trial)
            });
        }
        if action == Local::Trace {
            let answers = &world.resource::<Session>().answers;
            let reply = world
                .get_resource::<Interaction>()
                .filter(|i| i.topic == Some(Topic::Reply))
                .map(|i| i.query);
            let feature = match reply {
                None if world.resource::<Session>().page == Local::Profile => {
                    answers.rounds.as_ref().map(|r| r.step)
                }
                Some(Query::Lesson("cut_end")) => answers.cut_end.as_ref().map(|(id, _)| *id),
                Some(Query::Lesson("head_change")) => {
                    answers.head_change.as_ref().map(|(id, _)| *id)
                }
                Some(Query::Lesson("rim_step" | "measured_step")) => {
                    answers.rim_step.as_ref().map(|(id, _)| *id)
                }
                _ => answers.trace,
            }
            .ok_or("Choose a step in Design History")?;
            return history::trace_step(world, engine, bridge, receipt, feature);
        }
        if action == Local::Measure {
            let target = world
                .resource::<Session>()
                .answers
                .selection
                .clone()
                .ok_or("Select one face, edge or body")?;
            return measure::inspect(
                world,
                engine,
                bridge,
                &receipt.owner,
                target.body_id.0,
                target.target,
            );
        }
        if action == Local::Close {
            world.remove_resource::<Session>();
        } else {
            let page = intent::set(world, action)?;
            world.resource_mut::<Session>().page = page;
        }
    }
    if let Some(mut state) = world.get_resource_mut::<Interaction>() {
        state.reset()
    }
    Ok(json!({"local":true,"open":action!=Local::Close}))
}

#[cfg(test)]
mod tests {
    use super::*;
    use limo_cad_core::{Feature, FeatureId, FeatureKind};
    #[test]
    fn a_round_post_cannot_certify_a_fit_and_one_rim_cannot_certify_an_exit() {
        let ask = |opening: bool, q| {
            Circle {
                radius: 3.15,
                center: [0.; 3],
                normal: [0., 0., 1.],
                channel: opening.then_some(Channel::Exit(8.)),
            }
            .answer(1, parse(q))
            .text
            .title
        };
        for (q, key) in [
            ("Would a 6 mm pin fit?", "positive"),
            ("6.3 mm peg", "zero"),
            ("6.4 mm pin", "negative"),
            ("Is my diameter 3.15 mm?", "swap"),
            ("Is my radius 3.15 mm?", "right"),
            ("Why is Length so big?", "around"),
        ] {
            assert_eq!(ask(true, q), BOOK.cards[key].title, "{q}");
        }
        assert_eq!(ask(false, "6 mm pin"), BOOK.cards["unknown_bore"].title);
        assert_eq!(parse("What did I measure?"), Query::Lesson("last"));
        assert_eq!(parse("Which feature?"), Query::Lesson("history"));
        assert_eq!(parse("6 mm pin and 7 mm pin"), Query::Lesson("units"));
    }
    #[test]
    fn identical_rims_do_not_imply_the_same_path() {
        let answer = |channel, q| {
            Circle {
                radius: 4.15,
                center: [0.; 3],
                normal: [0., 0., 1.],
                channel,
            }
            .answer(1, parse(q))
            .text
        };
        let passage = "Does this hole go all the way through?";
        for (end, key) in [
            (Some(Channel::Exit(8.)), "exit"),
            (Some(Channel::Floor(8.0001)), "floor"),
            (None, "uncertain"),
        ] {
            let direct = answer(end, passage);
            assert_eq!(direct.title, BOOK.cards[key].title);
            assert!(!direct.observation.contains('{'));
            let sized = answer(end, "Would an 8 mm axle fit?");
            if end.is_some() {
                assert_eq!(sized.action, direct.observation);
                assert!(sized.observation.contains("0.15 mm"));
                assert_eq!(answer(end, "9 mm pin").title, BOOK.cards["negative"].title);
            } else {
                assert_eq!(sized.title, BOOK.cards["unknown_bore"].title);
            }
        }
    }
    #[test]
    fn distinguish_selected_suppressed_rolled_back_and_failed_steps() {
        let mut tree = FeatureTree {
            features: vec![
                Feature::new(FeatureId(1), "other", FeatureKind::Sketch),
                Feature::new(FeatureId(2), "custom", FeatureKind::Extrude),
            ],
            rollback_index: 2,
        };
        let check = |t: &FeatureTree, id, key: &str| {
            assert_eq!(history_answer(t, id).text.title, BOOK.cards[key].title)
        };
        check(&tree, None, "history");
        check(&tree, Some(1), "selected");
        tree.rollback_index = 1;
        check(&tree, None, "rollback");
        tree.features[1].suppressed = true;
        check(&tree, Some(2), "suppressed");
        tree.features[0].status = FeatureStatus::Error {
            message: "not a prompt".into(),
        };
        check(&tree, Some(2), "error");
    }
}
