//! Compare a radial bore move with the measured disk. The hole and outside
//! diameters, the translating foot and its guide stay fixed. This is a
//! section calculation. Only Design History can make a feature edit.
use super::*;

#[derive(Default)]
pub(super) struct Trial {
    text: String,
    checked: bool,
}

#[derive(Clone, Copy)]
pub(crate) struct Offer {
    pub offset: f64,
    pub wall: f64,
    pub margin: f64,
}

impl Offer {
    fn at(r: passage::Rim, [width, shift]: [f64; 2], offset: f64) -> Self {
        Self {
            offset,
            wall: r.outer - r.inner - offset,
            margin: 0.5 * width - shift.abs() - offset,
        }
    }
    pub fn result(self) -> &'static str {
        if self.wall <= EPS {
            "bore_break"
        } else if self.margin < -EPS {
            "bore_past"
        } else if self.margin <= EPS {
            "bore_edge"
        } else {
            "bore_flat"
        }
    }
    fn line(self) -> String {
        let n = fit::number;
        if self.wall <= EPS {
            return if self.wall < -EPS {
                format!("Past rim by {} mm", n(-self.wall))
            } else {
                "Hole touches the rim".into()
            };
        }
        let top = if self.margin < -EPS {
            format!("Top past end by {} mm", n(-self.margin))
        } else if self.margin <= EPS {
            "Top reaches an end".to_owned()
        } else {
            format!("{} mm to spare on the flat", n(self.margin))
        };
        format!(
            "Wall {} mm · Card rise {} mm\n{top}",
            n(self.wall),
            n(2. * self.offset)
        )
    }
}

pub(in super::super::super) fn active(state: &State) -> bool {
    super::active(state) && state.cam.as_ref().is_some_and(|c| c.foot.trial.is_some())
}

pub(in super::super::super) fn checked(state: &State) -> bool {
    state
        .cam
        .as_ref()
        .and_then(|c| c.foot.trial.as_ref())
        .is_some_and(|b| b.checked)
}

pub(in super::super::super) fn comparison(state: &State) -> Option<[Offer; 2]> {
    if !active(state) || !checked(state) {
        return None;
    }
    let r = state.rim?;
    let d = &state.cam.as_ref()?.foot;
    let sizes = d.sizes()?;
    let offer = |offset| Offer::at(r, sizes, offset);
    Some([
        offer(r.offset),
        offer(fit::dimension(&d.trial.as_ref()?.text)?),
    ])
}

pub(in super::super::super) fn leave(cam: &mut Cam) -> bool {
    cam.foot.trial.take().is_some()
}

pub(super) fn act(
    trial: &mut Trial,
    action: Action,
    input: &ControlInput,
) -> Result<Value, String> {
    if action == Action::Offset {
        if let ControlInput::SetValue(value) = input {
            if trial.text != *value {
                trial.text.clone_from(value);
                trial.checked = false;
            }
            return Ok(json!({"handled":true,"read_only":true}));
        }
        if !matches!(input,ControlInput::Key(k) if k==&KeyChord::plain("Enter")) {
            return Ok(json!({"handled":false}));
        }
    } else if action != Action::Compare
        || !crate::session_bridge::native_interface::is_activation(input)
    {
        return Err("Compare a bore position or go Back".into());
    }
    fit::dimension(&trial.text).ok_or("Enter the distance from disk center in millimeters")?;
    trial.checked = true;
    Ok(json!({"handled":true,"read_only":true}))
}

fn lines(state: &State) -> Option<[String; 3]> {
    let r = state.rim?;
    let d = &state.cam.as_ref()?.foot;
    let now = Offer::at(r, d.sizes()?, r.offset);
    let current = format!("Now · Offset {} mm\n{}", fit::number(r.offset), now.line());
    let (trial, note) = if let Some([_, next]) = comparison(state) {
        let tip = if next.wall <= EPS {
            "Keep the hole inside the rim. Try a smaller offset."
        } else if next.margin.abs() <= EPS {
            "Just at the edge. How much play does the guide allow?"
        } else if next.margin < -EPS {
            "The wide card can hide a corner push. Move the guide or widen the foot."
        } else if next.offset < now.offset - EPS {
            "The wall gains what the offset loses. Is there still enough rise?"
        } else if next.offset > now.offset + EPS {
            "More rise costs wall thickness. Will the guide still clear the stop?"
        } else {
            "Same distance, same rise. Try a different offset."
        };
        (
            format!(
                "Trial · Offset {} mm\n{}",
                fit::number(next.offset),
                next.line()
            ),
            tip,
        )
    } else if fit::dimension(&d.trial.as_ref()?.text).is_none() {
        (
            "Use zero or a positive distance from the disk center.".to_owned(),
            "Keep the same foot and guide. Which way will the wall change?",
        )
    } else {
        (
            "Compare before editing.".to_owned(),
            "Will the top stay on the flat? Predict the rise of a wide card.",
        )
    };
    Some([current, trial, note.into()])
}

