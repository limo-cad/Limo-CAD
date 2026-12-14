//! Read a single, completed slider study only on an explicit local question.
//! Never treat a joint coordinate as a distance between solids.
use super::*;
use limo_cad_sketch::{
    AssemblyDocumentDto, JointKindDto, MotionCoordinateDto, SampleMotionStudyRequestDto,
};
use limo_cad_solid::SolidSceneDto;

pub(super) fn question(input: &str) -> Option<Query> {
    let line = input
        .trim()
        .trim_end_matches(['?', '!', '.'])
        .to_lowercase();
    let phrase = BOOK.slider.iter().find_map(|prefix| {
        line.strip_prefix(prefix)
            .filter(|rest| rest.is_empty() || rest.starts_with(' '))
    })?;
    let time = phrase.trim();
    let time = time.strip_prefix("at ").unwrap_or(time);
    let seconds = ["seconds", "second", "s"]
        .iter()
        .find_map(|unit| time.strip_suffix(unit))
        .map(str::trim_end);
    let Some(value) = seconds
        .filter(|s| {
            !s.is_empty()
                && s.len() <= 12
                && s.bytes().all(|b| b.is_ascii_digit() || b == b'.')
                && !s.ends_with('.')
                && s.split_once('.').is_none_or(|(_, frac)| frac.len() <= 3)
        })
        .and_then(|s| s.parse::<f64>().ok())
    else {
        return Some(Query::Lesson("time_needed"));
    };
    Some(Query::SliderTime(value))
}

pub(super) fn answer(
    world: &World,
    engine: &AppState,
    bridge: &SessionBridgeState,
    receipt: &DocumentReceipt,
    time: f64,
) -> Response {
    let Some((tree, _)) = history::for_annie(world, receipt) else {
        return simple("wait_slider");
    };
    let scene = native_viewport::interface_geometry(world).scene;
    if !annie_live::installed(world, receipt)
        || tree.rollback_index != tree.features.len()
        || history::annie_has_failure(world, &receipt.owner, receipt.revision)
        || !scene.errors.is_empty()
    {
        return simple("wait_slider");
    }
    let Ok(document) = bridge.with_native_document_receipt(engine, &receipt.owner, |revision| {
        if revision != receipt.revision {
            return Err("Changed design".into());
        }
        assembly::document(engine)
    }) else {
        return simple("wait_slider");
    };
    sample(&document, scene, time)
}

fn sample(document: &AssemblyDocumentDto, scene: &SolidSceneDto, time: f64) -> Response {
    let [study] = document.motion_studies.as_slice() else {
        return simple("need_slider");
    };
    let [driver] = study.drivers.as_slice() else {
        return simple("need_slider");
    };
    let [joint] = document.joints.as_slice() else {
        return simple("need_slider");
    };
    if !driver.enabled
        || !joint.enabled
        || joint.kind != JointKindDto::Slider
        || driver.joint_id != joint.id
        || driver.coordinate != MotionCoordinateDto::PrimaryLinear
        || study.looped
        || document.contact_sets.iter().any(|set| set.enabled)
        || !document.gear_relations.is_empty()
        || scene.bodies.len() != 2
        || document.component_structure.occurrences.len() != 2
    {
        return simple("need_slider");
    }
    if !(0.0..=study.duration_seconds).contains(&time) {
        return card(
            "outside_study",
            None,
            &[("{duration}", mm(study.duration_seconds))],
        );
    }
    let Ok(pose) = document.sample_motion_study(
        SampleMotionStudyRequestDto {
            study_id: study.id,
            time_seconds: time,
        },
        scene,
    ) else {
        return simple("wait_slider");
    };
    let [motion] = pose.joint_motions.as_slice() else {
        return simple("wait_slider");
    };
    let offset = motion.linear_offset_mm;
    if !pose.solution.solved
        || pose.time_seconds != time
        || motion.joint_id != joint.id
        || !offset.is_finite()
    {
        return simple("wait_slider");
    }
    card(
        "slider_sample",
        None,
        &[
            ("{seconds}", mm(time)),
            (
                "{offset}",
                mm(if offset.abs() < 0.0000005 { 0. } else { offset }),
            ),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_slider_question_needs_one_explicit_study_time() {
        for (text, time) in [
            ("Where is the slider at 0.75 s?", 0.75),
            ("slider at 0 seconds", 0.),
            ("Slider position at .125s", 0.125),
        ] {
            assert_eq!(parse(text), Query::SliderTime(time));
        }
        for text in [
            "Where is the slider?",
            "slider at 3",
            "slider at -1 s",
            "slider at 0.75 s and a gap of 0.3 mm",
            "slider at 1 ms",
            "slider at 1.0001 seconds",
            "slider at 0.7 and 0.8 s",
            "slider at 1 s plus 2 s",
            "slider at 5 mm/s",
            "slider at 1e2 s",
            "slider at 1..5 s",
        ] {
            assert_eq!(parse(text), Query::Lesson("time_needed"), "{text}");
        }
        assert_eq!(parse("Would a 6 mm pin fit?"), Query::Size(Size::Pin, 6.));
        assert_eq!(parse("When does it touch?"), Query::Lesson("contact_time"));
        assert!(!matches!(parse("sliderat 0.75 s"), Query::SliderTime(_)));
    }
}
