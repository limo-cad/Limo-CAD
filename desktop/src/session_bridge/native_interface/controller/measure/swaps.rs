//! A swap changes one member of a fitting pair. The example reports and
//! the operator's observations are independent, even when revisiting a panel.
use super::*;

#[path = "swap_ovals.rs"]
mod ovals;
#[path = "swap_widths.rs"]
mod widths;
pub(in super::super) use ovals::reading as oval_reading;
pub(in super::super::super) use ovals::Reading as Oval;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Action {
    Open,
    Back,
    Try(usize),
    Ideas,
    Sizes,
    Ovals,
    Shorten,
    Rotate,
    Tilt,
    Fences,
    Solve,
    UseSizes,
    Predict(Option<Guess>),
    Clue,
    Next,
    Setup,
    Review,
    Entry(usize),
    Adult,
    Observe,
    Save,
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum Page {
    #[default]
    Closed,
    Practice,
    Ideas,
    Sizes,
    Ovals,
    Setup,
    Review,
    Trials,
}

#[derive(Default)]
pub(super) struct Bench {
    page: Page,
    example: usize,
    revealed: [bool; 4],
    last: Option<usize>,
    compare: Option<usize>,
    guess: Option<Guess>,
    clue: bool,
    proposed: [String; 4],
    draft: [String; 4],
    oval: ovals::Trial,
    setup: [String; 4],
    supervised: bool,
    results: [Option<bool>; 4],
    receipt: Option<String>,
}

const SETUP: [&str; 4] = ["Printer", "Material", "Setup", "Orientation"];
const PARTS: [&str; 4] = ["A in 1", "A in 2", "B in 1", "B in 2"];
// Each report starts with one witnessed catch. A pass is true.
// Columns in reading order: A1, A2, B1, B2.
const REPORTS: [(usize, [bool; 4]); 7] = [
    (0, [false, false, true, true]),
    (0, [false, true, false, true]),
    (0, [false, true, true, true]),
    (0, [false, true, true, false]),
    (3, [true, false, true, false]),
    (3, [true, true, false, false]),
    (3, [false, false, false, false]),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Guess {
    Pin,
    Guide,
    Pair,
    Cross,
    Sizes([bool; 4], [bool; 4]),
}

impl Guess {
    const CHOICES: [Self; 4] = [Self::Pin, Self::Guide, Self::Pair, Self::Cross];

    fn predicts_pass(self, first: usize, i: usize) -> bool {
        match self {
            Self::Sizes(passes, _) => passes[i],
            Self::Pin => first / 2 != i / 2,
            Self::Guide => first % 2 != i % 2,
            Self::Pair => first != i,
            Self::Cross => (first / 2 == i / 2) != (first % 2 == i % 2),
        }
    }

    fn label(self, start: usize) -> String {
        match self {
            Self::Sizes(_, outside) => return widths::limits(outside),
            Self::Pin => ["Pin A only", "Pin B only"][start / 2],
            Self::Guide => ["Guide 1 only", "Guide 2 only"][start % 2],
            Self::Pair => ["A in 1 only", "A in 2 only", "B in 1 only", "B in 2 only"][start],
            Self::Cross => ["A1 and B2", "A2 and B1", "A2 and B1", "A1 and B2"][start],
        }
        .into()
    }
}

// The workbook compares two proposed rules. It never reads the practice
// answer key, the current report, or a physical trial.
pub(in super::super::super) fn swap_predictions(
    later: bool,
    index: usize,
) -> (&'static str, [bool; 2]) {
    let guesses = if later {
        [Guess::Pair, Guess::Cross]
    } else {
        [Guess::Pin, Guess::Guide]
    };
    let i = if index < PARTS.len() { index } else { 0 };
    (PARTS[i], guesses.map(|g| g.predicts_pass(0, i)))
}

// Keep the proposed pattern separate from the observations. An unopened
// square can guide a prediction, but its result cannot influence the choice.
pub(in super::super::super) struct Prediction {
    pub claim: String,
    pub sizes: bool,
    pub evidence: String,
    pub conflict: bool,
}

fn pattern(results: [Option<bool>; 4]) -> &'static str {
    let [Some(a), Some(b), Some(c), Some(d)] = results else {
        return "Keep one part. Change the other. Which result would change your mind?";
    };
    match [a,b,c,d] {
        [true,true,true,true] => "All four passed here. Would a fresh pair pass too? Check for wobble.",
        [false,false,false,false] => "All four caught. Check alignment, sizes and the shared setup. Try a known good pair.",
        [false,false,true,true] => "A caught in both. Check A at several heights. Is there a ridge?",
        [true,true,false,false] => "B caught in both. Compare B with A. Where do their widths differ?",
        [false,true,false,true] => "Both caught in guide 1. Check its entrance and the shape inside.",
        [true,false,true,false] => "Both caught in guide 2. Check its entrance and the shape inside.",
        [false,true,true,false] | [true,false,false,true] => "The catches cross. One size alone cannot explain that. Check alignment and repeat.",
        _ if [a,b,c,d].into_iter().filter(|v| *v).count()==1 => "Only one pair passed. Measure both parts of that pair before changing the drawing.",
        _ => "Only one pair caught. Each part worked with another partner. Check that combination again.",
    }
}

impl Bench {
    pub(super) fn summary(&self, study: &Study) -> String {
        if self.page == Page::Ovals {
            return self.oval.summary(study);
        }
        if self.page == Page::Sizes {
            let detail = study
                .gaps()
                .map_err(str::to_owned)
                .and_then(|limits| widths::Fit::read(&self.draft, &limits))
                .map_or_else(
                    |problem| problem,
                    |fit| {
                        let [a, b, c, d] = fit.gaps.map(number);
                        format!(
                            "Gaps in guides 1 and 2, mm\nPin A   {a}, {b}\nPin B   {c}, {d}\n{}",
                            widths::limits(fit.outside)
                        )
                    },
                );
            return format!("{}\n{detail}\n{}", self.header(), self.prompt());
        }
        if self.page == Page::Setup {
            return self.header();
        }
        format!("{}\n{}", self.header(), self.prompt())
    }

    pub(super) fn guide(&self) -> Option<&'static str> {
        match self.page {
            Page::Closed => None,
            Page::Practice | Page::Ideas => Some("measure_swaps"),
            Page::Sizes => Some("measure_sizes"),
            Page::Ovals => Some("measure_ovals"),
            Page::Setup | Page::Review | Page::Trials => Some("measure_trials"),
        }
    }

    pub(super) fn open(&self) -> bool {
        self.page != Page::Closed
    }

    pub(super) fn back(&mut self) -> bool {
        self.page = match self.page {
            Page::Closed => return false,
            Page::Review => Page::Trials,
            Page::Sizes | Page::Ovals => Page::Ideas,
            Page::Practice => Page::Closed,
            Page::Setup | Page::Trials | Page::Ideas => Page::Practice,
        };
        true
    }

    fn story(&self) -> [Option<bool>; 4] {
        let (start, report) = REPORTS[self.example];
        std::array::from_fn(|i| (i == start || self.revealed[i]).then_some(report[i]))
    }

    fn prediction(&self) -> Option<Prediction> {
        let guess = self.guess?;
        let start = REPORTS[self.example].0;
        let claim = guess.label(start);
        let sizes = matches!(guess, Guess::Sizes(..));
        let seen = self.story();
        let passes = |i| guess.predicts_pass(start, i);
        let verb = |p| if p { "pass" } else { "catch" };
        if let Some(i) = (0..4).find(|&i| seen[i] == Some(!passes(i))) {
            let expected = verb(passes(i));
            let observed = if passes(i) { "caught" } else { "passed" };
            return Some(Prediction {
                claim,
                sizes,
                evidence: format!("{} should {expected}. It {observed}.", PARTS[i]),
                conflict: true,
            });
        }
        // Try one change before two. Prefer a pair that distinguishes
        // this prediction from another one consistent with the same clues.
        let viable = |other: Guess| {
            (0..4).all(|i| seen[i].is_none_or(|p| other.predicts_pass(start, i) == p))
        };
        let mut open = [start ^ 1, start ^ 2, start ^ 3]
            .into_iter()
            .filter(|&i| seen[i].is_none());
        let next = open
            .clone()
            .find(|&i| {
                Guess::CHOICES
                    .into_iter()
                    .any(|g| viable(g) && g.predicts_pass(start, i) != passes(i))
            })
            .or_else(|| open.next());
        let evidence = if let Some(i) = next {
            format!(
                "{} should {}. What would surprise you?",
                PARTS[i],
                verb(passes(i))
            )
        } else {
            "All four agree. What could cause that pattern?".into()
        };
        Some(Prediction {
            claim,
            sizes,
            evidence,
            conflict: false,
        })
    }

    fn prompt(&self) -> String {
        if self.page == Page::Sizes {
            return "A pass needs a positive gap in this model.".into();
        }
        if self.page == Page::Ideas {
            return "All other pairs pass.".into();
        }
        if self.page == Page::Trials {
            return self.receipt.clone().unwrap_or_else(|| {
                if self.results.iter().all(Option::is_none) {
                    "With an adult, tap each pair for Pass, Catch or blank. Stop at resistance."
                        .into()
                } else {
                    pattern(self.results).into()
                }
            });
        }
        if let Some(i) = self.compare {
            return [
                "Keep A. Compare the top row. Then follow guide 1 down. Do the clues agree?",
                "Keep guide 2. Compare the right column. Then look at A with guide 1. Which part changed?",
                "Keep B. Compare the bottom row. Then look up at A with the same guide. What changed?",
                "Keep guide 2 and compare pins. Does the bottom row tell the same story?",
            ][i].into();
        }
        if self.clue {
            return pattern(self.story()).into();
        }
        if let Some(test) = self.prediction() {
            let again = if test.conflict {
                " Try another rule."
            } else {
                ""
            };
            return format!("{}\n{}{again}", test.claim, test.evidence);
        }
        let seen = self.story();
        let start = REPORTS[self.example].0;
        if self.last == Some(start ^ 3) && seen[start ^ 1].is_none() && seen[start ^ 2].is_none() {
            return "Both parts changed. Which one helped? Keep one still and swap its partner."
                .into();
        }
        if let Some(i) = [start ^ 1, start ^ 2, start ^ 3]
            .into_iter()
            .find(|&i| seen[i].is_none())
        {
            return format!(
                "{} caught. What do you predict for {}? Try a rule or pick a swap.",
                PARTS[start], PARTS[i]
            );
        }
        "Which part would you inspect first? Choose a rule or ask for a clue.".into()
    }

    fn ready(&self) -> bool {
        self.supervised && self.setup.iter().all(|s| !s.trim().is_empty())
    }

    fn header(&self) -> String {
        match self.page {
            Page::Practice => format!("Practice {} · invented results", self.example + 1),
            Page::Ideas => "Which pairs will catch?".into(),
            Page::Sizes => "Round sizes · Ø in mm".into(),
            Page::Ovals => "Oval model · mm".into(),
            Page::Trials => "Your trials · tap to change".into(),
            Page::Review => "Your setup · one batch".into(),
            _ => "Cooled parts · one setup".into(),
        }
    }

    fn report(&self, gaps: &Gaps, depth: f64, revision: u64) -> String {
        let [printer, material, setup, orientation] = self.setup.each_ref().map(|s| s.trim());
        let mut report=format!("Pin swaps · recorded by the user with adult supervision confirmed\nCAD revision {revision} · through hole {} mm deep\nHole and pin diameters, total gaps in mm\n{}\n{}\n{}\n\nPrinter    {printer}\nMaterial   {material}\nSetup      {setup}\nOrientation   {orientation}\n\n",number(depth),gaps.nominal.line("Nominal"),gaps.small.line("Tightest"),gaps.large.line("Loosest"));
        for (part, result) in PARTS.into_iter().zip(self.results) {
            let outcome = match result {
                Some(true) => "Passed",
                Some(false) => "Caught",
                None => "Unobserved",
            };
            report.push_str(&format!("{part}    {outcome}\n"));
        }
        report.push_str(&format!(
            "\nNext check    {}\nThese observations only describe the tried parts and setup.\n",
            pattern(self.results)
        ));
        report
    }

    fn save(&self, gaps: &Gaps, depth: f64, revision: u64) -> Result<String, String> {
        use std::{
            fs,
            io::Write,
            time::{SystemTime, UNIX_EPOCH},
        };
        let folder = crate::app_config::native_directory()?.join("fit-trials");
        fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
        let id = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|e| e.to_string())?
            .as_millis();
        let name = format!("trial-{id}.txt");
        let mut file = fs::File::create_new(folder.join(&name)).map_err(|e| e.to_string())?;
        file.write_all(self.report(gaps, depth, revision).as_bytes())
            .and_then(|()| file.sync_all())
            .map_err(|e| e.to_string())?;
        Ok(format!(
            "Saved in the app settings folder under fit-trials\n{name}"
        ))
    }
}

