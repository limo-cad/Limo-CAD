//! Side view of an unrounded rectangular blank. A crossing is not an edge at Z.
use super::*;
use serde::Deserialize;

#[derive(Deserialize)]
struct Notes {
    waiting: String,
    top: String,
    bottom: String,
    middle: String,
    outside: String,
}

static NOTES: LazyLock<Notes> = LazyLock::new(|| {
    serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../assets/annie/learning/rim-search.json"
    )))
    .expect("B5h side view")
});

fn job(step: usize) -> Option<(u8, u8, &'static [u8])> {
    match step {
        0 | 2 => Some((0, 14, &[0, 12, 14])),
        4 => Some((9, 19, &[6, 9, 10, 19])),
        _ => None,
    }
}

pub(super) fn available(step: usize, n: usize) -> bool {
    job(step).is_some_and(|(_, _, heights)| (1..=heights.len()).contains(&n))
}

pub(super) fn paint(
    world: &mut World,
    widgets: &mut chrome::Widgets,
    camera: Entity,
    [x, top, w]: [f32; 3],
    sheet: usize,
    step: usize,
) -> Result<(), String> {
    let (low, high, levels) = job(step).ok_or("No side view here")?;
    let theme = native_viewport::ui::theme(world);
    let pick = world
        .resource::<Library>()
        .pad
        .checked_sub(1)
        .and_then(|i| levels.get(i))
        .copied();
    let y = |z: u8| top + 69. - f32::from(z) * 3.;
    let mut line = |key, left, start, width, height, ink, layer| {
        widgets.panel(
            world,
            camera,
            key,
            rect(x + left, start, width, height),
            ink,
            layer,
        );
    };
    let h = y(low) - y(high);
    line(
        "rim-stock",
        10.,
        y(high),
        72.,
        h,
        theme.ink.with_alpha(0.15),
        61,
    );
    line("rim-left", 10., y(high), 2., h, theme.ink, 62);
    line("rim-right", 80., y(high), 2., h, theme.ink, 62);
    line("rim-high", 10., y(high) - 1., 72., 2., theme.ink, 62);
    line("rim-low", 10., y(low) - 1., 72., 2., theme.ink, 62);
    let message = if let Some(z) = pick {
        line("rim-cut", 1., y(z) - 1.5, 90., 3., theme.accent, 63);
        line("rim-mark", 1., y(z) - 4., 6., 8., theme.ink, 64);
        if z == low {
            &NOTES.bottom
        } else if z == high {
            &NOTES.top
        } else if z < low {
            &NOTES.outside
        } else {
            &NOTES.middle
        }
    } else {
        &NOTES.waiting
    };
    widgets.text(
        world,
        camera,
        "rim-search-note",
        rect(x + 100., top + 4., w - 100., 72.),
        message,
        12.,
        62,
    );
    let col = (w + 4.) / levels.len() as f32;
    for (i, z) in levels.iter().enumerate() {
        let e = button(
            world,
            widgets,
            camera,
            &format!("Z = {z}"),
            Choice::Pad(sheet, step, i + 1),
            rect(x + col * i as f32, top + 81., col - 4., 28.),
        )?;
        interface_shell::caption_size(world, e, 12.);
    }
    Ok(())
}
