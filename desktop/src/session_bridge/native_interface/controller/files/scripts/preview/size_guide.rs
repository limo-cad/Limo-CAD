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

fn usable(spans: [f64; 2]) -> bool {
    spans.into_iter().all(|v| (0.001..=9999.).contains(&v))
}

#[derive(serde::Deserialize)]
struct Job {
    width: f64,
    case_scale: String,
    narrow: String,
    turn: String,
    wide: String,
    valid: String,
    flush: String,
    new_size: String,
    one_way: String,
    exact: String,
    either: String,
    question: String,
    predict: String,
    missing: String,
    touch: String,
    hit: String,
    clear: String,
    both: String,
    neither: String,
    one: String,
    scale: String,
    check: String,
}

static JOB: LazyLock<Job> =
    LazyLock::new(|| serde_json::from_str(include_str!("shelf_check.json")).expect("shelf check"));

pub(super) struct Check {
    pub question: String,
    pub caption: String,
    pub instruction: String,
    rows: [String; 2],
    depths: [f64; 2],
    limits: [f64; 2],
}

pub(super) fn check(world: &World, id: &str, step: usize, job: directory::Shelf) -> Option<Check> {
    if id != "sketch_try_size" || !matches!(step, 4 | 5) {
        return None;
    }
    let doc =
        world.get_resource::<crate::session_bridge::native_interface::NativeRenderedDocument>()?;
    let (_, SizeReading::Spans { after, .. }) =
        crate::native_editor::size_question(world, &doc.owner, doc.revision)?
    else {
        return None;
    };
    if !usable(after) {
        return None;
    }
    let limits = workshop::shelves::shelf_limits();
    let [book, door] = limits.map(measure::gate_number);
    let narrow = job == directory::Shelf::Narrow;
    use crate::session_bridge::native_interface::controller::shelf::{Fit, Order};
    let order = Order {
        book: limits[0],
        door: limits[1],
        width: narrow.then_some(JOB.width),
    };
    let width = measure::gate_number(JOB.width);
    let question = if narrow { &JOB.narrow } else { &JOB.question };
    let question = question
        .replace("{width}", &width)
        .replace("{book}", &book)
        .replace("{door}", &door);
    let mut fits = [false; 2];
    let mut flush = false;
    let rows = std::array::from_fn(|i| {
        let axis = ["X", "Y"][i];
        let label = measure::gate_number(after[i]);
        if step == 4 {
            return format!("{axis}   {label} mm");
        }
        let (template, n) = match order.test(after[i], after[1 - i]) {
            Fit::Short(n) => (&JOB.missing, n),
            Fit::Past(n) => (&JOB.hit, n),
            Fit::Touch => (&JOB.touch, 0.),
            Fit::Wide(n) => (&JOB.wide, n),
            Fit::Flush => {
                flush = true;
                fits[i] = true;
                (&JOB.flush, 0.)
            }
            Fit::Clear(gap) => {
                fits[i] = true;
                (if narrow { &JOB.valid } else { &JOB.clear }, gap)
            }
        };
        format!(
            "{axis} {label}  ·  {}",
            template
                .replace("{d}", &measure::gate_number(n))
                .replace("{other}", ["Y", "X"][i])
        )
    });
    let instruction = if step == 4 {
        if narrow {
            JOB.turn.replace("{width}", &width)
        } else {
            JOB.predict
                .replace("{book}", &book)
                .replace("{door}", &door)
        }
    } else if narrow {
        match fits {
            [false, false] => JOB.new_size.clone(),
            [true, true] => JOB.either.clone(),
            _ if flush => JOB.exact.replace("{axis}", if fits[0] { "X" } else { "Y" }),
            _ => JOB
                .one_way
                .replace("{axis}", if fits[0] { "X" } else { "Y" }),
        }
    } else {
        let text = match fits {
            [false, false] => JOB.neither.clone(),
            [true, true] => JOB.both.clone(),
            _ => JOB.one.replace("{axis}", if fits[0] { "X" } else { "Y" }),
        };
        format!("{text} {}", JOB.check)
    };
    let scale = if narrow { &JOB.case_scale } else { &JOB.scale };
    let caption = scale
        .replace("{book}", &book)
        .replace("{door}", &door)
        .replace("{width}", &width);
    Some(Check {
        question,
        caption,
        instruction,
        rows,
        depths: after,
        limits,
    })
}

