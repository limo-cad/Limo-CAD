//! Hypothetical straight, centered, axis-aligned elliptical sections.
//! A positive gap on BOTH principal axes is necessary and sufficient for
//! clearance in this special case. There is no interpolation between poses.
use super::*;

#[derive(Default)]
pub(super) struct Trial {
    pub(super) loss: String,
    pub(super) pair: usize,
    pub(super) turned: [bool; 2],
    pub(super) checked: bool,
}

#[derive(Clone, Copy)]
pub(in super::super::super::super) struct Reading {
    pin: [f64; 2],
    guide: [f64; 2],
    pub gaps: [f64; 2],
    pub name: &'static str,
    pub checked: bool,
}
impl Reading {
    fn result(self) -> &'static str {
        if !self.checked {
            return "?";
        }
        let [a, b] = self.gaps;
        match a.min(b).total_cmp(&0.) {
            std::cmp::Ordering::Less => "Catch",
            std::cmp::Ordering::Equal => "Touch",
            std::cmp::Ordering::Greater => "Pass",
        }
    }
    fn note(self) -> String {
        let [a, b] = self.gaps.map(number);
        if self.checked {
            format!("{} · {}\nGap across {a} · up {b}", self.name, self.result())
        } else {
            format!(
                "{} · Which way is tighter?\nDo both directions clear?",
                self.name
            )
        }
    }
}
impl Trial {
    pub(super) fn check(&self, g: &Gaps) -> Result<[Reading; 4], &'static str> {
        let max_loss = g.nominal.pin.min(g.nominal.hole);
        let loss = if self.loss.trim().is_empty() {
            0.
        } else {
            dimension(&self.loss)
                .filter(|v| *v >= 0. && *v < max_loss)
                .ok_or("Use 0 or a loss smaller than both diameters.")?
        };
        let axes = |wide, d: f64| if wide { [d, d - loss] } else { [d - loss, d] };
        Ok(std::array::from_fn(|i| {
            // Pin A and guide 2 begin wide. Pin B and guide 1 begin tall.
            let pin = axes((i < 2) ^ self.turned[i / 2], g.nominal.pin);
            let guide = axes(i % 2 == 1, g.nominal.hole);
            let gaps = std::array::from_fn(|axis| difference(guide[axis], pin[axis]));
            Reading {
                pin,
                guide,
                gaps,
                name: PARTS[i],
                checked: self.checked,
            }
        }))
    }
    pub(super) fn summary(&self, study: &Study) -> String {
        match study.gaps().and_then(|g| self.check(&g)) {
            Ok(cells) => {
                let r = cells[self.pair];
                let [a, b] = r.pin.map(number);
                let [w, h] = r.guide.map(number);
                format!(
                    "Oval model · mm\nPin {a} × {b} · Guide {w} × {h}\n{}",
                    r.note()
                )
            }
            Err(e) => e.to_owned(),
        }
    }
}

pub(in super::super::super) fn reading(study: &Study) -> Option<Reading> {
    let b = &study.bench;
    if b.page != Page::Ovals {
        return None;
    }
    Some(b.oval.check(&study.gaps().ok()?).ok()?[b.oval.pair])
}

