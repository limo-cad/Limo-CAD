//! Try the same outside-to-outside reading against both printed callouts.
//! A trial belongs to the editor and never enters a drawing or its undo list.
use super::super::*;
use super::fields::limits::Limits;
use super::panel::button;
use super::runtime::{native, Command, Editor};
use limo_cad_interface::Field;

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
    let previous = e.widgets.entity("trial-diameter");
    let typing =
        previous.is_some_and(|entity| interface_shell::fields::has_uncommitted_edit(world, entity));
    let sample = if typing { "" } else { e.trial_diameter.trim() };
    let value = sample.parse::<f64>().ok().filter(|v| {
        v.is_finite()
            && *v >= 0.
            && sample.len() <= 15
            && sample.bytes().all(|b| b.is_ascii_digit() || b == b'.')
    });
    let title = format!("Trial diameter ({})", limits.unit);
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
        value: e.trial_diameter.clone(),
        read_only: false,
        selection: None,
    };
    e.widgets.panel(
        world,
        camera,
        "trial-underline",
        rect(124., 144., width - 134., 1.),
        theme.mute,
        45,
    );
    let field = e.widgets.button(
        world,
        camera,
        "trial-diameter",
        input,
        Some(&e.trial_diameter),
        native(e.serial, Command::TrialDiameter),
        rect(124., 116., width - 134., 28.),
        None,
        46,
    )?;
    if previous.is_none() {
        if let Some(stamp) = &e.stamp {
            interface_shell::fields::request_focus(world, field, &stamp.owner);
        }
    }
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
        if changed {
            "Find a difference"
        } else {
            "Try upper limit"
        },
        Command::TryExample,
        rect(16. + half, 148., half, 28.),
        false,
    )?;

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
    let row = if graph { 60. } else { 40. };
    for (i, label) in ["Sheet", "Draft"].into_iter().enumerate() {
        let [a, b] = limits.ranges[i];
        let places = |s: &str| s.split_once('.').map_or(0, |(_, tail)| tail.len());
        let precision = places(e.trial_diameter.trim()).max(limits.digits[i]);
        let difference = |amount: f64, side: &str| {
            let distance = limo_cad_occt::drawing_presentation::text::trim(amount, precision);
            if distance == "0" || distance.len() > 12 {
                format!("{side} limit")
            } else {
                format!("{distance} {} {side}", limits.unit)
            }
        };
        let result = match value {
            Some(x) if x < a => difference(a - x, "below"),
            Some(x) if x > b => difference(x - b, "above"),
            Some(x) if x == a || x == b => "on the limit".into(),
            Some(_) => "in range".into(),
            None => "diameter limits".into(),
        };
        let y = 181. + i as f32 * row;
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
        None if e.trial_diameter.trim().is_empty() => "Which rule will accept it?",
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
    let y = 181. + 2. * row;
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
