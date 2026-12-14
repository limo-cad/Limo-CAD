//! Draft two reversible drive laws for a measured slide, never a change to the source.
use super::*;
use limo_cad_sketch::{
    AssemblyDocumentDto, JointKindDto, MotionCoordinateDto, MotionDriverLawDto,
    MotionInterpolationDto, MotionKeyframeDto, SampleMotionStudyRequestDto,
    SweptCollisionReportDto, SweptCollisionRequestDto,
};

#[derive(Clone, Copy, PartialEq)]
pub(in super::super) struct Brief {
    turn: f64,
    gap: f64,
    limit: f64,
    rate: f64,
}

fn single_slide(a: &AssemblyDocumentDto) -> bool {
    let ([study], [joint]) = (a.motion_studies.as_slice(), a.joints.as_slice()) else {
        return false;
    };
    let [driver] = study.drivers.as_slice() else {
        return false;
    };
    joint.enabled
        && joint.kind == JointKindDto::Slider
        && driver.enabled
        && driver.joint_id == joint.id
        && driver.coordinate == MotionCoordinateDto::PrimaryLinear
        && !study.looped
        && a.gear_relations.is_empty()
        && !a.contact_sets.iter().any(|set| set.enabled)
        && a.component_structure.occurrences.len() == 2
}

impl Brief {
    pub(in super::super) fn read(s: &assembly::Sweep<'_>) -> Option<Self> {
        let prior = s.report.previous_sample?;
        let turn = prior.time_seconds;
        let gap = prior.pair.minimum_clearance_mm;
        (single_slide(s.document)
            && turn > 0.
            && gap > s.limit + 1e-7
            && s.document.motion_studies[0].duration_seconds * s.rate <= 500.)
            .then_some(Self {
                turn,
                gap,
                limit: s.limit,
                rate: s.rate,
            })
    }

    pub(super) fn studies(
        self,
        snapshot: &ProjectSnapshot,
    ) -> Result<Vec<Arc<Idea>>, &'static str> {
        [false, true]
            .into_iter()
            .map(|back| {
                self.build(snapshot, back)
                    .map(Arc::new)
                    .map_err(|_| "Check the slide and its limits again")
            })
            .collect()
    }

    fn build(self, snapshot: &ProjectSnapshot, back: bool) -> Result<Idea, String> {
        let engine = AppState::new();
        parse_engine_envelope(engine.project_load_snapshot(snapshot))?;
        let a = assembly::document(&engine)?;
        let scene = engine.solid_scene_snapshot();
        if !single_slide(&a) || !scene.errors.is_empty() || scene.bodies.len() != 2 {
            return Err("Expected one completed two-body slide".into());
        }
        let mut study = a.motion_studies[0].clone();
        let offset = |time_seconds| -> Result<f64, String> {
            let pose = a.sample_motion_study(
                SampleMotionStudyRequestDto {
                    study_id: study.id,
                    time_seconds,
                },
                &scene,
            )?;
            let [joint] = pose.joint_motions.as_slice() else {
                return Err("Expected one joint".into());
            };
            if !pose.solution.solved
                || pose.time_seconds != time_seconds
                || joint.joint_id != a.joints[0].id
            {
                return Err("Cannot solve the measured slide".into());
            }
            Ok(joint.linear_offset_mm)
        };
        let start = offset(0.)?;
        let turn = offset(self.turn)?;
        if (start - turn).abs() < 1e-7 {
            return Err("The two positions coincide".into());
        }
        let (name, next_check) = if back {
            (
                "Slide back",
                "View the last key. Will it be home in time for another card? Check return speed.",
            )
        } else {
            (
                "Hold short",
                "View the last key. Is it close enough to read? Who moves it back?",
            )
        };
        let key = |time_seconds, value| MotionKeyframeDto {
            time_seconds,
            value,
            interpolation: MotionInterpolationDto::Linear,
        };
        study.name = name.into();
        study.drivers[0].name = "Approach".into();
        study.drivers[0].law = MotionDriverLawDto::Keyframes {
            keyframes: vec![
                key(0., start),
                key(self.turn, turn),
                key(study.duration_seconds, if back { start } else { turn }),
            ],
        };
        call(&engine, "assembly_update_motion_study", json!(study))?;
        // Use a wide enough search to measure the gap on the placed solids again.
        // A solved joint coordinate alone says nothing about clearance.
        let query = SweptCollisionRequestDto {
            study_id: study.id,
            sample_rate_hz: self.rate,
            clearance_threshold_mm: self.gap + 0.0001,
            stop_at_first: false,
        };
        let report: SweptCollisionReportDto = serde_json::from_value(parse_engine_envelope(
            engine.assembly_swept_collision_check(&json!(query).to_string()),
        )?)
        .map_err(|e| e.to_string())?;
        let [pair] = report.events.as_slice() else {
            return Err("Missing checked gap".into());
        };
        let gap = pair.minimum_clearance_mm;
        if !report.exact
            || gap <= self.limit + 1e-7
            || (gap - self.gap).abs() > 1e-6
            || pair.maximum_overlap_volume_mm3 > 0.
            || assembly::document(&engine)?.motion_studies != [study]
        {
            return Err("Could not verify the proposed motion".into());
        }
        call(
            &engine,
            "cad_set_document_name",
            json!({"name":format!("Annie · {name}")}),
        )?;
        let evidence = format!(
            "The slide {} at {} s. At {} Hz the smallest gap I saw was {} mm.",
            if back { "turns" } else { "stops" },
            annie_tutor::mm(self.turn),
            annie_tutor::mm(self.rate),
            annie_tutor::mm(gap)
        );
        Ok(Idea {
            kind: super::Kind::Drive,
            name,
            evidence,
            next_check,
            engine,
            opened: AtomicBool::new(false),
        })
    }
}
