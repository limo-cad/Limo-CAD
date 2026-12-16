//! Turn selected hole centers around a stationary axle in the picked face.
//! Independent of the camera, assembly animation and document history.
use super::*;
#[path = "turn_target.rs"]
pub(super) mod target;
pub(in super::super) use target::Comparison;
pub(super) use target::Target;
pub(crate) use target::TargetAction;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Action {
    Open,
    Step,
    Quarter,
    Reverse,
    Pivot,
    Reset,
    Back,
}

#[derive(Clone, Copy)]
pub(super) struct Turn {
    centers: [DVec3; 3],
    bores: [f64; 3],
    count: usize,
    third: Option<limo_cad_core::EdgeId>,
    tracing: Option<usize>,
    axis: DVec3,
    pivot: usize,
    degrees: u16,
    reverse: bool,
}

// These two new layouts have the pivot and flag on the lower row of
// the top face. Resolve the edges on the opened solid. A rebuild may
// assign different edge IDs than the study that proposed the layout.
#[derive(Clone, Copy, PartialEq)]
pub(in super::super) struct ArmTarget {
    pub degrees: u16,
    pub limits_mm: [f64; 2],
    pub corner: bool,
}

pub(in super::super) fn inspect_arm(
    world: &mut World,
    engine: &AppState,
    bridge: &SessionBridgeState,
    receipt: &workspace::DocumentReceipt,
    body: u64,
    target: ArmTarget,
) -> Result<Value, String> {
    if active(world) || !available(world) {
        return Err("Finish the current tool before checking the arm".into());
    }
    let owner = &receipt.owner;
    bridge.with_native_document_receipt(engine, owner, |revision| {
        let retry = "Choose the pivot and flag again in Measure";
        if revision != receipt.revision {
            return Err(retry.into());
        }
        let occurrences = native_viewport::interface_visible_occurrences(world, body);
        let [occurrence_id] = occurrences.as_slice() else {
            return Err(retry.into());
        };
        let scene = native_viewport::interface_geometry(world).scene;
        let part = scene.bodies.iter().find(|b| b.id.0 == body).ok_or(retry)?;
        let mut rims: Vec<_> = part
            .edges
            .iter()
            .filter_map(|edge| {
                let c = edge.circle?;
                (c.closed && c.center.z > 1e-6).then_some((c.center, edge.id))
            })
            .collect();
        if rims.len() != 2 + usize::from(target.corner) {
            return Err(retry.into());
        }
        rims.sort_by(|a, b| a.0.y.total_cmp(&b.0.y));
        if (rims[0].0.y - rims[1].0.y).abs() > 1e-6 {
            return Err(retry.into());
        }
        rims[..2].sort_by(|a, b| a.0.x.total_cmp(&b.0.x));
        let [a, b] = [rims[0].1, rims[1].1].map(|edge_id| MeasurementSelection {
            body_id: BodyId(body),
            occurrence_id: *occurrence_id,
            target: MeasurementTarget::Edge { edge_id },
        });
        let third = rims.get(2).map(|r| r.1);
        open(world, engine, owner, revision, Some(a))?;
        let mut state = world.resource_mut::<State>();
        state.selections.push(b);
        state.filter = "rim".into();
        state.requested = Some(Requested::Arm(target, third));
        Ok(())
    })?;
    queue(world, engine, bridge, owner)
}

pub(super) fn check_arm(
    world: &mut World,
    owner: &DocumentContext,
    goal: ArmTarget,
    third: Option<limo_cad_core::EdgeId>,
) -> Result<(), String> {
    act(world, Action::Open)?;
    if let Some(edge_id) = third {
        let pivot = &world.resource::<State>().selections[0];
        let drive = MeasurementSelection {
            target: MeasurementTarget::Edge { edge_id },
            ..pivot.clone()
        };
        add(world, Some(drive));
    }
    let mut state = world.resource_mut::<State>();
    let turn = state
        .turn
        .as_mut()
        .filter(|t| t.third == third)
        .ok_or("Choose the through holes on one face of the arm")?;
    turn.degrees = goal.degrees;
    sight::change(world, owner, Some(sight::View::Turn))?;
    let mut state = world.resource_mut::<State>();
    state.target = Some(Target::for_arm(goal, state.units));
    Ok(())
}

