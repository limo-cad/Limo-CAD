//! Static exact interference from coherent selected native copies.
use super::*;
use limo_cad_core::BodyId;
use limo_cad_sketch::{broad_phase_interference_pairs, InterferenceReportDto};
use std::{collections::BTreeMap, sync::Weak};

struct SourceProof {
    owner: String,
    scene: Weak<SolidSceneDto>,
    geometry_revision: u64,
    metadata_revision: u64,
    poses: Vec<InstanceBodyPoseDto>,
    identities: BTreeMap<BodyId, Option<limo_cad_occt::KernelBodyGeometryIdentity>>,
}
/// Owns only selected independent B-reps and immutable inspection inputs.
pub struct PreparedInterferenceReview {
    kernel: limo_cad_occt::DetachedInterferenceKernel,
    scene: Arc<SolidSceneDto>,
    request: InterferenceCheckRequestDto,
    joint_pair: Option<[InstanceBodyPoseDto; 2]>,
    source: SourceProof,
}
pub struct FinishedInterferenceReview {
    report: InterferenceReportDto,
    source: SourceProof,
}
impl PreparedInterferenceReview {
    pub fn inspect(self) -> Result<FinishedInterferenceReview, String> {
        let report = match self.joint_pair {
            Some(pair) => InterferenceReportDto {
                exact: true,
                pairs: vec![self.kernel.inspect_pair(&pair)?],
            },
            None => self
                .kernel
                .inspect(&self.scene, &self.source.poses, &self.request)?,
        };
        Ok(FinishedInterferenceReview {
            report,
            source: self.source,
        })
    }
}
impl FinishedInterferenceReview {
    pub fn report(&self) -> &InterferenceReportDto {
        &self.report
    }
    pub fn into_report(self) -> InterferenceReportDto {
        self.report
    }
}
/// Resolve the connector bodies in the proposed solve. A reused body id alone
/// cannot distinguish two occurrences of the same component.
fn joint_pair(
    manager: &SketchManager,
    args: serde_json::Value,
) -> Result<[InstanceBodyPoseDto; 2], String> {
    use limo_cad_sketch::{CreateJointRequestDto, UpdateJointRequestDto};
    let (advanced, a, b, solution) = if args.get("joint").is_some() {
        let update: UpdateJointRequestDto =
            serde_json::from_value(args).map_err(|err| err.to_string())?;
        let j = &update.joint;
        if !j.enabled {
            return Err("Enable this joint before checking its draft position".into());
        }
        (
            j.advanced,
            j.connector_a.body_id,
            j.connector_b.body_id,
            manager.preview_joint_update(update),
        )
    } else {
        let create: CreateJointRequestDto =
            serde_json::from_value(args).map_err(|err| err.to_string())?;
        (
            create.advanced,
            create.connector_a.body_id,
            create.connector_b.body_id,
            manager.preview_joint(create),
        )
    };
    let solution = solution.map_err(|err| err.to_string())?;
    if !solution.solved {
        return Err("Solve the draft before checking the gap".into());
    }
    let find = |occurrence, body| {
        solution
            .instance_body_poses
            .iter()
            .find(|p| p.visible && Some(p.occurrence_id) == occurrence && p.body_id == body)
            .copied()
            .ok_or("Show both connector bodies and pick their instances again")
    };
    Ok([
        find(advanced.connector_a_occurrence_id, a)?,
        find(advanced.connector_b_occurrence_id, b)?,
    ])
}

impl NativeEngineHost {
    pub fn prepare_interference_review(
        &self,
        payload: &str,
    ) -> Result<PreparedInterferenceReview, String> {
        let request: InterferenceCheckRequestDto =
            serde_json::from_str(payload).map_err(|e| format!("bad request payload: {e}"))?;
        self.prepare_body_review(request, None)
    }

    /// Measure only the two connector solids. Keep the applied poses for
    /// validation and the freshly solved draft poses for the exact query.
    pub fn prepare_joint_gap_review(
        &self,
        args: serde_json::Value,
    ) -> Result<PreparedInterferenceReview, String> {
        self.prepare_body_review(
            InterferenceCheckRequestDto {
                occurrence_ids: vec![],
                clearance_threshold_mm: 0.,
            },
            Some(args),
        )
    }

