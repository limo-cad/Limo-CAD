//! B5g paper cutouts. A pin is kept fixed across both sections. Reading
//! this study never starts a lesson or changes a CAD document.
use super::*;

#[derive(serde::Deserialize)]
struct Notes {
    // Measured at the actual inner rim of GuideB. Its saved cutting
    // plane is at 8 mm, slightly different from the finished wall.
    floor: f64,
    labels: [String; 7],
    calculation: String,
    choose: String,
    predict: String,
    plain: String,
    head: String,
    pass: String,
    long: String,
    short: String,
}

static NOTES: LazyLock<Notes> = LazyLock::new(|| {
    serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../assets/annie/learning/pin-sections.json"
    )))
    .expect("workshop pin comparison")
});

struct Parts {
    plain: f64,
    head: f64,
    shoulder: f64,
    shaft: f64,
    wide: f64,
    opening: f64,
    a: f64,
    b: f64,
    c: f64,
}

fn model(name: &str) -> Option<Value> {
    let archive =
        limo_cad_project_file::ProjectArchive::decode(kit::model(name).ok()?.to_vec()).ok()?;
    serde_json::from_str(archive.model_json()).ok()
}

static PARTS: LazyLock<Option<Parts>> = LazyLock::new(|| {
    let distance = |v: &Value, i: usize| v["extrudes"][i]["extent"]["distance"].as_f64();
    let diameter = |v: &Value, i: usize| {
        v["sketches"][i]["snapshot"]["entities"]
            .as_array()?
            .iter()
            .find_map(|e| e[1]["radius"].as_f64())
            .map(|r| 2. * r)
    };
    let straight = model("StraightPin")?;
    let shoulder = model("ShoulderPin")?;
    let head = distance(&shoulder, 0)?;
    let c = model("GuideC")?;
    Some(Parts {
        plain: distance(&straight, 0)?,
        head,
        shoulder: distance(&shoulder, 1)? - head,
        shaft: diameter(&shoulder, 1)?,
        wide: diameter(&shoulder, 0)?,
        opening: c["holes"][0]["diameter"].as_f64()?,
        a: distance(&model("GuideA")?, 0)?,
        b: distance(&model("GuideB")?, 0)?,
        c: distance(&c, 0)?,
    })
});

// 0 is empty, 1–3 are the movable pins and 4–6 are the same pins after Slide.
pub(super) fn available(step: usize, pick: usize, n: usize) -> bool {
    step <= 5 && (n <= 2 || (step == 5 && n == 3) || ((1..=3).contains(&pick) && n == pick + 3))
}
pub(super) fn selected(pick: usize, n: usize) -> Option<bool> {
    (1..=3).contains(&n).then_some(n == pick || n + 3 == pick)
}

pub(super) fn paint(
    world: &mut World,
    widgets: &mut chrome::Widgets,
    camera: Entity,
    [x, y, w]: [f32; 3],
    sheet: usize,
    step: usize,
) -> Result<(), String> {
    let parts = PARTS
        .as_ref()
        .ok_or("Cannot read the pin and guide examples")?;
    let theme = native_viewport::ui::theme(world);
    let pick = world.resource::<Library>().pad;
    let moved = pick > 3;
    let pin = if moved { pick - 3 } else { pick };
    let transfer = step >= 4;
    // On the final card both extrusions start at the same plane.
    // Let the learner try entering the old stem length as the new total.
    let sizing = step == 5;
    let straight = pin == 1 && !sizing;
    let stem = match pin {
        1 if sizing => parts.shoulder - parts.head,
        1 => parts.plain,
        3 => parts.shoulder - 0.5,
        _ => parts.shoulder,
    };
    let scale = 4.25;
    let mouth = y + 18.;
    let left = if transfer {
        ("A", parts.a)
    } else {
        ("B", parts.b)
    };
    for (index, (name, thick)) in [left, ("C", parts.c)].into_iter().enumerate() {
        let center = x + 35. + index as f32 * 76.;
        let blind = name == "B";
        let mut block = |key: &str, offset: f64, start: f64, width: f64, height: f64, ink, z| {
            widgets.panel(
                world,
                camera,
                &format!("pin-{key}-{index}"),
                rect(
                    center + offset as f32 * scale,
                    mouth + start as f32 * scale,
                    width as f32 * scale,
                    height as f32 * scale,
                ),
                ink,
                z,
            );
        };
        let half = parts.opening / 2.;
        let wall = theme.ink.with_alpha(0.50);
        block("left", -half - 2.8, 0., 2.8, thick, wall, 61);
        block("right", half, 0., 2.8, thick, wall, 61);
        if blind {
            block(
                "floor",
                -half,
                NOTES.floor,
                2. * half,
                thick - NOTES.floor,
                wall,
                61,
            );
        }
        if pin > 0 {
            let tip = if !moved {
                (stem - 1.).min(6.)
            } else if straight && blind {
                NOTES.floor
            } else {
                stem
            };
            block(
                "stem",
                -parts.shaft / 2.,
                tip - stem,
                parts.shaft,
                stem,
                theme.accent,
                62,
            );
            if !straight {
                block(
                    "cap",
                    -parts.wide / 2.,
                    tip - stem - parts.head,
                    parts.wide,
                    parts.head,
                    theme.accent,
                    62,
                );
            }
            block(
                "tip",
                -parts.shaft / 2.,
                tip - 0.38,
                parts.shaft,
                0.38,
                theme.ink,
                63,
            );
        }
        widgets.text(
            world,
            camera,
            &format!("pin-guide-{index}"),
            rect(center - 28., y + 64., 69., 15.),
            &format!("Guide {name}"),
            11.,
            61,
        );
    }
    let text = match (moved, pin, transfer) {
        (_, 0, _) => &NOTES.choose,
        (false, _, _) => &NOTES.predict,
        (_, 1, false) => &NOTES.plain,
        (_, 1, true) if !sizing => &NOTES.pass,
        (_, _, false) => &NOTES.head,
        (_, 2, true) => &NOTES.long,
        _ => &NOTES.short,
    };
    let line = if sizing && moved {
        format!(
            "{}\n{text}",
            NOTES
                .calculation
                .replace("{total}", &(stem + parts.head).to_string())
                .replace("{head}", &parts.head.to_string())
                .replace("{stem}", &stem.to_string())
        )
    } else {
        text.clone()
    };
    let line = line
        .replace("{over}", &(stem - parts.a).to_string())
        .replace(
            "{gap}",
            &(if pin == 2 {
                parts.c - stem
            } else {
                parts.a - stem
            })
            .to_string(),
        )
        .replace("{other}", &(parts.c - stem).to_string());
    widgets.text(
        world,
        camera,
        "pin-detail",
        rect(x + 157., y + 10., w - 157., 65.),
        &line,
        12.,
        61,
    );
    let mut choices = if sizing {
        vec![(5, 1), (6, 2), (2, 3)]
    } else {
        vec![(0, 1), (1, 2)]
    };
    if moved {
        choices.push((4, 0));
    } else if pin > 0 {
        choices.push((3, pin + 3));
    }
    let pitch = (w + 4.) / if sizing { 4. } else { 3. };
    for (slot, (label, target)) in choices.into_iter().enumerate() {
        let hit = button(
            world,
            widgets,
            camera,
            &NOTES.labels[label],
            Choice::Pad(sheet, step, target),
            rect(x + slot as f32 * pitch, y + 80., pitch - 4., 28.),
        )?;
        interface_shell::caption_size(world, hit, 12.);
    }
    Ok(())
}
