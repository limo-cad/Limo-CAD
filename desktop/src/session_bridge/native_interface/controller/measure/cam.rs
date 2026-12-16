//! Ideal translating flat follower, maintained contact and a fixed bore axis.
//! The diagram turns the measured disk in its own frame. No document edits.
use super::*;

#[path = "cam_foot.rs"]
pub(super) mod foot;

#[derive(Default)]
pub(super) struct Cam {
    step: u8,
    checked: bool,
    visited: u16,
    pub(super) foot_open: bool,
    foot: foot::Draft,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Action {
    Open,
    Start,
    Turn,
    High,
    Foot,
    Check,
    Back,
}

pub(super) fn eligible(state: &State) -> bool {
    state.rim.is_some_and(|r| r.disk_depth.is_some())
        && state.fit.is_none()
        && matches!(
            state.selections.as_slice(),
            [MeasurementSelection {
                target: MeasurementTarget::Face { .. },
                ..
            }]
        )
}

pub(super) fn act(state: &mut State, action: Action) -> Result<(), String> {
    if !eligible(state) {
        return Err("Select the flat end of one disk with a through hole".into());
    }
    match (action, &mut state.cam) {
        (Action::Open, None) => state.cam = Some(Cam::default()),
        (Action::Start, Some(cam)) => cam.step = 0,
        (Action::Turn, Some(cam)) => cam.step = cam.step % 8 + 1,
        (Action::High, Some(cam)) => cam.step = 4,
        (Action::Foot, Some(cam)) => cam.foot_open = true,
        (Action::Check, Some(cam)) => cam.checked = !cam.checked,
        (Action::Back, Some(_)) => state.cam = None,
        _ => return Err("Return to the current cam reading".into()),
    }
    if let Some(cam) = state.cam.as_mut() {
        cam.visited |= 1 << cam.step;
    }
    state.generation = state.generation.saturating_add(1);
    Ok(())
}

pub(super) fn caption(state: &State) -> Option<String> {
    if !eligible(state) {
        return None;
    }
    let cam = state.cam.as_ref()?;
    let r = state.rim?;
    let height = r.outer - r.offset * (cam.step as f64 * std::f64::consts::FRAC_PI_4).cos();
    let (now, status) = readings(state, cam, height, r.offset);
    Some(format!(
        "Fixed axle · Flat card in contact. {now}. {status}"
    ))
}

fn readings(state: &State, cam: &Cam, height: f64, offset: f64) -> (String, String) {
    let reading = |value| readout::format_value(value, 1, state.units, state);
    let status = if cam.checked {
        format!("Lift  {}", reading(2. * offset))
    } else if cam.step == 0 {
        "Predict the rise before turning.".into()
    } else if cam.step == 4 {
        "How far did the card rise?".into()
    } else if cam.step == 8 {
        "One turn. Back at the start?".into()
    } else {
        "Will the next turn raise the card?".into()
    };
    let now = format!(
        "{}°  ·  Above axle {}",
        cam.step as u16 * 45,
        reading(height)
    );
    (now, status)
}

pub(super) fn paint(
    world: &mut World,
    camera: Entity,
    state: &mut State,
    [x, y, w, h]: [f32; 4],
) -> Result<(), String> {
    if foot::active(state) {
        return foot::paint(world, camera, state, [x, y, w, h]);
    }
    let cam = state.cam.as_ref().ok_or("Open Cam lift")?;
    let r = state.rim.ok_or("Measure a disk first")?;
    let theme = native_viewport::ui::theme(world);
    let z = MEASURE_CONTENT;
    let angle = cam.step as f64 * std::f64::consts::FRAC_PI_4;
    let (sin, cos) = angle.sin_cos();
    let high = r.outer + r.offset;
    let height = r.outer - r.offset * cos;
    let compact = w < 294.;
    let foot = y + h - 74.;
    let top = y + 68.;
    let space = (foot - 60. - top).min(w - 26.).max(48.);
    let k = (space - 16.) / (2. * high) as f32;
    let pivot = Vec2::new(x + w * 0.5, top + space * 0.5 + 4.);
    let radial = Vec2::new(sin as f32, cos as f32);
    let center = pivot + radial * r.offset as f32 * k;
    let radius = r.outer as f32 * k;
    let bar_y = center.y - radius;
    state.widgets.text(
        world,
        camera,
        "lift-model",
        chrome::rect(x + 10., y + 41., w - 20., 21.),
        "Fixed axle · Flat card in contact",
        if compact { 11. } else { 13. },
        z,
    );
    let mut disk = |name: &str, at: Vec2, size: f32, color, layer| {
        state.widgets.panel(
            world,
            camera,
            name,
            Node {
                border_radius: BorderRadius::all(px(size)),
                ..chrome::rect(at.x - size, at.y - size, 2. * size, 2. * size)
            },
            color,
            z + layer,
        );
    };
    disk("lift-disk", center, radius, theme.accent, 0);
    disk(
        "lift-bore",
        pivot,
        r.inner as f32 * k,
        theme.panel.with_alpha(1.),
        1,
    );
    disk("lift-axle", pivot, 3., theme.ink, 2);
    // A mark on the thick side shows rotation even on a centered wheel.
    disk(
        "lift-mark",
        pivot + radial * (r.inner + 0.5 * r.opposite()) as f32 * k,
        (r.opposite() as f32 * k * 0.25).clamp(0.5, 3.),
        theme.panel,
        2,
    );
    state.widgets.panel(
        world,
        camera,
        "lift-card",
        chrome::rect(x + 12., bar_y - 6., w - 24., 6.),
        theme.ink,
        z + 1,
    );
    // Build the trace from visited positions, so a prediction remains possible.
    // The axle is the zero line. Do not exaggerate a small offset by rescaling.
    let trace_height = (foot - 60. - top - space).min(160.);
    if trace_height >= 100. {
        let start = y + 68. + space + (foot - 60. - top - space - trace_height) * 0.5;
        let scale = (trace_height - 56.) / high as f32;
        let base = start + trace_height - 24.;
        let pitch = (w - 32.) / 9.;
        state.widgets.text(
            world,
            camera,
            "trace-heading",
            chrome::rect(x + 12., start, w - 24., 24.),
            if cam.checked {
                "Height above axle · one turn"
            } else {
                "Turn by 45° to trace the height"
            },
            13.,
            z,
        );
        state.widgets.panel(
            world,
            camera,
            "trace-axis",
            chrome::rect(x + 12., base, w - 24., 1.),
            theme.mute,
            z,
        );
        for step in 0u8..=8 {
            let cx = x + 16. + pitch * (step as f32 + 0.5);
            if step % 4 == 0 {
                let left = (cx - 12.).clamp(x + 10., x + w - 44.);
                state.widgets.text(
                    world,
                    camera,
                    &format!("trace-degree-{step}"),
                    chrome::rect(left, base + 2., 36., 20.),
                    &format!("{}°", 45 * step as u16),
                    12.,
                    z,
                );
            }
            if step == 0 || cam.checked || cam.visited & (1 << step) != 0 {
                let height =
                    (r.outer - r.offset * (step as f64 * std::f64::consts::FRAC_PI_4).cos()) as f32
                        * scale;
                let color = if step == cam.step {
                    theme.accent
                } else {
                    theme.mute
                };
                state.widgets.panel(
                    world,
                    camera,
                    &format!("trace-{step}"),
                    chrome::rect(cx - pitch * 0.32, base - height, pitch * 0.64, height),
                    color,
                    z,
                );
                if step == cam.step {
                    state.widgets.panel(
                        world,
                        camera,
                        "trace-tip",
                        chrome::rect(cx - 3., base - height - 7., 6., 4.),
                        theme.ink,
                        z,
                    );
                }
            }
        }
    }
    let (now, status) = readings(state, cam, height, r.offset);
    for (key, yy, text) in [
        ("lift-height", foot - 56., now),
        ("lift-result", foot - 31., status),
    ] {
        state.widgets.text(
            world,
            camera,
            key,
            chrome::rect(x + 10., yy, w - 20., 28.),
            &text,
            if compact { 11. } else { 13. },
            z,
        );
    }
    let col = (w - 28.) / 3.;
    let check = if cam.checked {
        "Hide lift"
    } else {
        "Check lift"
    };
    for (act, label, caption, dx, dy, bw) in [
        (Action::Start, "Low point", "Low", 0., 0., col),
        (
            Action::Turn,
            "Turn cam 45 degrees",
            "+45°",
            col + 4.,
            0.,
            col,
        ),
        (Action::High, "High point", "High", 2. * (col + 4.), 0., col),
        (Action::Back, "Back to rim readings", "Back", 0., 34., col),
        (
            Action::Foot,
            "Check the width of the cam follower",
            "Foot",
            col + 4.,
            34.,
            col,
        ),
        (Action::Check, check, check, 2. * (col + 4.), 34., col),
    ] {
        let e = state.widgets.button(
            world,
            camera,
            &format!("lift-{act:?}"),
            InterfaceControl::button("solid/measure", label),
            Some(caption),
            NativeCommand::Measure(state.generation, Command::Cam(act)),
            Node {
                border: UiRect::all(px(1.)),
                border_radius: BorderRadius::all(px(5.)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..chrome::rect(x + 10. + dx, foot + dy, bw, 28.)
            },
            None,
            z,
        )?;
        interface_shell::caption_size(world, e, if compact { 11. } else { 13. });
    }
    Ok(())
}
