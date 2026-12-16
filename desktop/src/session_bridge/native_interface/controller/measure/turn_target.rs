//! Work backwards from a required distance along a center's circular path.
//! The limits are local Measure inputs. No feature edits or lesson credit.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TargetAction {
    Open,
    Limit(usize),
    Other,
    Check,
    Stop,
    Back,
}

pub(in super::super) struct Target {
    moving: usize,
    limits: [String; 2],
    checked: bool,
    prior_stop: Option<u16>,
}

#[derive(Clone, PartialEq)]
pub(in super::super::super) struct Comparison {
    pub radius_mm: f64,
    pub bores_mm: [f64; 2],
    pub limits_mm: [f64; 2],
    pub mark: usize,
    pub pivot: usize,
    pub degrees: u16,
    pub arc: String,
    pub radius: String,
    pub midpoint_radius: String,
    pub outcome: std::cmp::Ordering,
    pub margin: String,
    pub stop: Option<u16>,
    pub prior_stop: Option<u16>,
}

impl Target {
    fn bounds(&self, units: UnitSystem) -> Option<[f64; 2]> {
        let length = |s: &str| {
            let value = s.trim().parse::<f64>().ok()? * readout::scale(units).0;
            (value.is_finite() && (0.0..=f64::MAX / 4.).contains(&value)).then_some(value)
        };
        let [lo, hi] = self.limits.each_ref().map(|s| length(s));
        let (lo, hi) = (lo?, hi?);
        (lo < hi).then_some([lo, hi])
    }

    pub(in super::super) fn checked(&self) -> bool {
        self.checked
    }

    pub(in super::super) fn compare(&self, t: Turn, units: UnitSystem) -> Option<Comparison> {
        if !self.checked || t.degrees == 0 || !t.moving().any(|i| i == self.moving) {
            return None;
        }
        let [lo, hi] = self.bounds(units)?;
        let [radius, arc, _] = t.lengths(self.moving);
        // Keep the decision independent of rounded panel readings. Report
        // distance to the nearer limit, including a possible exact tie.
        let outcome = arc.partial_cmp(&arc.clamp(lo, hi))?;
        let length = |v| {
            if v / readout::scale(units).0 >= 10000. {
                format!("{} {}", display(v, units), readout::scale(units).1)
            } else {
                readout::trial_length(v, units)
            }
        };
        let midpoint = (lo + hi) * 0.5;
        // A movable stop is a separate design choice. Offer the nearest
        // whole degree to midrange only if it actually satisfies both limits.
        let degrees = (midpoint / radius).to_degrees().round().clamp(1., 360.) as u16;
        let travel = radius * f64::from(degrees).to_radians();
        let stop = (outcome != std::cmp::Ordering::Equal && (lo..=hi).contains(&travel))
            .then_some(degrees);
        Some(Comparison {
            radius_mm: radius,
            bores_mm: [t.bores[t.pivot], t.bores[self.moving]],
            limits_mm: [lo, hi],
            stop,
            prior_stop: self.prior_stop,
            mark: self.moving + 1,
            pivot: t.pivot + 1,
            degrees: t.degrees,
            radius: length(radius),
            arc: length(arc),
            midpoint_radius: length(midpoint / t.radians()),
            outcome,
            margin: length((arc - lo).abs().min((hi - arc).abs())),
        })
    }
}

