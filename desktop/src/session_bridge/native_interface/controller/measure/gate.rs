//! Compare one measured occurrence with an unobstructed rectangular opening.
//! Swapping the two projected spans models a roll before a straight pass.
//! This never changes the placement or the camera.
use super::*;
use limo_cad_interface::ControlInput;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Action {
    Open,
    Along(usize),
    Roll,
    Set(usize),
    Check,
    Back,
}

#[derive(Default)]
pub(super) struct Gate {
    axis: usize,
    rolled: bool,
    fields: [String; 2],
    checked: bool,
}

const AXES: [&str; 3] = ["X", "Y", "Z"];
const RESOLUTION: f64 = 1.0e-6;

#[derive(Clone, Copy)]
pub(in super::super) struct Pass {
    pub along: &'static str,
    pub body: [f64; 2],
    pub opening: [f64; 2],
}

impl Pass {
    pub fn spare(self) -> [f64; 2] {
        std::array::from_fn(|i| self.opening[i] - self.body[i])
    }
    pub fn limit(self) -> f64 {
        let [w, h] = self.spare();
        w.min(h)
    }
    pub fn rolled(self) -> Self {
        Self {
            body: [self.body[1], self.body[0]],
            ..self
        }
    }
    pub fn clears(self) -> bool {
        self.limit() > RESOLUTION
    }
    pub fn blocked(self) -> bool {
        self.limit() < -RESOLUTION
    }
}

pub(super) fn size(state: &State) -> Option<[f64; 3]> {
    let [p] = state.selections.as_slice() else {
        return None;
    };
    if !matches!(p.target, MeasurementTarget::Body) {
        return None;
    }
    let [reading] = state.report.as_ref()?.selections.as_slice() else {
        return None;
    };
    reading
        .size
        .filter(|dims| dims.iter().all(|d| d.is_finite() && *d > 0.))
}

impl Gate {
    fn axes(&self) -> [usize; 2] {
        let mut axes = [[1, 2], [0, 2], [0, 1]][self.axis];
        if self.rolled {
            axes.reverse();
        }
        axes
    }
    fn trial(&self, dims: [f64; 3]) -> Option<Pass> {
        let parse = |s: &str| fit::dimension(s).filter(|v| *v > 0.);
        Some(Pass {
            along: AXES[self.axis],
            body: self.axes().map(|i| dims[i]),
            opening: [parse(&self.fields[0])?, parse(&self.fields[1])?],
        })
    }
    fn spans(&self, dims: [f64; 3]) -> String {
        let [a, b] = self.axes();
        let fmt = fit::number;
        format!(
            "Body   {} {} × {} {} mm",
            AXES[a],
            fmt(dims[a]),
            AXES[b],
            fmt(dims[b])
        )
    }
    fn message(&self, dims: [f64; 3]) -> String {
        let trial = self.trial(dims);
        let shown = trial.filter(|_| self.checked);
        if let Some(pass) = shown {
            let [dw, dh] = pass.spare();
            format!("Width   {}\nHeight  {}", margin(dw), margin(dh))
        } else if trial.is_some() {
            "Will the box around this body clear the frame? Try a roll.".into()
        } else {
            "Enter two positive sizes in mm. Try 9 wide and 21 high.".into()
        }
    }
    pub(super) fn checked(&self) -> bool {
        self.checked
    }
}
pub(super) fn result(state: &State) -> Option<Pass> {
    state
        .gate
        .as_ref()
        .filter(|g| g.checked)?
        .trial(size(state)?)
}

