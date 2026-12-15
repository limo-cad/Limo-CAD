//! A2. Read the ends of the two supplied rectangular extrusions.
//! These starter parts have no features outside the original rectangle.
//! Measure checks actual solids, including any edits to a learner's copy.
use super::super::super::super::super::measure;
use super::*;
use serde::Deserialize;

#[derive(Deserialize)]
struct Job {
    part: String,
    gates: [[f64; 2]; 2],
    switch: [String; 2],
}
#[derive(Deserialize)]
struct Notes {
    jobs: [Job; 2],
    flat: String,
    roll: String,
    opening: String,
    end: String,
    request: String,
    missing: String,
    clears: String,
    stops: String,
    tight: String,
}
static NOTES: LazyLock<Notes> = LazyLock::new(|| {
    serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../assets/annie/learning/delivery.json"
    )))
    .expect("A2 delivery orders")
});

fn end(name: &str) -> Option<[f64; 2]> {
    let file =
        limo_cad_project_file::ProjectArchive::decode(kit::model(name).ok()?.to_vec()).ok()?;
    let model: Value = serde_json::from_str(file.model_json()).ok()?;
    let depth = model["extrudes"][0]["extent"]["distance"].as_f64()?.abs();
    let mut ys = Vec::new();
    for item in model["sketches"][0]["snapshot"]["entities"].as_array()? {
        if item[1]["type"] == "point" {
            ys.push(item[1]["position"]["y"].as_f64()?);
        }
    }
    ys.sort_by(f64::total_cmp);
    let [a, b, c, d] = ys.as_slice() else {
        return None;
    };
    (a == b && c == d && d > a && depth > 0.).then_some([d - a, depth])
}
static ENDS: LazyLock<[Option<[f64; 2]>; 2]> =
    LazyLock::new(|| NOTES.jobs.each_ref().map(|job| end(&job.part)));

fn pair(text: &str, [w, h]: [f64; 2]) -> String {
    text.replace("{w}", &w.to_string())
        .replace("{h}", &h.to_string())
}

pub(super) fn paint(
    world: &mut World,
    widgets: &mut chrome::Widgets,
    camera: Entity,
    [x, top, w]: [f32; 3],
    sheet: usize,
    step: usize,
) -> Result<(), String> {
    let index = usize::from(step == 4);
    let job = &NOTES.jobs[index];
    let state = world.resource::<Library>().pad;
    let (gate, pose) = (state / 3, state % 3);
    let opening = job.gates[gate];
    let mut message = pair(&NOTES.opening, opening);
    message.push('\n');
    if let Some(body) = ENDS[index] {
        let flat = measure::Pass {
            along: "X",
            body,
            opening,
        };
        let pass = if pose == 2 { flat.rolled() } else { flat };
        let picked = pose != 0;
        measure::draw_gate(
            world,
            widgets,
            camera,
            [x, top, 94., 77.],
            pass.body,
            picked.then_some(opening),
            62,
        );
        message.push_str(&pair(&NOTES.end, pass.body));
        message.push('\n');
        let line = if !picked {
            &NOTES.request
        } else if pass.clears() {
            &NOTES.clears
        } else if pass.blocked() {
            &NOTES.stops
        } else {
            &NOTES.tight
        };
        message.push_str(&line.replace("{d}", &measure::gate_number(pass.limit().abs())));
    } else {
        message.push_str(&NOTES.missing);
    }
    widgets.text(
        world,
        camera,
        "delivery-note",
        rect(x + 100., top + 4., w - 100., 72.),
        &message,
        12.,
        62,
    );
    let col = (w + 4.) / 3.;
    for (slot, (text, n)) in [
        (&NOTES.flat, gate * 3 + 1),
        (&NOTES.roll, gate * 3 + 2),
        (&job.switch[gate], (1 - gate) * 3 + pose),
    ]
    .into_iter()
    .enumerate()
    {
        let b = button(
            world,
            widgets,
            camera,
            text,
            Choice::Pad(sheet, step, n),
            rect(x + col * slot as f32, top + 81., col - 4., 28.),
        )?;
        interface_shell::caption_size(world, b, 12.);
    }
    Ok(())
}