pub(in super::super) fn act(
    state: &mut State,
    op: TargetAction,
    input: &ControlInput,
) -> Result<Value, String> {
    let turn = state
        .turn
        .filter(|t| t.degrees > 0)
        .ok_or("Try a turn first.")?;
    let active = crate::session_bridge::native_interface::is_activation(input);
    if op == TargetAction::Open && active && state.target.is_none() {
        state.target = Some(Target {
            moving: turn.moving().next().ok_or("Choose a moving center.")?,
            limits: Default::default(),
            checked: false,
            prior_stop: None,
        });
    } else {
        let target = state.target.as_mut().ok_or("Open Target first.")?;
        match op {
            TargetAction::Limit(i @ 0..=1) => match input {
                ControlInput::SetValue(s) => {
                    if target.limits[i] != *s {
                        target.limits[i].clone_from(s);
                        target.checked = false;
                    }
                    return Ok(json!({"read_only":true}));
                }
                ControlInput::Key(k) if k == &KeyChord::plain("Enter") => target.checked = true,
                ControlInput::Key(k) if k == &KeyChord::plain("Escape") => state.target = None,
                _ => return Ok(json!({"handled":false})),
            },
            TargetAction::Other if active => {
                target.moving = turn
                    .moving()
                    .find(|i| *i != target.moving)
                    .ok_or("Pick a third rim first.")?;
                target.checked = false;
            }
            TargetAction::Check if active => target.checked = true,
            TargetAction::Stop if active => {
                let degrees = if let Some(previous) = target.prior_stop.take() {
                    previous
                } else {
                    let angle = target
                        .compare(turn, state.units)
                        .and_then(|c| c.stop)
                        .ok_or("Check the arc limits again.")?;
                    target.prior_stop = Some(turn.degrees);
                    angle
                };
                state.turn = Some(Turn { degrees, ..turn });
            }
            TargetAction::Back if active => state.target = None,
            _ => return Err("Use a Target control.".into()),
        }
    }
    state.generation = state.generation.saturating_add(1);
    Ok(json!({"handled":true,"read_only":true}))
}

