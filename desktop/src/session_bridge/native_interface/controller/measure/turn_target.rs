//! Work backwards from a required distance along a center's circular path.
//! The limits are local Measure inputs. No feature edits or lesson credit.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TargetAction {
    Open,
    Limit(usize),
    Other,
    Both,
    Check,
    Radius,
    Stop,
    Back,
}

pub(in super::super) struct Target {
    pub(super) moving: usize,
    limits: [String; 2],
    other_limits: Option<[String; 2]>,
    checked: bool,
    trial_mm: Option<f64>,
    prior_stop: Option<u16>,
}

#[derive(Clone, PartialEq)]
pub(in super::super::super) struct Comparison {
    pub radius_mm: f64,
    pub bores_mm: [f64; 2],
    pub proposed_mm: f64,
    pub trial: Option<(usize, f64)>,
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
    pub partner: Option<Partner>,
}

#[derive(Clone, PartialEq)]
pub(in super::super::super) struct Partner {
    pub mark: usize,
    pub arc: String,
    pub limits_mm: [f64; 2],
    pub outcome: std::cmp::Ordering,
    pub common: bool,
    pub finer: Option<String>,
}

impl Comparison {
    fn candidate(&self) -> Option<f64> {
        (self.outcome != std::cmp::Ordering::Equal
            && self.partner.is_none()
            && self.prior_stop.is_none()
            && self.trial.is_none()
            && self.proposed_mm > 0.
            && self.proposed_mm <= f64::from(f32::MAX).sqrt()
            && (self.proposed_mm - self.radius_mm).abs() > 1e-9)
            .then_some(self.proposed_mm)
    }
}

impl Target {
    pub(super) fn for_arm(goal: ArmTarget, units: UnitSystem) -> Self {
        Self {
            moving: 1,
            limits: goal
                .limits_mm
                .map(|v| (v / readout::scale(units).0).to_string()),
            checked: true,
            other_limits: None,
            trial_mm: None,
            prior_stop: None,
        }
    }

    fn bounds(limits: &[String; 2], units: UnitSystem) -> Option<[f64; 2]> {
        let length = |s: &str| {
            let value = s.trim().parse::<f64>().ok()? * readout::scale(units).0;
            (value.is_finite() && (0.0..=f64::MAX / 4.).contains(&value)).then_some(value)
        };
        let [lo, hi] = limits.each_ref().map(|s| length(s));
        let (lo, hi) = (lo?, hi?);
        (lo < hi).then_some([lo, hi])
    }

    // Keep the original rim and its history intact. Only the overlaid
    // center moves, along the original ray in the picked face.
    pub(in super::super) fn pictured(&self, mut t: Turn) -> Turn {
        if let Some(radius) = self.trial_mm {
            let pivot = t.centers[t.pivot];
            let ray = (t.centers[self.moving] - pivot).normalize();
            t.centers[self.moving] = pivot + ray * radius;
        }
        t
    }

    pub(in super::super) fn trial_index(&self) -> Option<usize> {
        self.trial_mm.map(|_| self.moving)
    }

    pub(in super::super) fn checked(&self) -> bool {
        self.checked
    }

