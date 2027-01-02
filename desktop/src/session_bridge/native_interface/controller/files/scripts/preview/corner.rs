//! Compare a paper prediction with the gate currently visible in Measure.
//! Only the guesses travel with the book. An observation is read again on
//! every paint and never changes the learner record.
use super::*;
use serde::Deserialize;

#[derive(Deserialize)]
struct Case {
    edge: f64,
    end: [f64; 2],
}

#[derive(Deserialize)]
struct Notes {
    cases: [Case; 3],
    choices: [String; 3],
    start: String,
    again: String,
    axis: String,
    different: String,
    opening: String,
    straight: String,
    pose: String,
    room: String,
    caught: String,
    touch: String,
    surprise: String,
    reflect: String,
    #[serde(rename = "match")]
    matches: String,
}
static NOTES: LazyLock<Notes> = LazyLock::new(|| {
    serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../assets/annie/learning/corner.json"
    )))
    .expect("A2i turn orders")
});

fn rows(step: usize) -> std::ops::Range<usize> {
    match step {
        0..=2 => 0..1,
        4 => 1..3,
        _ => 0..0,
    }
}

pub(super) fn available(step: usize, n: usize) -> bool {
    rows(step).contains(&(n / 3))
}

pub(super) fn label(n: usize) -> String {
    format!("{} mm · {}", NOTES.cases[n / 3].edge, NOTES.choices[n % 3])
}

fn feedback(world: &World, step: usize) -> String {
    let Some((pass, turn)) = measure::workshop_gate(world) else {
        return if step == 4 {
            NOTES.again.clone()
        } else {
            NOTES.start.clone()
        };
    };
    if pass.along != "X" {
        return NOTES.axis.replace("{axis}", pass.along);
    }
    let sizes = |note: &str, [w, h]: [f64; 2]| {
        note.replace("{w}", &measure::gate_number(w))
            .replace("{h}", &measure::gate_number(h))
    };
    let Some(i) = rows(step).find(|&i| pass.opening == [NOTES.cases[i].edge; 2]) else {
        return sizes(&NOTES.opening, pass.opening);
    };
    let case = &NOTES.cases[i];
    let matches = |dims: [f64; 2]| (0..2).all(|a| (dims[a] - case.end[a]).abs() <= 1e-6);
    if !matches(pass.body) && !matches(pass.rolled().body) {
        return sizes(&NOTES.different, pass.body);
    }
    let Some(turn) = turn else {
        return NOTES.straight.clone();
    };
    if !turn.peak {
        return NOTES.pose.clone();
    }
    let (call, line) = if turn.minimum > 1e-6 {
        (0, &NOTES.room)
    } else if turn.minimum < -1e-6 {
        (1, &NOTES.caught)
    } else {
        return NOTES.touch.replace("{edge}", &case.edge.to_string());
    };
    let q = match world.resource::<Library>().corners[i] {
        None | Some(2) => &NOTES.reflect,
        Some(guess) if guess == call => &NOTES.matches,
        _ => &NOTES.surprise,
    };
    let result = line
        .replace("{edge}", &case.edge.to_string())
        .replace("{gap}", &measure::gate_number(turn.minimum.abs()));
    format!("{result} {q}")
}

pub(super) fn paint(
    world: &mut World,
    widgets: &mut chrome::Widgets,
    camera: Entity,
    [x, top, w, bottom]: [f32; 4],
    sheet: usize,
    step: usize,
) -> Result<(), String> {
    let pitch = (w - 57.) / 3.;
    let mut y = top;
    for i in rows(step) {
        widgets.text(
            world,
            camera,
            &format!("turn-order-{i}"),
            rect(x, y + 5., 59., 23.),
            &format!("{} mm", NOTES.cases[i].edge),
            12.,
            62,
        );
        for (j, choice) in NOTES.choices.iter().enumerate() {
            let hit = button(
                world,
                widgets,
                camera,
                choice,
                Choice::Pad(sheet, step, 3 * i + j),
                rect(x + 61. + pitch * j as f32, y, pitch - 4., 27.),
            )?;
            interface_shell::caption_size(world, hit, 12.);
        }
        y += 32.;
    }
    let note = feedback(world, step);
    widgets.text(
        world,
        camera,
        "turn-compare",
        rect(x, y + 2., w, bottom - y - 4.),
        &note.replace(" mm", "\u{a0}mm"),
        13.,
        62,
    );
    Ok(())
}
