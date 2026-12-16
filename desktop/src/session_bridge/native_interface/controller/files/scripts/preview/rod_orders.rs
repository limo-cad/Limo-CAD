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
    nominal: String,
    tight: String,
    pick: String,
    prompt: String,
    limits: String,
    labels: [String; 3],
    result: String,
    free: String,
    stuck: String,
    touch: String,
    check: String,
}
static NOTES: LazyLock<Notes> = LazyLock::new(|| {
    serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../assets/annie/learning/rod-orders.json"
    )))
    .expect("A2m rod orders")
});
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
    [x, top, w]: [f32; 3],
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
    let (label, message) = if pick == 0 {
        let hint = if mode == 0 {
            &note.prompt
        } else {
            &note.limits
        };
        (modes[mode].to_string(), format!("{}\n{}", note.pick, hint))
    } else {
        let sizes = [job.pin, note.hole_tolerance, note.pin_tolerance];
        let Some([hole, pin, gap]) =
            HOLES[order][pick - 1].and_then(|d| measure::paper_gap(d, sizes, mode == 1))
        else {
            return Err(note.check.clone());
        };
        let n = measure::gate_number;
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
            text,
            Choice::Pad(sheet, step, next),
            rect(x + col * i as f32, top + 81., col - 4., 28.),
        )?;
        interface_shell::caption_size(world, hit, 12.);
    }
    Ok(())
}
