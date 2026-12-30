//! The Measure book follows the checked range. Finder keeps its own worked example.
use super::*;
use crate::session_bridge::native_interface::controller::{
    chrome::{self, rect},
    measure::{gate_number, FitRange},
};
use std::sync::LazyLock;

#[derive(serde::Deserialize)]
struct Notes {
    question: String,
    change: String,
    steps: [String; 5],
    contact: String,
    overlap: String,
    clear: String,
}

static NOTES: LazyLock<Notes> = LazyLock::new(|| {
    serde_json::from_str(include_str!("coupon_guide.json")).expect("pin and hole guidance")
});

pub(super) struct Guide {
    pub question: &'static str,
    pub caption: String,
    pub instruction: String,
    rows: [[f64; 2]; 3],
    shown: usize,
}

// Two rounded diameters may look the same but have a nonzero gap.
fn number(value: f64) -> String {
    let text = gate_number(value);
    if text
        .parse::<f64>()
        .is_ok_and(|shown| (shown - value).abs() > 8. * f64::EPSILON * value.abs().max(1.))
    {
        format!("≈{text}")
    } else {
        text
    }
}

impl Guide {
    pub(super) fn new(range: FitRange, step: usize, hint_from: usize) -> Self {
        let page = if step == 3 { hint_from } else { step };
        let trial = page >= 4;
        let rows = range.coupon_rows(trial);
        let notes = &*NOTES;
        let instruction = if step != 5 {
            &notes.steps[step]
        } else if rows[0][1] < 0. {
            &notes.overlap
        } else if rows[0][1] == 0. {
            &notes.contact
        } else {
            &notes.clear
        };
        let mode = if trial {
            "Half tolerance"
        } else {
            "Your limits"
        };
        Self {
            question: if trial {
                &notes.change
            } else {
                &notes.question
            },
            caption: format!(
                "{mode}  ·  Pin Ø{} mm  ·  Total gap",
                number(range.tight[1])
            ),
            instruction: instruction.clone(),
            rows,
            shown: match page {
                1 => 1,
                2 | 5 => 3,
                _ => 0,
            },
        }
    }

    pub(super) fn draw(
        &self,
        world: &mut World,
        widgets: &mut chrome::Widgets,
        camera: Entity,
        [x, y, w, h]: [f32; 4],
    ) {
        let theme = native_viewport::ui::theme(world);
        let row = h / 3.;
        for (i, [hole, gap]) in self.rows.into_iter().enumerate() {
            let top = y + row * i as f32;
            // The verdict and its gap are one reveal. Keep both hidden
            // until the learner asks to see this row.
            let (result, space) = if i < self.shown {
                let label = if gap == 0. {
                    "Touch"
                } else if gap < 0. {
                    "Overlap"
                } else {
                    "Clear"
                };
                (label.to_owned(), format!("{} mm", number(gap)))
            } else {
                ("Gap?".to_owned(), String::new())
            };
            let diameter = format!("Ø{} mm", number(hole));
            for (j, (value, start, width)) in [
                (diameter, 0., 0.4),
                (result, 0.4, 0.24),
                (space, 0.64, 0.36),
            ]
            .into_iter()
            .enumerate()
            {
                widgets.text(
                    world,
                    camera,
                    &format!("coupon-{i}-{j}"),
                    rect(x + w * start, top + 2., width * w, row - 2.),
                    &value,
                    13.,
                    61,
                );
            }
            widgets.panel(
                world,
                camera,
                &format!("coupon-rule-{i}"),
                rect(x, top + row - 1., w, 1.),
                theme.edge,
                61,
            );
        }
    }
}
