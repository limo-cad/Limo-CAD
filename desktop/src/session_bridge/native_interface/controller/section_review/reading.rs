//! Compare two actual probes in the same model coordinates. Keep only the
//! sampled intervals and the three field values needed to return to the line.
use super::*;
use limo_cad_occt::section_review::SectionSpan;
use std::{collections::BTreeMap, sync::LazyLock};
use workspace::DocumentReceipt;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Action {
    Toggle,
    Keep,
    Restore,
    Lower,
    Middle,
    Higher,
}

#[derive(Clone)]
pub(super) struct Line {
    request: SectionReviewRequest,
    bounds: [f64; 4],
    spans: Vec<SectionSpan>,
}

impl Line {
    fn from_report(r: &SectionReview) -> Option<Self> {
        if r.outcome != SectionOutcome::MaterialSection || !r.source_errors.is_empty() {
            return None;
        }
        r.request.probe_mm?;
        Some(Self {
            request: r.request.clone(),
            bounds: r.bounds_mm?,
            spans: r.probe_spans.clone(),
        })
    }

    fn position(&self) -> String {
        let [_, v, n] = self.request.plane.labels();
        format!(
            "{n} {}  ·  {v} {} mm",
            number(self.request.offset_mm),
            number(self.request.probe_mm.unwrap())
        )
    }

    fn lengths(&self) -> String {
        let u = self.request.plane.labels()[0];
        match self.spans.as_slice() {
            [] => format!("No material along {u} here"),
            [only] => format!("{u} ≈ {} mm of material", number(only.length_mm)),
            [a, b] => format!(
                "{u} ≈ {}  |  {} gap  |  {} mm",
                number(a.length_mm),
                number(b.start_mm - a.end_mm),
                number(b.length_mm)
            ),
            spans => format!(
                "{u} · {} spans, ≈ {} mm total",
                spans.len(),
                number(spans.iter().map(|s| s.length_mm).sum())
            ),
        }
    }
}

fn number(value: f64) -> String {
    if value.abs() >= 1e5 || (value != 0. && value.abs() < 0.001) {
        return format!("{value:.2e}");
    }
    format!("{value:.3}")
        .trim_end_matches('0')
        .trim_end_matches('.')
        .to_owned()
}

pub(super) struct Kept {
    line: Line,
    offset: String,
    probe: String,
    side: String,
}

#[derive(serde::Deserialize)]
struct Advice {
    title: String,
    guide: String,
    ask: String,
}

static GUIDE: LazyLock<BTreeMap<String, Advice>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("reading.json")).expect("section reading guide")
});

fn current(state: &State) -> Option<&SectionReview> {
    state.report.as_ref().filter(|_| state.report_current())
}

pub(super) fn probes(state: &State) -> Vec<native_viewport::section_view::Probe> {
    use native_viewport::section_view::Probe;
    let Some(now) = current(state).filter(|r| {
        state.comparing
            && r.outcome == SectionOutcome::MaterialSection
            && r.source_errors.is_empty()
    }) else {
        return Vec::new();
    };
    let (Some(at), Some([low, _, high, _])) = (now.request.probe_mm, now.bounds_mm) else {
        return Vec::new();
    };
    let mut probes = Vec::new();
    // A previous depth still belongs in the comparison bars, never on this cut.
    if let Some(old) = state.kept.as_ref().map(|k| &k.line) {
        if old.request.offset_mm == now.request.offset_mm && old.request.probe_mm != Some(at) {
            probes.push(Probe {
                at: old.request.probe_mm.unwrap(),
                width: high - low,
                spans: old.spans.clone(),
                kept: true,
            });
        }
    }
    probes.push(Probe {
        at,
        width: high - low,
        spans: now.probe_spans.clone(),
        kept: false,
    });
    probes
}