pub(super) fn paint(
    world: &mut World,
    camera: Entity,
    state: &mut State,
    [x, y, w, h]: [f32; 4],
) -> Result<(), String> {
    let study = state.fit.as_ref().ok_or("Open Pin gap")?;
    let trial = &study.bench.oval;
    let g = study.gaps()?;
    let cells = trial.check(&g);
    let widgets = &mut state.widgets;
    let z = MEASURE_CONTENT;
    let left = x + 10.;
    let width = w - 20.;
    let half = (width - 6.) / 2.;
    let area = |cx, top, len, height| chrome::rect(left + cx, y + top, len, height);
    let command = |op| NativeCommand::Measure(state.generation, Command::Swap(op));
    let font = if w < 285. { 11. } else { 12. };
    widgets.text(
        world,
        camera,
        "oval-title",
        area(0., 40., width, 19.),
        &study.bench.header(),
        12.,
        z,
    );
    widgets.text(
        world,
        camera,
        "oval-shorten",
        area(0., 62., width - 73., 28.),
        "Shorten one axis by",
        font,
        z,
    );
    let mut ctrl = InterfaceControl::button(
        "solid/measure",
        "Loss on short axis of each part in millimeters",
    );
    ctrl.field = ControlField::Text {
        value: trial.loss.clone(),
        read_only: false,
        selection: None,
    };
    ctrl.owned_keys = vec![KeyChord::plain("Escape")];
    widgets.button(
        world,
        camera,
        "oval-input",
        ctrl,
        None,
        command(Action::Shorten),
        Node {
            border: UiRect::all(px(1.)),
            border_radius: BorderRadius::all(px(5.)),
            padding: UiRect::axes(px(5.), px(3.)),
            ..area(width - 70., 60., 70., 27.)
        },
        None,
        z,
    )?;
    let first = h - 136.;
    let theme = native_viewport::ui::theme(world);
    match &cells {
        Ok(pairs) => {
            let now = pairs[trial.pair];
            let side = (first - 165.).clamp(16., half - 10.);
            let max = g.nominal.pin.max(g.nominal.hole);
            for (col, key, label, dims, tint) in [
                (
                    0.,
                    "oval-pin",
                    ["Pin A", "Pin B"][trial.pair / 2],
                    now.pin,
                    theme.accent,
                ),
                (
                    1.,
                    "oval-guide",
                    ["Guide 1", "Guide 2"][trial.pair % 2],
                    now.guide,
                    theme.ink,
                ),
            ] {
                let start = col * (half + 6.);
                let [a, b] = dims.map(number);
                let caption = format!("{label}\n{a} × {b}");
                widgets.text(
                    world,
                    camera,
                    &format!("{key}-size"),
                    area(start, 90., half, 32.),
                    &caption,
                    font,
                    z,
                );
                // Put the rim outside the scaled opening. A filled pin and
                // a hollow guide stay distinguishable without relying on hue.
                let scale = Vec2::from_array(dims.map(|d| (d / max) as f32));
                let mut disk = |key: &str, size: f32, color, layer| {
                    let circle = area(
                        start + (half - size) * 0.5,
                        122. + (first - 156. - size) * 0.5,
                        size,
                        size,
                    );
                    widgets.panel(
                        world,
                        camera,
                        key,
                        Node {
                            border_radius: BorderRadius::MAX,
                            ..circle
                        },
                        color,
                        layer,
                    );
                    if let Some(id) = widgets.entity(key) {
                        let transform = bevy::ui::UiTransform { scale, ..default() };
                        if world.get::<bevy::ui::UiTransform>(id) != Some(&transform) {
                            world.entity_mut(id).insert(transform);
                        }
                    }
                };
                if col == 0. {
                    disk(key, side, tint, z);
                } else {
                    disk(key, side + 4., tint, z);
                    disk("oval-opening", side, theme.panel.with_alpha(1.), z + 1);
                }
            }
            widgets.text(
                world,
                camera,
                "oval-reading",
                area(0., first - 33., width, 33.),
                &now.note(),
                font,
                z,
            );
        }
        Err(problem) => widgets.text(
            world,
            camera,
            "oval-problem",
            area(0., 98., width, first - 100.),
            problem,
            font,
            z,
        ),
    }
    let mut button =
        |op, label: &str, title: &str, col: f32, top: f32, disabled| -> Result<(), String> {
            let mut c = InterfaceControl::button("solid/measure", label);
            c.disabled = disabled;
            if let Action::Try(i) = op {
                c.selected = Some(i == trial.pair);
            }
            let e = widgets.button(
                world,
                camera,
                &format!("oval-{op:?}"),
                c,
                Some(title),
                command(op),
                Node {
                    border: UiRect::all(px(1.)),
                    border_radius: BorderRadius::all(px(5.)),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..area(col * (half + 6.), top, half, 28.)
                },
                None,
                z,
            )?;
            interface_shell::caption_size(world, e, font);
            Ok(())
        };
    for (i, name) in PARTS.into_iter().enumerate() {
        let label = format!("{name} · {}", cells.as_ref().map_or("–", |p| p[i].result()));
        button(
            Action::Try(i),
            &format!("Inspect oval pair {label}"),
            &label,
            (i % 2) as f32,
            first + (i / 2) as f32 * 32.,
            false,
        )?;
    }
    let pin = ["A", "B"][trial.pair / 2];
    button(
        Action::Rotate,
        &format!("Turn pin {pin} by 90 degrees"),
        &format!("Turn {pin} 90°"),
        0.,
        first + 64.,
        cells.is_err(),
    )?;
    button(
        Action::Solve,
        "Check all four oval pairs",
        "Check four",
        1.,
        first + 64.,
        cells.is_err() || trial.checked,
    )?;
    button(
        Action::Back,
        "Return to swap rules",
        "Rules",
        0.,
        first + 96.,
        false,
    )?;
    widgets.text(
        world,
        camera,
        "oval-units",
        area(half + 6., first + 96., half, 29.),
        "Width × height",
        10.,
        z,
    );
    Ok(())
}
