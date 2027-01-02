//! Read the pending solver result. The bars show sketch spans, not a second solid.
use super::*;
use crate::native_editor::{size_report, SizeLink, SizeReading};
use crate::session_bridge::native_interface::controller::{
    chrome::{self, rect},
    measure,
};
use std::{collections::HashMap, sync::LazyLock};

#[derive(serde::Deserialize)]
struct Notes {
    question: String,
    caption: String,
    steps: [String; 3],
}

static NOTES: LazyLock<HashMap<String, Notes>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("size_guide.json")).expect("sketch trial guidance")
});

pub(super) struct Guide {
    pub question: &'static str,
    pub caption: String,
    pub instruction: String,
    spans: Option<[[f64; 2]; 2]>,
    stop_y: Option<f64>,
    lines: Option<[String; 2]>,
}

pub(super) fn read(world: &World, id: &str, step: usize) -> Option<Guide> {
    if step >= 3
        || !matches!(
            id,
            "sketch_try_size" | "sketch_formula" | "sketch_dimension_role"
        )
    {
        return None;
    }
    let doc =
        world.get_resource::<crate::session_bridge::native_interface::NativeRenderedDocument>()?;
    if id == "sketch_dimension_role" {
        if let Some(info) = crate::native_editor::dimension_info(world, &doc.owner, doc.revision) {
            let note = NOTES.get(info.kind)?;
            return Some(Guide {
                question: &note.question,
                caption: note.caption.clone(),
                instruction: note.steps[step].clone(),
                spans: None,
                stop_y: None,
                lines: Some(info.lines.clone()),
            });
        }
    }
    let (_, result, lines) = size_report(world, &doc.owner, doc.revision)?;
    let mut spans = None;
    let mut formula = None;
    let key = match result {
        SizeReading::Spans {
            before,
            after,
            link,
        } => {
            spans = Some([before, after]);
            match link {
                Some(SizeLink::Sum {
                    total,
                    input,
                    result,
                }) => {
                    formula = Some([total, input, result]);
                    "sum"
                }
                Some(SizeLink::Copy) => "copy",
                Some(SizeLink::Equal) => "equal",
                Some(SizeLink::Dropped) => "drop",
                None if before.iter().zip(after).all(|(a, b)| (a - b).abs() < 1e-7) => "same",
                None => "span",
            }
        }
        SizeReading::Cycle => "cycle",
        SizeReading::UnknownParameter => "name",
        SizeReading::ZeroDivisor => "divide",
        SizeReading::Expression => "expression",
        SizeReading::Unsolved => "unsolved",
        SizeReading::Other => "curve",
        SizeReading::Circles { .. } | SizeReading::Slot(_) => return None,
    };
    let note = NOTES.get(key)?;
    let fill = |s: &str| match formula {
        None => s.to_owned(),
        Some([t, i, r]) => {
            let n = measure::gate_number;
            s.replace("{t}", &n(t))
                .replace("{i}", &n(i))
                .replace("{r}", &n(r))
        }
    };
    Some(Guide {
        question: &note.question,
        caption: fill(&note.caption),
        instruction: fill(&note.steps[step]),
        spans,
        stop_y: None,
        lines: if spans.is_none() {
            Some(lines.clone())
        } else {
            None
        },
    })
}

impl Guide {
    pub(super) fn draw(
        &self,
        world: &mut World,
        widgets: &mut chrome::Widgets,
        camera: Entity,
        [x, y, w, h]: [f32; 4],
    ) {
        let theme = native_viewport::ui::theme(world);
        let Some([before, after]) = self.spans else {
            if let Some(lines) = &self.lines {
                for (i, line) in lines.iter().enumerate() {
                    widgets.text(
                        world,
                        camera,
                        &format!("size-diagnostic-{i}"),
                        rect(x, y + 6. + 24. * i as f32, w, 22.),
                        line,
                        14.,
                        61,
                    );
                }
            }
            return;
        };
        let n = measure::gate_number;
        let max = before
            .into_iter()
            .chain(after)
            .chain(self.stop_y)
            .fold(0., f64::max);
        // Both axes must have the same scale, even with a long decimal label.
        let lines: [String; 2] = std::array::from_fn(|i| {
            format!(
                "{}    {}  →  {} mm",
                ["X", "Y"][i],
                n(before[i]),
                n(after[i])
            )
        });
        let start = lines
            .iter()
            .map(|line| line.chars().count() as f32 * 8. + 15.)
            .fold(144., f32::max);
        for (i, axis) in ["X", "Y"].iter().enumerate() {
            let mid = y + h * (0.25 + 0.5 * i as f32);
            widgets.text(
                world,
                camera,
                &format!("size-value-{i}"),
                rect(x, mid - 10., w, 21.),
                &lines[i],
                13.,
                61,
            );
            if max > 0. && w - start > 64. {
                for (kind, size, offset, ink) in [
                    ("before", before[i], -8., theme.mute),
                    ("after", after[i], 2., theme.accent),
                ] {
                    if size > 0. {
                        widgets.panel(
                            world,
                            camera,
                            &format!("size-{kind}-{axis}"),
                            rect(
                                x + start,
                                mid + offset,
                                (w - start) * (size / max) as f32,
                                6.,
                            ),
                            ink,
                            61,
                        );
                    }
                }
                if let Some(stop) = self.stop_y.filter(|_| i == 1) {
                    let at = x + start + (w - start) * (stop / max) as f32;
                    widgets.panel(
                        world,
                        camera,
                        "size-stop-y",
                        rect(at - 1., mid - 12., 2., 24.),
                        theme.ink,
                        62,
                    );
                }
            }
        }
    }
}
