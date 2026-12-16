//! Test a proposed vertical post against a measured, placed opening. The post
//! is a construction at the entrance plane, never a solid or a recorded fit.
use super::*;

#[derive(Default)]
pub(super) struct Post {
    pub(super) open: bool,
    fields: [String; 2],
    checked: bool,
}

pub(in super::super::super) struct Margin {
    rim: DVec3,
    axis: DVec3,
    pin: f64,
    pub(in super::super::super) centered: f64,
    pub(in super::super::super) offset: f64,
    pub(in super::super::super) near: f64,
    pub(in super::super::super) tight: f64,
    pub(in super::super::super) loose: f64,
}

fn coordinate(text: &str) -> Option<f64> {
    let value = text.trim();
    let n = dimension(value.strip_prefix(['-', '+']).unwrap_or(value))?;
    Some(if value.starts_with('-') { -n } else { n })
}

impl Study {
    fn trial(&self) -> Result<Margin, &'static str> {
        let rim = self
            .vertical_rim
            .ok_or("Choose a round hole parallel to model Z.")?;
        let gaps = self.gaps()?;
        let [Some(x), Some(y)] = self.post.fields.each_ref().map(|s| coordinate(s)) else {
            return Err("Give the post’s X and Y in mm from the model origin. Use a minus sign for the other side.");
        };
        let axis = DVec3::new(x, y, rim.z);
        let offset = (x - rim.x).hypot(y - rim.y);
        // Allow for cancellation at the size of the coordinates, not the
        // rounded width displayed in Measure. Resolve contact conservatively.
        let scale = x
            .abs()
            .max(y.abs())
            .max(rim.x.abs())
            .max(rim.y.abs())
            .max(gaps.large.hole)
            .max(gaps.small.pin);
        let margin = |pair: &Pair| {
            let m = pair.gap() * 0.5 - offset;
            if m.abs() <= 8. * f64::EPSILON * scale {
                0.
            } else {
                m
            }
        };
        Ok(Margin {
            rim,
            axis,
            pin: gaps.nominal.pin,
            offset,
            centered: gaps.nominal.gap() * 0.5,
            near: margin(&gaps.nominal),
            tight: margin(&gaps.small),
            loose: margin(&gaps.large),
        })
    }
    pub(in super::super) fn post_margin(&self) -> Option<Margin> {
        if !self.post.open || !self.post.checked {
            return None;
        }
        self.trial().ok()
    }
}

impl Margin {
    pub(in super::super) fn draw(
        &self,
        line: &mut impl FnMut(Vec3, Vec3, [f32; 4], Option<String>),
    ) {
        // The OCCT report already includes the selected occurrence's pose.
        let ink = [1., 0.19, 0.67, 1.];
        let point = |i: usize| {
            let (sin, cos) = (std::f64::consts::TAU * i as f64 / 64.).sin_cos();
            (self.axis + DVec3::new(cos, sin, 0.) * (self.pin * 0.5)).as_vec3()
        };
        let mut from = point(0);
        for i in 1..=64 {
            let to = point(i);
            line(from, to, ink, None);
            from = to;
        }
        if self.offset > 0. {
            line(self.rim.as_vec3(), self.axis.as_vec3(), ink, None);
        }
        for d in [Vec3::X, Vec3::Y] {
            let mark = d * self.pin as f32 * 0.07;
            line(
                self.axis.as_vec3() - mark,
                self.axis.as_vec3() + mark,
                ink,
                None,
            );
        }
    }

    fn result(&self) -> String {
        let condition = if self.near < 0. {
            "Short by"
        } else if self.near == 0. {
            "Contact"
        } else {
            "Near side"
        };
        let mut out = format!(
            "Centered · {} per side\nOffset · {}\n{condition} · {} mm",
            number(self.centered),
            number(self.offset),
            number(self.near.abs())
        );
        if self.tight != self.loose {
            out.push_str(&format!(
                "\nTight {}   Loose {}",
                number(self.tight),
                number(self.loose)
            ));
        }
        let message = if self.loose < 0. {
            if self.centered < 0. {
                "Too wide even on center at nominal size."
            } else {
                "Outside the opening. Must the post stay there?"
            }
        } else if self.tight < 0. {
            "A tight pair misses. Negative means short."
        } else if self.tight == 0. {
            "Contact leaves no room for error."
        } else {
            "Room at the rim. Check depth and the rest of the part."
        };
        format!("{out}\n{message}")
    }
}

