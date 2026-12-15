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

#[derive(Default)]
pub(super) struct Trial {
    side: usize, // 0 is the plan
    link: Option<usize>,
}
impl Trial {
    pub(super) fn available(&self, step: usize, n: usize) -> bool {
        matches!(step, 0 | 2 | 4 | 5)
            && match n {
                0..=2 => n <= order(step).sides.len(),
                3 | 4 => self.side != 0 || step < 4,
                _ => false,
            }
    }
    pub(super) fn select(&mut self, n: usize) {
        match n {
            0 => *self = Self::default(),
            1 | 2 => self.side = n,
            _ => {
                self.side = self.side.max(1);
                self.link = Some(n - 3);
            }
        }
    }
    pub(super) fn selected(&self, n: usize) -> bool {
        if n < 3 {
            self.side == n
        } else {
            self.link == Some(n - 3)
        }
    }
}

pub(super) fn paint(
    world: &mut World,
    widgets: &mut chrome::Widgets,
    camera: Entity,
    [x, top, w]: [f32; 3],
    sheet: usize,
    step: usize,
) -> Result<(), String> {
    let job = order(step);
    let trial = &world.resource::<Library>().link;
    let side = trial.side.checked_sub(1).map(|i| &job.sides[i]);
    let length = trial.link.map(|i| job.links[i]);
    let theme = native_viewport::ui::theme(world);
    let across = f32::from(job.plan);
    let rise = side.map_or(0., |s| f32::from(s.rise));
    let span = across.hypot(rise);
    let scale = 68. / across;
    let start = Vec2::new(x + 10., top + if rise > 0. { 64. } else { 38. });
    let to_dot = Vec2::new(across, -rise);
    let target = start + scale * to_dot;
    widgets.panel(
        world,
        camera,
        "link-base",
        rect(start.x, start.y - 1., 68., 2.),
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
        message = sentence
            .replace("{view}", &s.name)
            .replace("{gap}", &gap.abs().to_string());
        let line = to_dot * (scale * f32::from(length) / span);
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
    widgets.colored_text(
        world,
        camera,
        "link-observation",
        rect(x + 112., top + 4., w - 112., 69.),
        &message.replace(" mm", "\u{a0}mm"),
        13.,
        62,
        theme.ink,
    );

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
            rect(x + j as f32 * pitch, top + 81., pitch - 4., 28.),
        )?;
        interface_shell::caption_size(world, e, 12.);
    }
    Ok(())
}
