//! Test a proposed vertical post against a measured, placed opening. The post
//! is a construction at the entrance plane, never a solid or a recorded fit.
use super::*;

#[derive(Default)]
pub(super) struct Post {
    pub(super) open: bool,
    fields: [String; 2],
    checked: bool,
}

#[derive(Clone, Copy)]
pub(crate) struct Margin {
    pub(crate) rim: DVec3,
    pub(crate) axis: DVec3,
    pub(crate) pin: f64,
    pub(crate) centered: f64,
    pub(crate) offset: f64,
    pub(crate) near: f64,
    pub(crate) tight: f64,
    pub(crate) loose: f64,
}

// Carry a checked proposal, not an edge id, through a private rebuild.
// New edges can receive unrelated ids after an upstream edit.
#[derive(Clone, Copy)]
pub(crate) struct PostGoal {
    body: BodyId,
    occurrence: Option<u64>,
    center: DVec3,
    axis: DVec3,
    sizes: [Option<f64>; 3],
}
pub(crate) fn post_goal(world: &World, receipt: &workspace::DocumentReceipt) -> Option<PostGoal> {
    if !history::tracing(world) {
        return None;
    }
    let state = current_measurement(world, receipt)?;
    let [pick] = state.selections.as_slice() else {
        return None;
    };
    let study = state.fit.as_ref()?;
    let m = study.post_margin()?;
    Some(PostGoal {
        body: pick.body_id,
        occurrence: pick.occurrence_id,
        center: m.rim,
        axis: m.axis,
        sizes: study.inputs(),
    })
}

impl PostGoal {
    pub(crate) fn recheck(
        self,
        frame: &native_viewport::ViewportModel,
        original: bool,
    ) -> Option<Margin> {
        let scene = &frame.document.scene;
        let body = scene.bodies.iter().find(|b| b.id == self.body)?;
        // Only a unique cylindrical wall is unambiguous without stable naming.
        if !scene.errors.is_empty()
            || !body.display_warnings.is_empty()
            || body.faces.iter().filter(|f| f.cylinder.is_some()).count() != 1
        {
            return None;
        }
        let (translation, rotation) = if let Some(id) = self.occurrence {
            let pose = frame
                .instance_body_poses
                .iter()
                .find(|p| p.body_id == self.body && p.occurrence_id.0 == id && p.visible)?;
            (pose.translation, pose.rotation)
        } else {
            if !frame.instance_body_poses.is_empty() {
                return None;
            }
            frame
                .body_poses
                .iter()
                .find(|p| p.body_id == self.body)
                .map(|p| (p.translation, p.rotation))
                .unwrap_or(([0.; 3], [0., 0., 0., 1.]))
        };
        let spin = DQuat::from_array(rotation).normalize();
        let offset = DVec3::from_array(translation);
        let mut candidates = body.edges.iter().filter_map(|e| {
            let c = e
                .circle
                .filter(|c| c.closed && c.radius.is_finite() && c.radius > 0.)?;
            let n = spin * DVec3::new(c.normal.x, c.normal.y, c.normal.z).try_normalize()?;
            let p = offset + spin * DVec3::new(c.center.x, c.center.y, c.center.z);
            if !p.is_finite()
                || !n.is_finite()
                || n.cross(DVec3::Z).length() >= 1e-10
                || !matches!(channel(body, e), Some(Channel::Exit(_)))
            {
                return None;
            }
            Some((p, 2. * c.radius))
        });
        let (a, d) = candidates.next()?;
        let (b, r) = candidates.next()?;
        if candidates.next().is_some()
            || (r - d).abs() > 1e-6
            || (a.x - b.x).hypot(a.y - b.y) > 1e-6
        {
            return None;
        }
        let rim = if (a.z - self.center.z).abs() <= (b.z - self.center.z).abs() {
            a
        } else {
            b
        };
        if original && rim.distance(self.center) > 1e-6 {
            return None;
        }
        let gaps = Gaps::for_hole(d, self.sizes).ok()?;
        Some(Margin::at(rim, self.axis.x, self.axis.y, &gaps))
    }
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
        Ok(Margin::at(rim, x, y, &gaps))
    }
    pub(in super::super) fn post_margin(&self) -> Option<Margin> {
        if !self.post.open || !self.post.checked {
            return None;
        }
        self.trial().ok()
    }
}

