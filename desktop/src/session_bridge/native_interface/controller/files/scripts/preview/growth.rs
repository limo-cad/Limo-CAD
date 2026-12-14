//! A movable pair of paper strips for B5c. The diagram is local to the
//! workbook. Use the model buttons and Measure to inspect actual solids.
use super::*;

#[derive(serde::Deserialize)]
struct Layers {
    labels: [String; 3],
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
            Some(5) => order < 3,
            _ => false,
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
    let count = if step == 5 { 3 } else { 2 };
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
        let blocked = (order == 1 && !upward) || (order == 2 && upward);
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
            if order != 0 {
                let top = if order == 1 { y + 19. } else { y + 64. };
                widgets.panel(
                    world,
                    camera,
                    &format!("guide-layer-{n}-{side}"),
                    rect(centre + dx, top, 39., 7.),
                    theme.accent,
                    61,
                );
                if blocked && side == 0 {
                    widgets.panel(
                        world,
                        camera,
                        &format!("guide-stop-{n}"),
                        rect(centre - 15., top, 30., 7.),
                        theme.accent,
                        61,
                    );
                }
            }
        }
        let (start, arrow) = if upward { (60., "↑") } else { (26., "↓") };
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
