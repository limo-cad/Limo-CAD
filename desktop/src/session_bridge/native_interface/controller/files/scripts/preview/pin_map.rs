//! Compare the paper job with a solved slot. No answer here is scored.
//! The map's axes follow the two locators, not the screen.
use super::*;
use crate::native_editor::{size_question, SizeReading, SketchSlot};
use measure::gate_number as number;

#[derive(serde::Deserialize)]
struct Order {
    pin: f64,
    pitch: f64,
    gap: f64,
    step: f64,
    sheet_width: f64,
    sheet_travel: f64,
    moves: [[(f64, f64, String); 3]; 2],
    prompts: [String; 5],
    sample: String,
    live: String,
    initial: String,
    sample_labels: [String; 2],
    live_labels: [String; 2],
    overlap: String,
    touch: String,
    space: String,
    joined: String,
    sample_result: [String; 4],
    live_result: [String; 4],
    keys: String,
    model: String,
    motion: String,
}
static ORDER: LazyLock<Order> = LazyLock::new(|| {
    serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../assets/annie/learning/pin-map.json"
    )))
    .expect("pin centre map")
});

fn fill(line: &str) -> String {
    line.replace("{pin}", &number(ORDER.pin))
        .replace("{step}", &number(ORDER.step))
        .replace("{pitch}", &number(ORDER.pitch))
        .replace("{gap}", &number(ORDER.gap))
}

pub(super) fn prompt(step: usize) -> String {
    fill(&ORDER.prompts[step - 1])
}

fn current(world: &World) -> Option<SketchSlot> {
    let doc =
        world.get_resource::<crate::session_bridge::native_interface::NativeRenderedDocument>()?;
    let (_, SizeReading::Slot(slot)) = size_question(world, &doc.owner, doc.revision)? else {
        return None;
    };
    Some(slot)
}

fn compact(n: f64) -> String {
    let value = number(n);
    if value.len() > 9 {
        format!("{n:.2e}")
    } else {
        value
    }
}

// The movable mark is a centre, so the boundary already allows for
// pin radius. Show the same scale on both of the paper samples.
pub(super) fn maps(
    world: &mut World,
    widgets: &mut chrome::Widgets,
    camera: Entity,
    [x, y, w]: [f32; 3],
    step: usize,
) -> bool {
    if current(world).is_some() {
        return false;
    }
    let order = &*ORDER;
    let chosen = world.resource::<Library>().pad;
    let trial = chosen
        .checked_sub(1)
        .and_then(|i| order.moves[usize::from(step >= 4)].get(i));
    let theme = native_viewport::ui::theme(world);
    let scale = 120.;
    let r = ((order.sheet_width - order.pin) * 0.5) as f32 * scale;
    let unit = order.step as f32 * scale;
    for (i, run) in [0., order.sheet_travel as f32 * scale]
        .into_iter()
        .enumerate()
    {
        let cx = x + (i as f32 + 0.5) * w * 0.5 - 0.5 * run;
        let cy = y + 29.;
        let mut shape = |name: &str, mut node: Node, ink, layer| {
            node.border_radius = BorderRadius::all(px(100.));
            widgets.panel(world, camera, &format!("map-{name}-{i}"), node, ink, layer);
        };
        shape(
            "outside",
            rect(cx - r, cy - r, 2. * r + run, 2. * r),
            theme.ink,
            61,
        );
        shape(
            "inside",
            rect(cx - r + 1.5, cy - r + 1.5, 2. * r + run - 3., 2. * r - 3.),
            theme.panel,
            62,
        );
        shape("along", rect(cx - 5., cy - 0.75, 10., 1.5), theme.ink, 63);
        shape("across", rect(cx - 0.75, cy - 5., 1.5, 10.), theme.ink, 63);
        if let Some((dx, dy, _)) = trial {
            let tx = cx + *dx as f32 * unit;
            let ty = cy - *dy as f32 * unit;
            shape("dot", rect(tx - 4., ty - 4., 8., 8.), theme.accent, 64);
        }
        widgets.text(
            world,
            camera,
            &format!("map-name-{i}"),
            rect(cx + 0.5 * run - 15., y + 47., 78., 17.),
            &order.sample_labels[i],
            12.,
            62,
        );
    }
    true
}

pub(super) fn paint(
    world: &mut World,
    widgets: &mut chrome::Widgets,
    camera: Entity,
    [x, y, w]: [f32; 3],
    sheet: usize,
    step: usize,
) -> Result<(), String> {
    let order = &*ORDER;
    let slot = current(world);
    let picked = world.resource::<Library>().pad;
    let moves = &order.moves[usize::from(step >= 4)];
    let text =
        |world: &mut World, widgets: &mut chrome::Widgets, key: &str, dy: f32, line: &str| {
            widgets.text(world, camera, key, rect(x, y + dy, w, 20.), line, 13., 62);
        };
    let (title, labels, results) = if slot.is_some() {
        (&order.live, &order.live_labels, &order.live_result)
    } else {
        (&order.sample, &order.sample_labels, &order.sample_result)
    };
    text(world, widgets, "map-title", 0., &fill(title));
    if slot.is_some_and(|s| s.web() <= 1e-6) {
        widgets.text(
            world,
            camera,
            "map-joined",
            rect(x, y + 28., w, 58.),
            &order.joined,
            13.,
            62,
        );
        return Ok(());
    }
    if let Some((right, up, _)) = picked.checked_sub(1).and_then(|i| moves.get(i)) {
        let dx = order.step * right;
        let dy = order.step * up;
        let along = order.pitch + dx;
        let gaps = if let Some(s) = slot {
            s.margins(order.pin, along, dy)
        } else {
            let room = (order.sheet_width - order.pin) * 0.5;
            [
                room - dx.hypot(dy),
                room - (dx - dx.clamp(0., order.sheet_travel)).hypot(dy),
            ]
        };
        text(
            world,
            widgets,
            "map-location",
            19.,
            &order
                .motion
                .replace("{x}", &number(along))
                .replace("{y}", &number(dy)),
        );
        let mut missed = 0;
        for (i, g) in gaps.into_iter().enumerate() {
            if g + 1e-9 < order.gap {
                missed += 2 - i;
            }
            let term = if g.abs() < 1e-9 {
                &order.touch
            } else if g < 0. {
                &order.overlap
            } else {
                &order.space
            };
            let caption = format!("{} · {}", labels[i], term.replace("{x}", &compact(g.abs())));
            widgets.text(
                world,
                camera,
                &format!("map-gap-{i}"),
                rect(x + i as f32 * w * 0.5, y + 38., w * 0.5, 20.),
                &caption,
                12.,
                62,
            );
        }
        text(world, widgets, "map-verdict", 58., &fill(&results[missed]));
    } else {
        let caption = slot.map_or_else(
            || order.keys.clone(),
            |s| {
                order
                    .model
                    .replace("{round}", &compact(s.diameter))
                    .replace("{width}", &compact(s.width))
                    .replace("{direction}", s.direction())
            },
        );
        text(world, widgets, "map-model", 22., &caption);
        widgets.text(
            world,
            camera,
            "map-first",
            rect(x, y + 45., w, 38.),
            &fill(&order.initial),
            13.,
            62,
        );
    }
    let col = (w + 4.) / 3.;
    for (i, (_, _, title)) in moves.iter().enumerate() {
        let e = button(
            world,
            widgets,
            camera,
            title,
            Choice::Pad(sheet, step, i + 1),
            rect(x + i as f32 * col, y + 86., col - 4., 28.),
        )?;
        interface_shell::caption_size(world, e, 12.);
    }
    Ok(())
}
