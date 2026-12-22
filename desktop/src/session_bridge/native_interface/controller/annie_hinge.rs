//! Move a hinge in the fixed part's own frame. Each proposal keeps the original
//! study, limits and feature tree. Mesh extents suggest a move, OCCT checks it.
use super::*;
use bevy::math::DVec3;
use limo_cad_sketch::{
    AssemblyDocumentDto, JointKindDto, MotionCoordinateDto, SweptCollisionReportDto,
    SweptCollisionRequestDto,
};

#[derive(Clone, Copy, PartialEq)]
pub(in super::super) struct Brief {
    limit: f64,
    rate: f64,
}

// Match the solver's explicit or temporary ground for two independent roots.
fn fixed_is_a(a: &AssemblyDocumentDto) -> Option<bool> {
    let ([study], [j]) = (a.motion_studies.as_slice(), a.joints.as_slice()) else {
        return None;
    };
    let [d] = study.drivers.as_slice() else {
        return None;
    };
    let cs = &a.component_structure;
    if !j.enabled
        || j.kind != JointKindDto::Revolute
        || !d.enabled
        || d.joint_id != j.id
        || d.coordinate != MotionCoordinateDto::PrimaryAngle
        || study.looped
        || !a.gear_relations.is_empty()
        || a.contact_sets.iter().any(|s| s.enabled)
        || j.connector_a.body_id == j.connector_b.body_id
        || cs.occurrences.len() != 2
        || cs
            .occurrences
            .iter()
            .any(|o| !o.visible || o.parent_occurrence_id.is_some())
        || cs.occurrences.iter().all(|o| o.grounded)
    {
        return None;
    }
    let ground = cs
        .occurrences
        .iter()
        .min_by_key(|o| (!o.grounded, o.id.0))?;
    let definition = cs
        .definitions
        .iter()
        .find(|d| d.id == ground.component_id)?;
    let [body] = definition.body_ids.as_slice() else {
        return None;
    };
    let is_a = *body == j.connector_a.body_id;
    let anchor = if is_a { &j.connector_a } else { &j.connector_b };
    // A planar connector can carry a virtual pivot away from its picked face.
    (*body == anchor.body_id && anchor.kind == Default::default()).then_some(is_a)
}

impl Brief {
    pub(in super::super) fn read(s: &assembly::Sweep<'_>) -> Option<Self> {
        s.report.first_flag?;
        fixed_is_a(s.document)?;
        let intervals = s.document.motion_studies[0].duration_seconds * s.rate;
        (intervals <= 500.).then_some(Self {
            limit: s.limit,
            rate: if intervals <= 250. && s.rate <= 120. {
                2. * s.rate
            } else {
                s.rate
            },
        })
    }

