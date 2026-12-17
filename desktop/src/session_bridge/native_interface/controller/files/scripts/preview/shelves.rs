//! Forecasts use the supplied sketches. My fix reads a finished block in
//! the active tab, so the builder can try a design outside the pair.
use super::*;
use crate::session_bridge::native_interface::controller::annie;

#[derive(serde::Deserialize)]
struct Notes {
    orders: Orders,
    widths: [f64; 4],
    labels: [String; 4],
    book: f32,
    door: f32,
    back: String,
    book_line: String,
    door_line: String,
    depth: String,
    unavailable: String,
    current: String,
    room: String,
    touch: String,
    crossed: String,
    enough: String,
    short: String,
    supports: String,
    overhang: String,
    door_hit: String,
}

static NOTES: LazyLock<Notes> = LazyLock::new(|| {
    serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../assets/annie/learning/shelf-choices.json"
    )))
    .expect("workshop shelf choices")
});

#[derive(serde::Deserialize)]
struct Orders {
    repair: Repair,
    prompts: [String; 3],
    predict: String,
    measure: String,
    wrong: String,
    tab: String,
    heading: String,
    widths: [f64; 3],
    labels: [String; 3],
    cupboards: [Cupboard; 2],
    short: String,
    gap: String,
    overlap: String,
    touch: String,
}

#[derive(serde::Deserialize)]
struct Repair {
    label: String,
    columns: [String; 3],
    need_part: String,
    setup: String,
    short: String,
    blocked: String,
    clear: String,
    measure: String,
    actual: String,
    flush: String,
    extra: String,
    overhang: String,
    room: String,
    blocked_by: String,
    contact: String,
}

#[derive(serde::Deserialize)]
struct Cupboard {
    name: String,
    book: f64,
    door: f64,
}

const PAIR: [&str; 2] = ["Alder", "Willow"];
const FIRST: usize = 4;
const REPAIR: usize = 3;
const LAST_PLAN: usize = REPAIR - 1;

pub(super) fn orders(step: Option<usize>, pick: usize) -> bool {
    step == Some(5) && (FIRST..=FIRST + REPAIR).contains(&pick)
}

pub(super) fn parts() -> &'static [&'static str] {
    &PAIR
}

pub(super) fn prompt(world: &World, pick: usize) -> &'static str {
    let words = &NOTES.orders;
    if pick != FIRST + REPAIR {
        return &words.prompts[pick - FIRST];
    }
    let repair = &words.repair;
    let pocket = &words.cupboards[1];
    match dimensions(world) {
        None => &repair.need_part,
        Some([x, _]) if x != words.widths[LAST_PLAN] => &repair.setup,
        Some([_, y]) if y < pocket.book => &repair.short,
        Some([_, y]) if y >= pocket.door => &repair.blocked,
        Some(_) => &repair.clear,
    }
}

// Read the tab only when choosing a plan or returning to the page. A stale
// receipt can never turn the forecasts into evidence about another document.
pub(super) fn read(world: &mut World, pick: usize) {
    let part = if pick > FIRST {
        annie::WidthPlan::read(world)
    } else {
        None
    };
    world.resource_mut::<Library>().shelf = part;
}

// Use the same hundredth marks in the prompt, the table and the check.
// A closer call needs Measure. Never display a rounded gap as contact.
fn dimensions(world: &World) -> Option<[f64; 2]> {
    let spans = world
        .resource::<Library>()
        .shelf
        .as_ref()
        .and_then(|p| p.spans(world))?;
    let marks = spans.map(|n| (n * 100.).round() / 100.);
    spans
        .iter()
        .zip(marks)
        .all(|(n, mark)| (0.01..=999.).contains(&mark) && (mark - n).abs() < 1e-9)
        .then_some(marks)
}

fn tab(part: Option<[f64; 2]>, pick: usize) -> String {
    let words = &NOTES.orders;
    if pick == 0 {
        return words.predict.clone();
    }
    let Some([x, y]) = part else {
        return if pick == REPAIR {
            words.repair.measure.clone()
        } else {
            words.measure.clone()
        };
    };
    let width = words.widths[pick.min(LAST_PLAN)];
    let line = if x != width {
        words.wrong.replace("{width}", &measure::gate_number(width))
    } else if pick == REPAIR {
        words.repair.actual.clone()
    } else {
        words.tab.clone()
    };
    line.replace("{x}", &measure::gate_number(x))
        .replace("{y}", &measure::gate_number(y))
}

fn sample<const N: usize>(name: &str, widths: [f64; N]) -> Option<[f64; N]> {
    let archive =
        limo_cad_project_file::ProjectArchive::decode(kit::model(name).ok()?.to_vec()).ok()?;
    let model = serde_json::from_str(archive.model_json()).ok()?;
    annie::shelf_depths(&model, widths)
}

