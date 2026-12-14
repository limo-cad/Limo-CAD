//! Compare a requested insertion with the axial extent of the selected passage.
use super::*;

/// Axial section through this one verified cylinder. The walls and pin
/// thickness are schematic. All three axial positions share one scale.
struct Reach {
    end: f64,
    floor: bool,
    wanted: f64,
    gaps: Gaps,
}

pub(in super::super::super) struct Insertion {
    pub wanted: String,
    pub end: String,
    pub floor: bool,
    pub delta: f64,
    pub distance: String,
    pub across: String,
    pub tight: String,
    pub blocked: bool,
    pub can_bind: bool,
}

pub(in super::super) fn reading(study: &Study) -> Option<Insertion> {
    if !study.rule.depth || !study.rule.tried {
        return None;
    }
    let r = Reach::read(study).ok()?;
    let delta = r.delta();
    let across = r.gaps.nominal.gap();
    let tight = r.gaps.small.gap();
    Some(Insertion {
        wanted: number(r.wanted),
        end: number(r.end),
        floor: r.floor,
        delta,
        distance: number(delta.abs()),
        across: number(across),
        tight: number(tight),
        blocked: across < 0.,
        can_bind: tight <= 0.,
    })
}

impl Reach {
    fn read(study: &Study) -> Result<Self, &'static str> {
        let Target::One { path, .. } = study.target else {
            return Err(NOT_A_HOLE);
        };
        let [_, hole, pin] = study.inputs();
        let gaps = study.pairs([dimension(&study.rule.fields[2]), hole, pin])?;
        let wanted = dimension(&study.rule.length)
            .filter(|n| *n > 0.)
            .ok_or("Enter how far the tip must go from the opening in mm.")?;
        let end = match path {
            Channel::Floor(d) | Channel::Exit(d) => d,
        };
        Ok(Self {
            end,
            floor: matches!(path, Channel::Floor(_)),
            wanted,
            gaps,
        })
    }

    fn delta(&self) -> f64 {
        difference(self.wanted, self.end)
    }

    fn explain(&self) -> String {
        let delta = self.delta();
        if self.gaps.nominal.gap() < 0. {
            return "The trial pin is wider than the hole. Go back to Gap rule and try a smaller diameter.".into();
        }
        use std::cmp::Ordering::{Greater, Less};
        let result = match (self.floor, delta.total_cmp(&0.)) {
            (true, Greater) => format!(
                "{} mm short. A wider hole would still have a floor.",
                number(delta)
            ),
            (false, Greater) => format!(
                "{} mm beyond the exit. Is there room outside?",
                number(delta)
            ),
            (true, Less) => format!("{} mm left before the floor.", number(-delta)),
            (false, Less) => format!("{} mm to go before the exit.", number(-delta)),
            (true, _) => "The tip touches the floor. No room left.".into(),
            (false, _) => "The tip ends flush with the far face.".into(),
        };
        let limits = if delta != 0. && delta.abs() < 0.001 && self.gaps.small.gap() > 0. {
            "Too small to see here. Check the real parts separately."
        } else if self.gaps.small.gap() <= 0. {
            "At the size limits a pin may bind."
        } else {
            "Assumes a straight, aligned pin."
        };
        format!("{result}\n{limits}")
    }
}