fn advice(state: &State) -> &'static Advice {
    let Some(report) = current(state) else {
        return &GUIDE[if state.finished_generation == Some(state.generation) {
            "invalid"
        } else {
            "waiting"
        }];
    };
    if !report.source_errors.is_empty() {
        return &GUIDE["failed"];
    }
    match report.outcome {
        SectionOutcome::NoIntersection => return &GUIDE["outside"],
        SectionOutcome::BoundaryContact => return &GUIDE["touch"],
        SectionOutcome::MaterialSection => {}
    }
    let q = &report.request;
    let Some(at) = q.probe_mm else {
        return &GUIDE["start"];
    };
    if report
        .bounds_mm
        .is_some_and(|[_, lower, _, upper]| at <= lower || at >= upper)
    {
        return &GUIDE["edge"];
    }
    let count = report.probe_spans.len();
    if let Some(kept) = &state.kept {
        let old = &kept.line;
        let moved = old.request.probe_mm != Some(at);
        let shifted = old.request.offset_mm != q.offset_mm;
        let flipped = old.request.keep_positive != q.keep_positive;
        let equal = report.probe_spans == old.spans;
        let key = match (moved, shifted, flipped) {
            (true, true, _) => "both",
            (_, true, _) => "depth",
            (false, false, true) if equal => "flip",
            (false, false, _) if !equal => "unexpected",
            (false, false, _) => "held",
            _ if count == 0 => "empty",
            _ if state.body.contains(',') => "union",
            _ if old.spans.is_empty() => "found",
            _ if count == 1 && old.spans.len() > 1 => "closed",
            _ if count > 1 && old.spans.len() == 1 => "opened",
            _ if equal => "same",
            _ if count == 2 && old.spans.len() == 2 => "chord",
            _ if count != old.spans.len() => "changed",
            _ => "shift",
        };
        return &GUIDE[key];
    }
    &GUIDE[match count {
        0 => "empty",
        _ if state.body.contains(',') => "union",
        1 => "one",
        2 => "two",
        _ => "many",
    }]
}

fn move_to(state: &State, action: Action) -> Option<f64> {
    let report = current(state)?;
    if report.outcome != SectionOutcome::MaterialSection || !report.source_errors.is_empty() {
        return None;
    }
    let [_, low, _, high] = report.bounds_mm?;
    let step = (high - low) / 10.;
    let at = report.request.probe_mm;
    let target = match action {
        Action::Middle => low.midpoint(high),
        Action::Lower => at? - step,
        Action::Higher => at? + step,
        _ => return None,
    };
    (target.is_finite() && step > 0. && Some(target) != at).then_some(target)
}

pub(super) fn act(state: &mut State, action: Action) -> Result<Value, String> {
    if action == Action::Toggle {
        state.comparing = !state.comparing;
        state.controls_generation = state.controls_generation.saturating_add(1);
        return Ok(json!({"comparing":state.comparing}));
    }
    if !state.comparing {
        return Err("Open Compare in Section Analysis".into());
    }
    match action {
        Action::Keep => {
            let line = current(state)
                .and_then(Line::from_report)
                .ok_or("Choose a probe on a current section first")?;
            state.kept = Some(Kept {
                line,
                offset: state.offset.clone(),
                probe: state.probe.clone(),
                side: state.side.clone(),
            });
        }
        Action::Restore => {
            let saved = state.kept.as_ref().ok_or("Keep a line first")?;
            let values = [
                saved.offset.clone(),
                saved.probe.clone(),
                saved.side.clone(),
            ];
            for (field, value) in [Field::Offset, Field::Probe, Field::Side]
                .into_iter()
                .zip(values)
            {
                state.set_value(field, value);
            }
        }
        _ => {
            let mm =
                move_to(state, action).ok_or("Wait for the section or check the cut position")?;
            state.set_value(Field::Probe, format!("{mm} mm"));
        }
    }
    Ok(json!({"handled":true}))
}

#[derive(Resource)]
pub(crate) struct LastCut {
    pub(super) receipt: DocumentReceipt,
    pub(crate) generation: u64,
    pub(crate) title: String,
    pub(crate) observation: String,
    pub(crate) action: String,
    single: Option<Line>,
}

impl LastCut {
    pub(crate) fn single_probe(&self) -> Option<(&SectionReviewRequest, &[SectionSpan])> {
        let line = self.single.as_ref()?;
        Some((&line.request, &line.spans))
    }
}

pub(crate) fn last_cut<'a>(world: &'a World, receipt: &DocumentReceipt) -> Option<&'a LastCut> {
    world
        .get_resource::<LastCut>()
        .filter(|cut| cut.receipt == *receipt)
}

