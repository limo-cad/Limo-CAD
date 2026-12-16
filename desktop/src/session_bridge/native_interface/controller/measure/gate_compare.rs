//! Six ways to face an empty opening before starting a straight pass.
//! Signs do not change the size of the box. Each row uses global body
//! extents, not the outline of the visible faces or a sampled sweep.
use super::*;

pub(super) struct Route {
    axes: [&'static str; 2],
    pass: Pass,
}

pub(super) fn routes(dims: [f64; 3], opening: [f64; 2]) -> [Route; 6] {
    std::array::from_fn(|i| {
        let axis = i / 2;
        let across = axes(axis, i % 2 == 1);
        Route {
            axes: across.map(|j| AXES[j]),
            pass: Pass {
                along: AXES[axis],
                body: across.map(|j| dims[j]),
                opening,
            },
        }
    })
}

impl Route {
    pub(super) fn describe(&self) -> String {
        let [width, height] = self.axes;
        let [a, b] = self.pass.body.map(fit::number);
        let [dx, dy] = self.pass.spare().map(margin);
        format!("Pass along {} with {width} across and {height} up · Width {a} mm, {dx} · Height {b} mm, {dy}",self.pass.along)
    }
    fn margin(&self) -> String {
        let n = self.pass.limit();
        let gap = fit::number(n.abs());
        if self.pass.clears() {
            format!("{gap} spare")
        } else if self.pass.blocked() {
            format!("{gap} short")
        } else {
            "No gap".to_owned()
        }
    }
}

pub(super) fn comparison(
    world: &mut World,
    camera: Entity,
    state: &mut State,
    [x, y, w, h]: [f32; 4],
    dims: [f64; 3],
) -> Result<(), String> {
    let gate = state.gate.as_ref().ok_or("Open Gate first")?;
    let pass = gate.trial(dims).ok_or("Enter the opening again")?;
    let active = gate.axis * 2 + usize::from(gate.rolled);
    let [width, height] = pass.opening.map(fit::number);
    let widgets = &mut state.widgets;
    let z = MEASURE_CONTENT;
    let area = |top, height| chrome::rect(x + 10., y + top, w - 20., height);
    let button = |top, height| Node {
        border: UiRect::all(px(1.)),
        border_radius: BorderRadius::all(px(5.)),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..area(top, height)
    };
    let command = |a| NativeCommand::Measure(state.generation, Command::Gate(a));
    let caption = format!("{width} × {height} mm");
    let compact = h < 327.;
    let font = if w < 250. { 11. } else { 12. };
    let top = if compact { 64. } else { 94. };
    if !compact {
        widgets.text(
            world,
            camera,
            "gate-opening",
            area(40., 22.),
            &caption,
            font + 1.,
            z,
        );
    }
    // Use fixed starts for the three columns. Leave one focus and pointer
    // target per row, including the text over it.
    let inner = w - 20.;
    let columns = [
        (8., 25.),
        (inner * 0.18, inner * 0.36),
        (inner * 0.55, inner * 0.44),
    ];
    for (i, label) in ["Go", "Across × Up", "Gap (mm)"].iter().enumerate() {
        let (start, len) = columns[i];
        widgets.text(
            world,
            camera,
            &format!("gate-head-{i}"),
            chrome::rect(x + 10. + start, y + top - 21., len, 20.),
            label,
            font,
            z,
        );
    }
    let footer = if compact { 39. } else { 85. };
    let step = ((h - top - footer) / 6.).min(44.);
    for (i, r) in routes(dims, pass.opening).into_iter().enumerate() {
        let mut control = InterfaceControl::button("solid/measure", r.describe());
        control.selected = Some(i == active);
        widgets.button(
            world,
            camera,
            &format!("gate-direction-{i}"),
            control,
            Some(""),
            command(Action::Select(i)),
            button(top + i as f32 * step, step - 3.),
            None,
            z,
        )?;
        let [a, b] = r.axes;
        let values = [r.pass.along.to_owned(), format!("{a} × {b}"), r.margin()];
        for (j, value) in values.iter().enumerate() {
            let key = format!("gate-cell-{i}-{j}");
            let (start, len) = columns[j];
            let font = if j == 2 && value.len() > 13 {
                10.
            } else {
                font
            };
            let row = y + top + i as f32 * step;
            widgets.text(
                world,
                camera,
                &key,
                chrome::rect(
                    x + 10. + start,
                    row + (step - 3. - font * 1.25) * 0.5,
                    len,
                    step - 3.,
                ),
                value,
                font,
                z + 1,
            );
            if let Some(entity) = widgets.entity(&key) {
                world
                    .entity_mut(entity)
                    .insert_if_new(bevy::picking::Pickable::IGNORE);
            }
        }
    }
    let bottom = top + 6. * step;
    if !compact {
        widgets.text(
            world,
            camera,
            "gate-limit",
            area(bottom + 3., 39.),
            "The tighter gap decides. Pick a row for width and height.",
            font,
            z,
        );
    }
    let half = (inner - 4.) / 2.;
    let top = bottom + footer - 36.;
    let e = widgets.button(
        world,
        camera,
        "gate-tilt",
        InterfaceControl::button(
            "solid/measure",
            format!("Tilt before entering along {}", pass.along),
        ),
        Some(&format!("Tilt along {}", pass.along)),
        command(Action::Tilt),
        Node {
            width: px(half),
            ..button(top, 27.)
        },
        None,
        z,
    )?;
    interface_shell::caption_size(world, e, font);
    let e = widgets.button(
        world,
        camera,
        "gate-compare-back",
        InterfaceControl::button("solid/measure", "Return to the same gate and direction"),
        Some("Back to gate"),
        command(Action::Compare),
        Node {
            left: px(x + 14. + half),
            width: px(half),
            ..button(top, 27.)
        },
        None,
        z,
    )?;
    interface_shell::caption_size(world, e, font);
    Ok(())
}

pub(in super::super) fn best(state: &State) -> Option<super::Choice> {
    let gate = state.gate.as_ref().filter(|g| g.comparing)?;
    let dims = size(state)?;
    let trial = gate.trial(dims)?;
    let cases = routes(dims, trial.opening);
    let mut best = &cases[0];
    for test in &cases[1..] {
        if test.pass.limit() > best.pass.limit() {
            best = test;
        }
    }
    let spare = best.pass.limit();
    let ties = cases
        .iter()
        .filter(|r| {
            (r.pass.limit() - spare).abs() <= RESOLUTION
                && r.pass.clears() == best.pass.clears()
                && r.pass.blocked() == best.pass.blocked()
        })
        .count();
    Some(super::Choice {
        pass: best.pass,
        axes: best.axes,
        ties,
    })
}