pub(super) fn paint(
    world: &mut World,
    camera: Entity,
    state: &mut State,
    [x, y, w, h]: [f32; 4],
) -> Result<(), String> {
    let study = state.fit.as_ref().ok_or("Open Gap rule")?;
    let (title, end) = study.headings()?;
    let reach = Reach::read(study);
    let shown = study.rule.tried;
    let widgets = &mut state.widgets;
    let area = |left, top, width, height| chrome::rect(x + left, y + top, width, height);
    let row = |top, height| area(10., top, w - 20., height);
    widgets.text(
        world,
        camera,
        "reach-title",
        row(41., 19.),
        &format!("{} · pin Ø {}", title, study.rule.fields[2].trim()),
        11.5,
        72,
    );
    widgets.text(world, camera, "reach-end", row(60., 20.), &end, 11.5, 72);
    widgets.text(
        world,
        camera,
        "reach-label",
        area(10., 90., 90., 20.),
        "Insert (mm)",
        11.5,
        72,
    );
    let bounds = |left, top, width| Node {
        border: UiRect::all(px(1.)),
        border_radius: BorderRadius::all(px(5.)),
        ..area(left, top, width, 28.)
    };
    let mut field =
        InterfaceControl::button("solid/measure", "Insertion from the opening in millimeters");
    field.field = ControlField::Text {
        value: study.rule.length.clone(),
        read_only: false,
        selection: None,
    };
    field.owned_keys = vec![KeyChord::plain("Enter"), KeyChord::plain("Escape")];
    widgets.button(
        world,
        camera,
        "reach-insert",
        field,
        None,
        NativeCommand::Measure(state.generation, Command::Allowance(3)),
        bounds(100., 83., w - 110.),
        None,
        72,
    )?;
    let theme = native_viewport::ui::theme(world);
    if let Ok(r) = &reach {
        let at = |d: f64| (d / r.wanted.max(r.end)) as f32 * (w - 46.);
        let stop = at(r.end);
        let goal = at(r.wanted);
        for (key, top) in [("wall-top", 132.), ("wall-bottom", 163.)] {
            widgets.panel(world, camera, key, area(23., top, stop, 6.), theme.ink, 72);
        }
        if r.floor {
            widgets.panel(
                world,
                camera,
                "wall-end",
                area(23. + stop, 132., 5., 37.),
                theme.ink,
                72,
            );
        }
        let travel = if !shown || r.gaps.nominal.gap() < 0. {
            0.
        } else if r.floor {
            goal.min(stop)
        } else {
            goal
        };
        widgets.panel(
            world,
            camera,
            "trial-pin",
            area(10., 144., 13. + travel, 13.),
            theme.accent,
            72,
        );
        widgets.panel(
            world,
            camera,
            "target-tip",
            area(22. + goal, 124., 2., 53.),
            theme.mute,
            73,
        );
        widgets.text(
            world,
            camera,
            "reach-key",
            row(183., 22.),
            "Entry at left · line marks goal",
            10.5,
            72,
        );
    }
    widgets.text(
        world,
        camera,
        "reach-result",
        row(
            if reach.is_ok() { 205. } else { 125. },
            h - if reach.is_ok() { 248. } else { 168. },
        ),
        &answer(study),
        11.5,
        72,
    );
    let width = if shown {
        (w - 28.) / 3.
    } else {
        (w - 24.) / 2.
    };
    if shown {
        let e = widgets.button(
            world,
            camera,
            "reach-history",
            InterfaceControl::button("solid/measure", "Trace the measured body in Design History"),
            Some("History"),
            NativeCommand::Measure(state.generation, Command::BodyHistory),
            bounds(14. + width, h - 39., width),
            None,
            72,
        )?;
        interface_shell::caption_size(world, e, 11.);
    }
    widgets.button(
        world,
        camera,
        "reach-back",
        InterfaceControl::button("solid/measure", "Back to Gap rule"),
        Some(if shown && w < 285. {
            "Back"
        } else {
            "Gap rule"
        }),
        NativeCommand::Measure(state.generation, Command::Reach),
        bounds(10., h - 39., width),
        None,
        72,
    )?;
    let mut check = InterfaceControl::button(
        "solid/measure",
        if shown {
            "Reset insertion"
        } else {
            "Try insertion"
        },
    );
    check.disabled = reach.is_err();
    widgets.button(
        world,
        camera,
        "reach-go",
        check,
        Some(if shown { "Reset" } else { "Try" }),
        NativeCommand::Measure(state.generation, Command::CheckGap),
        bounds(w - 10. - width, h - 39., width),
        None,
        72,
    )?;
    Ok(())
}

pub(super) fn answer(study: &Study) -> String {
    match Reach::read(study) {
        Ok(reach) if study.rule.tried => reach.explain(),
        Ok(_) => "Will the pin reach the line? What would a wider hole change?".into(),
        Err(e) => e.into(),
    }
}

pub(super) fn act(study: &mut Study, command: Command, input: &ControlInput) -> Result<(), String> {
    match (command, input) {
        (Command::Allowance(3), ControlInput::SetValue(value)) => {
            study.rule.length.clone_from(value);
            study.rule.tried = false;
        }
        (Command::Allowance(3), ControlInput::Key(k)) if k == &KeyChord::plain("Enter") => {
            study.rule.tried = Reach::read(study).is_ok();
        }
        (Command::CheckGap, _)
            if crate::session_bridge::native_interface::is_activation(input)
                && Reach::read(study).is_ok() =>
        {
            study.rule.tried = !study.rule.tried;
        }
        _ => return Err("Return to Gap rule to change the trial pin".into()),
    }
    Ok(())
}