    pub(in super::super) fn compare(&self, t: Turn, units: UnitSystem) -> Option<Comparison> {
        if !self.checked || t.degrees == 0 || !t.moving().any(|i| i == self.moving) {
            return None;
        }
        let [lo, hi] = Self::bounds(&self.limits, units)?;
        let radius = self.trial_mm.unwrap_or_else(|| t.lengths(self.moving)[0]);
        let arc = radius * t.radians();
        let trial = self.trial_index().and_then(|i| {
            let center = self.pictured(t).centers[i];
            (0..t.count)
                .filter(|&j| j != i)
                .map(|j| {
                    let gap = center.distance(t.centers[j]) - (t.bores[i] + t.bores[j]) / 2.;
                    (j + 1, gap)
                })
                .min_by(|a, b| a.1.total_cmp(&b.1))
        });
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
        let mut stop = (trial.is_none()
            && outcome != std::cmp::Ordering::Equal
            && (lo..=hi).contains(&travel))
        .then_some(degrees);
        // A rigid lever has just one angle. Intersect the two angular
        // intervals, then check whole-degree choices against BOTH original
        // distance bands. Never discard a narrow fractional solution.
        let partner = if let Some(fields) = &self.other_limits {
            let j = t.moving().find(|&i| i != self.moving)?;
            let [a, b] = Self::bounds(fields, units)?;
            let r = t.lengths(j)[0];
            let other = r * t.radians();
            let other_outcome = other.partial_cmp(&other.clamp(a, b))?;
            let start = (lo / radius).max(a / r);
            let end = (hi / radius).min(b / r).min(std::f64::consts::TAU);
            stop = None;
            let mut finer = None;
            if other_outcome != std::cmp::Ordering::Equal || outcome != std::cmp::Ordering::Equal {
                let mid = ((start + end) / 2.).to_degrees();
                let works = |degrees: f64| {
                    let theta = degrees.to_radians();
                    degrees > 0.
                        && degrees <= 360.
                        && (lo..=hi).contains(&(radius * theta))
                        && (a..=b).contains(&(r * theta))
                };
                stop = (1u16..=360)
                    .filter(|&n| works(f64::from(n)))
                    .min_by(|&x, &y| {
                        (mid - f64::from(x))
                            .abs()
                            .total_cmp(&(mid - f64::from(y)).abs())
                    });
                // Offer a decimal only if the exact displayed number clears both limits.
                if stop.is_none() && start <= end {
                    finer = (1..=6)
                        .map(|digits| format!("{mid:.digits$}"))
                        .find(|s| s.parse().is_ok_and(works));
                }
            }
            Some(Partner {
                mark: j + 1,
                arc: length(other),
                limits_mm: [a, b],
                outcome: other_outcome,
                common: start <= end || stop.is_some(),
                finer,
            })
        } else {
            None
        };
        Some(Comparison {
            partner,
            radius_mm: radius,
            proposed_mm: (midpoint / t.radians() * 100.).round() / 100.,
            trial,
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
            other_limits: None,
            checked: false,
            trial_mm: None,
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
                        target.trial_mm = None;
                        state.overlay_key = None;
                    }
                    return Ok(json!({"read_only":true}));
                }
                ControlInput::Key(k) if k == &KeyChord::plain("Enter") => target.checked = true,
                ControlInput::Key(k) if k == &KeyChord::plain("Escape") => state.target = None,
                _ => return Ok(json!({"handled":false})),
            },
            TargetAction::Both if active && target.other_limits.is_some() => {
                target.other_limits = None;
                target.checked = false;
            }
            TargetAction::Other | TargetAction::Both if active && turn.count == 3 => {
                if op == TargetAction::Both {
                    if target.trial_mm.is_some()
                        || target.prior_stop.is_some()
                        || target
                            .compare(turn, state.units)
                            .is_none_or(|c| c.outcome != std::cmp::Ordering::Equal)
                    {
                        return Err("Start from a travel that meets its limits.".into());
                    }
                    target.other_limits = Some(target.limits.clone());
                }
                if let Some(fields) = &mut target.other_limits {
                    if Target::bounds(&target.limits, state.units).is_none() {
                        target.checked = true;
                        state.generation = state.generation.saturating_add(1);
                        return Ok(json!({"handled":true,"read_only":true}));
                    }
                    std::mem::swap(fields, &mut target.limits);
                }
                target.moving = turn
                    .moving()
                    .find(|i| *i != target.moving)
                    .ok_or("Pick a third rim first.")?;
                target.checked = false;
                target.trial_mm = None;
            }
            TargetAction::Radius if active => {
                if target.trial_mm.take().is_none() {
                    target.trial_mm = Some(
                        target
                            .compare(turn, state.units)
                            .and_then(|c| c.candidate())
                            .ok_or("Check a missed target first.")?,
                    );
                }
            }
            TargetAction::Check if active => target.checked = true,
            TargetAction::Stop if active && target.trial_mm.is_none() => {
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

// Rotate the line of centers onto the page. Both diameters and the
// center spacing use the same scale. The readings resolve subpixel gaps.
fn rim_detail(
    world: &mut World,
    camera: Entity,
    widgets: &mut chrome::Widgets,
    [x, y, w, h]: [f32; 4],
    [near, mark]: [usize; 2],
    diameters: [f64; 2],
    gap: f64,
) {
    let theme = native_viewport::ui::theme(world);
    let [a, b] = diameters.map(|d| d / 2.);
    let distance = (a + b + gap).max(0.);
    let min = (-a).min(distance - b);
    let max = a.max(distance + b);
    let scale = (f64::from(w - 80.) / (max - min)).min(f64::from(h - 8.) / (2. * a.max(b)));
    let px_at = |v: f64| x + w / 2. + ((v - (max + min) * 0.5) * scale) as f32;
    let cy = y + h / 2.;
    let z = MEASURE_CONTENT;
    for (key, cx, r, color, label, left) in [
        ("near", px_at(0.), a, theme.ink, format!("#{near}"), x + 3.),
        (
            "trial",
            px_at(distance),
            b,
            theme.accent,
            format!("Try {mark}"),
            x + w - 36.,
        ),
    ] {
        let radius = (r * scale) as f32;
        let disk = |r| Node {
            border_radius: BorderRadius::MAX,
            ..chrome::rect(cx - r, cy - r, r * 2., r * 2.)
        };
        widgets.panel(
            world,
            camera,
            &format!("radius-{key}"),
            disk(radius),
            color.with_alpha(0.33),
            z,
        );
        widgets.panel(
            world,
            camera,
            &format!("radius-{key}-dot"),
            disk(1.75),
            color,
            z + 1,
        );
        widgets.text(
            world,
            camera,
            &format!("radius-{key}-name"),
            chrome::rect(left, cy - 8., 36., 18.),
            &label,
            11.,
            z,
        );
    }
    let (a, b) = (px_at(a), px_at(distance - b));
    if (a - b).abs() >= 1. {
        widgets.panel(
            world,
            camera,
            "radius-web",
            chrome::rect(a.min(b), cy - 1.5, (a - b).abs(), 3.),
            theme.ink,
            z + 2,
        );
    }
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
    let radius = target.trial_mm.unwrap_or_else(|| t.lengths(i)[0]);
    let arc = radius * t.radians();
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
    let paired = target.other_limits.is_some();
    let show_both = paired
        || (t.count == 3
            && target.prior_stop.is_none()
            && target.trial_mm.is_none()
            && result
                .as_ref()
                .is_some_and(|c| c.outcome == std::cmp::Ordering::Equal));
    let proposal = result.as_ref().and_then(Comparison::candidate);
    let trial = result.as_ref().and_then(|c| c.trial);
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
        if let Some(p) = c.partner {
            let status = |outcome| match outcome {
                std::cmp::Ordering::Equal => "meets",
                std::cmp::Ordering::Less => "short",
                std::cmp::Ordering::Greater => "over",
            };
            let decision = if inside && p.outcome == std::cmp::Ordering::Equal {
                "Both jobs fit this turn.".to_string()
            } else if let Some(d) = c.stop {
                format!("Both fit at {d}°.")
            } else if let Some(d) = p.finer {
                format!("Both fit at {d}°.")
            } else if p.common {
                "Needs a fractional angle.".into()
            } else {
                "No shared turn up to 360°.".into()
            };
            lines = vec![
                format!("#{mark} {} · {}", c.arc, status(c.outcome)),
                format!("#{} {} · {}", p.mark, p.arc, status(p.outcome)),
                decision,
                format!("Editing limits for #{mark}"),
            ];
        } else if let Some((near, gap)) = c.trial {
            let (kind, separation) = if gap < -1e-9 {
                ("Overlap", -gap)
            } else if gap <= 1e-9 {
                ("Touch", 0.)
            } else {
                ("Gap", gap)
            };
            lines = vec![
                format!("Trial radius · {}", c.radius),
                format!("Arc ≈ {}", c.arc),
                format!("{direction} {}", c.margin),
                format!(
                    "{kind} to #{near} · {}",
                    readout::trial_length(separation, units)
                ),
                "Picked rims only · no edit".into(),
            ];
        }
    } else if target.checked {
        lines.push("Start at zero or above.".into());
        lines.push("Max must exceed Min.".into());
    } else {
        lines.push(format!(
            "Pivot to center ≈ {} {unit}",
            display(radius, units)
        ));
        lines.push(if paired {
            format!("Set limits for hole {mark}.")
        } else {
            "Will it travel far enough?".into()
        });
        lines.push("Enter both limits. Try Check.".into());
    }
    let show_radius = proposal.is_some() || target.trial_mm.is_some();
    let mut available = h
        - 174.
        - if option.is_some() || show_radius || show_both {
            32.
        } else {
            0.
        };
    if let Some((near, gap)) = trial {
        // The trip and its margin stay above. Use the remaining space
        // for the second decision, even at a high Windows display scale.
        let height = (available - lines.len() as f32 * 16.).min(68.);
        if height >= 32. {
            available -= height;
            let diameters = [t.bores[near - 1], t.bores[i]];
            rim_detail(
                world,
                camera,
                widgets,
                [x + 10., y + 130. + available, inner, height],
                [near, mark],
                diameters,
                gap,
            );
        }
    // Like the paper strip in A2h, put the arc mark against the goal band.
    } else if let Some([lo, hi]) =
        Target::bounds(&target.limits, units).filter(|_| available >= 143. && target.checked)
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
    let split = (show_radius || show_both) && option.is_some();
    let col = if split { (inner - 4.) / 2. } else { inner };
    if show_both {
        let (label, caption) = if paired {
            ("Keep only this hole’s limits", "One job")
        } else {
            ("Give both moving holes separate travel limits", "Both jobs")
        };
        let b = widgets.button(
            world,
            camera,
            "target-both",
            InterfaceControl::button("solid/measure", label),
            Some(caption),
            command(TargetAction::Both),
            outline(0., h - 70., col),
            None,
            z,
        )?;
        interface_shell::caption_size(world, b, font);
    } else if show_radius {
        let (label, caption) = if let Some(mm) = proposal {
            (
                format!(
                    "Try radius {} for hole {mark}",
                    readout::trial_length(mm, units)
                ),
                "Try radius",
            )
        } else {
            (
                format!("Restore original position of hole {mark}"),
                "Original holes",
            )
        };
        let b = widgets.button(
            world,
            camera,
            "target-radius",
            InterfaceControl::button("solid/measure", label),
            Some(caption),
            command(TargetAction::Radius),
            outline(0., h - 70., col),
            None,
            z,
        )?;
        interface_shell::caption_size(world, b, font);
    }
    if let Some((label, caption)) = option {
        let caption = if split {
            caption.trim_start_matches("Keep holes · ")
        } else {
            &caption
        };
        let b = widgets.button(
            world,
            camera,
            "target-stop",
            InterfaceControl::button("solid/measure", label),
            Some(caption),
            command(TargetAction::Stop),
            outline(inner - col, h - 70., col),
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
