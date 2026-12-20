//! Side view of an unrounded rectangular blank. A crossing is not an edge at Z.
use super::*;
use serde::Deserialize;

#[derive(Deserialize)]
struct Notes {
    foot: Foot,
    waiting: String,
    top: String,
    bottom: String,
    middle: String,
    outside: String,
}

#[derive(Deserialize)]
struct Foot {
    top: u8,
    bottoms: [u8; 2],
    shelves: [u8; 3],
    prompt: String,
    level: String,
    space: String,
    crossing: String,
}

static NOTES: LazyLock<Notes> = LazyLock::new(|| {
    serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../assets/annie/learning/rim-search.json"
    )))
    .expect("B5h side view")
});

pub(super) fn neither(pad: usize) -> bool {
    pad.checked_sub(1)
        .and_then(|i| NOTES.foot.shelves.get(i))
        .is_some_and(|shelf| !NOTES.foot.bottoms.contains(shelf))
}

// End planes of the two editable alternatives, drawn to the same height
// scale. An intermediate shelf lets the learner reject both parts.
fn compare_feet(
    world: &mut World,
    widgets: &mut chrome::Widgets,
    camera: Entity,
    [x, top, w]: [f32; 3],
    sheet: usize,
) -> Result<(), String> {
    let job = &NOTES.foot;
    let theme = native_viewport::ui::theme(world);
    let shelf = world
        .resource::<Library>()
        .pad
        .checked_sub(1)
        .and_then(|i| job.shelves.get(i))
        .copied();
    let y = |z: u8| top + 6. + (f32::from(job.top) - f32::from(z)) * 4.4;
    let mut message = String::new();
    for (i, (name, base)) in ["A", "B"].into_iter().zip(job.bottoms).enumerate() {
        let left = x + 6. + i as f32 * 57.;
        let roof = y(job.top);
        let floor = y(base);
        widgets.panel(
            world,
            camera,
            &format!("runner-block-{i}"),
            rect(left, roof, 49., floor - roof),
            theme.ink.with_alpha(0.17),
            61,
        );
        for (edge, at) in [("top", roof), ("bottom", floor)] {
            widgets.panel(
                world,
                camera,
                &format!("runner-{edge}-{i}"),
                rect(left, at - 1., 49., 2.),
                theme.ink,
                62,
            );
        }
        widgets.text(
            world,
            camera,
            &format!("runner-name-{i}"),
            rect(left + 18., roof + 8., 26., 20.),
            name,
            14.,
            62,
        );
        if let Some(z) = shelf {
            if i > 0 {
                message.push('\n');
            }
            let gap = base.abs_diff(z);
            let status = if z < base { &job.space } else { &job.crossing };
            message.push_str(&if gap == 0 {
                format!("{name}  ·  {}", job.level)
            } else {
                format!("{name}  ·  {gap} mm {status}")
            });
        }
    }
    if let Some(z) = shelf {
        widgets.panel(
            world,
            camera,
            "runner-shelf",
            rect(x, y(z), 119., 3.),
            theme.accent,
            63,
        );
    } else {
        message.clone_from(&job.prompt);
    }
    widgets.text(
        world,
        camera,
        "runner-reading",
        rect(x + 130., top + 5., w - 130., 69.),
        &message,
        12.,
        62,
    );
    let col = (w + 4.) / job.shelves.len() as f32;
    for (i, z) in job.shelves.iter().enumerate() {
        let e = button(
            world,
            widgets,
            camera,
            &format!("Shelf {z} mm"),
            Choice::Pad(sheet, 5, i + 1),
            rect(x + col * i as f32, top + 81., col - 4., 28.),
        )?;
        interface_shell::caption_size(world, e, 12.);
    }
    Ok(())
}

fn job(step: usize) -> Option<(u8, u8, &'static [u8])> {
    match step {
        0 | 2 => Some((0, 14, &[0, 12, 14])),
        4 => Some((9, 19, &[6, 9, 10, 19])),
        _ => None,
    }
}

pub(super) fn available(step: usize, n: usize) -> bool {
    if step == 5 {
        return (1..=NOTES.foot.shelves.len()).contains(&n);
    }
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
    if step == 5 {
        return compare_feet(world, widgets, camera, [x, top, w], sheet);
    }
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
