//! Read only a current trial. The second column is a question, never an edit.
use super::*;
use crate::session_bridge::native_interface::{
    controller::chrome::{self, rect},
    feature::{edit_question, trial_number, Rebuild},
    NativeRenderedDocument,
};
use std::sync::LazyLock;

#[derive(serde::Deserialize)]
struct Notes {
    question: String,
    change: String,
    steps: [String; 6],
}

static NOTES: LazyLock<Notes> = LazyLock::new(|| {
    serde_json::from_str(include_str!("block_guide.json")).expect("trial view guidance")
});

pub(super) struct Guide {
    pub question: &'static str,
    pub instruction: String,
    pub caption: String,
    spans: [f32; 3],
    page: usize,
}

impl Guide {
    pub(super) fn read(world: &World, id: &str, step: usize, back: usize) -> Option<Self> {
        if id != "trial_block" {
            return None;
        }
        let doc = world.get_resource::<NativeRenderedDocument>()?;
        let edit = edit_question(world, &doc.owner, doc.revision)?;
        let Rebuild::AddedBlock { body, spans } = edit.rebuild else {
            return None;
        };
        // Use the labeled example if an edge would vanish at this scale.
        let largest = spans.into_iter().fold(0., f64::max);
        if !spans
            .iter()
            .all(|v| (0.01..=9999.).contains(v) && *v * 12. >= largest)
        {
            return None;
        }
        let page = if step == 3 { back } else { step };
        let half = spans[if page >= 4 { 1 } else { 2 }] / 2.;
        let shown = trial_number(half);
        let value = if shown.parse::<f64>().is_ok_and(|n| (n - half).abs() < 1e-9) {
            shown
        } else {
            format!("about {shown}")
        };
        Some(Self {
            question: if page >= 4 {
                &NOTES.change
            } else {
                &NOTES.question
            },
            instruction: NOTES.steps[step].replace("{half}", &value),
            caption: format!("Left · Trial B{body}      Right · What if?"),
            spans: spans.map(|n| n as f32),
            page,
        })
    }

    pub(super) fn draw(
        &self,
        world: &mut World,
        widgets: &mut chrome::Widgets,
        camera: Entity,
        [x, y, w, h]: [f32; 4],
    ) {
        let theme = native_viewport::ui::theme(world);
        let row = h * 0.5;
        let col = (w - 84.) * 0.5;
        let [width, depth, height] = self.spans;
        // Both views and both columns use the same scale.
        let scale = ((col - 8.) / width).min((row - 6.) / depth.max(height));
        for (i, (view, span)) in [("Top · XY", depth), ("Front · XZ", height)]
            .into_iter()
            .enumerate()
        {
            let mid = y + row * (i as f32 + 0.5);
            widgets.text(
                world,
                camera,
                &format!("block-axis-{i}"),
                rect(x, mid - 10., 72., 20.),
                view,
                12.,
                61,
            );
            let halved = if self.page >= 4 { i == 0 } else { i == 1 };
            let reveal = matches!(self.page, 2 | 5) || (self.page == 1 && i == 0);
            for j in 0..2 {
                let center = x + 78. + col * (j as f32 + 0.5);
                let key = format!("block-view-{i}-{j}");
                if j == 1 && !reveal {
                    widgets.text(
                        world,
                        camera,
                        &format!("block-guess-{i}"),
                        rect(center - 6., mid - 10., 24., 20.),
                        "?",
                        14.,
                        61,
                    );
                    continue;
                }
                let high = span * scale * if j == 1 && halved { 0.5 } else { 1. };
                widgets.panel(
                    world,
                    camera,
                    &key,
                    rect(
                        center - width * scale * 0.5,
                        mid + span * scale * 0.5 - high,
                        width * scale,
                        high,
                    ),
                    if j == 0 { theme.ink } else { theme.accent },
                    61,
                );
            }
        }
    }
}
