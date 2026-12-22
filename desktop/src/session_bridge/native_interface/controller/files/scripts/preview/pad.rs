//! Paper overlays for C2f, C3g and C3h. Coordinates use the same lower-left datum
//! as the sheet. The only way to change a solid is to edit a separate copy.
use super::*;

#[path = "zero.rs"]
pub(super) mod zero;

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
    zero_choices: [String; 4],
    zero_prompts: [String; 4],
    walk_choices: [String; 3],
    walk_prompts: [String; 3],
    strip_choices: [String; 4],
    strip_widths: [f32; 4],
    strip_prompts: [String; 4],
    strip_results: [String; 3],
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

fn hole(
    world: &mut World,
    widgets: &mut chrome::Widgets,
    camera: Entity,
    id: &str,
    [a, b, radius]: [f32; 3],
) {
    let theme = native_viewport::ui::theme(world);
    for (part, r, ink, z) in [
        ("rim", radius + 1., theme.ink, 64),
        ("hole", radius, theme.panel, 65),
    ] {
        let mut node = rect(a - r, b - r, 2. * r, 2. * r);
        node.border_radius = bevy::prelude::BorderRadius::MAX;
        widgets.panel(world, camera, &format!("{id}-{part}"), node, ink, z);
    }
}

// C3g uses the C2f plate geometry again. First trace the two stops, then
// compare full-height strips against *both* openings in the moved layout.
pub(super) fn walk(
    world: &mut World,
    widgets: &mut chrome::Widgets,
    camera: Entity,
    [x, y, w]: [f32; 3],
    sheet: usize,
    step: usize,
) -> Result<(), String> {
    let plan = &*PLAN;
    let theme = native_viewport::ui::theme(world);
    let pick = world.resource::<Library>().pad;
    let moved = step >= 4;
    let [u, v] = plan.moves[usize::from(moved)].xy;
    let scale = 70. / plan.height;
    let face = plan.width * scale;
    let left = x + 5.;
    let base = y + 74.;
    let tip = [left + u * scale, base - v * scale];
    widgets.panel(
        world,
        camera,
        "walk-plate",
        rect(left, base - 70., face, 70.),
        theme.accent_soft,
        61,
    );
    hole(
        world,
        widgets,
        camera,
        "walk-guide",
        [left + face / 2., base - 35., scale * plan.center_hole / 2.],
    );
    hole(
        world,
        widgets,
        camera,
        "walk-small",
        [tip[0], tip[1], scale * plan.relief / 2.],
    );
    let text = if moved {
        let from_right = pick == 3;
        let width = plan.strip_widths[pick];
        let dx = if from_right { plan.width - u } else { u };
        let reach = (dx - plan.relief / 2.).min((plan.width - plan.center_hole) / 2.);
        if width > 0. {
            let size = width * scale;
            let start = if from_right { left + face - size } else { left };
            widgets.panel(
                world,
                camera,
                "walk-strip",
                rect(start, base - 70., size, 70.),
                theme.accent.with_alpha(0.6),
                66,
            );
            let end = if from_right { start } else { start + size };
            widgets.panel(
                world,
                camera,
                "walk-edge",
                rect(end - 0.75, base - 70., 1.5, 70.),
                theme.ink,
                67,
            );
        }
        if step == 4 {
            plan.strip_prompts[pick].clone()
        } else if pick == 0 {
            plan.strip_results[0].clone()
        } else {
            let gap = reach - width;
            let amount = format!("{:.3}", gap.abs());
            format!(
                "{}\n{} mm",
                plan.strip_results[if gap >= 0. { 1 } else { 2 }],
                amount.trim_end_matches('0').trim_end_matches('.')
            )
        }
    } else {
        widgets.panel(
            world,
            camera,
            "walk-zero",
            rect(left - 3., base - 3., 6., 6.),
            theme.ink,
            66,
        );
        let stop = if pick == 1 { u - plan.relief / 2. } else { u };
        if pick != 0 {
            let run = scale * stop;
            widgets.panel(
                world,
                camera,
                "walk-across",
                rect(left, base - 1., run, 2.),
                theme.ink,
                66,
            );
            widgets.panel(
                world,
                camera,
                "walk-up",
                rect(left + run - 1., tip[1], 2., scale * v),
                theme.ink,
                66,
            );
            let mut marker = rect(left + run - 3., tip[1] - 3., 6., 6.);
            if pick == 1 {
                marker.border_radius = bevy::prelude::BorderRadius::MAX;
            }
            widgets.panel(world, camera, "walk-stop", marker, theme.ink, 67);
        }
        if step == 3 && pick != 0 {
            format!("X {stop} mm\nY {v} mm")
        } else {
            plan.walk_prompts[pick].clone()
        }
    };
    let next = left + face + 15.;
    widgets.text(
        world,
        camera,
        "walk-help",
        rect(next, y + 5., x + w - next, 72.),
        &text,
        if step == 5 { 13. } else { 12. },
        61,
    );
    let labels = if moved {
        &plan.strip_choices[..if step == 5 { 4 } else { 3 }]
    } else {
        &plan.walk_choices[..]
    };
    let pitch = (w + 4.) / labels.len() as f32;
    for (i, title) in labels.iter().enumerate() {
        let hit = button(
            world,
            widgets,
            camera,
            title,
            Choice::Pad(sheet, step, i),
            rect(x + pitch * i as f32, y + 82., pitch - 4., 28.),
        )?;
        interface_shell::caption_size(world, hit, 12.);
    }
    Ok(())
}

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
            hole(
                world,
                widgets,
                camera,
                &key(id),
                [a, b, diameter * scale / 2.],
            );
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