#[derive(Clone, Copy)]
pub(crate) enum Trial {
    Depth(f64),
    Center(f64),
    OffCenter(f64),
}

pub(crate) fn try_line(
    world: &mut World,
    receipt: &DocumentReceipt,
    trial: Trial,
) -> Result<Value, String> {
    let line = last_cut(world, receipt)
        .and_then(|c| c.single.as_ref())
        .cloned()
        .ok_or("Take a new section of one body first")?;
    // Closing the panel drops the preview but retains the exact input strings,
    // including unit suffixes. Change one field and keep the others untouched.
    let mut state = world
        .get_resource_mut::<State>()
        .filter(|s| {
            !s.visible && s.owner.as_ref() == Some(&receipt.owner) && s.revision == receipt.revision
        })
        .ok_or("The section changed. Inspect the current part again.")?;
    let request = state.request(state.units)?;
    let saved = &line.request;
    if state.body.contains(',')
        || request.body_id != saved.body_id
        || request.plane != saved.plane
        || request.offset_mm != saved.offset_mm
        || request.probe_mm != saved.probe_mm
        || request.keep_positive != saved.keep_positive
    {
        return Err("Take a new probe reading before comparing".into());
    }
    let (field, mm) = match trial {
        Trial::Depth(value) => (Field::Offset, value),
        Trial::Center(value) | Trial::OffCenter(value) => (Field::Probe, value),
    };
    let value = format!("{mm} mm");
    coordinate(&value, state.units)?;
    state.reset_controls("Updating section…");
    state.kept = Some(Kept {
        line,
        offset: state.offset.clone(),
        probe: state.probe.clone(),
        side: state.side.clone(),
    });
    state.set_value(field, value);
    state.comparing = true;
    state.choosing_bodies = false;
    state.show_diagram = false;
    state.visible = true;
    world.remove_resource::<LastCut>();
    Ok(json!({"opened":true,"comparing":true}))
}

pub(super) fn remember(world: &mut World) {
    world.remove_resource::<LastCut>();
    if !annie_cloud::enabled(world) {
        return;
    }
    let state = world.resource::<State>();
    let Some(owner) = &state.owner else { return };
    if presentation::lesson_running(world, owner) {
        return;
    }
    let Some(line) = current(state).and_then(Line::from_report) else {
        return;
    };
    let note = advice(state);
    let describe = |line: &Line| {
        let [u, v, n] = line.request.plane.labels();
        let at = number(line.request.probe_mm.unwrap());
        let cut = number(line.request.offset_mm);
        let sizes = match line.spans.as_slice() {
            [] => "I found no material on that line".into(),
            [one] => format!(
                "I found one stretch of about {} mm along {u}",
                number(one.length_mm)
            ),
            [a, b] => format!(
                "along {u} I found about {} mm of material, {} mm of space, then {} mm of material",
                number(a.length_mm),
                number(b.start_mm - a.end_mm),
                number(b.length_mm)
            ),
            spans => format!("I found {} stretches of material along {u}", spans.len()),
        };
        format!("At {n} {cut} mm and {v} {at} mm, {sizes}.")
    };
    let mut observation = describe(&line);
    if let Some(kept) = &state.kept {
        if kept.line.request.offset_mm != line.request.offset_mm
            || kept.line.request.probe_mm != line.request.probe_mm
        {
            observation = format!(
                "Kept line. {} New line. {observation}",
                describe(&kept.line)
            );
        }
    }
    if state.body.contains(',') {
        observation.push_str(" Overlapping bodies count once.");
    }
    world.insert_resource(LastCut {
        receipt: DocumentReceipt {
            owner: owner.clone(),
            revision: state.revision,
        },
        generation: state.generation,
        single: (!state.body.contains(',')).then_some(line),
        title: note.title.clone(),
        observation,
        action: note.ask.clone(),
    });
}