pub(super) fn paint(
    world: &mut World,
    camera: Entity,
    state: &mut State,
    t: Turn,
    [x, y, w, h]: [f32; 4],
) -> Result<(), String> {
    let target = state.target.as_ref().ok_or("Open Target first.")?;
    let units = state.units;
    let unit = readout::scale(units).1;
    let i = target.moving;
    let mark = i + 1;
    let [radius, arc, _] = t.lengths(i);
    let widgets = &mut state.widgets;
    let z = MEASURE_CONTENT;
    let inner = w - 20.;
    let font = if w < 252. { 11. } else { 12. };
    let area = |dx, dy, width, height| chrome::rect(x + 10. + dx, y + dy, width, height);
    let outline = |dx, dy, width| Node {
        border: UiRect::all(px(1.)),
        border_radius: BorderRadius::all(px(5.)),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..area(dx, dy, width, 26.)
    };
    let command = |op| NativeCommand::Measure(state.generation, Command::Target(op));
    let context = format!("Pivot {} · {}° · {unit}", t.pivot + 1, t.degrees);
    widgets.text(
        world,
        camera,
        "target-title",
        area(0., 42., inner - 64., 23.),
        &context,
        font,
        z,
    );
    if t.count == 3 {
        let b = widgets.button(
            world,
            camera,
            "target-swap",
            InterfaceControl::button("solid/measure", format!("Change moving hole from {mark}")),
            Some(&format!("Hole {mark} ↔")),
            command(TargetAction::Other),
            outline(inner - 62., 38., 62.),
            None,
            z,
        )?;
        interface_shell::caption_size(world, b, font);
    } else {
        widgets.text(
            world,
            camera,
            "target-hole",
            area(inner - 50., 42., 50., 23.),
            &format!("Hole {mark}"),
            font,
            z,
        );
    }
    for (j, limit) in ["Min", "Max"].into_iter().enumerate() {
        let label = format!("{limit} arc ({unit})");
        let top = 68. + j as f32 * 30.;
        widgets.text(
            world,
            camera,
            &format!("target-label-{j}"),
            area(0., top + 5., 80., 21.),
            &label,
            font,
            z,
        );
        let mut control = InterfaceControl::button("solid/measure", label.clone());
        control.field = ControlField::Text {
            value: target.limits[j].clone(),
            read_only: false,
            selection: None,
        };
        control.owned_keys = vec![KeyChord::plain("Enter"), KeyChord::plain("Escape")];
        widgets.button(
            world,
            camera,
            &label,
            control,
            None,
            command(TargetAction::Limit(j)),
            Node {
                padding: UiRect::axes(px(5.), px(3.)),
                ..outline(82., top, inner - 82.)
            },
            None,
            z,
        )?;
    }
    let result = target.compare(t, units);
    let option = if let Some(old) = target.prior_stop {
        Some((
            format!("Restore the {old} degree stop"),
            format!("Restore {old}°"),
        ))
    } else {
        result.as_ref().and_then(|c| c.stop).map(|angle| {
            (
                format!("Try a {angle} degree stop with the same holes"),
                format!("Keep holes · Try {angle}°"),
            )
        })
    };
    let mut lines = vec![format!("Arc ≈ {} {unit}", display(arc, units))];
    if let Some(c) = result {
        let direction = match c.outcome {
            std::cmp::Ordering::Less => "Short by",
            std::cmp::Ordering::Greater => "Over by",
            std::cmp::Ordering::Equal => "In range · margin",
        };
        lines[0] = format!("Arc ≈ {}", c.arc);
        lines.push(format!("{direction} {}", c.margin));
        let inside = c.outcome == std::cmp::Ordering::Equal;
        if inside {
            lines.push(format!("Keep radius ≈ {}", c.radius));
            if h >= 298. {
                lines.push("The center meets both limits.".into());
            }
        } else {
            if h >= 298. {
                lines.push(format!("Radius now ≈ {}", c.radius));
            }
            let action = if c.outcome == std::cmp::Ordering::Less {
                "Out"
            } else {
                "In"
            };
            lines.push(format!("{action} to radius ≈ {}", c.midpoint_radius));
        }
        if h >= 298. {
            if let Some(degrees) = target.prior_stop {
                lines.push(format!("Was {degrees}° · same holes"));
            } else if c.stop.is_some() {
                lines.push("Or change the stop below.".into());
            } else if !inside {
                lines.push("No match at 1° steps.".into());
            }
        }
        lines.push("Check walls and stops too.".into());
    } else if target.checked {
        lines.push("Start at zero or above.".into());
        lines.push("Max must exceed Min.".into());
    } else {
        lines.push(format!(
            "Pivot to center ≈ {} {unit}",
            display(radius, units)
        ));
        lines.push("Will it travel far enough?".into());
        lines.push("Enter both limits. Try Check.".into());
    }
    let mut available = h - 174. - if option.is_some() { 32. } else { 0. };
    // Like the paper strip in A2h, put the arc mark against the goal band.
    // The unrounded comparison above resolves subpixel differences.
    if let Some([lo, hi]) = target
        .bounds(units)
        .filter(|_| available >= 143. && target.checked)
    {
        let left = lo.min(arc);
        let span = hi.max(arc) - left;
        let pos = |v: f64| 6. + (inner - 12.) * ((v - left) / span) as f32;
        let theme = native_viewport::ui::theme(world);
        available -= 39.;
        let baseline = 140. + available;
        for (name, dx, dy, width, height, ink, order) in [
            ("track", 0., -1., inner, 2., theme.ink.with_alpha(0.42), 0),
            (
                "band",
                pos(lo),
                -5.,
                (pos(hi) - pos(lo)).max(2.),
                10.,
                theme.accent,
                1,
            ),
            ("mark", pos(arc) - 1.5, -9., 3., 18., theme.ink, 2),
        ] {
            widgets.panel(
                world,
                camera,
                &format!("target-{name}"),
                area(dx, baseline + dy, width, height),
                ink,
                z + order,
            );
        }
        widgets.text(
            world,
            camera,
            "target-key",
            area(0., baseline + 11., inner, 18.),
            "Band = target · Line = arc",
            font,
            z,
        );
    }
    let step = (available / lines.len() as f32).clamp(13., 29.);
    for (j, line) in lines.iter().enumerate() {
        widgets.text(
            world,
            camera,
            &format!("target-info-{j}"),
            area(0., 130. + step * j as f32, inner, step),
            line,
            font,
            z,
        );
    }
    if let Some((label, caption)) = option {
        let b = widgets.button(
            world,
            camera,
            "target-stop",
            InterfaceControl::button("solid/measure", label),
            Some(&caption),
            command(TargetAction::Stop),
            outline(0., h - 70., inner),
            None,
            z,
        )?;
        interface_shell::caption_size(world, b, font);
    }
    let width = (inner - 8.) / 3.;
    for (j, (label, caption, action)) in [
        (
            "Return to Turn".into(),
            "Back".into(),
            command(TargetAction::Back),
        ),
        (
            "Check arc limits".into(),
            "Check".into(),
            command(TargetAction::Check),
        ),
        (
            format!("Find hole {mark} in Design History"),
            format!("History {mark}"),
            NativeCommand::Measure(state.generation, Command::TurnHistory(i)),
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let b = widgets.button(
            world,
            camera,
            &format!("target-action-{j}"),
            InterfaceControl::button("solid/measure", label),
            Some(&caption),
            action,
            outline((width + 4.) * j as f32, h - 38., width),
            None,
            z,
        )?;
        interface_shell::caption_size(world, b, font);
    }
    Ok(())
}
