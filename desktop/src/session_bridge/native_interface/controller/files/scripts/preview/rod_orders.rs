//! A2m. Paper trials use the hole settings in the editable examples.
//! A different order resets the prediction. No results enter learner records.
use super::*;
use serde::Deserialize;

#[derive(Deserialize)]
struct Order {
    plates: [String; 2],
    pin: f64,
}
#[derive(Deserialize)]
struct Notes {
    orders: [Order; 2],
    hole_tolerance: f64,
    pin_tolerance: f64,
    redesign: Redesign,
    nominal: String,
    tight: String,
    pick: String,
    compare: String,
    center: String,
    side: String,
    prompt: String,
    limits: String,
    labels: [String; 3],
    result: String,
    free: String,
    stuck: String,
    touch: String,
    check: String,
}
#[derive(Deserialize)]
struct Redesign {
    rule: [f64; 2],
    hole: String,
    limits: String,
    ends: String,
    before: String,
    narrow: String,
    wide: String,
    exact: String,
    buttons: [String; 4],
}

static NOTES: LazyLock<Notes> = LazyLock::new(|| {
    serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../assets/annie/learning/rod-orders.json"
    )))
    .expect("A2m rod orders")
});
// Try seven diameters between the two drawings. Each move hides
// the old answer. Checking is a rehearsal, never a recorded attempt.
const CHOICES: usize = 7;
pub(super) fn available(current: usize, next: usize) -> bool {
    let index = current % CHOICES;
    next == (current + CHOICES) % (2 * CHOICES) || (next < CHOICES && next.abs_diff(index) == 1)
}

pub(super) fn redesign(
    world: &mut World,
    widgets: &mut chrome::Widgets,
    camera: Entity,
    [x, y, w, h]: [f32; 4],
    sheet: usize,
) -> Result<(), String> {
    let n = measure::gate_number;
    let state = world.resource::<Library>().pad;
    let checked = state >= CHOICES;
    let index = state % CHOICES;
    let note = &*NOTES;
    let lesson = &note.redesign;
    let [Some(a), Some(b)] = HOLES[1] else {
        return Err(note.check.clone());
    };
    let hole = a + (b - a) * index as f64 / (CHOICES - 1) as f64;
    let sizes = [note.orders[1].pin, note.hole_tolerance, note.pin_tolerance];
    let [low, high] = measure::paper_limits(hole, sizes).ok_or_else(|| note.check.clone())?;
    let [least, most] = lesson.rule;
    let eps = 8. * f64::EPSILON * (hole + sizes[1]).max(sizes[0] + sizes[2]);
    let message = if !checked {
        &lesson.before
    } else if low < least - eps {
        &lesson.narrow
    } else if high > most + eps {
        &lesson.wide
    } else {
        &lesson.exact
    };
    let theme = native_viewport::ui::theme(world);
    let values = if checked {
        lesson
            .ends
            .replace("{lo}", &n(low))
            .replace("{hi}", &n(high))
    } else {
        lesson.limits.clone()
    };
    widgets.colored_text(
        world,
        camera,
        "design-size",
        rect(x, y, w, 21.),
        &lesson.hole.replace("{d}", &n(hole)),
        14.,
        62,
        theme.ink,
    );
    widgets.text(
        world,
        camera,
        "design-limits",
        rect(x, y + 23., w, 19.),
        &values,
        12.,
        62,
    );
    if h > 120. {
        // Both bars share a scale. The end marks denote the permitted
        // interval. The second bar is the range for the proposed hole.
        let span = most - least;
        let at = |v: f64| x + 6. + (w - 12.) * ((v - least + span * 0.5) / (2. * span)) as f32;
        let left = at(least);
        let right = at(most);
        widgets.panel(
            world,
            camera,
            "design-allowed",
            rect(left, y + 49., right - left, 7.),
            theme.mute,
            62,
        );
        for (id, pos) in [("design-min", left), ("design-max", right)] {
            widgets.panel(
                world,
                camera,
                id,
                rect(pos - 1., y + 44., 2., 32.),
                theme.ink,
                62,
            );
        }
        if checked {
            widgets.panel(
                world,
                camera,
                "design-proposal",
                rect(at(low), y + 63., at(high) - at(low), 8.),
                theme.accent,
                63,
            );
        }
    }
    widgets.text(
        world,
        camera,
        "design-feedback",
        rect(x, y + h - 71., w, 33.),
        message,
        12.,
        62,
    );
    let col = (w + 4.) / 3.;
    let buttons = [
        (0, index.checked_sub(1)),
        (
            if checked { 3 } else { 1 },
            Some((state + CHOICES) % (2 * CHOICES)),
        ),
        (2, (index + 1 < CHOICES).then_some(index + 1)),
    ];
    for (i, (label, next)) in buttons.into_iter().enumerate() {
        let Some(next) = next else { continue };
        let hit = button(
            world,
            widgets,
            camera,
            &lesson.buttons[label],
            Choice::Pad(sheet, 5, next),
            rect(x + col * i as f32, y + h - 33., col - 4., 28.),
        )?;
        interface_shell::caption_size(world, hit, 12.);
    }
    Ok(())
}