pub(super) fn act(world: &mut World, action: Action) -> Result<(), String> {
    let state = world.resource::<State>();
    let start = state.turn.is_some_and(|t| t.degrees == 0);
    let mut turn = state.turn;
    match (action, &mut turn) {
        (Action::Open, None) if state.filter == "rim" && fit::pair_candidate(state) => {
            let Ok(([a, b, axis], [d1, d2])) = fit::arm(world, &state.selections) else {
                world.resource_mut::<State>().message =
                    "Use two through holes on one flat side.".into();
                return Ok(());
            };
            turn = Some(Turn {
                centers: [a, b, b],
                bores: [d1, d2, d2],
                count: 2,
                third: None,
                tracing: None,
                axis,
                pivot: 0,
                degrees: 0,
                reverse: false,
            });
        }
        (Action::Step, Some(t)) => t.degrees = (t.degrees + 29) % 360 + 1,
        (Action::Quarter, Some(t)) => t.degrees = 90,
        (Action::Reverse, Some(t)) => t.reverse = !t.reverse,
        (Action::Pivot, Some(t)) => {
            t.pivot = (t.pivot + 1) % t.count;
            t.degrees = 0;
        }
        (Action::Reset, Some(t)) => t.degrees = 0,
        (Action::Back, Some(_)) => turn = None,
        _ => return Err("Pick two circular rims first.".into()),
    }
    let owner = state.owner.clone().ok_or("Open Measure first.")?;
    if start && matches!(action, Action::Step | Action::Quarter) {
        sight::change(world, &owner, Some(sight::View::Turn))?;
    } else if matches!(action, Action::Back | Action::Pivot | Action::Reset) {
        restore(world, &owner)?;
    }
    let mut state = world.resource_mut::<State>();
    state.turn = turn;
    state.target = None;
    state.message.clear();
    state.generation = state.generation.saturating_add(1);
    Ok(())
}

pub(super) fn restore(world: &mut World, owner: &DocumentContext) -> Result<(), String> {
    if world
        .resource::<State>()
        .angle
        .is_some_and(|a| a.view == sight::View::Turn && a.current(world))
    {
        sight::change(world, owner, None)?;
    }
    Ok(())
}

// The optional third mark must be a distinct through hole in this placement.
// It never replaces the ordered Measure picks, even on an unsuccessful try.
pub(super) fn add(world: &mut World, pick: Option<MeasurementSelection>) {
    let state = world.resource::<State>();
    let Some(mut t) = state.turn else { return };
    if state.target.is_some() {
        return;
    }
    if t.pivot == 2 {
        world.resource_mut::<State>().message =
            "Hole 3 is fixed. Choose Pivot before replacing it.".into();
        return;
    }
    let point = pick.and_then(|other| {
        let [a, b] = state.selections.as_slice() else {
            return None;
        };
        let ([_, p, _], [_, bore]) = fit::arm(world, &[a.clone(), other.clone()]).ok()?;
        let MeasurementTarget::Edge { edge_id } = other.target else {
            return None;
        };
        fit::arm(world, &[b.clone(), other]).ok()?;
        Some((p, edge_id, bore))
    });
    let mut state = world.resource_mut::<State>();
    if let Some((p, id, bore)) = point {
        t.bores[2] = bore;
        t.third = Some(id);
        t.centers[2] = p;
        t.count = 3;
        t.degrees = 0;
        state.turn = Some(t);
        state.message.clear();
    } else {
        state.message = "Try a different through hole on the same side. Picks kept.".into();
    }
    state.generation = state.generation.saturating_add(1);
}

fn display(mm: f64, units: UnitSystem) -> String {
    let n = mm / readout::scale(units).0;
    if n > 0. && !(0.001..10000.).contains(&n) {
        format!("{n:.2e}")
    } else {
        format!("{n:.3}")
    }
}

pub(in super::super) struct Travel {
    units: UnitSystem,
    pub pivot: usize,
    pub degrees: u16,
    pub moving: usize,
    pub radius: f64,
    pub arc: f64,
    pub chord: f64,
    pub second: Option<(usize, f64, f64)>,
}

