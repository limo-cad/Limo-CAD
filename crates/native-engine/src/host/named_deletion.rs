//! Deleting a feature on a kernel that names topology after the features
//! that made it.
//!
//! Open CASCADE numbers the faces and edges of a body, and the numbers move
//! when anything before them in the history changes. Deleting a finish there
//! needs proof that the finishes after it still mean the same edges, and the
//! proof only reaches as far as [`finish_deletion`](super::finish_deletion)
//! says: the last two features, a history with nothing rolled back, no
//! drawing, assembly or CAM data that might hold a number.
//!
//! On the Limo kernel a name stays with what it names. Any feature can be
//! deleted from anywhere in the history, and what comes after replays by the
//! names it already has. The one thing that can still go wrong is real: a
//! later feature was applied to something the deleted one made. That is
//! found by trying the deletion out on a copy of the project first; if a
//! feature that was sound would stop building, nothing is changed and the
//! reply says which.
use super::*;
use limo_cad_core::FeatureStatus;

impl NativeEngineHost {
    /// Whether the kernel of the active project names faces and edges in a
    /// way that survives edits of the history before them.
    pub(super) fn kernel_names_survive_edits(&self) -> bool {
        self.inner
            .lock()
            .expect("engine lock poisoned")
            .active()
            .kernel
            .uses_limo_kernel()
    }

    pub(super) fn delete_by_name(&self, payload: &str) -> String {
        let request: DeleteFeatureRequest = match serde_json::from_str(payload) {
            Ok(request) => request,
            Err(error) => return err_json(format!("bad request payload: {error}")),
        };
        let mut workspace = self.inner.lock().expect("engine lock poisoned");
        let active = workspace.active();
        if !active.kernel.uses_limo_kernel() {
            return err_json("The active document changed during feature deletion. Retry on the intended document");
        }
        // Not while a sketch is being edited or another project is about to
        // take this one's place: the same boundary the proof-based deletion
        // keeps.
        if let Err(error) = active.manager.validate_sketch_session_retention_boundary() {
            return err_json(error.to_string());
        }
        if let Some(refusal) = Self::deletion_breaks_a_later_feature(active, request) {
            return err_json(refusal);
        }
        // The proof, preparation and commit must see the same document state.
        Self::execute_with_kernel(
            &mut workspace,
            |manager| manager.prepare_delete_feature_with_stable_names(request),
            err_json,
            OcctKernel::recompute_with_supports,
        )
    }

    /// Check the active scene and, when necessary, the inactive downstream
    /// features on private copies of the project.
    fn deletion_breaks_a_later_feature(
        active: &NativeEngine,
        request: DeleteFeatureRequest,
    ) -> Option<String> {
        let history = active.manager.document().features();
        let mut features = history.features.iter().enumerate();
        let (_, candidate) = features.find(|(_, feature)| feature.id == request.feature_id)?;
        let check_inactive = features.any(|(index, feature)| {
            candidate.suppressed || index >= history.rollback_index || feature.suppressed
        });
        let snapshot = match active.manager.export_project_snapshot() {
            Ok(snapshot) => snapshot,
            Err(error) => return Some(format!("Cannot verify feature deletion: {error}")),
        };
        let trial = |model: String, require_healthy: bool| -> Result<Option<String>, String> {
            let mut manager = SketchManager::new();
            let mut kernel = active.kernel.empty_same_kind().map_err(|e| e.to_string())?;
            let mut build =
                |manager: &mut SketchManager,
                 plan: limo_cad_solid::RecomputePlanDto|
                 -> Result<Vec<limo_cad_solid::KernelFeatureErrorDto>, String> {
                    let (scene, verified) = kernel
                        .recompute_with_supports(&plan, &manager.history_support_queries())
                        .map_err(|e| e.to_string())?;
                    let errors = scene.errors.clone();
                    manager
                        .commit_solid_with_verified_supports(
                            limo_cad_solid::CommitKernelRequest {
                                transaction_id: plan.transaction_id,
                                scene,
                            },
                            &verified,
                        )
                        .map_err(|e| e.to_string())?;
                    Ok(errors)
                };
            let plan = manager
                .prepare_load_project(model)
                .map_err(|e| e.to_string())?;
            let baseline_errors = build(&mut manager, plan)?;
            let document = manager.document_dto();
            let sound: BTreeSet<limo_cad_core::FeatureId> = document
                .features
                .iter()
                .filter(|f| matches!(f.status, FeatureStatus::Ok))
                .map(|f| f.id)
                .collect();
            if require_healthy
                && (!baseline_errors.is_empty() || sound.len() != document.features.len())
            {
                return Err("the complete history already contains a feature error".into());
            }
            let plan = manager
                .prepare_delete_feature_with_stable_names(request)
                .map_err(|e| e.to_string())?;
            let errors = build(&mut manager, plan)?;
            let document = manager.document_dto();
            let Some(broken) = document
                .features
                .iter()
                .find(|f| sound.contains(&f.id) && !matches!(f.status, FeatureStatus::Ok))
            else {
                return Ok(None);
            };
            let why = errors
                .iter()
                .find(|e| e.feature_id == broken.id)
                .map(|e| e.message.clone())
                .or_else(|| match &broken.status {
                    FeatureStatus::Error { message } => Some(message.clone()),
                    FeatureStatus::Ok => None,
                })
                .unwrap_or_default();
            Ok(Some(format!(
                "Cannot delete this feature: '{}' was applied to something it made, which has no survivor without it ({why}). Delete or re-apply '{}' first; nothing was changed",
                broken.name, broken.name
            )))
        };
        let active = trial(snapshot.model_json().to_owned(), check_inactive);
        if !check_inactive {
            return active.ok().flatten();
        }

        let full_history_trial = || -> Result<Option<String>, String> {
            if let Some(refusal) = active? {
                return Ok(Some(refusal));
            }
            let mut model: serde_json::Value =
                serde_json::from_str(snapshot.model_json()).map_err(|e| e.to_string())?;
            let history = &mut model["document"]["history"];
            let rollback_index = history["rollback_index"]
                .as_u64()
                .ok_or("missing rollback index")?;
            let features = history["features"]
                .as_array_mut()
                .ok_or("missing history")?;
            let full_count = features.len();
            let suppressed = features
                .iter()
                .filter(|feature| feature["suppressed"] == true)
                .count();
            if suppressed > 1 {
                return Err("multiple suppressed features allow reactivation orders that the deletion trial cannot verify".into());
            }
            history["rollback_index"] = full_count.into();
            // With one suppressed feature, check both with and without it
            // active. The already-tested scene covers the suppressed variant
            // only if we were already at the end of the history.
            if suppressed == 1 {
                if rollback_index < full_count as u64 {
                    if let Some(refusal) = trial(model.to_string(), true)? {
                        return Ok(Some(refusal));
                    }
                }
                for feature in model["document"]["history"]["features"]
                    .as_array_mut()
                    .ok_or("missing history")?
                {
                    feature["suppressed"] = false.into();
                }
            }
            trial(model.to_string(), true)
        };
        match full_history_trial() {
            Ok(refusal) => refusal,
            Err(error) => Some(format!(
                "Cannot delete this feature: inactive downstream history could not be verified ({error}). Restore the inactive features and resolve any feature errors first"
            )),
        }
    }
}
