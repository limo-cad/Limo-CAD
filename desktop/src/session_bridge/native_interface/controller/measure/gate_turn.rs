//! Turning a rectangular package in place is a different question from
//! turning it before entry. The two largest projections occur at different
//! angles. Use the diagonal for the continuous bound, never the sampled poses.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Pose {
    Start,
    Half,
    End,
    Widest,
    Tallest,
    Hold { half_degrees: u8, searched: bool },
}

#[derive(Clone, Copy)]
pub(crate) struct Turn {
    pub angle: f64,
    pub span: [f64; 2],
    pub held: Option<bool>,
    pub room: [f64; 2],
    pub diagonal: f64,
    pub minimum: f64,
    pub peak: bool,
}

impl Pose {
    pub(super) fn check(self, pass: Pass) -> Turn {
        let [w, h] = pass.body;
        let [width, height] = pass.opening;
        let diagonal = w.hypot(h);
        let angle = match self {
            Self::Hold { half_degrees, .. } => (f64::from(half_degrees) * 0.5).to_radians(),
            Self::Start => 0.,
            Self::Half => std::f64::consts::FRAC_PI_4,
            Self::End => std::f64::consts::FRAC_PI_2,
            Self::Widest => h.atan2(w),
            Self::Tallest => w.atan2(h),
        };
        let (sin, cos) = angle.sin_cos();
        let span = match self {
            Self::Start
            | Self::Hold {
                half_degrees: 0, ..
            } => [w, h],
            Self::End
            | Self::Hold {
                half_degrees: 180, ..
            } => [h, w],
            _ => [w * cos + h * sin, w * sin + h * cos],
        };
        Turn {
            angle,
            span,
            room: [width - span[0], height - span[1]],
            diagonal,
            minimum: width.min(height) - diagonal,
            held: if let Self::Hold { searched, .. } = self {
                Some(searched)
            } else {
                None
            },
            peak: matches!(self, Self::Widest | Self::Tallest),
        }
    }
}

impl Turn {
    pub(super) fn report(self) -> String {
        // Use readable millimeters for the sketch. Keep the decision
        // and the remaining gap at measurement precision.
        let show = |n: f64| {
            if (0.01..10_000.).contains(&n) {
                fit::number((n * 1000.).round() / 1000.)
            } else {
                fit::number(n)
            }
        };
        let [w, h] = self.span;
        let [x, y] = self.room;
        let decision = if self.peak {
            format!("Full 90° · {}", margin(self.minimum))
        } else {
            "Could a corner go farther?".to_owned()
        };
        format!(
            "{:.2}° · {} × {} mm\nHere · {}\n{decision}",
            self.angle.to_degrees(),
            show(w),
            show(h),
            margin(x.min(y))
        )
    }
}

pub(super) fn paint(
    world: &mut World,
    camera: Entity,
    state: &mut State,
    [x, y, w, h]: [f32; 4],
    pass: Pass,
    pose: Pose,
) -> Result<(), String> {
    let check = pose.check(pass);
    let widgets = &mut state.widgets;
    let generation = state.generation;
    let z = MEASURE_CONTENT;
    let inner = w - 20.;
    let left = x + 10.;
    let font = if w < 252. { 11. } else { 12. };
    let area = |dx, dy, width, height| chrome::rect(left + dx, y + dy, width, height);
    let [width, height] = pass.opening.map(fit::number);
    let [bw, bh] = pass.body.map(fit::number);
    let info = format!("Gate  {width} × {height} mm\nBox    {bw} × {bh} mm");
    widgets.text(
        world,
        camera,
        "corner-opening",
        area(0., 39., inner, 35.),
        &info,
        font,
        z,
    );
    let busy = h < 320.;
    let chart_top = if busy { 73. } else { 80. };
    let chart = (h - chart_top - 126.).clamp(35., 205.);
    draw_frame(
        world,
        widgets,
        camera,
        [left, y + chart_top, inner, chart],
        Frame {
            body: pass.body,
            opening: Some(pass.opening),
            turn: Some(check),
        },
        z,
    );
    let rows = h - 66.;
    let reading = check.report();
    widgets.text(
        world,
        camera,
        "corner-result",
        area(0., rows - 55., inner, 54.),
        &reading,
        font,
        z,
    );
    let col = (inner - 8.) / 3.;
    for (i, (pick, caption, label)) in [
        (Some(Pose::Start), "0°", "Start of the turn"),
        (Some(Pose::Half), "45°", "Halfway through the turn"),
        (Some(Pose::End), "90°", "End of the turn"),
        (
            Some(Pose::Widest),
            "Widest",
            "Show the greatest width during the turn",
        ),
        (
            Some(Pose::Tallest),
            "Tallest",
            "Show the greatest height during the turn",
        ),
        (None, "Back", "Back to gate sizes"),
    ]
    .into_iter()
    .enumerate()
    {
        let mut control = InterfaceControl::button("solid/measure", label);
        if let Some(which) = pick {
            control.selected = Some(pose == which);
        }
        let node = Node {
            border: UiRect::all(px(1.)),
            border_radius: BorderRadius::all(px(5.)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..area(
                (i % 3) as f32 * (col + 4.),
                rows + (i / 3) as f32 * 30.,
                col,
                26.,
            )
        };
        let command = NativeCommand::Measure(generation, Command::Gate(Action::Inside(pick)));
        let e = widgets.button(
            world,
            camera,
            &format!("corner-{i}"),
            control,
            Some(caption),
            command,
            node,
            None,
            z,
        )?;
        interface_shell::caption_size(world, e, font);
    }
    Ok(())
}
