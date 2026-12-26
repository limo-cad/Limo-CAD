//! Hypothetical centered, straight elliptical sections in fixed poses.
//! Rotating just one oval can move the contact off both screen axes.
use super::*;

#[derive(Default)]
pub(super) struct Trial {
    pub(super) loss: String,
    pub(super) pair: usize,
    pub(super) turned: [bool; 2],
    pub(super) tilted: [bool; 2],
    pub(super) fences: Fences,
    pub(super) checked: bool,
}

#[derive(Clone, Copy)]
pub(in super::super::super::super) struct Reading {
    pin: [f64; 2],
    guide: [f64; 2],
    pub gaps: [f64; 2],
    pub slant: Option<f64>,
    pub name: &'static str,
    pub checked: bool,
}
#[derive(Clone, Copy, Default)]
pub(super) enum Fences {
    #[default]
    Slant,
    Across,
    Up,
}

impl Fences {
    pub(super) fn next(self) -> Self {
        match self {
            Self::Slant => Self::Across,
            Self::Across => Self::Up,
            Self::Up => Self::Slant,
        }
    }
    fn label(self) -> &'static str {
        match self {
            Self::Slant => "slant",
            Self::Across => "across",
            Self::Up => "up",
        }
    }
}

// A pair of parallel fences just touching an ellipse. Work in the
// ellipse's own axes. The point of contact need not lie on the normal
// through its center, so draw the tick on the actual tangent.
#[derive(Clone, Copy)]
struct Span {
    width: f64,
    contact: Vec2,
}

fn span([a, b]: [f64; 2], angle: f64, rotation: f64, max: f64) -> Span {
    let (s, c) = (angle - rotation).sin_cos();
    let width = (a * c).hypot(b * s);
    let contact = Vec2::new(
        (a / max * (a * c / width)) as f32,
        (b / max * (b * s / width)) as f32,
    );
    Span {
        width,
        contact: bevy::math::Rot2::radians(rotation as f32) * contact,
    }
}

#[derive(Clone, Copy)]
struct Calipers {
    angle: f64,
    pin: Span,
    guide: Span,
}
impl Calipers {
    fn gap(self) -> f64 {
        difference(self.guide.width, self.pin.width)
    }
}

fn calipers(pin: [f64; 2], guide: [f64; 2], direction: Fences) -> Calipers {
    let [a, b] = pin;
    let [w, h] = guide;
    let scale = a.max(b).max(w).max(h);
    // Along a unit direction u the squared width is u' M u. Centered
    // containment needs guide minus pin positive in every direction.
    // For a 45 degree pin the diagonal entries of its M are equal.
    // Evaluate actual widths on the smaller eigenvector of the difference.
    // Its sign decides containment, not the minimum wall-to-wall distance.
    let angle = match direction {
        Fences::Across => 0.,
        Fences::Up => std::f64::consts::FRAC_PI_2,
        Fences::Slant => {
            let square_delta = |x: f64, y: f64| ((x - y) / scale) * (x / scale + y / scale);
            (-square_delta(a, b)).atan2(square_delta(w, h)) / 2. + std::f64::consts::FRAC_PI_2
        }
    };
    Calipers {
        angle,
        pin: span(pin, angle, std::f64::consts::FRAC_PI_4, scale),
        guide: span(guide, angle, 0., scale),
    }
}