static FORECAST: LazyLock<Option<[[f64; 3]; 2]>> = LazyLock::new(|| {
    let widths = NOTES.orders.widths;
    Some([sample(PAIR[0], widths)?, sample(PAIR[1], widths)?])
});

impl Cupboard {
    fn margins(&self, depth: f64) -> [String; 3] {
        let words = &NOTES.orders.repair;
        let label = |amount: f64, less: &str, equal: &str, more: &str| {
            if amount == 0. {
                equal.to_owned()
            } else {
                let template = if amount < 0. { less } else { more };
                template.replace("{n}", &measure::gate_number(amount.abs()))
            }
        };
        [
            self.name.clone(),
            label(
                depth - self.book,
                &words.overhang,
                &words.flush,
                &words.extra,
            ),
            label(
                self.door - depth,
                &words.blocked_by,
                &words.contact,
                &words.room,
            ),
        ]
    }

    fn outcome(&self, depth: f64) -> String {
        let gap = self.door - depth;
        let words = &NOTES.orders;
        let (text, amount) = if gap.abs() < 1e-7 {
            return words.touch.clone();
        } else if gap < 0. {
            (&words.overlap, -gap)
        } else if depth < self.book {
            (&words.short, self.book - depth)
        } else {
            (&words.gap, gap)
        };
        text.replace("{n}", &measure::gate_number(amount))
    }
}

pub(super) fn compare(
    world: &mut World,
    widgets: &mut chrome::Widgets,
    camera: Entity,
    [x, top, w]: [f32; 3],
    sheet: usize,
) -> Result<(), String> {
    let pick = world.resource::<Library>().pad - FIRST;
    let words = &NOTES.orders;
    let pitch = w / 3.;
    let part = dimensions(world);
    let rows = if pick == REPAIR {
        part.map(|[_, depth]| {
            [
                words.repair.columns.clone(),
                words.cupboards[0].margins(depth),
                words.cupboards[1].margins(depth),
            ]
        })
    } else {
        FORECAST.as_ref().map(|depths| {
            let plan = |index: usize| {
                let depth = depths[index][pick];
                let outcome = |order: &Cupboard| {
                    if pick == 0 {
                        "…".to_owned()
                    } else {
                        order.outcome(depth)
                    }
                };
                [
                    format!("{} · {} mm", PAIR[index], measure::gate_number(depth)),
                    outcome(&words.cupboards[0]),
                    outcome(&words.cupboards[1]),
                ]
            };
            [
                [
                    words.heading.clone(),
                    words.cupboards[0].name.clone(),
                    words.cupboards[1].name.clone(),
                ],
                plan(0),
                plan(1),
            ]
        })
    };
    if let Some(rows) = rows {
        for (row, labels) in rows.iter().enumerate() {
            for (col, label) in labels.iter().enumerate() {
                widgets.text(
                    world,
                    camera,
                    &format!("shelf-order-{row}-{col}"),
                    rect(x + col as f32 * pitch, top + row as f32 * 21., pitch, 20.),
                    label,
                    12.,
                    62,
                );
            }
        }
    } else if pick != REPAIR {
        widgets.text(
            world,
            camera,
            "shelf-none",
            rect(x, top, w, 60.),
            &NOTES.unavailable,
            13.,
            61,
        );
    }
    let actual = tab(part, pick);
    let ink = native_viewport::ui::theme(world).ink;
    widgets.colored_text(
        world,
        camera,
        "shelf-tab",
        rect(x, top + 62., w, 20.),
        &actual,
        12.,
        62,
        ink,
    );
    card::emphasize(world, widgets, "shelf-tab");
    let pitch = w / (words.labels.len() + 1) as f32;
    for (index, label) in words.labels.iter().chain([&words.repair.label]).enumerate() {
        let hit = button(
            world,
            widgets,
            camera,
            label,
            Choice::Pad(sheet, 5, FIRST + index),
            rect(x + index as f32 * pitch, top + 84., pitch - 4., 28.),
        )?;
        interface_shell::caption_size(world, hit, 12.);
    }
    Ok(())
}

static DEPTHS: LazyLock<Option<[[f64; 4]; 4]>> = LazyLock::new(|| {
    let sample = |name| sample(name, NOTES.widths);
    Some([
        sample("Sample 1")?,
        sample("Sample 2")?,
        sample("Sample 3")?,
        sample("Sample 4")?,
    ])
});

pub(in super::super) fn shelf_limits() -> [f64; 2] {
    [NOTES.book.into(), NOTES.door.into()]
}

