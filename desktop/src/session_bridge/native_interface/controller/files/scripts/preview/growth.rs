//! A movable pair of paper strips for B5c. The diagram is local to the
//! workbook. Use the model buttons and Measure to inspect actual solids.
use super::*;

#[derive(serde::Deserialize)]
struct Layers {
    labels: [String; 4],
    first_try: String,
    original: String,
    above: String,
    both: String,
    names: [String; 2],
    open: String,
    blocked: String,
}

static LAYERS: LazyLock<Layers> = LazyLock::new(|| {
    serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../assets/annie/learning/guide-strips.json"
    )))
    .expect("embedded guide labels")
});

pub(super) fn available(key: &str, step: Option<usize>, order: usize) -> bool {
    key == "B5c"
        && match step {
            Some(0 | 2 | 3) => order < 2,
            Some(5) => order < LAYERS.labels.len(),
            _ => false,
        }
}

pub(super) fn message(step: usize, order: usize, prompt: &'static str) -> &'static str {
    match (step, order) {
        (0, 1) => &LAYERS.first_try,
        (3 | 5, 0) => &LAYERS.original,
        (5, 1) => &LAYERS.above,
        (5, 3) => &LAYERS.both,
        _ => prompt,
    }
}

pub(super) fn paint(
    world: &mut World,
    widgets: &mut chrome::Widgets,
    camera: Entity,
    [x, y, w]: [f32; 3],
    i: usize,
    step: usize,
) -> Result<(), String> {
    let theme = native_viewport::ui::theme(world);
    let order = world.resource::<Library>().growth;
    let count = if step == 5 { LAYERS.labels.len() } else { 2 };
    let pitch = (w + 4.) / count as f32;
    for n in 0..count {
        let hit = button(
            world,
            widgets,
            camera,
            &LAYERS.labels[n],
            Choice::Grow(i, n),
            rect(x + pitch * n as f32, y + 74., pitch - 4., 28.),
        )?;
        interface_shell::caption_size(world, hit, 12.);
    }
    // A new layer behind the saved start stays intact. In front of
    // the start the through cut removes the middle of the new layer.
    for (n, name) in LAYERS.names.iter().enumerate() {
        let upward = n == 1;
        let above = matches!(order, 1 | 3);
        let below = matches!(order, 2 | 3);
        let blocked = if upward { below } else { above };
        let centre = x + w * (0.25 + 0.5 * n as f32);
        let label = format!(
            "{name} · {}",
            if blocked {
                &LAYERS.blocked
            } else {
                &LAYERS.open
            }
        );
        widgets.text(
            world,
            camera,
            &format!("guide-name-{n}"),
            rect(centre - 56., y, 118., 18.),
            &label,
            12.,
            61,
        );
        for (side, dx) in [-54., 15.].into_iter().enumerate() {
            widgets.panel(
                world,
                camera,
                &format!("guide-wall-{n}-{side}"),
                rect(centre + dx, y + 26., 39., 38.),
                theme.ink,
                61,
            );
        }
        for (end, present, top, cap) in [
            ("top", above, y + 19., !upward),
            ("base", below, y + 64., upward),
        ] {
            if !present {
                continue;
            }
            // Draw an intact cap as one strip, without a seam over the hole.
            let strips: &[(f32, f32)] = if cap {
                &[(-54., 108.)]
            } else {
                &[(-54., 39.), (15., 39.)]
            };
            for (side, &(dx, width)) in strips.iter().enumerate() {
                widgets.panel(
                    world,
                    camera,
                    &format!("guide-layer-{n}-{end}-{side}"),
                    rect(centre + dx, top, width, 7.),
                    theme.accent,
                    61,
                );
            }
        }
        let (start, arrow) = if upward { (57., "↑") } else { (28., "↓") };
        widgets.panel(
            world,
            camera,
            &format!("guide-start-{n}"),
            rect(centre - 3., y + start, 6., 5.),
            theme.accent,
            61,
        );
        widgets.colored_text(
            world,
            camera,
            &format!("guide-direction-{n}"),
            rect(centre - 7., y + 31., 20., 27.),
            arrow,
            20.,
            62,
            theme.ink,
        );
    }
    Ok(())
}