pub(super) fn act(
    state: &mut State,
    action: Action,
    input: &ControlInput,
) -> Result<Value, String> {
    let dims = size(state).ok_or("Pick one body in Measure")?;
    let activate = crate::session_bridge::native_interface::is_activation(input);
    if action == Action::Open && activate && state.gate.is_none() {
        state.gate = Some(Gate::default());
    } else {
        let g = state.gate.as_mut().ok_or("Open Gate first")?;
        match action {
            Action::Set(i @ 0..=1) => {
                if let ControlInput::SetValue(value) = input {
                    if g.fields[i] != *value {
                        g.fields[i].clone_from(value);
                        g.checked = false;
                    }
                    return Ok(json!({"read_only":true}));
                } else if matches!(input,ControlInput::Key(k) if k==&KeyChord::plain("Enter")) {
                    g.checked = g.trial(dims).is_some();
                } else {
                    return Ok(json!({"handled":false}));
                }
            }
            Action::Along(i @ 0..=2) if activate => {
                g.axis = i;
                g.rolled = false;
            }
            Action::Roll if activate => g.rolled = !g.rolled,
            Action::Check if activate && g.trial(dims).is_some() => g.checked = !g.checked,
            Action::Back if activate => state.gate = None,
            _ => return Err("Enter a positive width and height in millimeters".into()),
        }
    }
    state.generation = state.generation.saturating_add(1);
    Ok(json!({"handled":true,"read_only":true}))
}

pub(super) fn caption(state: &State) -> Option<String> {
    let gate = state.gate.as_ref()?;
    let dims = size(state)?;
    let sizes = gate
        .trial(dims)
        .map(|pass| {
            format!(
                " · Opening {} × {} mm",
                fit::number(pass.opening[0]),
                fit::number(pass.opening[1])
            )
        })
        .unwrap_or_default();
    Some(format!(
        "Travel {} · {}{sizes}\n{}",
        AXES[gate.axis],
        gate.spans(dims),
        gate.message(dims)
    ))
}

fn margin(delta: f64) -> String {
    if delta.abs() <= RESOLUTION {
        "no clear gap".into()
    } else if delta < 0. {
        format!("{} mm short", fit::number(-delta))
    } else {
        format!("{} mm spare", fit::number(delta))
    }
}

// Use the same centered envelope for the workbook and the live body.
// Keep a fixed scale when a learner rolls in the same frame.
pub(in super::super) fn draw_gate(
    world: &mut World,
    widgets: &mut chrome::Widgets,
    camera: Entity,
    [x, y, inner, space]: [f32; 4],
    body: [f64; 2],
    opening: Option<[f64; 2]>,
    z: i32,
) {
    let theme = native_viewport::ui::theme(world);
    let area = |dx, dy, w, h| chrome::rect(x + dx, y + dy, w, h);
    let [width, height] = opening.unwrap_or(body);
    let scale = ((inner - 12.) as f64 / width.max(body[0]).max(body[1]))
        .min((space - 6.) as f64 / height.max(body[1]).max(body[0]));
    let draw = |d: f64| (d * scale) as f32;
    let cx = inner * 0.5;
    let cy = space * 0.5;
    let bw = draw(body[0]).max(1.);
    let bh = draw(body[1]).max(1.);
    widgets.panel(
        world,
        camera,
        "gate-shadow",
        area(cx - bw * 0.5, cy - bh * 0.5, bw, bh),
        theme.accent,
        z,
    );
    if opening.is_some() {
        let rw = draw(width).max(1.);
        let rh = draw(height).max(1.);
        let left = cx - rw * 0.5;
        let top = cy - rh * 0.5;
        for (key, rect) in [
            ("gate-top", area(left - 1., top - 1., rw + 2., 2.)),
            ("gate-base", area(left - 1., top + rh - 1., rw + 2., 2.)),
            ("gate-left", area(left - 1., top, 2., rh)),
            ("gate-right", area(left + rw - 1., top, 2., rh)),
        ] {
            widgets.panel(world, camera, key, rect, theme.ink, z + 1);
        }
        // A subpixel interference can look clear. Mark the two tight
        // sides without exaggerating either of the actual spans.
        if body[0] + RESOLUTION >= width {
            for (i, edge) in [left, left + rw].into_iter().enumerate() {
                widgets.panel(
                    world,
                    camera,
                    &format!("gate-jamb-{i}"),
                    area(edge - 4., cy - 3., 8., 6.),
                    theme.ink,
                    z + 2,
                );
            }
        }
        if body[1] + RESOLUTION >= height {
            for (i, edge) in [top, top + rh].into_iter().enumerate() {
                widgets.panel(
                    world,
                    camera,
                    &format!("gate-sill-{i}"),
                    area(cx - 3., edge - 4., 6., 8.),
                    theme.ink,
                    z + 2,
                );
            }
        }
    }
}