pub(super) fn caption(state: &State) -> Option<String> {
    Some(format!(
        "Cam bore · Read only\n{}",
        lines(state)?.join("\n")
    ))
}

// Section along the line through both centers. Both strips use the same
// outside diameter, with the bore toward the right. Skip a trial beyond the rim.
fn section(
    world: &mut World,
    camera: Entity,
    state: &mut State,
    [x, y, w]: [f32; 3],
    which: &str,
    offset: f64,
) {
    let Some(r) = state.rim else { return };
    let theme = native_viewport::ui::theme(world);
    let at = |u: f64| w * (0.5 + 0.5 * u / r.outer).clamp(0., 1.) as f32;
    let a = at(offset - r.inner);
    let b = at(offset + r.inner);
    for (side, dx, length) in [("far", 0., a), ("near", b, w - b)] {
        if length > 0. {
            state.widgets.panel(
                world,
                camera,
                &format!("bore-{which}-{side}"),
                chrome::rect(x + dx, y, length, 6.),
                theme.accent,
                MEASURE_CONTENT,
            );
        }
    }
    if offset <= r.outer {
        state.widgets.panel(
            world,
            camera,
            &format!("bore-{which}-axis"),
            chrome::rect(x + at(offset) - 1., y - 2., 2., 10.),
            theme.ink,
            MEASURE_CONTENT + 1,
        );
    }
}

pub(super) fn paint(
    world: &mut World,
    camera: Entity,
    state: &mut State,
    [x, y, w, h]: [f32; 4],
) -> Result<(), String> {
    let z = MEASURE_CONTENT;
    let size = if w < 252. || h < 305. { 11. } else { 12. };
    let inner = w - 20.;
    let generation = state.generation;
    let cmd = |a| NativeCommand::Measure(generation, Command::Foot(a));
    let node = |dx, dy, width| Node {
        border: UiRect::all(px(1.)),
        border_radius: BorderRadius::all(px(5.)),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..chrome::rect(x + 10. + dx, y + dy, width, 26.)
    };
    let trial = state
        .cam
        .as_ref()
        .and_then(|c| c.foot.trial.as_ref())
        .ok_or("Open Bore first")?;
    let valid = fit::dimension(&trial.text).is_some();
    let label = "Trial distance from disk center in millimeters";
    let mut control = InterfaceControl::button("solid/measure", label);
    control.field = ControlField::Text {
        value: trial.text.clone(),
        read_only: false,
        selection: None,
    };
    control.owned_keys = vec![KeyChord::plain("Enter"), KeyChord::plain("Escape")];
    state.widgets.text(
        world,
        camera,
        "bore-size",
        chrome::rect(x + 10., y + 45., 83., 20.),
        "Offset (mm)",
        size,
        z,
    );
    state.widgets.button(
        world,
        camera,
        label,
        control,
        None,
        cmd(Action::Offset),
        Node {
            padding: UiRect::axes(px(5.), px(3.)),
            ..node(84., 40., inner - 84.)
        },
        None,
        z,
    )?;
    let [now, proposal, note] = lines(state).ok_or("Check the foot first")?;
    let end = h - 36.;
    let row = ((end - 73.) * 0.36).min(78.);
    for (name, line, dy, height) in [
        ("now", now, 73., row),
        ("trial", proposal, 73. + row, row),
        ("tip", note, 73. + 2. * row, end - 73. - 2. * row),
    ] {
        state.widgets.text(
            world,
            camera,
            &format!("bore-{name}"),
            chrome::rect(x + 10., y + dy, inner, height),
            &line,
            size,
            z,
        );
    }
    if row >= 74. {
        if let Some(pair) = comparison(state) {
            for (i, which) in ["now", "trial"].into_iter().enumerate() {
                let offer = pair[i];
                if offer.wall >= -EPS
                    && (inner >= 250.
                        || offer.line().lines().all(|line| line.chars().count() <= 32))
                {
                    section(
                        world,
                        camera,
                        state,
                        [x + 10., y + 73. + (i + 1) as f32 * row - 19., inner],
                        which,
                        offer.offset,
                    );
                }
            }
        }
    }
    let col = (inner - 8.) / 3.;
    for (i, (name, title, command)) in [
        ("Back", "Back to the measured foot", cmd(Action::Back)),
        (
            "History",
            "Find the cam bore in Design History",
            NativeCommand::Measure(generation, Command::BodyHistory),
        ),
        (
            "Compare",
            "Compare the proposed bore offset",
            cmd(Action::Compare),
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let mut control = InterfaceControl::button("solid/measure", title);
        control.disabled = i == 2 && !valid;
        let hit = state.widgets.button(
            world,
            camera,
            &format!("bore-{name}"),
            control,
            Some(name),
            command,
            node(i as f32 * (col + 4.), end, col),
            None,
            z,
        )?;
        interface_shell::caption_size(world, hit, size);
    }
    Ok(())
}
