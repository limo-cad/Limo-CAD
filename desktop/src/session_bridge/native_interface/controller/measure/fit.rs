//! A what-if comparison on a single measured circular edge. The tolerances
//! belong to this pick only and never edit a sketch or create a constraint.
use super::super::passage::{channel, Channel};
use super::*;
use limo_cad_interface::ControlInput;

pub(super) struct Study {
    diameter: f64,
    path: Option<Channel>,
    fields: [String; 3],
    revealed: bool,
}

pub(super) fn diameter(state: &State) -> Option<f64> {
    let [pick] = state.selections.as_slice() else {
        return None;
    };
    if !matches!(pick.target, MeasurementTarget::Edge { .. }) {
        return None;
    }
    let d = state.report.as_ref()?.selections.first()?.radius? * 2.;
    (d > 0. && d.is_finite()).then_some(d)
}

fn inspect(world: &World, state: &State, d: f64) -> Option<Channel> {
    let scene = native_viewport::interface_geometry(world).scene;
    if !scene.errors.is_empty() {
        return None;
    }
    let pick = state.selections.first()?;
    let MeasurementTarget::Edge { edge_id } = pick.target else {
        return None;
    };
    let body = scene.bodies.iter().find(|b| b.id == pick.body_id)?;
    let rim = body.edges.iter().find(|e| e.id == edge_id)?;
    let circle = rim.circle.as_ref()?;
    if (circle.radius * 2. - d).abs() > 1e-6 {
        return None;
    }
    channel(body, rim)
}

fn number(value: f64) -> String {
    if value == 0. {
        return "0".into();
    }
    if !(0.0001..1e5).contains(&value.abs()) {
        return format!("{value:.3e}");
    }
    format!("{value:.6}")
        .trim_end_matches('0')
        .trim_end_matches('.')
        .into()
}

const NOT_A_HOLE: &str =
    "A post has a radius too. This edge alone can’t confirm a straight hole.\n\n\
    Choose Clear and pick the inside rim of a hole on a flat face.";
fn depth(path: Channel) -> String {
    match path {
        Channel::Floor(depth) => format!("Blind hole. Floor at {} mm.", number(depth)),
        Channel::Exit(depth) => format!("Through hole · {} mm deep", number(depth)),
    }
}

pub(in super::super) fn caption(world: &World) -> Option<String> {
    let state = world.get_resource::<State>().filter(|s| s.visible)?;
    let study = state.fit.as_ref()?;
    Some(if let Some(path) = study.path {
        let (message, tip) = study.outcome();
        format!(
            "Hole Ø {} mm. {}\n{}\n{}",
            number(study.diameter),
            depth(path),
            message,
            tip
        )
    } else {
        NOT_A_HOLE.to_owned()
    })
}

struct Pair {
    hole: f64,
    pin: f64,
}

impl Pair {
    fn gap(&self) -> f64 {
        let n = self.hole - self.pin;
        if n.abs() <= 8. * f64::EPSILON * self.hole.max(self.pin) {
            0.
        } else {
            n
        }
    }

    // Keep a readable result if a worked subtraction would wrap or
    // suggest that two rounded, identical operands gave a nonzero gap.
    fn line(&self, label: &str) -> String {
        let values = [self.hole, self.pin, self.gap()];
        let [hole, pin, gap] = values.map(number);
        let equation = format!("{hole} − {pin} = {gap}");
        let faithful = [&hole, &pin, &gap].iter().zip(values).all(|(s, v)| {
            s.parse::<f64>()
                .is_ok_and(|n| (n - v).abs() <= 8. * f64::EPSILON * v.abs().max(1.))
        });
        if faithful && equation.chars().count() <= 21 {
            format!("{label}   {equation}")
        } else {
            format!("{label}   {gap}")
        }
    }
}

struct Gaps {
    nominal: Pair,
    small: Pair,
    large: Pair,
}