    pub(super) fn studies(
        self,
        snapshot: &ProjectSnapshot,
    ) -> Result<Vec<Arc<Idea>>, &'static str> {
        [false, true]
            .into_iter()
            .map(|along| {
                self.build(snapshot, along).map(Arc::new).map_err(|_| {
                    "I couldn't verify both layouts. Check the hinge and its mounting faces."
                })
            })
            .collect()
    }

    fn build(self, snapshot: &ProjectSnapshot, along: bool) -> Result<Idea, String> {
        let engine = AppState::new();
        parse_engine_envelope(engine.project_load_snapshot(snapshot))?;
        let a = assembly::document(&engine)?;
        let fixed_a = fixed_is_a(&a).ok_or("Expected a driven hinge")?;
        let scene = engine.solid_scene_snapshot();
        let mut joint = a.joints[0].clone();
        joint.connector_a = joint.connector_a.resolved_on(&scene)?;
        joint.connector_b = joint.connector_b.resolved_on(&scene)?;
        let (base, arm) = if fixed_a {
            (&mut joint.connector_a, &joint.connector_b)
        } else {
            (&mut joint.connector_b, &joint.connector_a)
        };
        if !scene.errors.is_empty() || scene.bodies.len() != 2 {
            return Err("Expected two solids".into());
        }
        let points = |id, origin: DVec3| {
            let b = scene.bodies.iter().find(|b| b.id == id)?;
            (!b.mesh.positions.is_empty() && b.display_warnings.is_empty()).then(|| {
                b.mesh
                    .positions
                    .as_chunks::<3>()
                    .0
                    .iter()
                    .map(move |xyz| DVec3::from_array(xyz.map(f64::from)) - origin)
            })
        };
        let origin = DVec3::from_array(base.frame.origin);
        let fixed = points(base.body_id, origin).ok_or("Missing fixed body")?;
        let moving = points(arm.body_id, arm.frame.origin.into()).ok_or("Missing moving body")?;
        let axis = DVec3::from_array(base.frame.primary_axis).normalize();
        let pin = DVec3::from_array(arm.frame.primary_axis).normalize();
        // A sideways move puts the entire swing radius beyond the post's support
        // plane. Along the axis, account for opposed connector normals instead.
        let (direction, reach) = if along {
            let sign = if joint.flipped { 1. } else { -1. };
            let reach = moving
                .map(|p| -sign * p.dot(pin))
                .fold(f64::NEG_INFINITY, f64::max);
            (axis, reach)
        } else {
            let (lo, hi) = fixed
                .clone()
                .fold((DVec3::INFINITY, DVec3::NEG_INFINITY), |(lo, hi), p| {
                    (lo.min(p), hi.max(p))
                });
            let away = (-(lo + hi))
                .reject_from_normalized(axis)
                .try_normalize()
                .unwrap_or_else(|| DVec3::from_array(base.frame.secondary_axis).normalize());
            let reach = moving
                .map(|p| p.reject_from_normalized(pin).length())
                .fold(0., f64::max);
            (away, reach)
        };
        let edge = fixed
            .map(|p| p.dot(direction))
            .fold(f64::NEG_INFINITY, f64::max);
        // Round outward to the next half millimetre, leaving room above the limit.
        let shift = ((edge + reach + self.limit) * 2.).floor().mul_add(0.5, 0.5);
        if !shift.is_finite() || shift <= 0. {
            return Err("Invalid shift".into());
        }
        let target = origin + shift * direction;
        base.source_surface_frame.get_or_insert(base.frame);
        base.frame.origin = target.into();
        call(&engine, "assembly_update_joint", json!({"joint":joint}))?;
        let changed = assembly::document(&engine)?;
        let [saved] = changed.joints.as_slice() else {
            return Err("Hinge missing".into());
        };
        let anchor = if fixed_a {
            &saved.connector_a
        } else {
            &saved.connector_b
        };
        if changed.motion_studies != a.motion_studies
            || DVec3::from_array(anchor.frame.origin).distance(target) > 1e-6
        {
            return Err("Hinge lost its placement".into());
        }
        // The original flagged pair was within the limit. Moving its pivot by
        // shift can increase that same pose's separation by at most shift.
        let query = SweptCollisionRequestDto {
            study_id: a.motion_studies[0].id,
            sample_rate_hz: self.rate,
            clearance_threshold_mm: shift + self.limit + 0.001,
            stop_at_first: false,
        };
        let report: SweptCollisionReportDto = serde_json::from_value(parse_engine_envelope(
            engine.assembly_swept_collision_check(&json!(query).to_string()),
        )?)
        .map_err(|e| e.to_string())?;
        let [pair] = report.events.as_slice() else {
            return Err("Missing checked pair".into());
        };
        let gap = pair.minimum_clearance_mm;
        if !report.exact
            || !gap.is_finite()
            || gap <= self.limit + 1e-7
            || pair.maximum_overlap_volume_mm3 > 0.
        {
            return Err("Sampled clearance too small".into());
        }
        let (name, summary, next_check) = annie::hinge_copy(along);
        call(
            &engine,
            "cad_set_document_name",
            json!({"name":format!("Annie · {name}")}),
        )?;
        let evidence = summary
            .replace("{shift}", &annie_tutor::mm(shift))
            .replace("{gap}", &annie_tutor::mm(gap))
            .replace("{count}", &report.sample_count.to_string());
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
