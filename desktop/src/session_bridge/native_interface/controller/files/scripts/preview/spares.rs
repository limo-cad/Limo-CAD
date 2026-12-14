//! Count the uncovered ends of the same strips used on the C3c paper sheet.
//! This board is scratch work. It never writes a document or a learner record.
use super::*;

#[derive(serde::Deserialize)]
struct Parts {
    hole_tenths: [u8; 2],
    pin_tenths: [u8; 3],
    orders: [Order; 3],
    legend: String,
    prompt: String,
    spares: String,
}

#[derive(serde::Deserialize)]
struct Order {
    button: String,
    pins: [usize; 2],
}

static PARTS: LazyLock<Parts> = LazyLock::new(|| {
    serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../assets/annie/learning/spare-parts.json"
    )))
    .expect("embedded matching strips")
});

pub(super) fn active(key: &str, step: Option<usize>) -> bool {
    key == "C3c" && matches!(step, Some(0 | 2 | 3))
}

pub(super) fn pick(world: &mut World, index: usize, order: usize) -> Result<Value, String> {
    let mut library = world.resource_mut::<Library>();
    if order >= PARTS.orders.len() || !active(sheet(index)?.key, library.step) {
        return Err("Return to the matching strips first".into());
    }
    library.order = Some(order);
    let gaps =
        [0usize, 1].map(|i| PARTS.hole_tenths[i] - PARTS.pin_tenths[PARTS.orders[order].pins[i]]);
    Ok(json!({"gap_tenths_mm":gaps}))
}

pub(super) fn paint(
    world: &mut World,
    widgets: &mut chrome::Widgets,
    camera: Entity,
    [x, y, w]: [f32; 3],
    i: usize,
) -> Result<(), String> {
    let theme = native_viewport::ui::theme(world);
    let selected = world.resource::<Library>().order;
    let col = (w - 8.) / 3.;
    for (n, order) in PARTS.orders.iter().enumerate() {
        let hit = button(
            world,
            widgets,
            camera,
            &order.button,
            Choice::Pair(i, n),
            rect(x + (col + 4.) * n as f32, y + 72., col, 27.),
        )?;
        interface_shell::caption_size(world, hit, 12.);
        if selected == Some(n) {
            interface_shell::primary_button(world, hit);
        }
    }
    let heading = match selected {
        None => &PARTS.prompt,
        Some(2) => &PARTS.spares,
        _ => &PARTS.legend,
    };
    widgets.text(
        world,
        camera,
        "pack-heading",
        rect(x, y, w, 19.),
        heading,
        12.,
        61,
    );
    // Only the final ten cells differ. Both strips start at the same datum.
    let cells = 10u8;
    let datum = PARTS.hole_tenths.into_iter().max().unwrap() - cells;
    let pitch = ((w - 130.) / f32::from(cells)).min(22.);
    for (row, hole) in PARTS.hole_tenths.into_iter().enumerate() {
        let top = y + 20. + row as f32 * 24.;
        let letter = ["A", "B"][row];
        let pin = selected.map(|n| PARTS.orders[n].pins[row]);
        let (label, result) = if let Some(p) = pin {
            let gap = hole - PARTS.pin_tenths[p];
            let unit = if gap == 1 { "box" } else { "boxes" };
            (
                format!("{letter} + {}", ["X", "Y", "6"][p]),
                format!("{gap} {unit}"),
            )
        } else {
            (
                format!("Hole {letter}"),
                format!("{:.1} mm", f32::from(hole) / 10.),
            )
        };
        widgets.text(
            world,
            camera,
            &format!("pack-label-{row}"),
            rect(x, top, w, 20.),
            &label,
            12.,
            61,
        );
        widgets.text(
            world,
            camera,
            &format!("pack-end-{row}"),
            rect(x + w - 63., top, 63., 20.),
            &result,
            12.,
            61,
        );
        for cell in datum..hole {
            let left = x + 54. + f32::from(cell - datum) * pitch;
            let key = format!("pack-cell-{row}-{cell}");
            let filled = pin.is_some_and(|p| cell < PARTS.pin_tenths[p]);
            widgets.panel(
                world,
                camera,
                &key,
                rect(left, top, pitch - 2., 16.),
                if filled { theme.accent } else { theme.ink },
                61,
            );
            if !filled {
                widgets.panel(
                    world,
                    camera,
                    &format!("{key}-open"),
                    rect(left + 1.5, top + 1.5, pitch - 5., 13.),
                    theme.panel.with_alpha(1.),
                    62,
                );
            }
        }
    }
    Ok(())
}