impl Study {
    pub(super) fn height(&self, available: f32) -> f32 {
        if self.path.is_none() {
            210.
        } else {
            available.clamp(325., 362.)
        }
    }

    fn outcome(&self) -> (String, &'static str) {
        match self.gaps() {
            Err(_) if self.fields[0].trim().is_empty() => (
                "What size pin would you try?".into(),
                "Enter its diameter. Use ± for how far each size can vary. Zero holds a size fixed.",
            ),
            Err(reason) => (
                reason.into(),
                "Use ± on each diameter. Zero keeps that size exact for this check.",
            ),
            Ok(_) if !self.revealed => (
                "Which pair leaves the least room?".into(),
                "You can swap parts. Which hole and which pin would you choose to test your guess?",
            ),
            Ok(gaps) => {
                let message = format!(
                    "Hole − pin · total gap (mm)\n{}\n{}\n{}",
                    gaps.nominal.line("Nominal"),
                    gaps.small.line("Tightest"),
                    gaps.large.line("Loosest")
                );
                let tip = if gaps.large.gap() < 0. {
                    "Overlap even in the loosest pair. Check the sizes."
                } else if gaps.small.gap() < 0. {
                    "A negative gap means overlap. A tight pair can bind."
                } else if gaps.small.gap() == 0. {
                    "The tightest pair has no room. Sliding is uncertain."
                } else {
                    match self.path {
                        Some(Channel::Floor(_)) => "Even the tight pair has room across. The floor can still stop the pin.",
                        _ => "Both have room. Is the loose pair too loose? Test real parts.",
                    }
                };
                (message, tip)
            }
        }
    }
    fn gaps(&self) -> Result<Gaps, &'static str> {
        let [pin, hole_tol, pin_tol] = self.fields.each_ref().map(|text| {
            let text = text.trim();
            if text.len() > 14 || !text.bytes().all(|c| c.is_ascii_digit() || c == b'.') {
                return None;
            }
            text.parse::<f64>().ok().filter(|v| v.is_finite())
        });
        let pin = pin
            .filter(|v| *v > 0.)
            .ok_or("Enter a positive pin diameter in mm.")?;
        let hole_tol = hole_tol
            .filter(|v| *v < self.diameter)
            .ok_or("Use 0 or a tolerance smaller than the hole.")?;
        let pin_tol = pin_tol
            .filter(|v| *v < pin)
            .ok_or("Use 0 or a tolerance smaller than the pin.")?;
        let hole = self.diameter;
        Ok(Gaps {
            nominal: Pair { hole, pin },
            small: Pair {
                hole: hole - hole_tol,
                pin: pin + pin_tol,
            },
            large: Pair {
                hole: hole + hole_tol,
                pin: pin - pin_tol,
            },
        })
    }
}

pub(super) fn study(world: &World, pin: Option<f64>) -> Option<Study> {
    let state = world.resource::<State>();
    let diameter = diameter(state)?;
    Some(Study {
        diameter,
        path: inspect(world, state, diameter),
        fields: [
            pin.map(|value| value.to_string()).unwrap_or_default(),
            "0".into(),
            "0".into(),
        ],
        revealed: false,
    })
}

