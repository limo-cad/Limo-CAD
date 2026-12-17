//! Help for an existing block or a transient extrusion trial. A trial's
//! second column is a question, never an edit.
use super::*;
use crate::session_bridge::native_interface::{
    controller::{
        browser,
        chrome::{self, rect},
    },
    feature::{edit_question, trial_number, Rebuild},
    NativeRenderedDocument,
};
use std::sync::LazyLock;

#[derive(serde::Deserialize)]
struct Notes {
    question: String,
    change: String,
    steps: [String; 6],
    part: PartNotes,
}

#[derive(serde::Deserialize)]
struct PartNotes {
    questions: [String; 3],
    hints: [String; 3],
    start: String,
    edit: String,
    sketch: String,
    pull: String,
    span: String,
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
    part: bool,
}

impl Guide {
    pub(super) fn read(world: &World, id: &str, step: usize, back: usize) -> Option<Self> {
        if id == "first_block" {
            let page = if step == 3 { back } else { step };
            if page >= 3 {
                return None;
            }
            let mut view = Self::part(world, page)?;
            if step == 3 {
                view.instruction = NOTES.part.hints[page].clone();
            }
            return Some(view);
        }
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
            part: false,
        })
    }

    // Show the same part from two directions, including when the outline
    // was drawn upright. There is no simulated or suggested geometry here.
    fn part(world: &World, page: usize) -> Option<Self> {
        use limo_cad_core::OriginPlane;
        let (plane, shape) = browser::locate(world, false, 1)?.block(world)?;
        let shape = shape?;
        let spans = shape.size();
        let max = spans.into_iter().fold(0., f64::max);
        if spans.iter().any(|s| *s * 12. < max) {
            return None;
        }
        let notes = &NOTES.part;
        let (name, axis) = match plane {
            OriginPlane::Xy => ("XY", "Z"),
            OriginPlane::Xz => ("XZ", "Y"),
            OriginPlane::Yz => ("YZ", "X"),
        };
        let instruction = match page {
            0 => notes.start.replace("{plane}", name).replace("{axis}", axis),
            1 => notes
                .edit
                .replace(
                    "{height}",
                    if axis == "Z" {
                        "Extrude in History"
                    } else {
                        "the sketch in History"
                    },
                )
                .replace(
                    "{how}",
                    if axis == "Z" {
                        &notes.pull
                    } else {
                        &notes.sketch
                    },
                )
                .replace("{low}", &trial_number(shape.bounds[2][0])),
            _ => notes
                .span
                .replace(
                    "{length}",
                    if axis == "X" { "Extrude" } else { "the sketch" },
                )
                .replace("{start}", &trial_number(shape.bounds[0][0]))
                .replace("{end}", &trial_number(shape.bounds[0][1])),
        };
        let [x, y, z] = spans.map(trial_number);
        Some(Self {
            question: &notes.questions[page],
            instruction,
            caption: format!("Part XYZ ≈ {x} × {y} × {z} mm"),
            spans: spans.map(|n| n as f32),
            page,
            part: true,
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
        if self.part {
            let [width, depth, height] = self.spans;
            let cell = w * 0.5;
            let scale = ((cell - 24.) / width).min((h - 28.) / depth.max(height));
            for (i, (title, span)) in [("Top · XY", depth), ("Front · XZ", height)]
                .into_iter()
                .enumerate()
            {
                let left = x + cell * i as f32;
                let edge = left + (cell - width * scale) * 0.5;
                let bottom = y + h - 4.;
                widgets.text(
                    world,
                    camera,
                    &format!("block-view-name-{i}"),
                    rect(left + (cell - 62.) * 0.5, y, 82., 20.),
                    title,
                    12.,
                    61,
                );
                widgets.panel(
                    world,
                    camera,
                    &format!("block-view-size-{i}"),
                    rect(edge, bottom - span * scale, width * scale, span * scale),
                    theme.ink,
                    61,
                );
                let mark = match (self.page, i) {
                    (1, 1) => Some(rect(
                        edge + width * scale,
                        bottom - span * scale,
                        4.,
                        span * scale,
                    )),
                    (2, _) => Some(rect(edge, bottom, width * scale, 4.)),
                    _ => None,
                };
                if let Some(line) = mark {
                    widgets.panel(
                        world,
                        camera,
                        &format!("block-view-check-{i}"),
                        line,
                        theme.accent,
                        62,
                    );
                }
            }
            return;
        }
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