impl Margin {
    fn at(rim: DVec3, x: f64, y: f64, gaps: &Gaps) -> Self {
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
        Self {
            rim,
            axis,
            pin: gaps.nominal.pin,
            offset,
            centered: gaps.nominal.gap() * 0.5,
            near: margin(&gaps.nominal),
            tight: margin(&gaps.small),
            loose: margin(&gaps.large),
        }
    }
    pub(crate) fn draw(&self, line: &mut impl FnMut(Vec3, Vec3, [f32; 4], Option<String>)) {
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

    pub(in super::super) fn history_line(&self) -> String {
        let pair = |p: DVec3| format!("X {}   Y {}", number(p.x), number(p.y));
        let line = format!(
            "Model rim {}\nTrial post {} mm",
            pair(self.rim),
            pair(self.axis)
        );
        if line.lines().any(|l| l.chars().count() > 38) {
            format!("Model center offset {} mm", number(self.offset))
        } else {
            line
        }
    }

    // A millimeter-scale hole can hide a micron-scale miss. Draw the locus of
    // allowable post centers instead. Keep the numeric decision at full precision.
    fn center_map(
        &self,
        world: &mut World,
        camera: Entity,
        widgets: &mut chrome::Widgets,
        [x, y, w, h]: [f32; 4],
    ) {
        let theme = native_viewport::ui::theme(world);
        let (cx, cy) = (x + 43., y + h - 81.);
        let scale = 28. / self.offset.max(self.centered);
        let radius = (scale * self.centered) as f32;
        let d = self.axis - self.rim;
        let (dx, dy) = ((scale * d.x) as f32, (-scale * d.y) as f32);
        let disc = |x, y, r: f32| Node {
            border_radius: BorderRadius::all(px(r)),
            ..chrome::rect(x - r, y - r, r * 2., r * 2.)
        };
        let z = MEASURE_CONTENT;
        widgets.panel(
            world,
            camera,
            "post-limit",
            disc(cx, cy, radius),
            theme.ink,
            z,
        );
        if radius > 1.5 {
            widgets.panel(
                world,
                camera,
                "post-inner",
                disc(cx, cy, radius - 1.5),
                theme.panel.with_alpha(1.),
                z + 1,
            );
        }
        for (key, left, top, width, height) in [
            ("post-axis-x", cx - 4., cy - 0.5, 8., 1.),
            ("post-axis-y", cx - 0.5, cy - 4., 1., 8.),
            ("post-leg-x", cx + dx.min(0.), cy - 0.5, dx.abs(), 1.),
            ("post-leg-y", cx + dx - 0.5, cy + dy.min(0.), 1., dy.abs()),
        ] {
            if width >= 1. && height >= 1. {
                widgets.panel(
                    world,
                    camera,
                    key,
                    chrome::rect(left, top, width, height),
                    theme.mute,
                    z + 2,
                );
            }
        }
        widgets.panel(
            world,
            camera,
            "post-dot",
            disc(cx + dx, cy + dy, 3.),
            theme.accent,
            z + 3,
        );
        let position = if self.near < 0. {
            "outside"
        } else if self.near > 0. {
            "inside"
        } else {
            "on ring"
        };
        let text = format!(
            "Nominal · {position}\nX shift {}\nY shift {}",
            number(d.x),
            number(d.y)
        );
        widgets.text(
            world,
            camera,
            "post-deltas",
            chrome::rect(x + 83., cy - 23., w - 92., 50.),
            &text,
            11.,
            z,
        );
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
            "{} · {} mm\nOffset · {}\n{condition} · {} mm",
            if self.centered < 0. {
                "Per side"
            } else {
                "Offset limit"
            },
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
        if self.centered < 0. {
            out.push_str("\nToo wide even on center.");
        } else if self.tight < 0. && self.tight != self.loose {
            out.push_str("\nNegative means short.");
        } else if self.tight == 0. {
            out.push_str(if self.tight == self.loose {
                "\nNo room for error."
            } else {
                "\nTight pair touches."
            });
        } else if self.near < 0. {
            let d = self.axis - self.rim;
            let scale = self
                .axis
                .abs()
                .max(self.rim.abs())
                .max_element()
                .max(self.pin);
            if self.centered - d.x.abs().max(d.y.abs()) > 8. * f64::EPSILON * scale
                && self.tight == self.loose
            {
                out.push_str("\nX or Y alone clears.\nTogether they miss.");
            } else if self.tight == self.loose {
                out.push_str("\nCheck moves in History.");
            }
        } else if self.tight > 0. && self.tight == self.loose {
            out.push_str("\nCheck depth too.");
        }
        out
    }
}

pub(super) fn answer(study: &Study) -> String {
    match study.trial() {
        Err(problem) => problem.into(),
        Ok(m) if study.post.checked => m.result(),
        Ok(_) => "Which side runs out of room first? Check XY draws the post in pink. On the small map, its center must stay inside the ring for a gap.".into(),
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
    let result = answer(study);
    if let Some(m) = study.post_margin().filter(|m| {
        m.centered > 0.
            && result.lines().count() as f32 * 14. <= h - 268.
            && result.lines().all(|l| l.chars().count() <= 30)
    }) {
        m.center_map(world, camera, widgets, [x, y, w, h]);
        widgets.text(
            world,
            camera,
            "post-result",
            area(10., 153., w - 20., h - 268.),
            &result,
            11.5,
            MEASURE_CONTENT,
        );
    } else {
        widgets.text(
            world,
            camera,
            "post-result",
            area(10., 156., w - 20., h - 202.),
            &result,
            11.5,
            MEASURE_CONTENT,
        );
    }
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