pub(super) fn paint(
    world: &mut World,
    camera: Entity,
    state: &mut State,
    [x, y, w, h]: [f32; 4],
) -> Result<(), String> {
    let dims = size(state).ok_or("Select a body again")?;
    let gate = state.gate.as_ref().ok_or("Open Gate first")?;
    let trial = gate.trial(dims);
    let shown = trial.filter(|_| gate.checked);
    let [a, b] = gate.axes();
    let widgets = &mut state.widgets;
    let z = MEASURE_CONTENT;
    let area = |dx, dy, width, height| chrome::rect(x + 10. + dx, y + dy, width, height);
    let box_at = |dx, dy, width| Node {
        border: UiRect::all(px(1.)),
        border_radius: BorderRadius::all(px(5.)),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..area(dx, dy, width, 26.)
    };
    let command = |action| NativeCommand::Measure(state.generation, Command::Gate(action));
    let col = (w - 28.) / 3.;
    let inner = w - 20.;
    let font = if w < 252. { 11. } else { 12. };
    widgets.text(
        world,
        camera,
        "gate-along",
        area(0., 45., 60., 22.),
        &format!("Travel {}", AXES[gate.axis]),
        font,
        z,
    );
    let axis_w = (inner - 66.) / 3.;
    for (i, axis) in AXES.into_iter().enumerate() {
        let label = format!("Pass along global {axis}");
        let mut control = InterfaceControl::button("solid/measure", label.clone());
        control.selected = Some(i == gate.axis);
        widgets.button(
            world,
            camera,
            &label,
            control,
            Some(axis),
            command(Action::Along(i)),
            box_at(58. + i as f32 * (axis_w + 4.), 38., axis_w),
            None,
            z,
        )?;
    }
    for (i, (label, caption)) in [
        ("Opening width in millimeters", "Width (mm)"),
        ("Opening height in millimeters", "Height (mm)"),
    ]
    .into_iter()
    .enumerate()
    {
        let top = 68. + i as f32 * 30.;
        widgets.text(
            world,
            camera,
            &format!("gate-label-{i}"),
            area(0., top + 5., 79., 21.),
            caption,
            font,
            z,
        );
        let mut control = InterfaceControl::button("solid/measure", label);
        control.field = ControlField::Text {
            value: gate.fields[i].clone(),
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
            command(Action::Set(i)),
            Node {
                padding: UiRect::axes(px(5.), px(3.)),
                ..box_at(82., top, inner - 82.)
            },
            None,
            z,
        )?;
    }
    let label = gate.spans(dims);
    widgets.text(
        world,
        camera,
        "gate-spans",
        area(0., 128., inner, 32.),
        &label,
        font,
        z,
    );

    let space = (h - 244.).min(200.);
    if space >= 40. {
        draw_gate(
            world,
            widgets,
            camera,
            [x + 10., y + 155., inner, space],
            [dims[a], dims[b]],
            shown.map(|p| p.opening),
            z,
        );
    }
    let message = gate.message(dims);
    widgets.text(
        world,
        camera,
        "gate-decision",
        area(0., h - 83., inner, 42.),
        &message,
        font,
        z,
    );
    for (i, (act, label, caption)) in [
        (Action::Back, "Back to body measurement", "Back"),
        (
            Action::Roll,
            "Roll the body envelope 90 degrees",
            "Roll 90°",
        ),
        if gate.checked {
            (Action::Check, "Hide opening comparison", "Hide")
        } else {
            (Action::Check, "Check rectangular opening", "Check")
        },
    ]
    .into_iter()
    .enumerate()
    {
        let mut control = InterfaceControl::button("solid/measure", label);
        control.disabled = act == Action::Check && trial.is_none();
        let e = widgets.button(
            world,
            camera,
            &format!("gate-{act:?}"),
            control,
            Some(caption),
            command(act),
            box_at(i as f32 * (col + 4.), h - 35., col),
            None,
            z,
        )?;
        interface_shell::caption_size(world, e, font);
    }
    Ok(())
}