    fn prepare_body_review(
        &self,
        request: InterferenceCheckRequestDto,
        joint: Option<serde_json::Value>,
    ) -> Result<PreparedInterferenceReview, String> {
        let workspace = self.inner.lock().map_err(|_| "engine lock poisoned")?;
        let inner = workspace.active();
        let solution = inner.manager.assembly_solution();
        if !solution.solved {
            return Err("Cannot inspect interference in an unsolved assembly".into());
        }
        let scene = inner.manager.solid_scene_snapshot();
        limo_cad_occt::validate_interference_source(
            &scene,
            &solution.instance_body_poses,
            &request,
        )?;
        // Preserve every repeated occurrence pose. Only candidate-pair geometry
        // was accessed by the original exact algorithm; empty reports stay valid.
        let mut identities = BTreeMap::new();
        let joint_pair = joint
            .map(|args| joint_pair(&inner.manager, args))
            .transpose()?;
        let (ids, source_ids) = if let Some(pair) = joint_pair {
            let selected = pair.map(|p| p.body_id).into_iter().collect::<BTreeSet<_>>();
            (selected.clone(), selected)
        } else {
            let pairs =
                broad_phase_interference_pairs(&scene, &solution.instance_body_poses, &request)?;
            let ids: std::collections::BTreeSet<_> = pairs
                .iter()
                .flat_map(|&(a, b)| {
                    [
                        solution.instance_body_poses[a].body_id,
                        solution.instance_body_poses[b].body_id,
                    ]
                })
                .collect();
            let source_ids: std::collections::BTreeSet<_> = solution
                .instance_body_poses
                .iter()
                .filter(|pose| {
                    pose.visible
                        && (request.occurrence_ids.is_empty()
                            || request.occurrence_ids.contains(&pose.occurrence_id))
                })
                .map(|pose| pose.body_id)
                .collect();
            (ids, source_ids)
        };
        if !source_ids.is_empty() {
            let current = inner
                .kernel
                .body_geometry_identities()
                .map_err(|e| e.to_string())?;
            for id in source_ids {
                // A missing non-candidate shape did not enter native exact work
                // previously. Retain its absence without adding an admission gate.
                identities.insert(id, current.get(&id).copied());
            }
        }
        let kernel = inner
            .kernel
            .detached_interference_snapshot(&ids.into_iter().collect::<Vec<_>>())
            .map_err(|e| e.to_string())?;
        let source = SourceProof {
            owner: workspace.verification_owner_key(),
            scene: Arc::downgrade(&scene),
            geometry_revision: inner.geometry_revision,
            metadata_revision: inner.viewport_revision,
            poses: solution.instance_body_poses,
            identities,
        };
        Ok(PreparedInterferenceReview {
            kernel,
            scene,
            request,
            joint_pair,
            source,
        })
    }
    pub fn validate_interference_review(
        &self,
        finished: &FinishedInterferenceReview,
    ) -> Result<(), String> {
        let workspace = self.inner.lock().map_err(|_| "engine lock poisoned")?;
        let source = &finished.source;
        if workspace.verification_owner_key() != source.owner {
            return Err("The owning interference document was replaced during inspection".into());
        }
        let inner = workspace.active();
        let solution = inner.manager.assembly_solution();
        // Placement is authoritative independently of geometry/render revisions.
        if !solution.solved || solution.instance_body_poses != source.poses {
            return Err("The interference occurrence poses changed during inspection".into());
        }
        if inner.geometry_revision != source.geometry_revision
            || inner.viewport_revision != source.metadata_revision
            || !std::ptr::eq(
                source.scene.as_ptr(),
                Arc::as_ptr(&inner.manager.solid_scene_snapshot()),
            )
        {
            return Err("The interference source changed during inspection".into());
        }
        if !source.identities.is_empty() {
            let current = inner
                .kernel
                .body_geometry_identities()
                .map_err(|e| e.to_string())?;
            if source
                .identities
                .iter()
                .any(|(id, identity)| current.get(id).copied() != *identity)
            {
                return Err(
                    "The native geometry changed or was replaced during interference inspection"
                        .into(),
                );
            }
        }
        Ok(())
    }
}
#[cfg(test)]
#[path = "interference_snapshot_tests.rs"]
mod tests;
