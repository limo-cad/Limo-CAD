//! Lower a rigid cover until the first pad meets it. The paper drawing
//! and the saved solids share the same bottom datum and millimetres.
use super::*;
use serde::Deserialize;

#[derive(Deserialize)]
struct Stand {
    pads: [u8; 2],
    raised: u8,
    bridge: u8,
    steps: [u8; 2],
    predict: String,
    both: String,
    left: String,
    right: String,
}

static STAND: LazyLock<Stand> = LazyLock::new(|| {
    serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../assets/annie/learning/step-stand.json"
    )))
    .expect("B5i paper stand")
});

pub(super) fn available(step: usize, n: usize) -> bool {
    matches!(step, 0 | 2 | 4 | 5) && n <= STAND.steps.len()
}

pub(super) fn paint(
    world: &mut World,
    widgets: &mut chrome::Widgets,
    camera: Entity,
    [x, top, w]: [f32; 3],
    sheet: usize,
    step: usize,
) -> Result<(), String> {
    let job = &*STAND;
    let [a, b] = job.pads;
    let b = if step >= 4 { job.raised } else { b };
    let choice = world.resource::<Library>().pad;
    let theme = native_viewport::ui::theme(world);
    let unit = 4.;
    let at = |level: u8| top + 72. - unit * f32::from(level);
    let mut block = |key: &str, start: f32, end: f32, lo: u8, hi: u8, ink: Color| {
        widgets.panel(
            world,
            camera,
            key,
            rect(
                x + start * unit,
                at(hi),
                (end - start) * unit,
                at(lo) - at(hi),
            ),
            ink,
            61,
        );
    };
    block("stand-bridge", 0., 30., 0, job.bridge, theme.mute);
    block("stand-left", 0., 13., job.bridge, a, theme.ink);
    block("stand-right", 17., 30., job.bridge, b, theme.ink);
    let text = if let Some(&drop) = choice.checked_sub(1).and_then(|n| job.steps.get(n)) {
        // At contact both faces must still be above their pads.
        let high = b.max(a + drop);
        let low = high - drop;
        block("stand-cover", 0., 30., high, high + 3, theme.accent);
        block("stand-lip", 0., 15., low, high, theme.accent);
        if high > b {
            job.left.replace("{gap}", &(high - b).to_string())
        } else if low > a {
            job.right.replace("{gap}", &(low - a).to_string())
        } else {
            job.both.clone()
        }
    } else {
        job.predict.clone()
    };
    widgets.text(
        world,
        camera,
        "stand-contact",
        rect(x + 132., top + 6., w - 132., 68.),
        &text,
        12.,
        62,
    );
    let col = (w + 4.) / 3.;
    for (i, label) in [
        "Lift off".to_owned(),
        format!("A · {} mm", job.steps[0]),
        format!("B · {} mm", job.steps[1]),
    ]
    .into_iter()
    .enumerate()
    {
        let e = button(
            world,
            widgets,
            camera,
            &label,
            Choice::Pad(sheet, step, i),
            rect(x + i as f32 * col, top + 81., col - 4., 28.),
        )?;
        interface_shell::caption_size(world, e, 12.);
    }
    Ok(())
}
