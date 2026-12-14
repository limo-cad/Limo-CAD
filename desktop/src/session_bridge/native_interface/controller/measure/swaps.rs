//! A swap changes one member of a fitting pair. The example reports and
//! the operator's observations are independent, even when revisiting a panel.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Action {
    Open,
    Back,
    Try(usize),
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
    setup: [String; 4],
    supervised: bool,
    results: [Option<bool>; 4],
    receipt: Option<String>,
}

const SETUP: [&str; 4] = ["Printer", "Material", "Setup", "Orientation"];
const PARTS: [&str; 4] = ["A in 1", "A in 2", "B in 1", "B in 2"];
// true means the cooled pin went through in this one trial.
const REPORTS: [[bool; 4]; 4] = [
    [false, false, true, true],
    [false, true, false, true],
    [false, true, true, true],
    [false, true, true, false],
];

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
    pub(super) fn summary(&self) -> String {
        if self.page == Page::Setup {
            return self.header();
        }
        format!("{}\n{}", self.header(), self.instruction())
    }

    pub(super) fn guide(&self) -> Option<&'static str> {
        match self.page {
            Page::Closed => None,
            Page::Practice => Some("measure_swaps"),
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
            Page::Practice => Page::Closed,
            Page::Setup | Page::Trials => Page::Practice,
        };
        true
    }

    fn story(&self) -> [Option<bool>; 4] {
        std::array::from_fn(|i| (i == 0 || self.revealed[i]).then_some(REPORTS[self.example][i]))
    }

    fn instruction(&self) -> &str {
        if self.page == Page::Practice {
            if let Some(i) = self.compare {
                return [
                    "Keep A. Compare the top row. Then follow guide 1 down. Do the clues agree?",
                    "Keep guide 2. Compare the right column. Then look at A with guide 1. Which part changed?",
                    "Keep B. Compare the bottom row. Then look up at A with the same guide. What changed?",
                    "Keep guide 2 and compare pins. Would you draw the same conclusion from just the bottom row?",
                ][i];
            }
        }
        match self.page {
            Page::Trials => self.receipt.as_deref().unwrap_or_else(|| {
                if self.results.iter().all(Option::is_none) {
                    "With an adult, tap each pair for Pass, Catch or blank. Stop at resistance."
                } else {pattern(self.results)}
            }),
            _ if self.story().iter().all(Option::is_some) => pattern(self.story()),
            _ if self.last==Some(3) && !self.revealed[1] && !self.revealed[2] =>
                "Both parts changed. Can you keep A or guide 1 and change only its partner?",
            _ if self.revealed[1] && !self.revealed[2] =>
                "Now keep guide 1 and change pins. Predict what B will do.",
            _ if self.revealed[2] && !self.revealed[1] =>
                "Now keep pin A and change guides. Predict what guide 2 will do.",
            _ if self.revealed[1] && self.revealed[2] =>
                "What should B do in guide 2 if your idea is right? Try to prove yourself wrong.",
            _ => "A catches in guide 1. Pick a swap. What would you expect if the pin is the problem?",
        }
    }

    fn ready(&self) -> bool {
        self.supervised && self.setup.iter().all(|s| !s.trim().is_empty())
    }

    fn header(&self) -> String {
        match self.page {
            Page::Practice => format!("Practice {} · invented results", self.example + 1),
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
    if !matches!(action, Action::Entry(_))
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
        }
        (Page::Practice, Action::Try(i @ 0..=3)) => {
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
    if page != b.page || matches!(action, Action::Next | Action::Try(_)) {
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
    widgets.text(
        world,
        camera,
        "swap-explain",
        row(
            165.,
            if practice && h >= 350. {
                h - 275.
            } else {
                h - 250.
            },
        ),
        b.instruction(),
        11.,
        MEASURE_CONTENT,
    );
    if practice {
        if h >= 350. && b.story().iter().all(Option::is_some) {
            widgets.text(
                world,
                camera,
                "swap-revisit",
                row(h - 109., 27.),
                "Tap a result to compare. Tap again to return.",
                10.5,
                MEASURE_CONTENT,
            );
        }
        button(
            world,
            widgets,
            Action::Next,
            "Try a different swap report",
            "Next case",
            bounds(10., h - 78., w - 20., 30.),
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
