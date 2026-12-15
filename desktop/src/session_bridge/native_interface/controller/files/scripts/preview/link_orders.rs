//! The plan is deliberately ambiguous. Pin a link at one end and aim
//! straight at the other dot. Switching posts keeps the same link.
use super::*;
use bevy::prelude::{BorderRadius, Rot2, UiTransform, Vec2};
use serde::Deserialize;

#[derive(Deserialize)]
struct Side {
    name: String,
    rise: u16,
    prompt: String,
}
#[derive(Deserialize)]
struct Order {
    plan: u16,
    links: [u16; 2],
    top: String,
    sides: Vec<Side>,
}
#[derive(Deserialize)]
struct Orders {
    stand: Order,
    posts: Order,
    turned: String,
    short: String,
    long: String,
    fits: String,
    compare: String,
}

static ORDERS: LazyLock<Orders> = LazyLock::new(|| {
    serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../assets/annie/learning/link-orders.json"
    )))
    .expect("A2f link orders")
});

fn order(step: usize) -> &'static Order {
    if step >= 4 {
        &ORDERS.posts
    } else {
        &ORDERS.stand
    }
}

#[derive(Default, Clone, Copy, PartialEq)]
enum Angle {
    Flat,
    #[default]
    Aim,
    Up,
}

#[derive(Default, Clone, Copy)]
pub(super) struct Trial {
    side: usize, // 0 is the plan
    link: Option<usize>,
    angle: Angle,
}
impl Trial {
    pub(super) fn available(&self, step: usize, n: usize) -> bool {
        matches!(step, 0 | 2 | 4 | 5)
            && match n {
                0..=2 => n <= order(step).sides.len(),
                3 | 4 => self.side != 0 || step < 4,
                5..=7 => self.link.is_some(),
                _ => false,
            }
    }
    pub(super) fn select(&mut self, n: usize) {
        match n {
            0 => *self = Self::default(),
            1 | 2 => self.side = n,
            5 => self.angle = Angle::Flat,
            6 => self.angle = Angle::Aim,
            7 => self.angle = Angle::Up,
            _ => {
                self.side = self.side.max(1);
                self.link = Some(n - 3);
            }
        }
    }
    pub(super) fn selected(&self, n: usize) -> bool {
        match n {
            0..=2 => self.side == n,
            5 => self.angle == Angle::Flat,
            6 => self.angle == Angle::Aim,
            7 => self.angle == Angle::Up,
            _ => self.link == Some(n - 3),
        }
    }
}

pub(super) fn paint(
    world: &mut World,
    widgets: &mut chrome::Widgets,
    camera: Entity,
    [x, top, w, bottom]: [f32; 4],
    sheet: usize,
    step: usize,
) -> Result<(), String> {
    let job = order(step);
    let trial = world.resource::<Library>().link;
    let side = trial.side.checked_sub(1).map(|i| &job.sides[i]);
    let length = trial.link.map(|i| job.links[i]);
    let theme = native_viewport::ui::theme(world);
    let across = f32::from(job.plan);
    let rise = side.map_or(0., |s| f32::from(s.rise));
    let span = across.hypot(rise);
    let controls = bottom - 34.;
    let height = controls - top;
    let extent = (height - 23.) * 0.8;
    let scale = extent.min(68.) / across;
    let start = Vec2::new(
        x + 10.,
        if side.is_some() {
            controls - 14.
        } else {
            top + height * 0.5
        },
    );
    let to_dot = Vec2::new(across, -rise);
    let target = start + scale * to_dot;
    widgets.panel(
        world,
        camera,
        "link-base",
        rect(start.x, start.y - 1., scale * across, 2.),
        theme.mute,
        61,
    );
    if rise > 0. {
        widgets.panel(
            world,
            camera,
            "link-rise",
            rect(target.x - 1., target.y, 2., start.y - target.y),
            theme.mute,
            61,
        );
    }
    let mut message = side.map_or(&job.top, |s| &s.prompt).clone();
    let end = if let (Some(s), Some(length)) = (side, length) {
        let direction = match trial.angle {
            Angle::Flat => Vec2::X,
            Angle::Aim => to_dot / span,
            Angle::Up => Vec2::NEG_Y,
        };
        let offset = direction * f32::from(length);
        let line = offset * scale;
        let (sentence, gap) =
            if trial.angle == Angle::Up || (trial.angle == Angle::Flat && rise > 0.) {
                (&ORDERS.turned, format!("{:.1}", offset.distance(to_dot)))
            } else {
                let gap = f32::from(length) - span;
                let sentence = if gap < 0. {
                    &ORDERS.short
                } else if gap > 0. {
                    &ORDERS.long
                } else if step < 4 {
                    &ORDERS.fits
                } else {
                    &ORDERS.compare
                };
                (sentence, gap.abs().to_string())
            };
        message = sentence.replace("{view}", &s.name).replace("{gap}", &gap);
        let center = start + line * 0.5;
        let key = "link-strip";
        widgets.panel(
            world,
            camera,
            key,
            rect(
                center.x - line.length() / 2.,
                center.y - 4.,
                line.length(),
                8.,
            ),
            theme.accent,
            62,
        );
        world
            .entity_mut(widgets.entity(key).unwrap())
            .insert(UiTransform::from_rotation(Rot2::radians(
                line.y.atan2(line.x),
            )));
        Some(start + line)
    } else {
        None
    };
    let mut dot = |key: &str, at: Vec2, radius: f32, color, z| {
        let mut bounds = rect(at.x - radius, at.y - radius, radius * 2., radius * 2.);
        bounds.border_radius = BorderRadius::MAX;
        widgets.panel(world, camera, key, bounds, color, z);
    };
    if let Some(end) = end {
        dot("link-pivot", start, 8., theme.accent, 63);
        dot("link-eye", end, 8., theme.accent, 63);
        dot("link-inner", end, 4., theme.panel, 64);
    }
    dot("link-start", start, 3.5, theme.ink, 65);
    dot("link-target", target, 3.5, theme.ink, 65);
    let text_left = 44. + scale * across;
    widgets.colored_text(
        world,
        camera,
        "link-observation",
        rect(
            x + text_left,
            top + 1.,
            w - text_left,
            height - if length.is_some() { 36. } else { 4. },
        ),
        &message.replace(" mm", "\u{a0}mm"),
        if height < 94. { 12. } else { 13. },
        62,
        theme.ink,
    );

    if length.is_some() {
        let pitch = (w - 108.) / 3.;
        for (j, label) in ["Flat", "Aim", "Up"].into_iter().enumerate() {
            let e = button(
                world,
                widgets,
                camera,
                label,
                Choice::Pad(sheet, step, 5 + j),
                rect(x + 112. + j as f32 * pitch, controls - 34., pitch - 4., 28.),
            )?;
            interface_shell::caption_size(world, e, 12.);
        }
    }
    let mut options = vec![(0, "Top".to_string())];
    options.extend(
        job.sides
            .iter()
            .enumerate()
            .map(|(i, s)| (i + 1, s.name.clone())),
    );
    if side.is_some() || step < 4 {
        options.extend(
            job.links
                .iter()
                .enumerate()
                .map(|(i, n)| (i + 3, format!("{n} mm"))),
        );
    }
    let pitch = (w + 4.) / options.len() as f32;
    for (j, (n, label)) in options.into_iter().enumerate() {
        let e = button(
            world,
            widgets,
            camera,
            &label,
            Choice::Pad(sheet, step, n),
            rect(x + j as f32 * pitch, controls, pitch - 4., 28.),
        )?;
        interface_shell::caption_size(world, e, 12.);
    }
    Ok(())
}
