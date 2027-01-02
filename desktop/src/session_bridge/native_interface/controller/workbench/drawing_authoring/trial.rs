//! Try the same outside-to-outside reading against both printed callouts.
//! A trial belongs to the editor and never enters a drawing or its undo list.
use super::super::*;
use super::fields::limits::Limits;
use super::panel::button;
use super::runtime::{native, Command, Editor};
use limo_cad_interface::Field;

/// These are different physical quantities. Never recycle a sample as
/// a mating limit, or treat a wheel as an opening without a choice.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Kind {
    #[default]
    Reading,
    Pin,
    Cover,
}

#[derive(Default)]
pub(super) struct Trial {
    pub kind: Kind,
    values: [String; 3],
}

impl Trial {
    pub fn set(&mut self, value: String) {
        self.values[self.kind as usize] = value;
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Mate {
    sheet: u64,
    annotation: u64,
    pub pin: bool,
    pub extremes: [f64; 2],
    pub size: f64,
    pub unit: &'static str,
}

fn diameter(text: &str, kind: Kind) -> Option<f64> {
    text.parse::<f64>().ok().filter(|v| {
        v.is_finite()
            && (*v > 0. || (*v == 0. && kind == Kind::Reading))
            && text.len() <= 15
            && text.bytes().all(|b| b.is_ascii_digit() || b == b'.')
    })
}

pub(crate) fn question(
    world: &World,
    owner: &super::DocumentContext,
    revision: u64,
) -> Option<Mate> {
    let e = world.get_resource::<Editor>()?;
    let stamp = e.stamp.as_ref()?;
    if !e.trying_size
        || stamp.owner != *owner
        || stamp.revision != revision
        || workspace(world) != Workspace::Drawing
    {
        return None;
    }
    let (key, pin) = match e.trial.kind {
        Kind::Reading => return None,
        Kind::Pin => ("trial-pin", true),
        Kind::Cover => ("trial-cover", false),
    };
    let state = world.get_resource::<Workbench>()?;
    let annotation = e.selected?;
    if state.unresolved().contains(&annotation)
        || e.widgets
            .entity(key)
            .is_some_and(|field| interface_shell::fields::has_uncommitted_edit(world, field))
    {
        return None;
    }
    let limits = e.radial_limits(state)?;
    Some(Mate {
        sheet: stamp.sheet_id,
        annotation,
        pin,
        extremes: limits.ranges.map(|ends| ends[usize::from(!pin)]),
        size: diameter(e.trial.values[e.trial.kind as usize].trim(), e.trial.kind)?,
        unit: limits.unit,
    })
}

pub(super) fn paint(
    world: &mut World,
    camera: Entity,
    e: &mut Editor,
    width: f32,
    bottom: f32,
    limits: &Limits,
) -> Result<(), String> {
    let theme = crate::native_viewport::ui::theme(world);
    let [saved, draft] = limits.ranges;
    let changed = saved != draft;
    let kind = e.trial.kind;
    let (key, name) = match kind {
        Kind::Reading => ("trial-diameter", "Trial diameter"),
        Kind::Pin => ("trial-pin", "Largest pin Ø"),
        Kind::Cover => ("trial-cover", "Min cover Ø"),
    };
    let current = &e.trial.values[kind as usize];
    let previous = e.widgets.entity(key);
    let typing =
        previous.is_some_and(|entity| interface_shell::fields::has_uncommitted_edit(world, entity));
    let sample = if typing { "" } else { current.trim() };
    let value = diameter(sample, kind);
    let title = format!("{name} ({})", limits.unit);
    e.widgets.text(
        world,
        camera,
        "trial-title",
        rect(10., 122., 116., 22.),
        &title,
        11.,
        45,
    );
    let mut input = InterfaceControl::button("drawing/annotation", title);
    input.field = Field::Text {
        value: current.clone(),
        read_only: false,
        selection: None,
    };
    e.widgets.panel(
        world,
        camera,
        "trial-underline",
        rect(124., 144., width - 168., 1.),
        theme.mute,
        45,
    );
    let field = e.widgets.button(
        world,
        camera,
        key,
        input,
        Some(current),
        native(e.serial, Command::TrialDiameter(kind)),
        rect(124., 116., width - 168., 28.),
        None,
        46,
    )?;
    if previous.is_none() {
        if let Some(stamp) = &e.stamp {
            interface_shell::fields::request_focus(world, field, &stamp.owner);
        }
    }
    let places = |s: &str| s.split_once('.').map_or(0, |(_, tail)| tail.len());
    let input_digits = if value.is_some() { places(sample) } else { 0 };
    let empty = current.trim().is_empty();
    e.widgets.button(
        world,
        camera,
        "trial-guide",
        InterfaceControl::button("drawing/annotation", "Help with the tightest pair"),
        Some(""),
        NativeCommand::File(files::FileCommand::ScriptPreview(
            files::TutorPreviewAction::panel_help("drawing_mates"),
        )),
        rect(width - 38., 116., 28., 28.),
        Some(Icon::Book),
        46,
    )?;
    let half = (width - 26.) / 2.;
    button(
        (world, camera, e),
        "annotation-try-size",
        "Back to label",
        Command::TrySize,
        rect(10., 148., half, 28.),
        false,
    )?;
    button(
        (world, camera, e),
        "trial-example",
        if kind != Kind::Reading {
            "Touch on sheet"
        } else if changed {
            "Find a difference"
        } else {
            "Try upper limit"
        },
        Command::TryExample,
        rect(16. + half, 148., half, 28.),
        false,
    )?;

    for (i, (target, label)) in [(Kind::Pin, "Try pin"), (Kind::Cover, "Try cover")]
        .into_iter()
        .enumerate()
    {
        let (choice, label) = if kind == target {
            (Kind::Reading, "Try reading")
        } else {
            (target, label)
        };
        button(
            (world, camera, e),
            if i == 0 {
                "trial-use-pin"
            } else {
                "trial-use-cover"
            },
            label,
            Command::TryMate(choice),
            rect(10. + i as f32 * (half + 6.), 180., half, 28.),
            false,
        )?;
    }

    // Same scale, including the trial mark. Reserve room for the exact
    // numbers and result first when the native window is short.
    let lo = saved[0].min(draft[0]).min(value.unwrap_or(saved[0]));
    let hi = saved[1].max(draft[1]).max(value.unwrap_or(saved[1]));
    let position = |n: f64| {
        if hi == lo {
            width / 2.
        } else {
            14. + (width - 28.) * ((n - lo) / (hi - lo)) as f32
        }
    };
    let graph = bottom >= 354.;
    let row = if graph { 60. } else { 34. };
    for (i, label) in ["Sheet", "Draft"].into_iter().enumerate() {
        let [a, b] = limits.ranges[i];
        let precision = input_digits.max(limits.digits[i]);
        let difference = |amount: f64, side: &str| {
            let distance = limo_cad_occt::drawing_presentation::text::trim(amount, precision);
            if distance == "0" || distance.len() > 12 {
                format!("{side} · see limits")
            } else {
                format!("{distance} {} {side}", limits.unit)
            }
        };
        let result = match value {
            Some(x) if kind != Kind::Reading => {
                // Diametral clearance in drawing units. Compare printed
                // endpoints directly so equality is never a positive gap.
                let gap = if kind == Kind::Pin { a - x } else { x - b };
                if gap > 0. {
                    difference(gap, "gap")
                } else if gap < 0. {
                    difference(-gap, "overlap")
                } else {
                    "touches".into()
                }
            }
            Some(x) if x < a => difference(a - x, "below"),
            Some(x) if x > b => difference(x - b, "above"),
            Some(x) if x == a || x == b => "on the limit".into(),
            Some(_) => "in range".into(),
            None if typing => "press Enter".into(),
            None if !empty => "check the size".into(),
            None if kind == Kind::Pin => "smallest hole".into(),
            None if kind == Kind::Cover => "largest outside Ø".into(),
            None => "diameter limits".into(),
        };
        let y = 211. + i as f32 * row;
        e.widgets.text(
            world,
            camera,
            &format!("trial-row-{i}"),
            rect(12., y, width - 24., 18.),
            &format!("{label}   ·   {result}"),
            12.,
            45,
        );
        e.widgets.text(
            world,
            camera,
            &format!("trial-range-{i}"),
            rect(12., y + 17., width - 24., 18.),
            &limits.labels[i],
            11.,
            45,
        );
        if graph {
            e.widgets.panel(
                world,
                camera,
                &format!("trial-track-{i}"),
                rect(14., y + 43., width - 28., 2.),
                theme.edge,
                45,
            );
            e.widgets.panel(
                world,
                camera,
                &format!("trial-band-{i}"),
                rect(
                    position(a),
                    y + 40.,
                    (position(b) - position(a)).max(2.),
                    8.,
                ),
                theme.accent,
                46,
            );
            if let Some(x) = value {
                e.widgets.panel(
                    world,
                    camera,
                    &format!("trial-mark-{i}"),
                    rect(position(x) - 1.5, y + 35., 3., 18.),
                    theme.ink,
                    47,
                );
            }
        }
    }
    let result = match value {
        None if typing => "Press Enter to check this size.",
        None if empty && kind == Kind::Pin => "Will the smallest hole clear it?",
        None if empty && kind == Kind::Cover => "Will the largest wheel clear it?",
        None if empty => "Which rule will accept it?",
        None if kind != Kind::Reading => "Enter a positive diameter.",
        Some(_) if kind == Kind::Pin => "Smallest hole minus largest pin",
        Some(_) if kind == Kind::Cover => "Cover opening minus largest outside Ø",
        None => "Enter a size like 6.48.",
        Some(x) => match (
            (saved[0]..=saved[1]).contains(&x),
            (draft[0]..=draft[1]).contains(&x),
        ) {
            (true, false) => "Only the sheet accepts it.",
            (false, true) => "Only the draft accepts it.",
            (true, true) => "Both accept this size.",
            (false, false) => "Neither accepts this size.",
        },
    };
    let y = 211. + 2. * row;
    if bottom < y + 19. {
        return Ok(());
    }
    e.widgets.text(
        world,
        camera,
        "trial-result",
        rect(12., y, width - 24., 19.),
        result,
        11.,
        45,
    );
    if bottom - y >= 67. {
        let hint = if !e.message.is_empty() {
            &e.message
        } else if kind == Kind::Pin {
            "Treat this circle as a hole. Compare\nwidths only. Check the real fit too."
        } else if kind == Kind::Cover {
            "Use the smallest opening in the lid.\nA gap across says nothing about tilt."
        } else if value.is_none() {
            "Enter a size across the circle.\nUse the drawing units. Press Enter."
        } else if value.is_some_and(|x| {
            (saved[0]..=saved[1]).contains(&x) != (draft[0]..=draft[1]).contains(&x)
        }) {
            "This size crosses one limit.\nWhich order would you choose?"
        } else if changed {
            "One size can hide a change. Try\nFind a difference to see where."
        } else {
            "Both ends match. Size alone cannot\ntell us whether parts will slide."
        };
        e.widgets.text(
            world,
            camera,
            "trial-hint",
            rect(12., y + 24., width - 24., 40.),
            hint,
            11.,
            45,
        );
    }
    Ok(())
}