// Compare only the proposed Y span. The workbook supplies the limits,
// not an inference about the purpose or orientation of the user's sketch.
pub(super) fn current(world: &World) -> Option<String> {
    let doc =
        world.get_resource::<crate::session_bridge::native_interface::NativeRenderedDocument>()?;
    let (_, crate::native_editor::SizeReading::Spans { after: [x, y], .. }) =
        crate::native_editor::size_question(world, &doc.owner, doc.revision)?
    else {
        return None;
    };
    if x <= 0. || y <= 0. || x > 9999. || y > 9999. {
        return None;
    }
    let label = measure::gate_number;
    let gap = f64::from(NOTES.door) - y;
    let short = f64::from(NOTES.book) - y;
    let door = if gap.abs() <= 1e-7 {
        NOTES.touch.clone()
    } else {
        (if gap > 0. {
            &NOTES.room
        } else {
            &NOTES.crossed
        })
        .replace("{gap}", &label(gap.abs()))
    };
    let book = if short > 1e-7 {
        NOTES.short.replace("{gap}", &label(short))
    } else {
        NOTES.enough.clone()
    };
    Some(
        NOTES
            .current
            .replace("{x}", &label(x))
            .replace("{y}", &label(y))
            .replace("{door}", &door)
            .replace("{book}", &book),
    )
}

pub(super) fn paint(
    world: &mut World,
    widgets: &mut chrome::Widgets,
    camera: Entity,
    [x, top, w, bottom]: [f32; 4],
    sheet: usize,
    step: usize,
) -> Result<(), String> {
    let y = bottom - 114.;
    let Some(depths) = DEPTHS.as_ref() else {
        widgets.text(
            world,
            camera,
            "shelf-none",
            rect(x, y, w, 48.),
            &NOTES.unavailable,
            13.,
            61,
        );
        return Ok(());
    };
    let pick = world.resource::<Library>().pad;
    let theme = native_viewport::ui::theme(world);
    let samples: &[usize] = match step {
        4 => &[1, 2, 3],
        5 => &[1, 3, 4],
        _ => &[1, 2],
    };
    let scale = 1.64;
    let back = y + 4.;
    let left = x + 61.;
    let span = w - 61.;
    let pitch = span / samples.len() as f32;
    let width = NOTES.widths[pick] as f32 * scale;
    for (slot, &n) in samples.iter().enumerate() {
        let d = depths[n - 1][pick];
        let center = left + (slot as f32 + 0.5) * pitch;
        if top < y {
            let status = if d >= f64::from(NOTES.door) {
                NOTES.door_hit.clone()
            } else if d < f64::from(NOTES.book) {
                NOTES
                    .overhang
                    .replace("{gap}", &format!("{:.0}", f64::from(NOTES.book) - d))
            } else {
                NOTES.supports.clone()
            };
            widgets.text(
                world,
                camera,
                &format!("shelf-outcome-{n}"),
                rect(center - 30., top, pitch - 3., 19.),
                &status,
                12.,
                62,
            );
        }
        let h = d as f32 * scale;
        widgets.panel(
            world,
            camera,
            &format!("shelf-{n}"),
            rect(center - width * 0.5, back, width, h),
            theme.accent.with_alpha(0.35),
            61,
        );
        widgets.panel(
            world,
            camera,
            &format!("shelf-front-{n}"),
            rect(center - width * 0.5, back + h - 2., width, 2.),
            theme.accent,
            63,
        );
        widgets.text(
            world,
            camera,
            &format!("shelf-depth-{n}"),
            rect(center - 30., y + 57., pitch - 4., 19.),
            &format!("{n} · {d:.0} mm"),
            12.,
            63,
        );
    }
    // A dashed lower bound and a continuous upper bound also work in monochrome.
    let rule = theme.ink.with_alpha(0.74);
    widgets.panel(
        world,
        camera,
        "shelf-back",
        rect(left, back - 1., span, 1.5),
        rule,
        62,
    );
    widgets.panel(
        world,
        camera,
        "shelf-door",
        rect(left, back + NOTES.door * scale, span, 1.5),
        rule,
        62,
    );
    if step == 5 {
        let mut dx = 0.;
        while dx < span {
            widgets.panel(
                world,
                camera,
                &format!("shelf-book-{dx}"),
                rect(
                    left + dx,
                    back + NOTES.book * scale,
                    (span - dx).min(6.),
                    1.5,
                ),
                rule,
                62,
            );
            dx += 10.;
        }
        widgets.text(
            world,
            camera,
            "book-key",
            rect(x, y + 21., 61., 18.),
            &NOTES.book_line,
            12.,
            62,
        );
    }
    for (id, offset, label) in [
        ("back", 0., &NOTES.back),
        ("door", 39., &NOTES.door_line),
        ("depth", 57., &NOTES.depth),
    ] {
        widgets.text(
            world,
            camera,
            &format!("shelf-key-{id}"),
            rect(x, y + offset, 61., 18.),
            label,
            12.,
            62,
        );
    }
    let pitch = (w + 4.) / 4.;
    for (n, label) in NOTES.labels.iter().enumerate() {
        let hit = button(
            world,
            widgets,
            camera,
            label,
            Choice::Pad(sheet, step, n),
            rect(x + n as f32 * pitch, y + 80., pitch - 4., 28.),
        )?;
        interface_shell::caption_size(world, hit, 12.);
    }
    Ok(())
}
