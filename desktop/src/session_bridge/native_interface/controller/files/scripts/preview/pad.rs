//! Paper overlays for C2f. Coordinates use the same lower-left datum
//! as the sheet. The only way to change a solid is to edit a separate copy.
use super::*;

#[derive(serde::Deserialize)]
struct Spot {
    label: String,
    xy: [f32; 2],
}

#[derive(serde::Deserialize)]
struct Plan {
    width: f32,
    height: f32,
    center_hole: f32,
    relief: f32,
    pad: f32,
    seat: [f32; 2],
    plates: [String; 2],
    pads: [String; 2],
    moves: [Spot; 3],
    drawing: String,
    prompts: [String; 3],
}

static PLAN: LazyLock<Plan> = LazyLock::new(|| {
    serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../assets/annie/learning/guide-pad.json"
    )))
    .expect("guide and mounting pad")
});

pub(super) fn paint(
    world: &mut World,
    widgets: &mut chrome::Widgets,
    camera: Entity,
    [x, y, w]: [f32; 3],
    sheet: usize,
    step: usize,
) -> Result<(), String> {
    let theme = native_viewport::ui::theme(world);
    let plan = &*PLAN;
    let pick = world.resource::<Library>().pad;
    let repair = step == 5;
    let scale = 58. / plan.height;
    let half = plan.width * scale / 2.;
    let spot = &plan.moves[if repair { pick } else { 0 }];
    for (i, name) in plan.plates.iter().enumerate() {
        if repair && i == 0 {
            continue;
        }
        let cx = if repair {
            x + half + 6.
        } else {
            x + (0.25 + i as f32 * 0.5) * w
        };
        let cy = y + 47.;
        let key = |part: &str| format!("pad-{i}-{part}");
        let center = |[a, b]: [f32; 2]| (cx - half + a * scale, cy + 29. - b * scale);
        widgets.colored_text(
            world,
            camera,
            &key("name"),
            rect(cx - half - 5., y, w * 0.5 - 6., 17.),
            name,
            12.,
            61,
            theme.ink,
        );
        widgets.panel(
            world,
            camera,
            &key("face"),
            rect(cx - half, cy - 29., 2. * half, 58.),
            theme.accent_soft,
            61,
        );
        if step >= 4 {
            let (u, v) = center(plan.seat);
            let side = plan.pad * scale;
            // With the pad lifted, keep a fine footprint around the
            // actual opening. Covering it should conceal the hole.
            let square = |s: f32| rect(u - s / 2., v - s / 2., s, s);
            widgets.panel(world, camera, &key("seat"), square(side), theme.ink, 62);
            if repair || pick == 0 {
                widgets.panel(
                    world,
                    camera,
                    &key("outline"),
                    square(side - 2.5),
                    theme.accent_soft,
                    63,
                );
            }
        }
        for (id, (a, b), diameter) in [
            ("guide", (cx, cy), plan.center_hole),
            ("light", center(spot.xy), plan.relief),
        ] {
            if id == "light" && (i == 0 || (step == 4 && pick == 1)) {
                continue;
            }
            let radius = diameter * scale / 2.;
            for (part, r, ink, z) in [
                ("rim", radius + 1., theme.ink, 64),
                ("hole", radius, theme.panel, 65),
            ] {
                let mut node = rect(a - r, b - r, 2. * r, 2. * r);
                node.border_radius = bevy::prelude::BorderRadius::MAX;
                widgets.panel(world, camera, &key(&format!("{id}-{part}")), node, ink, z);
            }
        }
    }
    if repair {
        let left = x + half * 2. + 22.;
        let width = w - (left - x);
        let [a, b] = spot.xy;
        let (u, v) = (a - plan.width * 0.5, b - plan.height * 0.5);
        widgets.colored_text(
            world,
            camera,
            "pad-plan",
            rect(left, y, width, 17.),
            &plan.drawing,
            11.,
            61,
            theme.ink,
        );
        widgets.colored_text(
            world,
            camera,
            "pad-uv",
            rect(left, y + 18., width, 20.),
            &format!("U {u} mm     V {v} mm"),
            13.,
            61,
            theme.ink,
        );
        widgets.text(
            world,
            camera,
            "pad-ask",
            rect(left, y + 40., width, 39.),
            &plan.prompts[pick],
            12.,
            61,
        );
    }
    let count = match step {
        4 => 2,
        5 => 3,
        _ => return Ok(()),
    };
    let pitch = (w + 4.) / count as f32;
    for n in 0..count {
        let title = if repair {
            &plan.moves[n].label
        } else {
            &plan.pads[n]
        };
        let hit = button(
            world,
            widgets,
            camera,
            title,
            Choice::Pad(sheet, step, n),
            rect(x + pitch * n as f32, y + 82., pitch - 4., 28.),
        )?;
        interface_shell::caption_size(world, hit, 12.);
    }
    Ok(())
}
