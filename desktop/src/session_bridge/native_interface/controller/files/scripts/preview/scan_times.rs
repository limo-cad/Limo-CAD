//! D1b. A bar is a sample of the saved linear drive. Deliberately leave
//! the spaces between bars blank. Inspect measures the actual body pair.
use super::*;
use limo_cad_sketch::{MotionCoordinateDto, MotionStudyDto};
use serde::Deserialize;

#[derive(Deserialize)]
struct Trip {
    name: String,
    rates: [u32; 4],
}

#[derive(Deserialize)]
struct Notes {
    trips: [Trip; 2],
    choice: String,
    seen: String,
    early: String,
    late: String,
    missing: String,
}

static NOTES: LazyLock<Notes> = LazyLock::new(|| {
    serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../assets/annie/learning/scan-times.json"
    )))
    .expect("scanner activity")
});

fn read(trip: &Trip) -> Option<MotionStudyDto> {
    let archive =
        limo_cad_project_file::ProjectArchive::decode(kit::model(&trip.name).ok()?.to_vec())
            .ok()?;
    let mut model: Value = serde_json::from_str(archive.model_json()).ok()?;
    let study: MotionStudyDto =
        serde_json::from_value(model["assembly"]["motion_studies"][0].take()).ok()?;
    let [driver] = study.drivers.as_slice() else {
        return None;
    };
    (driver.enabled
        && driver.coordinate == MotionCoordinateDto::PrimaryLinear
        && study.duration_seconds >= 0.6)
        .then_some(study)
}

static DRIVES: LazyLock<[Option<MotionStudyDto>; 2]> =
    LazyLock::new(|| NOTES.trips.each_ref().map(read));

fn sample(study: &MotionStudyDto, t: f64) -> Option<f64> {
    let position = study.driver_sample(study.drivers[0].id, t).ok()?.value;
    (0.0..=1.0).contains(&position).then_some(position)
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
    let job = usize::from(step == 4);
    let trip = &NOTES.trips[job];
    let pick = world.resource::<Library>().pad;
    let base = top + 58.;
    let left = x + 18.;
    let span = w - 36.;
    let mut title = NOTES.choice.replace("{name}", &trip.name);
    widgets.panel(
        world,
        camera,
        "scan-axis",
        rect(left - 7., base, span + 14., 1.),
        theme.ink,
        61,
    );
    if let Some(hz) = pick.checked_sub(1).and_then(|i| trip.rates.get(i)).copied() {
        let points = DRIVES[job].as_ref().and_then(|study| {
            // All four rates are multiples of 10. Include both endpoints.
            (hz / 2..=hz * 6 / 10)
                .map(|n| sample(study, f64::from(n) / f64::from(hz)))
                .collect::<Option<Vec<_>>>()
        });
        if let Some(points) = points {
            let low = points.iter().copied().fold(f64::INFINITY, f64::min);
            title = NOTES
                .seen
                .replace("{name}", &trip.name)
                .replace("{hz}", &hz.to_string())
                .replace("{low}", &format!("{low:.2}"));
            for (i, slide) in points.iter().enumerate() {
                let mid = left + span * i as f32 / (points.len() - 1) as f32;
                let h = *slide as f32 * 34.;
                widgets.panel(
                    world,
                    camera,
                    &format!("scan-bar-{i}"),
                    rect(mid - 6., base - h, 12., h),
                    theme.accent,
                    62,
                );
                widgets.panel(
                    world,
                    camera,
                    &format!("scan-tip-{i}"),
                    rect(mid - 7., base - h - 2., 14., 3.),
                    theme.ink,
                    63,
                );
            }
        } else {
            title.clone_from(&NOTES.missing);
        }
    }
    widgets.text(
        world,
        camera,
        "scan-read",
        rect(x, top, w, 20.),
        &title,
        12.,
        62,
    );
    widgets.text(
        world,
        camera,
        "scan-start",
        rect(x, base + 1., 52., 18.),
        &NOTES.early,
        11.,
        62,
    );
    widgets.text(
        world,
        camera,
        "scan-end",
        rect(x + w - 40., base + 1., 40., 18.),
        &NOTES.late,
        11.,
        62,
    );
    let col = (w + 4.) / 4.;
    for (i, rate) in trip.rates.iter().enumerate() {
        let hit = button(
            world,
            widgets,
            camera,
            &format!("{rate} Hz"),
            Choice::Pad(sheet, step, i + 1),
            rect(x + col * i as f32, top + 80., col - 4., 28.),
        )?;
        interface_shell::caption_size(world, hit, 12.);
    }
    Ok(())
}
