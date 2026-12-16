//! Try translations on a rigid pin pair. Only the exercise supplies pins.
//! The sketch solver supplies circles in its own plane, not verified holes.
use super::*;
use measure::gate_number as number;

#[derive(serde::Deserialize)]
struct Order {
    diameter: f64,
    spacing: f64,
    minimum: f64,
    titles: [String; 3],
    prompts: [String; 3],
    circles: String,
    before: String,
    mismatch: String,
    holds: String,
    toward: String,
    away: String,
    overlap: String,
    touch: String,
    gap: String,
    joined: String,
    enough: String,
    short: String,
}
static ORDER: LazyLock<Order> = LazyLock::new(|| {
    serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../assets/annie/learning/lid-trial.json"
    )))
    .expect("workshop pin order")
});

pub(super) struct Trial {
    diameters: [f64; 2],
    spacing: f64,
}

pub(super) fn current(world: &World) -> Option<Trial> {
    use crate::native_editor::{size_question, SizeReading};
    let doc =
        world.get_resource::<crate::session_bridge::native_interface::NativeRenderedDocument>()?;
    let (_, SizeReading::Circles { diameters, spacing }) =
        size_question(world, &doc.owner, doc.revision)?
    else {
        return None;
    };
    let [a, b] = diameters;
    if [a, b, spacing]
        .iter()
        .any(|&v| number(v).len() > 6 || v > 9999.)
    {
        return None;
    }
    Some(Trial { diameters, spacing })
}

pub(super) fn prompt(step: usize) -> String {
    ORDER.prompts[step - 1]
        .replace("{limit}", &number(ORDER.minimum))
        .replace("{pin}", &number(ORDER.diameter))
        .replace("{spacing}", &number(ORDER.spacing))
}

impl Trial {
    pub(super) fn separate(&self) -> bool {
        self.spacing > self.diameters.iter().sum::<f64>() * 0.5 + 1e-8
    }

    pub(super) fn paint(
        &self,
        world: &mut World,
        widgets: &mut chrome::Widgets,
        camera: Entity,
        [x, y, w]: [f32; 3],
        sheet: usize,
        step: usize,
    ) -> Result<(), String> {
        let [a, b] = self.diameters;
        let text =
            |world: &mut World, widgets: &mut chrome::Widgets, key: &str, dy: f32, line: &str| {
                widgets.text(world, camera, key, rect(x, y + dy, w, 19.), line, 13., 62);
            };
        let title = ORDER
            .circles
            .replace("{a}", &number(a))
            .replace("{b}", &number(b))
            .replace("{pitch}", &number(self.spacing));
        text(world, widgets, "lid-actual", 0., &title);
        if !self.separate() {
            widgets.text(
                world,
                camera,
                "lid-joined",
                rect(x, y + 26., w, 64.),
                &ORDER.joined,
                14.,
                62,
            );
            return Ok(());
        }
        let mode = match world.resource::<Library>().pad {
            0 if step == 3 => 3,
            n => n,
        };
        let error = self.spacing - ORDER.spacing;
        if mode == 0 {
            text(
                world,
                widgets,
                "lid-mismatch",
                23.,
                &ORDER.mismatch.replace("{error}", &number(error.abs())),
            );
            widgets.text(
                world,
                camera,
                "lid-ask",
                rect(x, y + 46., w, 38.),
                &ORDER.before,
                13.,
                62,
            );
        } else {
            let radii = self.diameters.map(|d| d * 0.5);
            let shift = match mode {
                1 => 0.,
                2 => error * 0.5,
                _ => {
                    measure::pair_position(
                        radii,
                        self.spacing,
                        ORDER.diameter,
                        ORDER.spacing,
                        false,
                    )
                    .0
                }
            };
            let movement = if shift.abs() < 1e-9 {
                ORDER.holds.clone()
            } else {
                (if shift > 0. {
                    &ORDER.toward
                } else {
                    &ORDER.away
                })
                .replace("{shift}", &number(shift.abs()))
            };
            text(world, widgets, "lid-shift", 19., &movement);
            let gaps = [
                (a - ORDER.diameter) * 0.5 - shift.abs(),
                (b - ORDER.diameter) * 0.5 - (error - shift).abs(),
            ];
            let theme = native_viewport::ui::theme(world);
            let range = gaps.iter().fold(ORDER.minimum * 1.1, |r, n| r.max(n.abs()));
            let half = w * 0.5;
            for (i, gap) in gaps.into_iter().enumerate() {
                let label = if gap.abs() < 1e-9 {
                    &ORDER.touch
                } else if gap < 0. {
                    &ORDER.overlap
                } else {
                    &ORDER.gap
                };
                let label = label
                    .replace("{n}", &(i + 1).to_string())
                    .replace("{gap}", &number(gap.abs()));
                let left = x + half * i as f32;
                widgets.text(
                    world,
                    camera,
                    &format!("lid-gap-{i}"),
                    rect(left, y + 38., half, 18.),
                    &label,
                    12.,
                    62,
                );
                // One scale on both sides of zero. The sign and exact value
                // are also in the text for monochrome and keyboard users.
                let span = half * 0.5 - 7.;
                let zero = left + span;
                let bar = (gap / range) as f32 * span;
                widgets.panel(
                    world,
                    camera,
                    &format!("lid-line-{i}"),
                    rect(left, y + 59., span * 2., 1.),
                    theme.ink.with_alpha(0.35),
                    61,
                );
                if gap.abs() >= 1e-9 {
                    widgets.panel(
                        world,
                        camera,
                        &format!("lid-band-{i}"),
                        rect(zero + bar.min(0.), y + 57., bar.abs().max(1.), 5.),
                        theme.accent,
                        62,
                    );
                }
                widgets.panel(
                    world,
                    camera,
                    &format!("lid-zero-{i}"),
                    rect(zero, y + 54., 1.5, 11.),
                    theme.ink,
                    63,
                );
            }
            let meets = gaps.iter().all(|&g| g + 1e-9 >= ORDER.minimum);
            text(
                world,
                widgets,
                "lid-verdict",
                66.,
                &(if meets { &ORDER.enough } else { &ORDER.short })
                    .replace("{limit}", &number(ORDER.minimum)),
            );
        }
        let col = (w + 4.) / 3.;
        for (idx, title) in ORDER.titles.iter().enumerate() {
            let e = button(
                world,
                widgets,
                camera,
                title,
                Choice::Pad(sheet, step, idx + 1),
                rect(x + idx as f32 * col, y + 88., col - 4., 28.),
            )?;
            interface_shell::caption_size(world, e, 12.);
            if idx + 1 == mode {
                interface_shell::primary_button(world, e);
            }
        }
        Ok(())
    }
}