// Only the four visible results and geometric limits enter a local answer.
// Never include setup text, unopened practice cells, or a saved record.
pub(in super::super::super) struct Comparison {
    pub practice: bool,
    pub fixed: bool,
    pub prediction: Option<Prediction>,
    pub outcomes: [Option<bool>; 4],
    pub gaps: [f64; 3],
}

pub(in super::super) fn comparison(study: &Study) -> Option<Comparison> {
    let b = &study.bench;
    let outcomes = match b.page {
        Page::Practice => b.story(),
        Page::Trials => b.results,
        _ => return None,
    };
    let gaps = study.gaps().ok()?;
    Some(Comparison {
        practice: b.page == Page::Practice,
        fixed: gaps.fixed_sizes(),
        prediction: if b.page == Page::Practice {
            b.prediction()
        } else {
            None
        },
        outcomes,
        gaps: [gaps.nominal.gap(), gaps.small.gap(), gaps.large.gap()],
    })
}

pub(super) fn act(
    state: &mut State,
    action: Action,
    input: &ControlInput,
) -> Result<Value, String> {
    let study = state.fit.as_mut().ok_or("Open Pin gap first")?;
    let Target::One {
        path: Channel::Exit(depth),
        ..
    } = study.target
    else {
        return Err("Pick a through hole".into());
    };
    if !study.revealed {
        return Err("Check gaps first".into());
    }
    let gaps = study.gaps()?;
    let b = &mut study.bench;
    let page = b.page;
    if !matches!(action, Action::Entry(_) | Action::Shorten)
        && !crate::session_bridge::native_interface::is_activation(input)
    {
        return Err("Choose a swap control".into());
    }
    match (page, action) {
        (Page::Closed, Action::Open) => b.page = Page::Practice,
        (_, Action::Back) => {
            b.back();
        }
        (Page::Practice, Action::Next) => {
            b.example = (b.example + 1) % REPORTS.len();
            b.revealed = [false; 4];
            b.last = None;
            b.compare = None;
            b.guess = None;
            b.clue = false;
            b.proposed = default();
        }
        (Page::Practice, Action::Ideas) => b.page = Page::Ideas,
        (Page::Ideas, Action::Ovals) => b.page = Page::Ovals,
        (Page::Ovals, Action::Shorten) => {
            let ControlInput::SetValue(text) = input else {
                return Err("Enter the loss in mm.".into());
            };
            if text.len() > 32 || text.chars().any(char::is_control) {
                return Err("Use a short number in mm.".into());
            }
            b.oval.loss.clone_from(text);
            b.oval.checked = false;
        }
        (Page::Ovals, Action::Try(i @ 0..=3)) => b.oval.pair = i,
        (Page::Ovals, Action::Tilt) => {
            let tilted = &mut b.oval.tilted[b.oval.pair / 2];
            *tilted = !*tilted;
            b.oval.checked = false;
        }
        (Page::Ovals, Action::Rotate) => {
            let turned = &mut b.oval.turned[b.oval.pair / 2];
            *turned = !*turned;
            b.oval.checked = false;
        }
        (Page::Ovals, Action::Fences) if b.oval.checked && b.oval.tilted[b.oval.pair / 2] => {
            b.oval.fences = b.oval.fences.next();
        }
        (Page::Ovals, Action::Solve) => {
            b.oval.fences = ovals::Fences::Slant;
            b.oval.check(&gaps)?;
            b.oval.checked = true;
        }
        (Page::Ideas, Action::Sizes) => {
            b.draft.clone_from(&b.proposed);
            b.page = Page::Sizes;
        }
        (Page::Sizes, Action::Entry(i @ 0..=3)) => {
            let ControlInput::SetValue(text) = input else {
                return Err("Use a diameter field".into());
            };
            if text.len() > 64 || text.chars().any(char::is_control) {
                return Err("Use one short diameter in mm.".into());
            }
            b.draft[i].clone_from(text);
        }
        (Page::Ideas, Action::Predict(_)) | (Page::Sizes, Action::UseSizes) => {
            b.guess = if let Action::Predict(guess) = action {
                guess
            } else {
                let fit = widths::Fit::read(&b.draft, &gaps)?;
                b.proposed.clone_from(&b.draft);
                Some(Guess::Sizes(fit.passes(), fit.outside))
            };
            b.compare = None;
            b.clue = false;
            b.page = Page::Practice;
        }
        (Page::Practice, Action::Clue) if b.story().iter().all(Option::is_some) => {
            b.compare = None;
            b.clue = !b.clue;
        }
        (Page::Practice, Action::Try(i @ 0..=3)) => {
            b.clue = false;
            if b.story()[i].is_some() {
                b.compare = (b.compare != Some(i)).then_some(i);
            } else {
                b.revealed[i] = true;
                b.last = Some(i);
                b.compare = None;
            }
        }
        (Page::Practice | Page::Review, Action::Setup) => b.page = Page::Setup,
        (Page::Trials, Action::Review) => b.page = Page::Review,
        (Page::Setup, Action::Entry(i @ 0..=3)) => {
            let ControlInput::SetValue(text) = input else {
                return Err("Use the setup field".into());
            };
            if text.chars().any(char::is_control) || text.chars().count() > 100 {
                return Err("Use one line up to 100 characters".into());
            }
            if b.setup[i] != *text {
                b.setup[i].clone_from(text);
                b.results = [None; 4];
                b.receipt = None;
                b.supervised = false;
            }
        }
        (Page::Setup, Action::Adult) => b.supervised = !b.supervised,
        (Page::Setup, Action::Observe) if b.ready() => b.page = Page::Trials,
        (Page::Trials, Action::Try(i @ 0..=3)) if b.ready() => {
            b.results[i] = match b.results[i] {
                None => Some(true),
                Some(true) => Some(false),
                Some(false) => None,
            };
            b.receipt = None;
        }
        (Page::Trials, Action::Save)
            if b.ready() && b.results.iter().any(Option::is_some) && b.receipt.is_none() =>
        {
            let revision = state.revision;
            b.receipt = Some(b.save(&gaps, depth, revision)?);
            return Ok(json!({"saved":true,"model_changed":false}));
        }
        _ => return Err("Go back to Pin gap and check the current pair".into()),
    }
    if page != b.page
        || matches!(
            action,
            Action::Next
                | Action::Try(_)
                | Action::Clue
                | Action::Rotate
                | Action::Tilt
                | Action::Fences
                | Action::Solve
        )
    {
        state.generation = state.generation.saturating_add(1);
    }
    Ok(json!({"handled":true,"read_only":true}))
}