impl Check {
    pub(super) fn draw(
        &self,
        world: &mut World,
        widgets: &mut chrome::Widgets,
        camera: Entity,
        [x, y, w, h]: [f32; 4],
    ) {
        let theme = native_viewport::ui::theme(world);
        let left = x + 192.;
        let length = w - 196.;
        let max = self.depths.into_iter().fold(self.limits[1] + 3., f64::max);
        let span = |d: f64| length * (d / max) as f32;
        let [book, door] = self.limits.map(span);
        let bars =
            length >= 72. && door - book >= 4. && self.rows.iter().all(|s| s.chars().count() <= 26);
        if bars {
            widgets.panel(
                world,
                camera,
                "job-band",
                rect(left + book, y + 3., door - book, h - 6.),
                theme.accent.with_alpha(0.16),
                61,
            );
        }
        for (i, row) in self.rows.iter().enumerate() {
            let mid = y + h * (0.25 + i as f32 * 0.5);
            widgets.text(
                world,
                camera,
                &format!("job-value-{i}"),
                rect(x, mid - 10., w, 21.),
                row,
                13.,
                61,
            );
            if bars {
                widgets.panel(
                    world,
                    camera,
                    &format!("job-depth-{i}"),
                    rect(left, mid - 4., span(self.depths[i]), 8.),
                    theme.accent,
                    62,
                );
            }
        }
        if bars {
            for (key, offset) in [("book", book), ("door", door)] {
                widgets.panel(
                    world,
                    camera,
                    &format!("job-{key}"),
                    rect(left + offset - 1., y + 2., 2., h - 4.),
                    theme.ink,
                    63,
                );
            }
        }
    }
}

pub(super) struct Guide {
    pub question: &'static str,
    pub caption: String,
    pub instruction: String,
    spans: Option<[[f64; 2]; 2]>,
    stop_y: Option<f64>,
    lines: Option<[String; 2]>,
}

#[derive(serde::Deserialize)]
struct WidthNotes {
    question: String,
    caption: String,
    predict: String,
    hint: String,
    rules: HashMap<String, WidthRule>,
    trial: HashMap<String, String>,
}

#[derive(serde::Deserialize)]
struct WidthRule {
    caption: String,
    why: String,
    check: String,
}

static WIDTH: LazyLock<WidthNotes> = LazyLock::new(|| {
    serde_json::from_str(include_str!("width_plan.json")).expect("width guidance")
});

pub(super) fn checked_copy(reason: &str, [plan, now]: [[f64; 3]; 2], stop: f64) -> Option<Guide> {
    let trial = &WIDTH.trial;
    let n = measure::gate_number;
    let spans = [[plan[0], plan[1]], [now[0], now[1]]];
    if !spans.into_iter().all(usable) || !usable([plan[2], now[2]]) {
        return None;
    }
    Some(Guide {
        question: trial.get("question")?,
        caption: trial
            .get("caption")?
            .replace("{h}", &n(plan[2]))
            .replace("{z}", &n(now[2]))
            .replace("{stop}", &n(stop)),
        instruction: trial
            .get(reason)?
            .replace("{x}", &n(plan[0]))
            .replace("{stop}", &n(stop)),
        spans: Some(spans),
        stop_y: Some(stop),
        lines: None,
    })
}

// Reuse the trial chart, but show the two present measurements first.
// The second set of bars is a forecast from a rule, never a solver result.
pub(super) fn forecast(rule: &str, spans: [[f64; 2]; 2], step: usize) -> Option<Guide> {
    let [before, after] = spans;
    if !usable(before) || !usable(after) {
        return None;
    }
    let n = measure::gate_number;
    let note = &*WIDTH;
    let answer = note.rules.get(rule)?;
    let reveal = matches!(step, 1 | 2);
    let text = match step {
        0 => &note.predict,
        1 => &answer.why,
        2 => &answer.check,
        3 => &note.hint,
        _ => return None,
    };
    // This obstacle belongs to this question, not to the document.
    let stop = before[1] + 1.;
    let fill = |s: &str| {
        s.replace("{x}", &n(after[0]))
            .replace("{y}", &n(after[1]))
            .replace("{total}", &n(before[0] + before[1]))
            .replace("{stop}", &n(stop))
    };
    Some(Guide {
        question: &note.question,
        caption: if reveal {
            fill(&answer.caption)
        } else {
            fill(&note.caption)
        },
        stop_y: Some(stop),
        instruction: fill(text),
        spans: reveal.then_some(spans),
        lines: (!reveal).then(|| {
            [
                format!("X   {} mm    →    {} mm", n(before[0]), n(after[0])),
                format!("Y   {} mm    →    ?", n(before[1])),
            ]
        }),
    })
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
    pub(super) fn can_check(&self) -> bool {
        self.spans.is_some_and(|[_, trial]| usable(trial))
    }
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