impl Travel {
    pub fn length(&self, mm: f64) -> String {
        format!(
            "{} {}",
            display(mm, self.units),
            readout::scale(self.units).1
        )
    }
}

impl Turn {
    fn lengths(self, i: usize) -> [f64; 3] {
        let radius = self.centers[i].distance(self.centers[self.pivot]);
        let angle = self.radians();
        let chord = if self.degrees == 360 {
            0.
        } else {
            2. * radius * (angle * 0.5).sin()
        };
        [radius, radius * angle, chord]
    }

    pub(super) fn travel(self, units: UnitSystem) -> Travel {
        let i = usize::from(self.pivot == 0);
        let [radius, arc, chord] = self.lengths(i);
        Travel {
            units,
            pivot: self.pivot + 1,
            degrees: self.degrees,
            moving: i + 1,
            radius,
            arc,
            chord,
            second: self.moving().nth(1).map(|j| {
                let [r, a, _] = self.lengths(j);
                (j + 1, r, a)
            }),
        }
    }
    // Keep the complete orbit clear of the dial and bottom navigation.
    // Use the picked occurrence's normal and preserve the viewer's side.
    pub(super) fn camera(
        self,
        world: &World,
        state: &State,
        original: native_viewport::ViewportCamera,
    ) -> Option<native_viewport::ViewportCamera> {
        let pick = state.selections.first()?;
        let square = sight::pick_camera(world, pick, original, false)?;
        let pose =
            native_viewport::interface_body_transform(world, pick.body_id.0, pick.occurrence_id);
        let center = pose.transform_point(self.centers[self.pivot].as_vec3());
        let normal = (Vec3::from_array(square.position) - Vec3::from_array(square.target))
            .try_normalize()?;
        let right = Vec3::from_array(square.up).cross(normal);
        let radius = self
            .moving()
            .map(|i| self.lengths(i)[0] as f32)
            .fold(0., f32::max);
        let target = center + right * radius * 0.95;
        let distance = 1.95 * radius / (original.vertical_fov_degrees.to_radians() * 0.5).tan();
        if !target.is_finite() || !distance.is_finite() || distance <= 0. {
            return None;
        }
        Some(native_viewport::ViewportCamera {
            position: (target + normal * distance).to_array(),
            target: target.to_array(),
            ..square
        })
    }

    pub(super) fn trace(&mut self, i: usize) -> Result<(), String> {
        if i >= self.count {
            return Err("Pick that rim again.".into());
        }
        self.tracing = Some(i);
        Ok(())
    }

    pub(super) fn history(self, state: &State) -> Option<HistoryPick> {
        let i = self.tracing?;
        let selection = if i == 2 {
            MeasurementSelection {
                target: MeasurementTarget::Edge {
                    edge_id: self.third?,
                },
                ..state.selections.first()?.clone()
            }
        } else {
            state.selections.get(i)?.clone()
        };
        let line = if i == self.pivot {
            format!("Fixed at hole {}", i + 1)
        } else {
            format!(
                "Hole {} · {} from pivot {}",
                i + 1,
                readout::trial_length(self.lengths(i)[0], state.units),
                self.pivot + 1
            )
        };
        Some(HistoryPick {
            selection,
            line,
            planes: None,
            shoulder: None,
        })
    }

    fn radians(self) -> f64 {
        f64::from(self.degrees).to_radians()
    }
    fn moving(self) -> impl Iterator<Item = usize> {
        (0..self.count).filter(move |i| *i != self.pivot)
    }
    pub(super) fn focus(self, target: &Target, endpoint: bool) -> DVec3 {
        let t = target.pictured(self);
        let pivot = t.centers[t.pivot];
        let start = t.centers[target.moving];
        if endpoint {
            pivot + DQuat::from_axis_angle(t.axis, t.angle()) * (start - pivot)
        } else {
            start
        }
    }

    fn angle(self) -> f64 {
        if self.reverse {
            -self.radians()
        } else {
            self.radians()
        }
    }

