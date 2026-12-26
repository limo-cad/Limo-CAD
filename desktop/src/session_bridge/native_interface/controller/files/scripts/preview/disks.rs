//! A close-up of the left edge on the paper sheet. No model mutations
//! or scoring. The actual edit still starts with the unmodified mount.
use super::*;

#[derive(serde::Deserialize)]
struct Disks {
    centers: [i32; 4],
    diameters: [f32; 2],
    home: i32,
    half_width: i32,
    strip: f32,
    move_prompt: String,
    size_prompt: String,
    short: String,
    extra: String,
    first: String,
    small: String,
}

static DISKS: LazyLock<Disks> = LazyLock::new(|| {
    serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../assets/annie/learning/plate-disks.json"
    )))
    .expect("plate and paper disks")
});

fn count(size: bool) -> usize {
    if size {
        DISKS.diameters.len()
    } else {
        DISKS.centers.len()
    }
}

pub(super) fn pick(world: &mut World, i: usize, size: bool, n: usize) -> Result<Value, String> {
    let mut library = world.resource_mut::<Library>();
    if sheet(i)?.key != "B5d" || library.step.is_none_or(|s| (s >= 4) != size) || n >= count(size) {
        return Err("Return to the matching order first".into());
    }
    library.disk = Some(n);
    let (x, d) = geometry(size, Some(n));
    Ok(json!({"paper":true,"center_mm":x,"diameter_mm":d,"strip_mm":x as f32-d/2.}))
}

fn geometry(size: bool, pick: Option<usize>) -> (i32, f32) {
    let rules = &*DISKS;
    if size {
        (rules.home, rules.diameters[pick.unwrap_or(0)])
    } else {
        (
            pick.map_or(rules.home, |n| rules.centers[n]),
            rules.diameters[0],
        )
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
    let size = step >= 4;
    let selected = world.resource::<Library>().disk;
    let rule = &*DISKS;
    let (center, d) = geometry(size, selected);
    let remaining = center as f32 - d / 2.;
    let pitch = (w + 4.) / count(size) as f32;
    for n in 0..count(size) {
        let label = if size {
            format!("Ø{} mm", rule.diameters[n])
        } else {
            format!("{} mm", rule.centers[n])
        };
        let hit = button(
            world,
            widgets,
            camera,
            &label,
            Choice::Disk(i, size, n),
            rect(x + pitch * n as f32, y + 82., pitch - 4., 28.),
        )?;
        interface_shell::caption_size(world, hit, 12.);
    }
    // The cross stays on the same horizontal line. The strip is fixed
    // behind the disk so any overlap removes part of the visible strip.
    let unit = 7.;
    let cx = x + unit * center as f32;
    let cy = y + 38.;
    let r = d * unit * 0.5;
    widgets.panel(
        world,
        camera,
        "disk-plate",
        rect(x, y, 121., 76.),
        theme.accent_soft,
        61,
    );
    widgets.panel(
        world,
        camera,
        "disk-strip",
        rect(x, y, unit * rule.strip, 76.),
        theme.accent,
        62,
    );
    if !size || selected.is_some() {
        for (id, r, color, z) in [("rim", r, theme.ink, 63), ("void", r - 2., theme.panel, 64)] {
            let mut circle = rect(cx - r, cy - r, r * 2., r * 2.);
            circle.border_radius = bevy::prelude::BorderRadius::MAX;
            widgets.panel(world, camera, &format!("disk-{id}"), circle, color, z);
        }
    }
    widgets.panel(
        world,
        camera,
        "disk-x",
        rect(cx - 6., cy - 1., 12., 2.),
        theme.ink,
        65,
    );
    widgets.panel(
        world,
        camera,
        "disk-y",
        rect(cx - 1., cy - 6., 2., 12.),
        theme.ink,
        65,
    );
    let message = if selected.is_none() {
        if size {
            rule.size_prompt.clone()
        } else {
            rule.move_prompt.clone()
        }
    } else {
        let question = if remaining < rule.strip {
            &rule.short
        } else if size {
            &rule.small
        } else if remaining > rule.strip {
            &rule.extra
        } else {
            &rule.first
        };
        let field = if size {
            format!("Diameter {d}")
        } else {
            format!("Position U {}", center - rule.half_width)
        };
        format!("{field} mm\nStrip {remaining} mm\n{question}")
    };
    widgets.text(
        world,
        camera,
        "paper-reading",
        rect(x + 131., y + 1., w - 131., 74.),
        &message,
        13.,
        62,
    );
    Ok(())
}
