//! Read a single, completed slider study only on an explicit local question.
//! Never treat a joint coordinate as a distance between solids.
use super::*;
use limo_cad_sketch::{
    AssemblyDocumentDto, JointKindDto, MotionCoordinateDto, SampleMotionStudyRequestDto,
};
use limo_cad_solid::SolidSceneDto;

pub(super) fn sweep(s: &assembly::Sweep<'_>) -> [Response; 4] {
    let quantity = |value: f64| {
        if value > 0. && value < 0.000001 {
            "under 0.000001".to_string()
        } else {
            mm(value)
        }
    };
    let Some(first) = s.report.first_flag else {
        if let Some(key) = &s.missed {
            let fields = [
                ("{time}", format!("{:.4}", key.time)),
                ("{before}", format!("{:.4}", key.before)),
                ("{after}", format!("{:.4}", key.after)),
                (
                    "{rate}",
                    key.finer.map(|hz| hz.to_string()).unwrap_or_default(),
                ),
                ("{limit}", quantity(s.limit)),
                ("{count}", s.report.sample_count.to_string()),
            ];
            return [
                card("sweep_skipped", None, &fields),
                card(
                    if key.finer.is_some() {
                        "sweep_denser"
                    } else {
                        "sweep_at_key"
                    },
                    None,
                    &fields,
                ),
                card("sweep_clear", None, &fields),
                simple("sweep_unseen"),
            ];
        }
        return [
            card(
                "sweep_clear",
                None,
                &[
                    ("{count}", s.report.sample_count.to_string()),
                    ("{limit}", quantity(s.limit)),
                ],
            ),
            simple("sweep_missed"),
            simple("sweep_unseen"),
            simple("sweep_missed"),
        ];
    };
    let pair = first.pair;
    let event = s.first_event().map(|(_, event)| *event);
    let timing = if s.stop_first {
        simple("sweep_stopped")
    } else if let Some(runs) = event.and_then(|event| event.runs) {
        let first = runs.longest_start_seconds;
        let last = runs.longest_end_seconds;
        let key = if last == first {
            "sweep_isolated"
        } else if runs.run_count > 1 {
            "sweep_visits"
        } else {
            "sweep_run"
        };
        card(
            key,
            None,
            &[
                ("{count}", runs.run_count.to_string()),
                ("{first}", format!("{first:.4}")),
                ("{last}", format!("{last:.4}")),
                ("{span}", format!("{:.4}", last - first)),
            ],
        )
    } else {
        simple("sweep_missed")
    };
    let trip = if s.stop_first {
        simple("sweep_stopped")
    } else if let Some(event) = event {
        if let Some(time) = event.extreme_time_seconds {
            let peak = event.maximum_overlap_volume_mm3 > 1e-7;
            card(
                if peak {
                    "sweep_peak_at"
                } else {
                    "sweep_min_at"
                },
                None,
                &[
                    ("{time}", format!("{time:.4}")),
                    ("{gap}", quantity(event.minimum_clearance_mm)),
                    ("{volume}", quantity(event.maximum_overlap_volume_mm3)),
                ],
            )
        } else if event.maximum_overlap_volume_mm3 > 1e-7 {
            card(
                "sweep_peak",
                None,
                &[("{volume}", quantity(event.maximum_overlap_volume_mm3))],
            )
        } else {
            card(
                "sweep_min",
                None,
                &[("{gap}", quantity(event.minimum_clearance_mm))],
            )
        }
    } else {
        simple("sweep_missed")
    };
    let answer = if pair.interfering {
        "sweep_overlap"
    } else if pair.minimum_clearance_mm <= 1e-7 {
        "sweep_touch"
    } else if (s.limit - pair.minimum_clearance_mm).abs() <= 1e-7 {
        "sweep_equal"
    } else {
        "sweep_short"
    };
    let next = if let Some(key) = &s.missed {
        card(
            if key.finer.is_some() {
                "sweep_flagged_skip"
            } else {
                "sweep_at_key"
            },
            None,
            &[
                ("{time}", format!("{:.4}", key.time)),
                (
                    "{rate}",
                    key.finer.map(|hz| hz.to_string()).unwrap_or_default(),
                ),
            ],
        )
    } else {
        match s.report.previous_sample {
            Some(before) => card(
                "sweep_before",
                None,
                &[
                    ("{time}", format!("{:.4}", before.time_seconds)),
                    ("{gap}", quantity(before.pair.minimum_clearance_mm)),
                    ("{rate}", mm(s.rate)),
                ],
            ),
            None if first.time_seconds == 0. => simple("sweep_start"),
            None => simple("sweep_missed"),
        }
    };
    [
        card(
            answer,
            None,
            &[
                ("{time}", format!("{:.4}", first.time_seconds)),
                ("{gap}", quantity(pair.minimum_clearance_mm)),
                ("{limit}", quantity(s.limit)),
                ("{volume}", quantity(pair.overlap_volume_mm3)),
            ],
        ),
        next,
        trip,
        timing,
    ]
}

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
