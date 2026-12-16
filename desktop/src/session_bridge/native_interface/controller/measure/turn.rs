//! Turn selected hole centers around a stationary axle in the picked face.
//! Independent of the camera, assembly animation and document history.
use super::*;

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
    count: usize,
    axis: DVec3,
    pivot: usize,
    degrees: u16,
    reverse: bool,
}

pub(super) fn act(world: &mut World, action: Action) -> Result<(), String> {
    let state = world.resource::<State>();
    let mut turn = state.turn;
    match (action, &mut turn) {
        (Action::Open, None) if state.filter == "rim" && fit::pair_candidate(state) => {
            let Ok([a, b, axis]) = fit::arm(world, &state.selections) else {
                world.resource_mut::<State>().message =
                    "Use two through holes on one flat side.".into();
                return Ok(());
            };
            turn = Some(Turn {
                centers: [a, b, b],
                count: 2,
                axis,
                pivot: 0,
                degrees: 0,
                reverse: false,
            });
        }
        (Action::Step, Some(t)) => t.degrees = t.degrees % 360 + 30,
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
    let mut state = world.resource_mut::<State>();
    state.turn = turn;
    state.message.clear();
    state.generation = state.generation.saturating_add(1);
    Ok(())
}

// The optional third mark must be a distinct through hole in this placement.
// It never replaces the ordered Measure picks, even on an unsuccessful try.
pub(super) fn add(world: &mut World, pick: Option<MeasurementSelection>) {
    let state = world.resource::<State>();
    let Some(mut t) = state.turn else { return };
    let point = pick.and_then(|other| {
        let [a, b] = state.selections.as_slice() else {
            return None;
        };
        let [_, p, _] = fit::arm(world, &[a.clone(), other.clone()]).ok()?;
        fit::arm(world, &[b.clone(), other]).ok()?;
        Some(p)
    });
    let mut state = world.resource_mut::<State>();
    if let Some(p) = point {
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

impl Turn {
    fn radians(self) -> f64 {
        f64::from(self.degrees).to_radians()
    }
    fn moving(self) -> impl Iterator<Item = usize> {
        (0..self.count).filter(move |i| *i != self.pivot)
    }
    pub(super) fn draw(
        self,
        at: impl Fn(DVec3) -> Vec3,
        line: &mut impl FnMut(Vec3, Vec3, [f32; 4], Option<String>),
    ) {
        let pivot = self.centers[self.pivot];
        let angle = if self.reverse {
            -self.radians()
        } else {
            self.radians()
        };
        let start = at(pivot);
        let fixed = [1., 0.69, 0.09, 1.];
        line(start, start, fixed, Some(format!("Fix {}", self.pivot + 1)));
        for (index, i) in self.moving().enumerate() {
            let ink = if index == 0 {
                [0., 0.63, 1., 1.]
            } else {
                [1., 0.19, 0.59, 1.]
            };
            let arm = self.centers[i] - pivot;
            let mut from = at(self.centers[i]);
            line(start, from, [0.43, 0.49, 0.57, 1.], None);
            let segments = self.degrees / 3;
            for n in 1..=segments {
                let theta = angle * f64::from(n) / f64::from(segments);
                let to = at(pivot + DQuat::from_axis_angle(self.axis, theta) * arm);
                line(from, to, ink, None);
                from = to;
            }
            line(start, from, ink, None);
            line(from, from, ink, Some((i + 1).to_string()));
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
    let compact = w < 294.;
    let foot = y + h - 74.;
    let gap = ((foot - y - 80.) / 5.).clamp(20., 32.);
    let (factor, unit) = match state.units {
        UnitSystem::Mm => (1., "mm"),
        UnitSystem::Cm => (10., "cm"),
        UnitSystem::In => (25.4, "in"),
    };
    let value = |mm: f64| {
        let n = mm / factor;
        if n > 0. && !(0.001..10000.).contains(&n) {
            format!("{n:.2e}")
        } else {
            format!("{n:.3}")
        }
    };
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
        &format!(
            "Pivot {}    ·    {}°    ·    {}",
            t.pivot + 1,
            t.degrees,
            unit
        ),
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
        let radius = t.centers[i].distance(t.centers[t.pivot]);
        label(
            &format!("turn-id-{i}"),
            &(i + 1).to_string(),
            row,
            0.,
            20.,
            gap,
        );
        let angle = t.radians();
        let chord = if t.degrees == 360 {
            0.
        } else {
            2. * radius * (angle * 0.5).sin()
        };
        for (k, v) in [radius, radius * angle, chord].into_iter().enumerate() {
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
        "Pick a third rim to compare paths. No collision check."
    } else if t.degrees == 0 {
        "Which hole will travel farther? Try 90°."
    } else if t.degrees == 360 {
        "Back at the start. How far did each center go?"
    } else {
        "Arc follows the turn. Chord goes straight across."
    };
    label(
        "turn-hint",
        hint,
        4.,
        0.,
        w - 20.,
        foot - y - 42. - 4. * gap,
    );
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