fn width(name: &str) -> Option<f64> {
    let archive =
        limo_cad_project_file::ProjectArchive::decode(kit::model(name).ok()?.to_vec()).ok()?;
    let model: Value = serde_json::from_str(archive.model_json()).ok()?;
    let [cut] = model["holes"].as_array()?.as_slice() else {
        return None;
    };
    cut["diameter"].as_f64().filter(|d| *d > 0.)
}
static HOLES: LazyLock<[[Option<f64>; 2]; 2]> = LazyLock::new(|| {
    NOTES
        .orders
        .each_ref()
        .map(|o| o.plates.each_ref().map(|s| width(s)))
});

pub(super) fn paint(
    world: &mut World,
    widgets: &mut chrome::Widgets,
    camera: Entity,
    [x, top, w, band]: [f32; 4],
    sheet: usize,
    step: usize,
) -> Result<(), String> {
    let order = usize::from(step == 4);
    let note = &*NOTES;
    let job = &note.orders[order];
    let state = world.resource::<Library>().pad;
    let (mode, pick) = (state / 3, state % 3);
    let modes = [&note.nominal, &note.tight];
    let theme = native_viewport::ui::theme(world);
    let sizes = [job.pin, note.hole_tolerance, note.pin_tolerance];
    let pair = |plate: usize, tight: bool| {
        HOLES[order][plate]
            .and_then(|d| measure::paper_gap(d, sizes, tight))
            .ok_or_else(|| note.check.clone())
    };
    let n = measure::gate_number;
    let (label, message) = if pick == 0 {
        let hint = if mode == 0 {
            &note.prompt
        } else {
            &note.limits
        };
        (modes[mode].to_string(), format!("{}\n{}", note.pick, hint))
    } else {
        let [hole, pin, gap] = pair(pick - 1, mode == 1)?;
        let (kind, tip) = if gap > 0. {
            (0, note.free.replace("{half}", &n(gap / 2.)))
        } else if gap < 0. {
            (1, note.stuck.clone())
        } else {
            (2, note.touch.clone())
        };
        let label = format!("{} mm\n{}", n(gap.abs()), note.labels[kind]);
        let calculation = note
            .result
            .replace("{name}", &job.plates[pick - 1])
            .replace("{mode}", modes[mode])
            .replace("{hole}", &n(hole))
            .replace("{pin}", &n(pin));
        (label, format!("{calculation}\n{tip}"))
    };
    widgets.panel(
        world,
        camera,
        "rod-rule",
        rect(x + 94., top + 8., 2., 59.),
        theme.accent,
        62,
    );
    widgets.colored_text(
        world,
        camera,
        "rod-gap",
        rect(x, top + 19., 92., 54.),
        &label,
        14.,
        63,
        theme.ink,
    );
    widgets.text(
        world,
        camera,
        "rod-reading",
        rect(x + 104., top + 4., w - 104., 74.),
        &message,
        12.,
        62,
    );
    if band > 0. {
        // Front sections at one scale across both views. Before a choice,
        // keep the rods above the mouths. Never draw a jammed rod inside.
        let view = w / 2.;
        let y = top - band;
        let selected = pick
            .checked_sub(1)
            .map(|p| pair(p, mode == 1))
            .transpose()?;
        for (i, &scenario) in modes.iter().enumerate() {
            let (name, [hole, pin, gap], against_wall) = match selected {
                None => (job.plates[i].clone(), pair(i, mode == 1)?, false),
                Some([_, _, gap]) if gap <= 0. => {
                    (scenario.clone(), pair(pick - 1, i == 1)?, false)
                }
                Some(sizes) => {
                    let text = if i == 0 { &note.center } else { &note.side };
                    (
                        text.replace("{half}", &n(sizes[2] / 2.))
                            .replace("{total}", &n(sizes[2])),
                        sizes,
                        i == 1,
                    )
                }
            };
            let left = x + i as f32 * view;
            let scale = (view - 36.) / 7.5;
            let mouth = hole as f32 * scale;
            let edge = left + (view - mouth) / 2.;
            let rod = pin as f32 * scale;
            let shift = if against_wall { 0. } else { (mouth - rod) / 2. };
            let lip = y + 36.;
            let rod_top = if pick == 0 {
                y + 17.
            } else if gap < 0. {
                lip - 16.
            } else {
                lip + 1.
            };
            widgets.text(
                world,
                camera,
                &format!("rod-title-{i}"),
                rect(left + 6., y, view - 10., 17.),
                &name,
                12.,
                62,
            );
            for (j, node) in [
                rect(edge - 12., lip, 12., 19.),
                rect(edge + mouth, lip, 12., 19.),
            ]
            .into_iter()
            .enumerate()
            {
                widgets.panel(
                    world,
                    camera,
                    &format!("rod-wall-{i}-{j}"),
                    node,
                    theme.ink,
                    62,
                );
            }
            widgets.panel(
                world,
                camera,
                &format!("rod-section-{i}"),
                rect(edge + shift, rod_top, rod, 16.),
                theme.accent,
                63,
            );
        }
    }
    let col = (w + 4.) / 3.;
    for (i, (text, next)) in [
        (&job.plates[0], mode * 3 + 1),
        (&job.plates[1], mode * 3 + 2),
        (modes[1 - mode], (1 - mode) * 3 + pick),
    ]
    .into_iter()
    .enumerate()
    {
        let hit = button(
            world,
            widgets,
            camera,
            &if i < 2 {
                note.compare.replace("{name}", text)
            } else {
                text.clone()
            },
            Choice::Pad(sheet, step, next),
            rect(x + col * i as f32, top + 81., col - 4., 28.),
        )?;
        interface_shell::caption_size(world, hit, 12.);
    }
    Ok(())
}
