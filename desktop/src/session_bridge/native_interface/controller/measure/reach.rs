//! Compare a requested insertion with the axial extent of the selected passage.
use super::*;

/// Axial section through this one verified cylinder. The walls and pin
/// thickness are schematic. All three axial positions share one scale.
pub(in super::super::super) struct Reach {
    end: f64,
    floor: bool,
    wanted: f64,
    tried: bool,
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
            tried: study.rule.tried,
            gaps,
        })
    }

    pub(in super::super) fn for_guide(study: &Study) -> Option<Result<Self, &'static str>> {
        if !study.rule.depth {
            return None;
        }
        Some(Self::read(study))
    }

    /// The same section is used in the panel and in the open-book explanation.
    pub(in super::super::super) fn draw(
        &self,
        world: &mut World,
        camera: Entity,
        widgets: &mut chrome::Widgets,
        [x, y, w, h]: [f32; 4],
        z: i32,
    ) {
        let theme = native_viewport::ui::theme(world);
        let area = |left, top, width, height| {
            chrome::rect(x + left, y + (h - 53.) / 2. + top, width, height)
        };
        let at = |d: f64| (d / self.wanted.max(self.end)) as f32 * (w - 46.);
        let stop = at(self.end);
        let goal = at(self.wanted);
        for (key, top) in [("wall-top", 8.), ("wall-bottom", 39.)] {
            widgets.panel(world, camera, key, area(23., top, stop, 6.), theme.ink, z);
        }
        if self.floor {
            widgets.panel(
                world,
                camera,
                "wall-end",
                area(23. + stop, 8., 5., 37.),
                theme.ink,
                z,
            );
        }
        let travel = if !self.tried || self.gaps.nominal.gap() < 0. {
            0.
        } else if self.floor {
            goal.min(stop)
        } else {
            goal
        };
        widgets.panel(
            world,
            camera,
            "trial-pin",
            area(10., 20., 13. + travel, 13.),
            theme.accent,
            z,
        );
        widgets.panel(
            world,
            camera,
            "target-tip",
            area(22. + goal, 0., 2., 53.),
            theme.mute,
            z + 1,
        );
    }

    pub(in super::super::super) fn label(&self) -> String {
        let end = if self.floor { "Floor" } else { "Exit" };
        format!(
            "{}    ·    {end} {} mm    ·    Goal {} mm",
            if self.tried {
                "Your section"
            } else {
                "Predict"
            },
            number(self.end),
            number(self.wanted)
        )
    }

    pub(in super::super::super) fn guidance(&self, step: usize) -> String {
        if !self.tried {
            return match step {
                0 => "Start at the left rim. The line marks your goal. Point to the place you think the pin will stop.".into(),
                1 => "Follow the path with your finger. Can the pin get in? Is the far end open? Make a prediction, then choose Try in Depth.".into(),
                2 => "This length has no result yet. Choose Try in Depth to check the pin. Changing the length clears the old result.".into(),
                _ => "Use a positive length measured from the left rim. Try the same length with a different pin to separate width from depth.".into(),
            };
        }
        let blocked = self.gaps.nominal.gap() < 0.;
        match step {
            0 if blocked => "Look at the opening first. Is the pin wider than the hole? Moving the far end cannot change the entrance.".into(),
            0 => "Read from the left rim. The line marks your goal. Is there a wall across the passage, or can the pin come out?".into(),
            1 if blocked => format!("The pin is {} mm wider than the hole. Close Help, return to Gap rule and choose a narrower pin. Try the same insertion.",number(-self.gaps.nominal.gap())),
            1 => format!("Subtract {} mm at the {} from {} mm requested. What would a negative answer tell you? Check before rounding.",number(self.end),if self.floor {"floor"}else{"exit"},number(self.wanted)),
            2 if blocked => "The first stop is the entrance. Changing the depth cannot repair a width mismatch. Try a smaller pin before comparing lengths.".into(),
            2 => self.compare_lengths(),
            _ if blocked => "Close Help and compare the diameters in Gap rule. Check the biggest allowed pin against the smallest hole too.".into(),
            _ if self.floor => "Close Help and choose History. Did the body extend behind the cut start? Follow Needs and compare the saved settings.".into(),
            _ => "An exit is open. A positive difference means the tip sticks out. Check the next part for room beyond the guide.".into(),
        }
    }

    fn compare_lengths(&self) -> String {
        use std::cmp::Ordering::{Equal, Greater, Less};
        let delta = self.delta();
        let why = match (self.floor,delta.total_cmp(&0.)) {
            (true,Greater) => "The missing travel is inside solid material. Changing the width alone leaves the floor in place.",
            (false,Greater) => "That length sticks out. Look at the next part. Is there enough room beyond the guide?",
            (true,Less) => "The tip stops before the floor. A little space at the end can be too small to see in this view.",
            (false,Less) => "The passage is open, but the tip is still inside. How much farther would it need to go to come out?",
            (true,Equal) => "The tip just touches the floor. There is no extra travel. What if the real hole is a little shallower?",
            (false,Equal) => "The tip is flush with the exit. To stick out, it must go farther. Check what is beyond the guide.",
        };
        format!("Goal minus length = {} mm. {why}", number(delta))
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
        MEASURE_CONTENT,
    );
    widgets.text(
        world,
        camera,
        "reach-end",
        row(60., 20.),
        &end,
        11.5,
        MEASURE_CONTENT,
    );
    widgets.text(
        world,
        camera,
        "reach-label",
        area(10., 90., 90., 20.),
        "Insert (mm)",
        11.5,
        MEASURE_CONTENT,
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
        MEASURE_CONTENT,
    )?;
    if let Ok(r) = &reach {
        r.draw(
            world,
            camera,
            widgets,
            [x, y + 124., w, 53.],
            MEASURE_CONTENT,
        );
        widgets.text(
            world,
            camera,
            "reach-key",
            row(183., 22.),
            "Entry at left · line marks goal",
            10.5,
            MEASURE_CONTENT,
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
        MEASURE_CONTENT,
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
            MEASURE_CONTENT,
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
        MEASURE_CONTENT,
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
        MEASURE_CONTENT,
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