    pub(super) fn draw(
        self,
        trial: Option<usize>,
        at: impl Fn(DVec3) -> Vec3,
        line: &mut impl FnMut(Vec3, Vec3, [f32; 4], Option<String>),
    ) {
        let pivot = self.centers[self.pivot];
        let angle = self.angle();
        let start = at(pivot);
        let fixed = [1., 0.69, 0.09, 1.];
        // The panel names the pivot and the proposed replacement. During
        // a close pass a screen-sized label here would hide both rims.
        if trial.is_none() {
            line(
                start,
                start,
                fixed,
                Some(format!("Pivot {}", self.pivot + 1)),
            );
        }
        for (index, i) in self.moving().enumerate() {
            let ink = if trial == Some(i) {
                [0.14, 0.79, 0.51, 1.]
            } else if index == 0 {
                [0., 0.63, 1., 1.]
            } else {
                [1., 0.19, 0.59, 1.]
            };
            let arm = self.centers[i] - pivot;
            let mut from = at(self.centers[i]);
            if trial == Some(i) {
                let radial = arm.normalize() * (self.bores[i] * 0.5);
                let circle = |k: usize| {
                    at(self.centers[i]
                        + DQuat::from_axis_angle(self.axis, std::f64::consts::TAU * k as f64 / 64.)
                            * radial)
                };
                let mut prior = circle(0);
                for k in 1..=64 {
                    let next = circle(k);
                    line(prior, next, ink, None);
                    prior = next;
                }
            }
            line(start, from, [0.43, 0.49, 0.57, 1.], None);
            let segments = self.degrees.div_ceil(3);
            for n in 1..=segments {
                let theta = angle * f64::from(n) / f64::from(segments);
                let to = at(pivot + DQuat::from_axis_angle(self.axis, theta) * arm);
                line(from, to, ink, None);
                from = to;
            }
            if (1..360).contains(&self.degrees) {
                let origin = at(self.centers[i]);
                for k in 0..12 {
                    let u = k as f32 / 12.;
                    line(
                        origin.lerp(from, u),
                        origin.lerp(from, u + 1. / 24.),
                        ink,
                        None,
                    );
                }
            }
            line(start, from, ink, None);
            if trial.is_none() {
                line(from, from, ink, Some((i + 1).to_string()));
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
    let t = state.turn.ok_or("Pick a pivot first.")?;
    if state.target.is_some() {
        return target::paint(world, camera, state, t, [x, y, w, h]);
    }
    let compact = w < 294.;
    let foot = y + h - 74.;
    let gap = ((foot - y - 124.) / 4.).clamp(15., 32.);
    let unit = readout::scale(state.units).1;
    let value = |mm| display(mm, state.units);
    let mut label = |key: &str, text: &str, row: f32, dx: f32, width: f32, height: f32| {
        state.widgets.text(
            world,
            camera,
            key,
            chrome::rect(x + 10. + dx, y + 41. + row * gap, width, height),
            text,
            if compact { 11. } else { 13. },
            MEASURE_CONTENT,
        );
    };
    label(
        "turn-title",
        &format!("Pivot {}  ·  {}°  ·  {}", t.pivot + 1, t.degrees, unit),
        0.,
        0.,
        w - 20.,
        gap,
    );
    let col = (w - 40.) / 3.;
    for (k, title) in ["Radius", "Arc", "Chord"].into_iter().enumerate() {
        label(
            &format!("turn-col-{k}"),
            title,
            1.,
            20. + k as f32 * col,
            col,
            gap,
        );
    }
    for (idx, i) in t.moving().enumerate() {
        let row = 2. + idx as f32;
        label(
            &format!("turn-id-{i}"),
            &(i + 1).to_string(),
            row,
            0.,
            20.,
            gap,
        );
        for (k, v) in t.lengths(i).into_iter().enumerate() {
            label(
                &format!("turn-{i}-{k}"),
                &value(v),
                row,
                20. + k as f32 * col,
                col,
                gap,
            );
        }
    }
    let hint = if !state.message.is_empty() {
        &state.message
    } else if t.count == 2 {
        "Try swapping the pivot or pick a third rim. No collision check."
    } else if t.degrees == 0 {
        "Which hole will travel farther? Try 90°."
    } else if t.degrees == 360 {
        "Back at the start. How far did each center go?"
    } else {
        "Follow the arc. The dashed chord goes straight across."
    };
    label(
        "turn-hint",
        hint,
        4.,
        0.,
        w - 20.,
        foot - y - 77. - 4. * gap,
    );
    // Tie the numbered readings to the trails, even when the two markers
    // coincide. Preserve the numbered labels for non-color identification.
    for (idx, i) in t.moving().enumerate() {
        let row = 2. + idx as f32;
        let color = if idx == 0 {
            Color::srgb(0., 0.63, 1.)
        } else {
            Color::srgb(1., 0.19, 0.59)
        };
        state.widgets.panel(
            world,
            camera,
            &format!("turn-ink-{i}"),
            chrome::rect(x + 5., y + 43. + row * gap, 2.5, 11.),
            color,
            MEASURE_CONTENT,
        );
    }
    if h >= 357. && state.panel_left() && annie_cloud::enabled(world) {
        state.widgets.text(
            world,
            camera,
            "turn-here",
            chrome::rect(x + 10., foot - 71., w - 20., 35.),
            "Move Turn right to ask Annie.",
            if compact { 11. } else { 13. },
            MEASURE_CONTENT,
        );
    }
    state.widgets.text(
        world,
        camera,
        "turn-history",
        chrome::rect(x + 10., foot - 29., 59., 22.),
        "History",
        if compact { 11. } else { 13. },
        MEASURE_CONTENT,
    );
    if t.degrees != 0 {
        let b = state.widgets.button(
            world,
            camera,
            "turn-target",
            InterfaceControl::button("solid/measure", "Check arc travel against a target"),
            Some("Target"),
            NativeCommand::Measure(state.generation, Command::Target(TargetAction::Open)),
            Node {
                border: UiRect::all(px(1.)),
                border_radius: BorderRadius::all(px(5.)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..chrome::rect(x + w - 74., y + 36., 64., 25.)
            },
            None,
            MEASURE_CONTENT,
        )?;
        interface_shell::caption_size(world, b, if compact { 11. } else { 13. });
    }
    let width = (w - 78.) / t.count as f32 - 4.;
    for i in 0..t.count {
        let b = state.widgets.button(
            world,
            camera,
            &format!("turn-history-{i}"),
            InterfaceControl::button(
                "solid/measure",
                format!("Find hole {} in Design History", i + 1),
            ),
            Some(&(i + 1).to_string()),
            NativeCommand::Measure(state.generation, Command::TurnHistory(i)),
            Node {
                border: UiRect::all(px(1.)),
                border_radius: BorderRadius::all(px(5.)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..chrome::rect(x + 71. + (width + 4.) * i as f32, foot - 34., width, 28.)
            },
            None,
            MEASURE_CONTENT,
        )?;
        interface_shell::caption_size(world, b, if compact { 11. } else { 13. });
    }
    let col = (w - 28.) / 3.;
    for (act, label, caption, dx, dy, bw) in [
        (
            Action::Reset,
            "Return to starting angle",
            "Start",
            0.,
            0.,
            col,
        ),
        (
            Action::Step,
            "Advance 30 degrees",
            "+30°",
            col + 4.,
            0.,
            col,
        ),
        (
            Action::Quarter,
            "Turn a quarter circle",
            "90°",
            2. * (col + 4.),
            0.,
            col,
        ),
        (Action::Back, "Back to the two rims", "Back", 0., 34., col),
        (
            Action::Reverse,
            "Reverse turn direction",
            "Reverse",
            col + 4.,
            34.,
            col,
        ),
        (
            Action::Pivot,
            "Fix the next hole",
            "Pivot",
            2. * (col + 4.),
            34.,
            col,
        ),
    ] {
        let e = state.widgets.button(
            world,
            camera,
            &format!("turn-{act:?}"),
            InterfaceControl::button("solid/measure", label),
            Some(caption),
            NativeCommand::Measure(state.generation, Command::Turn(act)),
            Node {
                border: UiRect::all(px(1.)),
                border_radius: BorderRadius::all(px(5.)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..chrome::rect(x + 10. + dx, foot + dy, bw, 28.)
            },
            None,
            MEASURE_CONTENT,
        )?;
        interface_shell::caption_size(world, e, if compact { 11. } else { 13. });
    }
    Ok(())
}
