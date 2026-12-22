//! The two paper views read the stock and allowances from the same
//! archives opened by the lesson. No active CAD document or scoring.
use super::*;
use limo_cad_cam::{CamDocumentDto, CamStockShape, CamStockSpecDto};

struct Boxes {
    stock: [[f32; 3]; 2],
    part: [[f32; 3]; 2],
    zero: [f32; 3],
    part_zero: [f32; 3],
}

fn load(name: &str) -> Option<Boxes> {
    #[derive(serde::Deserialize)]
    struct Source {
        cam: CamDocumentDto,
    }
    let archive =
        limo_cad_project_file::ProjectArchive::decode(kit::model(name).ok()?.to_vec()).ok()?;
    let source: Source = serde_json::from_str(archive.model_json()).ok()?;
    let setup = source.cam.setups.first()?;
    let b = setup.stock_model_box?;
    let CamStockSpecDto::FromModel {
        shape: CamStockShape::Box,
        offsets: a,
    } = &setup.stock_spec
    else {
        return None;
    };
    let low = [b.min.x, b.min.y, b.min.z];
    let high = [b.max.x, b.max.y, b.max.z];
    let o = setup.wcs.origin;
    let zero = [o.x, o.y, o.z];
    let part_low = [b.min.x + a.x_min, b.min.y + a.y_min, b.min.z + a.z_min];
    let part_high = [b.max.x - a.x_max, b.max.y - a.y_max, b.max.z - a.z_max];
    // Preserve each anchor's fractional position in the other box.
    let part_zero = std::array::from_fn(|i| {
        let t = (zero[i] - low[i]) / (high[i] - low[i]);
        (part_low[i] + t * (part_high[i] - part_low[i])) as f32
    });
    let xyz = |p: [f64; 3]| p.map(|v| v as f32);
    Some(Boxes {
        stock: [xyz(low), xyz(high)],
        part: [xyz(part_low), xyz(part_high)],
        zero: xyz(zero),
        part_zero,
    })
}

static CORNER: LazyLock<Option<Boxes>> = LazyLock::new(|| load("StockTrial"));
static CENTER: LazyLock<Option<Boxes>> = LazyLock::new(|| load("CenterTrial"));

pub(in super::super) fn paint(
    world: &mut World,
    widgets: &mut chrome::Widgets,
    camera: Entity,
    [x, y, w]: [f32; 3],
    sheet: usize,
    step: usize,
) -> Result<(), String> {
    let data = if step < 4 { &CORNER } else { &CENTER };
    let Some(b) = data.as_ref() else {
        return Ok(());
    };
    let theme = native_viewport::ui::theme(world);
    let pick = world.resource::<Library>().pad;
    // Trading 2/2 for 1/3 translates the stock alone along model X.
    let shift = if pick == 3 { 1. } else { 0. };
    let mut zero = if pick == 2 { b.part_zero } else { b.zero };
    zero[0] += shift;
    let scale = 2.25;
    for (index, (axis, title)) in [(1, "Top"), (2, "Side")].into_iter().enumerate() {
        let left = x + 6. + index as f32 * 91.;
        let bottom = y + 58.;
        let px = |coord: f32| left + (coord - b.stock[0][0]) * scale;
        let py = |coord: f32| bottom - (coord - b.stock[0][axis]) * scale;
        for (id, [lo, hi], dx, fill, z) in [
            ("stock", b.stock, shift, theme.accent_soft, 61),
            ("part", b.part, 0., theme.accent.with_alpha(0.72), 62),
        ] {
            widgets.panel(
                world,
                camera,
                &format!("zero-{id}-{index}"),
                rect(
                    px(lo[0] + dx),
                    py(hi[axis]),
                    (hi[0] - lo[0]) * scale,
                    (hi[axis] - lo[axis]) * scale,
                ),
                fill,
                z,
            );
        }
        if pick != 0 {
            let (cx, cy) = (px(zero[0]), py(zero[axis]));
            for (id, r, ink, z) in [("edge", 4., theme.ink, 64), ("dot", 2., theme.panel, 65)] {
                let mut dot = rect(cx - r, cy - r, 2. * r, 2. * r);
                dot.border_radius = bevy::prelude::BorderRadius::MAX;
                widgets.panel(world, camera, &format!("zero-{id}-{index}"), dot, ink, z);
            }
        }
        widgets.text(
            world,
            camera,
            &format!("zero-view-{index}"),
            rect(left, y + 61., 80., 16.),
            title,
            11.,
            61,
        );
    }
    let prompt = match pick {
        0 => PLAN.zero_prompts[0].clone(),
        3 => format!("{}\nX {} mm", PLAN.zero_prompts[3], zero[0]),
        _ if step == 3 || step == 5 => {
            format!("X {} mm\nY {} mm\nZ {} mm", zero[0], zero[1], zero[2])
        }
        _ => PLAN.zero_prompts[pick].clone(),
    };
    widgets.text(
        world,
        camera,
        "zero-prompt",
        rect(x + 184., y + 4., w - 184., 72.),
        &prompt,
        12.,
        61,
    );
    let count = if step == 5 { 4 } else { 3 };
    let pitch = (w + 4.) / count as f32;
    for (n, label) in PLAN.zero_choices.iter().take(count).enumerate() {
        let hit = button(
            world,
            widgets,
            camera,
            label,
            Choice::Pad(sheet, step, n),
            rect(x + pitch * n as f32, y + 79., pitch - 4., 28.),
        )?;
        interface_shell::caption_size(world, hit, 12.);
    }
    Ok(())
}