pub(super) fn paint(
    world: &mut World,
    camera: Entity,
    state: &mut State,
    column: SectionColumn,
    h: f32,
) -> Result<(), String> {
    let SectionColumn { x, y, w } = column;
    let theme = native_viewport::ui::theme(world);
    let now = current(state).and_then(Line::from_report);
    let kept = state.kept.as_ref().map(|k| &k.line);
    let note = advice(state);
    let slim = h < 300.;
    let pitch = if slim { 45. } else { 54. };
    let mut top = y + 37.;
    let left = x + 12.;
    let width = w - 24.;
    let [_, v, _] = match state.plane.as_str() {
        "xy" => SectionPlane::Xy,
        "xz" => SectionPlane::Xz,
        _ => SectionPlane::Yz,
    }
    .labels();

    // The same origin and scale for both rows, even after moving the plane.
    let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
    for line in [kept, now.as_ref()].into_iter().flatten() {
        lo = lo.min(line.bounds[0]);
        hi = hi.max(line.bounds[2]);
    }
    for (slot, line, empty) in [
        ("Kept", kept, "Keep a line to compare it here."),
        ("Now", now.as_ref(), "Choose a line through the cut."),
    ] {
        if let Some(line) = line {
            state.widgets.text(
                world,
                camera,
                &format!("cut-at-{slot}"),
                chrome::rect(left, top, width, 16.),
                &format!("{slot}   {}", line.position()),
                11.,
                72,
            );
            let lengths = line.lengths();
            let size = if lengths.len() > 38 { 10. } else { 11. };
            state.widgets.text(
                world,
                camera,
                &format!("cut-mm-{slot}"),
                chrome::rect(left, top + 15., width, 16.),
                &lengths,
                size,
                72,
            );
            state.widgets.panel(
                world,
                camera,
                &format!("cut-track-{slot}"),
                chrome::rect(left, top + 32., width, 7.),
                theme.edge,
                71,
            );
            if hi > lo {
                let pos = |mm: f64| width * ((mm - lo) / (hi - lo)) as f32;
                for (i, span) in line.spans.iter().enumerate() {
                    let start = pos(span.start_mm);
                    state.widgets.panel(
                        world,
                        camera,
                        &format!("cut-solid-{slot}-{i}"),
                        chrome::rect(left + start, top + 32., pos(span.end_mm) - start, 7.),
                        if slot == "Kept" {
                            theme.ink
                        } else {
                            theme.accent
                        },
                        72,
                    );
                }
            }
        } else {
            state.widgets.colored_text(
                world,
                camera,
                &format!("cut-empty-{slot}"),
                chrome::rect(left, top + 9., width, 30.),
                empty,
                11.,
                72,
                theme.mute,
            );
        }
        top += pitch;
    }
    let bottom = y + h - 66.;
    state.widgets.text(
        world,
        camera,
        "cut-guide",
        chrome::rect(left, top, width, bottom - top - 3.),
        &note.guide.replace("{axis}", v),
        if h < 310. { 11. } else { 12. },
        72,
    );
    let third = (width - 12.) / 3.;
    let half = (width - 6.) / 2.;
    for (key, action, caption, label, start, row, size) in [
        (
            "lower",
            Action::Lower,
            format!("{v} −"),
            format!("Decrease probe {v} by a tenth of section height"),
            0.,
            bottom,
            third,
        ),
        (
            "mid",
            Action::Middle,
            format!("Mid {v}"),
            format!("Move probe to the middle of the section along {v}"),
            third + 6.,
            bottom,
            third,
        ),
        (
            "higher",
            Action::Higher,
            format!("{v} +"),
            format!("Increase probe {v} by a tenth of section height"),
            2. * (third + 6.),
            bottom,
            third,
        ),
        (
            "keep",
            Action::Keep,
            "Keep line".into(),
            "Keep current section and probe for comparison".into(),
            0.,
            bottom + 32.,
            half,
        ),
        (
            "restore",
            Action::Restore,
            "Restore".into(),
            "Restore kept section, probe and side".into(),
            half + 6.,
            bottom + 32.,
            half,
        ),
    ] {
        let mut button = control(&label);
        button.disabled = match action {
            Action::Keep => now.is_none(),
            Action::Restore => state.kept.is_none(),
            _ => move_to(state, action).is_none(),
        };
        state.widgets.button(
            world,
            camera,
            &format!("cut-{key}"),
            button,
            Some(&caption),
            NativeCommand::SectionReview(state.controls_generation, Command::Compare(action)),
            chrome::rect(left + start, row, size, 26.),
            None,
            72,
        )?;
    }
    Ok(())
}