impl Reading {
    pub(in super::super::super::super) fn deciding(self) -> f64 {
        self.slant.unwrap_or_else(|| self.gaps[0].min(self.gaps[1]))
    }
    fn result(self) -> &'static str {
        if !self.checked {
            return "?";
        }
        match self.deciding().total_cmp(&0.) {
            std::cmp::Ordering::Less => "Catch",
            std::cmp::Ordering::Equal => "Touch",
            std::cmp::Ordering::Greater => "Pass",
        }
    }
    fn note(self) -> String {
        let [a, b] = self.gaps.map(number);
        if let Some(gap) = self.slant {
            if self.checked {
                format!(
                    "{} · {} at 45°\nAcross {a} · up {b}\nSlant gap {}",
                    self.name,
                    self.result(),
                    number(gap)
                )
            } else {
                format!("{} · Pin turned 45°\nCould it catch on a slant?", self.name)
            }
        } else if self.checked {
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
    fn view(&self, r: Reading) -> Option<Calipers> {
        (r.checked && r.slant.is_some()).then(|| calipers(r.pin, r.guide, self.fences))
    }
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
            let (gaps, slant) = if self.tilted[i / 2] {
                let gaps = [Fences::Across, Fences::Up].map(|d| calipers(pin, guide, d).gap());
                (gaps, Some(calipers(pin, guide, Fences::Slant).gap()))
            } else {
                (
                    std::array::from_fn(|axis| difference(guide[axis], pin[axis])),
                    None,
                )
            };
            Reading {
                slant,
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
                    "Oval model · mm\nPin {a} × {b} · Guide {w} × {h}\n{}{}",
                    r.note(),
                    self.view(r).map_or_else(String::new, |v| format!(
                        "\nWidths {} · pin {} · guide {}",
                        self.fences.label(),
                        number(v.pin.width),
                        number(v.guide.width)
                    ))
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
            let tilted = now.slant.is_some();
            let note_h = if tilted && now.checked { 49. } else { 33. };
            let space = first - 123. - note_h;
            let view = trial.view(now);
            let side = (space - 8.).clamp(12., half - 10.) / if view.is_some() { 1.15 } else { 1. };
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
                let pin = col == 0.;
                let span = view.map(|v| if pin { v.pin } else { v.guide });
                let caption = if let Some(span) = span {
                    format!("{label} · {}\n{}", trial.fences.label(), number(span.width))
                } else if pin && tilted {
                    format!("{label} · 45°\n{a} × {b}")
                } else {
                    format!("{label}\n{a} × {b}")
                };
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
                        122. + (space - size) * 0.5,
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
                        let rotation = if pin && tilted {
                            bevy::math::Rot2::degrees(-45.)
                        } else {
                            bevy::math::Rot2::IDENTITY
                        };
                        let transform = bevy::ui::UiTransform {
                            scale,
                            rotation,
                            ..default()
                        };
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
                if let (Some(v), Some(span)) = (view, span) {
                    let center = Vec2::new(start + half * 0.5, 122. + space * 0.5);
                    let delta = span.contact * Vec2::new(1., -1.) * (side * 0.5);
                    let length = side * 0.55;
                    let transform = bevy::ui::UiTransform {
                        rotation: bevy::math::Rot2::radians(-(v.angle as f32)),
                        ..default()
                    };
                    for (i, p) in [center + delta, center - delta].into_iter().enumerate() {
                        let tick = format!("{key}-fence-{i}");
                        widgets.panel(
                            world,
                            camera,
                            &tick,
                            area(p.x - 0.8, p.y - length * 0.5, 1.6, length),
                            if pin { theme.ink } else { theme.accent },
                            z + 2,
                        );
                        if let Some(id) = widgets.entity(&tick).filter(|id| {
                            world.get::<bevy::ui::UiTransform>(*id) != Some(&transform)
                        }) {
                            world.entity_mut(id).insert(transform);
                        }
                    }
                }
            }
            widgets.text(
                world,
                camera,
                "oval-reading",
                area(0., first - note_h, width, note_h),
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
    if cells
        .as_ref()
        .is_ok_and(|p| trial.view(p[trial.pair]).is_some())
    {
        button(
            Action::Fences,
            &format!(
                "Turn fences to compare widths {}",
                trial.fences.next().label()
            ),
            "Turn fences",
            1.,
            first + 64.,
            false,
        )?;
    } else {
        button(
            Action::Solve,
            "Check all four oval pairs",
            "Check four",
            1.,
            first + 64.,
            cells.is_err() || trial.checked,
        )?;
    }
    button(
        Action::Back,
        "Return to swap rules",
        "Rules",
        0.,
        first + 96.,
        false,
    )?;
    let tilted = trial.tilted[trial.pair / 2];
    let (label, caption) = if tilted {
        (
            format!("Undo 45 degree turn of pin {pin}"),
            format!("Undo {pin} 45°"),
        )
    } else {
        (
            format!("Turn pin {pin} by 45 degrees"),
            format!("Turn {pin} 45°"),
        )
    };
    button(
        Action::Tilt,
        &label,
        &caption,
        1.,
        first + 96.,
        cells.is_err(),
    )?;
    Ok(())
}