pub(super) fn answer(study: &Study) -> String {
    match study.trial() {
        Err(problem)=>problem.into(),
        Ok(m) if study.post.checked => m.result(),
        Ok(_) => "Point to the side that will run out of room first. Will the post stay inside the rim? Check to draw it in pink.".into(),
    }
}

pub(super) fn act(study: &mut Study, command: Command, input: &ControlInput) -> Result<(), String> {
    match (command, input) {
        (Command::Allowance(i @ 0..=1), ControlInput::SetValue(value)) => {
            study.post.checked = false;
            study.post.fields[i].clone_from(value);
        }
        (Command::Allowance(_), ControlInput::Key(k)) if k == &KeyChord::plain("Enter") => {
            study.post.checked = study.trial().is_ok();
        }
        (Command::CheckGap, _)
            if crate::session_bridge::native_interface::is_activation(input)
                && study.trial().is_ok() =>
        {
            study.post.checked = !study.post.checked;
        }
        _ => return Err("Return to Pin gap to change sizes.".into()),
    }
    Ok(())
}

pub(super) fn paint(
    world: &mut World,
    camera: Entity,
    state: &mut State,
    [x, y, w, h]: [f32; 4],
) -> Result<(), String> {
    let study = state.fit.as_ref().ok_or("Open Pin gap")?;
    let rim = study.vertical_rim.ok_or("Pick a vertical hole first")?;
    let gaps = study.gaps()?;
    let show = study.post.checked;
    let widgets = &mut state.widgets;
    let area = |left, top, width, height| chrome::rect(x + left, y + top, width, height);
    let button = |left, top, width| Node {
        border: UiRect::all(px(1.)),
        border_radius: BorderRadius::all(px(5.)),
        ..area(left, top, width, 27.)
    };
    let heading = format!(
        "Model XY · mm   Pin Ø {}\nHole X {}   Y {}",
        number(gaps.nominal.pin),
        number(rim.x),
        number(rim.y)
    );
    widgets.text(
        world,
        camera,
        "post-origin",
        area(10., 39., w - 20., 48.),
        &heading,
        11.5,
        MEASURE_CONTENT,
    );
    for (index, (label, caption)) in [
        ("Post X in model millimeters", "Post X"),
        ("Post Y in model millimeters", "Post Y"),
    ]
    .into_iter()
    .enumerate()
    {
        let top = 89. + index as f32 * 32.;
        widgets.text(
            world,
            camera,
            caption,
            area(10., top + 5., 55., 20.),
            caption,
            11.5,
            MEASURE_CONTENT,
        );
        let mut field = InterfaceControl::button("solid/measure", label);
        field.field = ControlField::Text {
            value: study.post.fields[index].clone(),
            read_only: false,
            selection: None,
        };
        field.owned_keys = vec![KeyChord::plain("Enter"), KeyChord::plain("Escape")];
        widgets.button(
            world,
            camera,
            label,
            field,
            None,
            NativeCommand::Measure(state.generation, Command::Allowance(index)),
            button(68., top, w - 78.),
            None,
            MEASURE_CONTENT,
        )?;
    }
    widgets.text(
        world,
        camera,
        "post-result",
        area(10., 156., w - 20., h - 202.),
        &answer(study),
        11.5,
        MEASURE_CONTENT,
    );
    let width = if show { (w - 28.) / 3. } else { (w - 24.) / 2. };
    let commands = [
        (
            "post-back",
            "Back to Pin gap",
            "Pin gap",
            Command::Post,
            10.,
        ),
        (
            "post-history",
            "Trace the measured body in Design History",
            "History",
            Command::BodyHistory,
            14. + width,
        ),
        (
            "post-check",
            if show {
                "Hide the trial post"
            } else {
                "Check post position"
            },
            if show { "Hide" } else { "Check XY" },
            Command::CheckGap,
            w - 10. - width,
        ),
    ];
    for (key, label, short, command, left) in commands {
        if command == Command::BodyHistory && !show {
            continue;
        }
        let mut control = InterfaceControl::button("solid/measure", label);
        control.disabled = command == Command::CheckGap && study.trial().is_err();
        let entity = widgets.button(
            world,
            camera,
            key,
            control,
            Some(short),
            NativeCommand::Measure(state.generation, command),
            button(left, h - 39., width),
            None,
            MEASURE_CONTENT,
        )?;
        interface_shell::caption_size(world, entity, 11.5);
    }
    Ok(())
}
