//! Place one workshop coupon at the lower left. Read its outline and the
//! three cuts from the bundled design. A paper placement never edits a tab.
use super::*;
use serde::Deserialize;

#[derive(Deserialize)]
struct Order {
    parts: [String; 2],
    trays: [[f64; 2]; 2],
    switch: [String; 2],
}

#[derive(Deserialize)]
struct Notes {
    orders: [Order; 2],
    pieces: [String; 2],
    tray: String,
    part: String,
    choose: String,
    fits: String,
    wide: String,
    tall: String,
    missing: String,
}

static NOTES: LazyLock<Notes> = LazyLock::new(|| {
    serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../assets/annie/learning/trays.json"
    )))
    .expect("tray orders")
});

struct Piece {
    size: [f64; 2],
    holes: [[f64; 3]; 3],
}

fn read(name: &str) -> Option<Piece> {
    let archive =
        limo_cad_project_file::ProjectArchive::decode(kit::model(name).ok()?.to_vec()).ok()?;
    let model: Value = serde_json::from_str(archive.model_json()).ok()?;
    let mut size = [0_f64; 2];
    for item in model["sketches"][0]["snapshot"]["entities"].as_array()? {
        if item[1]["type"] == "point" {
            let p = &item[1]["position"];
            size[0] = size[0].max(p["x"].as_f64()?);
            size[1] = size[1].max(p["y"].as_f64()?);
        }
    }
    let mut holes = [[0.; 3]; 3];
    let cuts = model["holes"].as_array()?;
    if cuts.len() != 3 || size.contains(&0.) {
        return None;
    }
    for (out, hole) in holes.iter_mut().zip(cuts) {
        let surface = &hole["face_basis"];
        let at = &hole["position"];
        let axis = |i: usize| -> Option<f64> {
            Some(
                surface["origin"][i].as_f64()?
                    + surface["u"][i].as_f64()? * at["x"].as_f64()?
                    + surface["v"][i].as_f64()? * at["y"].as_f64()?,
            )
        };
        *out = [axis(0)?, axis(1)?, hole["diameter"].as_f64()?];
    }
    Some(Piece { size, holes })
}

static PIECES: LazyLock<[[Option<Piece>; 2]; 2]> = LazyLock::new(|| {
    NOTES
        .orders
        .each_ref()
        .map(|order| order.parts.each_ref().map(|s| read(s)))
});

fn label(text: &str, [w, h]: [f64; 2]) -> String {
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
    let theme = native_viewport::ui::theme(world);
    let job = usize::from(step >= 4);
    let order = &NOTES.orders[job];
    // A tray change keeps the chosen part. Zero means no prediction yet.
    let state = world.resource::<Library>().pad;
    let (tray, pick) = (state / 3, state % 3);
    let [tw, th] = order.trays[tray];
    let scale = 3_f32;
    let left = x + 4.;
    let base = top + 75.;
    let width = tw as f32 * scale;
    let height = th as f32 * scale;
    let mut text = label(&NOTES.tray, [tw, th]);
    text.push('\n');
    widgets.panel(
        world,
        camera,
        "tray-floor",
        rect(left, base - height, width, height),
        theme.accent_soft,
        61,
    );
    if pick == 0 {
        text.push_str(&NOTES.choose);
    } else if let Some(piece) = &PIECES[job][pick - 1] {
        let [pw, ph] = piece.size;
        text.push_str(&label(&NOTES.part, piece.size));
        text.push('\n');
        let result = if pw > tw {
            NOTES.wide.replace("{d}", &format!("{:.1}", pw - tw))
        } else if ph > th {
            NOTES.tall.replace("{d}", &format!("{:.1}", ph - th))
        } else {
            NOTES.fits.clone()
        };
        text.push_str(&result);
        let h = ph as f32 * scale;
        widgets.panel(
            world,
            camera,
            "tray-piece",
            rect(left, base - h, pw as f32 * scale, h),
            theme.accent,
            62,
        );
        for (n, [a, b, d]) in piece.holes.into_iter().enumerate() {
            let d = d as f32 * scale;
            let mut node = rect(
                left + a as f32 * scale - d / 2.,
                base - b as f32 * scale - d / 2.,
                d,
                d,
            );
            node.border_radius = bevy::prelude::BorderRadius::MAX;
            widgets.panel(
                world,
                camera,
                &format!("tray-hole-{n}"),
                node,
                theme.panel,
                63,
            );
        }
    } else {
        text.push_str(&NOTES.missing);
    }
    // Draw the tray last so a crossed edge remains visible in either theme.
    for (n, node) in [
        rect(left - 1., base - height - 1., width + 2., 2.),
        rect(left - 1., base - 1., width + 2., 2.),
        rect(left - 1., base - height, 2., height),
        rect(left + width - 1., base - height, 2., height),
    ]
    .into_iter()
    .enumerate()
    {
        widgets.panel(
            world,
            camera,
            &format!("tray-edge-{n}"),
            node,
            theme.ink,
            64,
        );
    }
    widgets.text(
        world,
        camera,
        "tray-note",
        rect(x + 121., top + 7., w - 121., 68.),
        &text,
        12.,
        62,
    );
    let col = (w + 4.) / 3.;
    for (i, (caption, choice)) in [
        (&NOTES.pieces[0], tray * 3 + 1),
        (&NOTES.pieces[1], tray * 3 + 2),
        (&order.switch[tray], (1 - tray) * 3 + pick),
    ]
    .into_iter()
    .enumerate()
    {
        let hit = button(
            world,
            widgets,
            camera,
            caption,
            Choice::Pad(sheet, step, choice),
            rect(x + col * i as f32, top + 81., col - 4., 28.),
        )?;
        interface_shell::caption_size(world, hit, 12.);
    }
    Ok(())
}