pub(super) fn paint(
    world: &mut World,
    camera: Entity,
    state: &mut State,
    [x, y, w, h]: [f32; 4],
) -> Result<(), String> {
    let study = state.fit.as_ref().ok_or("Open Pin gap")?;
    let b = &study.bench;
    if b.page == Page::Ovals {
        return ovals::paint(world, camera, state, [x, y, w, h]);
    }
    let generation = state.generation;
    let widgets = &mut state.widgets;
    let row = |top, height| chrome::rect(x + 10., y + top, w - 20., height);
    let bounds = |left, top, width, height| Node {
        border: UiRect::all(px(1.)),
        border_radius: BorderRadius::all(px(5.)),
        ..chrome::rect(x + left, y + top, width, height)
    };
    let half = (w - 26.) * 0.5;
    let button = |world: &mut World,
                  widgets: &mut chrome::Widgets,
                  act: Action,
                  label: &str,
                  caption: &str,
                  rect: Node,
                  enabled: bool|
     -> Result<(), String> {
        let mut control = InterfaceControl::button("solid/measure", label);
        control.disabled = !enabled;
        if act == Action::Adult {
            control.selected = Some(b.supervised);
        } else if let Action::Predict(Some(guess)) = act {
            control.selected = Some(b.guess == Some(guess));
        } else if let Action::Try(i) = act {
            if b.page == Page::Practice && b.story()[i].is_some() {
                control.selected = Some(b.compare == Some(i));
            }
        }
        let e = widgets.button(
            world,
            camera,
            &format!("pin-swaps-{act:?}"),
            control,
            Some(caption),
            NativeCommand::Measure(generation, Command::Swap(act)),
            rect,
            None,
            MEASURE_CONTENT,
        )?;
        interface_shell::caption_size(world, e, if w < 285. { 11. } else { 12. });
        Ok(())
    };
    widgets.text(
        world,
        camera,
        "swap-head",
        row(40., 20.),
        &b.header(),
        12.,
        MEASURE_CONTENT,
    );
    let back = match b.page {
        Page::Practice => "Pin gap",
        Page::Review => "My trials",
        Page::Sizes => "Rules",
        _ => "Practice",
    };
    button(
        world,
        widgets,
        Action::Back,
        &format!("Return to {back}"),
        back,
        bounds(10., h - 39., half, 28.),
        true,
    )?;
    if b.page == Page::Review {
        let pitch = (h - 104.) / 4.;
        for (i, label) in SETUP.iter().enumerate() {
            let top = 60. + pitch * i as f32;
            let value = format!("{label} · {}", b.setup[i].trim());
            widgets.text(
                world,
                camera,
                &format!("swap-full-{i}"),
                row(top, pitch - 2.),
                &value,
                10.5,
                MEASURE_CONTENT,
            );
        }
        button(
            world,
            widgets,
            Action::Setup,
            "Edit trial setup",
            "Edit setup",
            bounds(16. + half, h - 39., half, 28.),
            true,
        )?;
        return Ok(());
    }
    if b.page == Page::Setup {
        let note = if b.results.iter().any(Option::is_some) {
            "An edit clears prior results."
        } else {
            "Use two pins and two guides."
        };
        widgets.text(
            world,
            camera,
            "swap-explain",
            row(58., 18.),
            note,
            10.5,
            MEASURE_CONTENT,
        );
        let pitch = (h - 150.) / 4.;
        for (i, label) in SETUP.iter().enumerate() {
            let top = 76. + i as f32 * pitch;
            let prompt = [
                "Printer",
                "Material",
                "Setup · nozzle and layer height",
                "Orientation · pin and guide",
            ][i];
            widgets.text(
                world,
                camera,
                &format!("swap-label-{i}"),
                row(top, 15.),
                prompt,
                10.5,
                MEASURE_CONTENT,
            );
            let mut c = InterfaceControl::button("solid/measure", format!("Fit trial {label}"));
            c.field = ControlField::Text {
                value: b.setup[i].clone(),
                read_only: false,
                selection: None,
            };
            c.owned_keys = vec![KeyChord::plain("Escape")];
            widgets.button(
                world,
                camera,
                &format!("trial-input-{i}"),
                c,
                None,
                NativeCommand::Measure(generation, Command::Swap(Action::Entry(i))),
                bounds(10., top + 15., w - 20., (pitch - 19.).min(29.)),
                None,
                MEASURE_CONTENT,
            )?;
        }
        button(
            world,
            widgets,
            Action::Adult,
            "Confirm adult supervision and cooled parts",
            if b.supervised {
                "Adult present · cooled ✓"
            } else {
                "Adult present · parts cool?"
            },
            bounds(10., h - 73., w - 20., 28.),
            true,
        )?;
        button(
            world,
            widgets,
            Action::Observe,
            "Open my fit trials",
            "My trials",
            bounds(16. + half, h - 39., half, 28.),
            b.ready(),
        )?;
        return Ok(());
    }
    if b.page == Page::Sizes {
        let g = study.gaps()?;
        let fit = widths::Fit::read(&b.draft, &g);
        let pitch = ((h - 201.) / 4.).min(35.);
        widgets.text(
            world,
            camera,
            "swap-model-start",
            row(60., 34.),
            "Blank keeps the size at left. A pass needs a positive gap.",
            10.5,
            MEASURE_CONTENT,
        );
        for (i, label) in widths::LABELS.iter().enumerate() {
            let top = 94. + pitch * i as f32;
            let start = if i < 2 { g.nominal.pin } else { g.nominal.hole };
            let title = format!("{label}  {}", number(start));
            widgets.text(
                world,
                camera,
                &format!("swap-size-label-{i}"),
                chrome::rect(x + 10., y + top + 4., 96., pitch - 5.),
                &title,
                10.5,
                MEASURE_CONTENT,
            );
            let mut c = InterfaceControl::button(
                "solid/measure",
                format!("Practice diameter for {label} in millimeters"),
            );
            c.field = ControlField::Text {
                value: b.draft[i].clone(),
                read_only: false,
                selection: None,
            };
            c.owned_keys = vec![KeyChord::plain("Escape")];
            widgets.button(
                world,
                camera,
                &format!("swap-size-{i}"),
                c,
                None,
                NativeCommand::Measure(generation, Command::Swap(Action::Entry(i))),
                bounds(108., top, w - 118., pitch - 3.),
                None,
                MEASURE_CONTENT,
            )?;
        }
        let end = 96. + pitch * 4.;
        match &fit {
            Ok(fit) => {
                let step = ((h - end - 42.) / 4.).min(18.);
                let col = (w - 67.) * 0.5;
                let [a, b, c, d] = fit.gaps.map(number);
                let rows = [
                    ["Gap mm", "Guide 1", "Guide 2"],
                    ["Pin A", &a, &b],
                    ["Pin B", &c, &d],
                ];
                for (i, values) in rows.iter().enumerate() {
                    for (j, text) in values.iter().enumerate() {
                        let left = if j == 0 {
                            10.
                        } else {
                            57. + col * (j - 1) as f32
                        };
                        let width = if j == 0 { 46. } else { col - 1. };
                        let size = if text.len() > 10 { 9. } else { 10.5 };
                        widgets.text(
                            world,
                            camera,
                            &format!("swap-gap-{i}-{j}"),
                            chrome::rect(x + left, y + end + step * i as f32, width, step),
                            text,
                            size,
                            MEASURE_CONTENT,
                        );
                    }
                }
                widgets.text(
                    world,
                    camera,
                    "swap-model-limits",
                    row(end + 3. * step, step),
                    &widths::limits(fit.outside),
                    10.5,
                    MEASURE_CONTENT,
                );
            }
            Err(problem) => {
                widgets.text(
                    world,
                    camera,
                    "swap-size-error",
                    row(end, h - end - 42.),
                    problem,
                    10.5,
                    MEASURE_CONTENT,
                );
            }
        }
        button(
            world,
            widgets,
            Action::UseSizes,
            "Test these diameters against the open pairs",
            "Test sizes",
            bounds(16. + half, h - 39., half, 28.),
            fit.is_ok(),
        )?;
        return Ok(());
    }
    if b.page == Page::Ideas {
        let start = REPORTS[b.example].0;
        widgets.text(
            world,
            camera,
            "swap-start",
            row(61., 33.),
            &format!(
                "{} caught. Every pair you leave out should pass.",
                PARTS[start]
            ),
            10.5,
            MEASURE_CONTENT,
        );
        let pitch = ((h - 182.) / 4.).min(41.);
        for (i, guess) in Guess::CHOICES.into_iter().enumerate() {
            let caption = match guess {
                Guess::Sizes(..) => continue,
                Guess::Pin => format!("Pin {} in both guides", ["A", "B"][start / 2]),
                Guess::Guide => format!("Both pins in guide {}", 1 + start % 2),
                Guess::Pair => guess.label(start),
                Guess::Cross => format!("{} and {}", PARTS[start], PARTS[start ^ 3]),
            };
            button(
                world,
                widgets,
                Action::Predict(Some(guess)),
                &format!("Predict catches · {caption}"),
                &caption,
                bounds(10., 96. + pitch * i as f32, w - 20., pitch - 4.),
                true,
            )?;
        }
        button(
            world,
            widgets,
            Action::Predict(None),
            "Try my own idea without a preset rule",
            "My own idea",
            bounds(10., h - 78., half, 30.),
            true,
        )?;
        button(
            world,
            widgets,
            Action::Sizes,
            "Try two pin and guide diameters",
            "Try sizes",
            bounds(16. + half, h - 78., half, 30.),
            true,
        )?;
        button(
            world,
            widgets,
            Action::Ovals,
            "Try oval pins and guides",
            "Try ovals",
            bounds(16. + half, h - 39., half, 28.),
            true,
        )?;
        return Ok(());
    }
    let practice = b.page == Page::Practice;
    let g = study.gaps()?;
    let result = g.nominal.line("CAD");
    let line = format!("{result} mm across");
    widgets.text(
        world,
        camera,
        "swap-dim",
        row(60., 30.),
        &line,
        10.5,
        MEASURE_CONTENT,
    );
    let cells = if practice { b.story() } else { b.results };
    for (i, (part, result)) in PARTS.into_iter().zip(cells).enumerate() {
        let value = match result {
            Some(true) => "Pass",
            Some(false) => "Catch",
            None if practice => "?",
            None => "–",
        };
        let short = format!("{part} · {value}");
        let label = if practice {
            if result.is_some() {
                format!("Compare pin {part} · {value}")
            } else {
                format!("Try pin {part} · {value}")
            }
        } else {
            format!("Record pin {part} · {value}")
        };
        button(
            world,
            widgets,
            Action::Try(i),
            &label,
            &short,
            bounds(
                10. + (i % 2) as f32 * (half + 6.),
                90. + (i / 2) as f32 * 36.,
                half,
                32.,
            ),
            true,
        )?;
    }
    let complete = practice && cells.iter().all(Option::is_some);
    widgets.text(
        world,
        camera,
        "swap-explain",
        row(165., if complete { h - 275. } else { h - 250. }),
        &b.prompt(),
        11.,
        MEASURE_CONTENT,
    );
    if practice {
        if complete {
            button(
                world,
                widgets,
                Action::Clue,
                if b.clue {
                    "Return to my prediction"
                } else {
                    "Show a clue about the pattern"
                },
                if b.clue { "Back to mine" } else { "One clue" },
                bounds(10., h - 111., w - 20., 28.),
                true,
            )?;
        }
        button(
            world,
            widgets,
            Action::Ideas,
            "Try a rule for which pairs catch",
            if b.guess.is_some() {
                "Change rule"
            } else {
                "Try a rule"
            },
            bounds(10., h - 78., half, 30.),
            true,
        )?;
        button(
            world,
            widgets,
            Action::Next,
            "Try a different swap report",
            "Next case",
            bounds(16. + half, h - 78., half, 30.),
            true,
        )?;
        button(
            world,
            widgets,
            Action::Setup,
            "Set up my fit trials",
            "Real parts",
            bounds(16. + half, h - 39., half, 28.),
            true,
        )?;
    } else {
        button(
            world,
            widgets,
            Action::Review,
            "Review trial setup",
            "Review setup",
            bounds(10., h - 78., w - 20., 30.),
            true,
        )?;
        button(
            world,
            widgets,
            Action::Save,
            "Save fit trials in the local app settings folder",
            "Save locally",
            bounds(16. + half, h - 39., half, 28.),
            b.ready() && cells.iter().any(Option::is_some) && b.receipt.is_none(),
        )?;
    }
    Ok(())
}