pub(super) fn act(
    world: &mut World,
    command: Command,
    input: &ControlInput,
) -> Result<Value, String> {
    let active = crate::session_bridge::native_interface::is_activation(input);
    if command == Command::Pin && active {
        let result = study(world, None).ok_or("Pick one circular edge first")?;
        let mut state = world.resource_mut::<State>();
        state.fit = Some(result);
        state.generation = state.generation.saturating_add(1);
        return Ok(json!({"opened":true,"read_only":true}));
    }
    let mut state = world.resource_mut::<State>();
    let study = state.fit.as_mut().ok_or("Open Pin gap first")?;
    match command {
        Command::BackToMeasure if active => {
            state.fit = None;
            state.generation = state.generation.saturating_add(1);
        }
        Command::Allowance(index) if index < 3 && study.path.is_some() => {
            if let ControlInput::SetValue(value) = input {
                study.fields[index].clone_from(value);
                study.revealed = false;
            } else if matches!(input,ControlInput::Key(k) if k==&KeyChord::plain("Enter")) {
                study.revealed = study.gaps().is_ok();
            }
        }
        Command::CheckGap if active && study.path.is_some() && study.gaps().is_ok() => {
            study.revealed = !study.revealed;
        }
        _ => return Err("Go back to Measure to change the reading".into()),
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
    let widgets = &mut state.widgets;
    let box_at = |left, top, width, height| Node {
        border: UiRect::all(px(1.)),
        border_radius: BorderRadius::all(px(5.)),
        ..chrome::rect(x + left, y + top, width, height)
    };
    let row = |top, height| chrome::rect(x + 10., y + top, w - 20., height);
    let half = (w - 24.) / 2.;
    widgets.button(
        world,
        camera,
        "measure-pin-back",
        InterfaceControl::button("solid/measure", "Back to measurement"),
        Some("Back"),
        NativeCommand::Measure(state.generation, Command::BackToMeasure),
        box_at(10., h - 39., half, 28.),
        None,
        72,
    )?;
    let Some(path) = study.path else {
        widgets.text(
            world,
            camera,
            "fit-no-opening",
            row(43., 124.),
            NOT_A_HOLE,
            12.,
            72,
        );
        return Ok(());
    };
    let d = number(study.diameter);
    let description = depth(path);
    widgets.text(
        world,
        camera,
        "pin-rim",
        row(41., 19.),
        &format!("Hole Ø {d} mm"),
        13.,
        72,
    );
    widgets.text(
        world,
        camera,
        "pin-depth",
        row(60., 22.),
        &description,
        11.,
        72,
    );
    let spacing = if h < 350. { 28. } else { 32. };
    for (index, (label, caption)) in [
        ("Pin diameter in millimeters", "Pin Ø (mm)"),
        ("Hole diameter tolerance in millimeters", "Hole ± (mm)"),
        ("Pin diameter tolerance in millimeters", "Pin ± (mm)"),
    ]
    .into_iter()
    .enumerate()
    {
        let top = 83. + index as f32 * spacing;
        widgets.text(
            world,
            camera,
            &format!("gap-label-{index}"),
            chrome::rect(x + 10., y + top + 6., 90., 18.),
            caption,
            11.,
            72,
        );
        let mut control = InterfaceControl::button("solid/measure", label);
        control.field = ControlField::Text {
            value: study.fields[index].clone(),
            read_only: false,
            selection: None,
        };
        control.owned_keys = vec![KeyChord::plain("Enter"), KeyChord::plain("Escape")];
        widgets.button(
            world,
            camera,
            label,
            control,
            None,
            NativeCommand::Measure(state.generation, Command::Allowance(index)),
            box_at(100., top, w - 110., spacing - 3.),
            None,
            72,
        )?;
    }
    let result = study.gaps();
    let label = if study.revealed {
        "Hide gaps"
    } else {
        "Check gaps"
    };
    let mut reveal = InterfaceControl::button("solid/measure", label);
    reveal.disabled = result.is_err();
    widgets.button(
        world,
        camera,
        "pin-check",
        reveal,
        Some(label),
        NativeCommand::Measure(state.generation, Command::CheckGap),
        box_at(14. + half, h - 39., half, 28.),
        None,
        72,
    )?;
    let top = 87. + spacing * 3.;
    let (message, tip) = study.outcome();
    let detail = if study.revealed { 64. } else { 38. };
    widgets.text(
        world,
        camera,
        "pin-gaps",
        row(top, detail),
        &message,
        11.5,
        72,
    );
    widgets.text(
        world,
        camera,
        "pin-tip",
        row(top + detail + 2., h - 46. - top - detail),
        tip,
        10.5,
        72,
    );
    Ok(())
}
