//! Topology editors display the actual feature input in an isolated kernel. Opening
//! and cancelling never move the live history cursor or dirty the document.
use super::*;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Mutex,
};

pub(super) const MISSED_HOLE: &str =
    "No material removed. Check U and V from the plane zero, or reverse the cut.";
pub(super) const EMPTY_HOLE: &str =
    "This hole leaves no faces on its body. Reduce the diameter or change the depth.";

pub(crate) struct Stage {
    pub(super) engine: AppState,
    source: limo_cad_project_file::ProjectSnapshot,
    input_index: usize,
    restore_index: usize,
    usable: AtomicBool,
    receipt: DocumentReceipt,
    feature_id: u64,
    create_split: bool,
}
impl Stage {
    fn new(engine: &AppState, receipt: &DocumentReceipt, id: u64) -> Result<Self, String> {
        let (input_index, restore_index) = engine.with_document(|document| {
            let features = document.features();
            features
                .features
                .iter()
                .position(|f| f.id.0 == id)
                .map(|index| (index, features.rollback_index))
                .ok_or("The feature no longer exists")
        })?;
        Self::for_edit(
            engine.project_snapshot()?,
            receipt,
            id,
            input_index,
            restore_index,
        )
    }
    fn for_edit(
        source: limo_cad_project_file::ProjectSnapshot,
        receipt: &DocumentReceipt,
        id: u64,
        input_index: usize,
        restore_index: usize,
    ) -> Result<Self, String> {
        let stage = Self {
            engine: AppState::new(),
            source,
            input_index,
            restore_index,
            usable: AtomicBool::new(false),
            receipt: receipt.clone(),
            feature_id: id,
            create_split: false,
        };
        parse_engine_envelope(
            stage
                .engine
                .bind_project_session(&receipt.owner.document_id),
        )?;
        stage.reset()?;
        Ok(stage)
    }
    pub(super) fn rehearse(
        &self,
        operation: &str,
        args: &Value,
    ) -> Result<(AppState, bool, usize), String> {
        if args["feature_id"].as_u64() != Some(self.feature_id)
            || self.input_index >= self.restore_index
        {
            return Err("Pick a completed feature in Design History.".into());
        }
        let copy = Self::for_edit(
            self.source.clone(),
            &self.receipt,
            self.feature_id,
            self.input_index,
            self.restore_index,
        )?;
        copy.prepare_commit(operation, args)?;
        let solution: limo_cad_sketch::AssemblySolutionDto = serde_json::from_value(
            parse_engine_envelope(copy.engine.engine_call("assembly_solution", ""))?,
        )
        .map_err(|e| e.to_string())?;
        Ok((
            copy.engine,
            solution.solved,
            self.restore_index - self.input_index - 1,
        ))
    }

    fn new_split(engine: &AppState, receipt: DocumentReceipt) -> Result<Self, String> {
        let live_errors = engine.solid_scene_snapshot().errors.clone();
        let source = engine.project_snapshot()?;
        let stage = Self {
            engine: AppState::new(),
            source,
            input_index: 0,
            restore_index: 0,
            usable: AtomicBool::new(false),
            receipt,
            feature_id: 0,
            create_split: true,
        };
        parse_engine_envelope(
            stage
                .engine
                .bind_project_session(&stage.receipt.owner.document_id),
        )?;
        stage.reset()?;
        let replay = stage.engine.solid_scene_snapshot();
        let replay_errors: Vec<_> = replay
            .errors
            .iter()
            .filter(|error| !live_errors.contains(error))
            .collect();
        if !replay_errors.is_empty() {
            let messages = replay_errors
                .into_iter()
                .map(|error| error.message.as_str())
                .collect::<Vec<_>>()
                .join("; ");
            return Err(format!(
                "The Split Body baseline could not rebuild: {messages}"
            ));
        }
        Ok(stage)
    }
    fn reset(&self) -> Result<(), String> {
        self.usable.store(false, Ordering::Release);
        parse_engine_envelope(self.engine.project_load_snapshot(&self.source))?;
        if !self.create_split {
            parse_engine_envelope(
                self.engine
                    .solid_set_rollback(&json!({"rollback_index":self.input_index}).to_string()),
            )?;
        }
        self.usable.store(true, Ordering::Release);
        Ok(())
    }
    // Inspect the selected target at the input cursor. Comparing with the
    // old finished part would reject intentional moves of the same cutter.
    fn cut_input(&self, args: &Value) -> Option<(BodyId, usize, f64)> {
        let id = BodyId(args["hole"]["body_id"].as_u64()?);
        let enabled = self.engine.with_document(|doc| {
            doc.features()
                .features
                .get(self.input_index)
                .is_some_and(|f| f.id.0 == self.feature_id && !f.suppressed)
        });
        if !enabled || self.input_index >= self.restore_index {
            return None;
        }
        let (faces, volume) = self.cut_measure(id)?;
        Some((id, faces, volume))
    }

    fn cut_measure(&self, id: BodyId) -> Option<(usize, f64)> {
        let frame = model_snapshot(&self.engine);
        let target = frame.document.scene.bodies.iter().find(|b| b.id == id)?;
        // Even a single placed part requires its occurrence in Measure.
        // A rigid placement leaves volume invariant.
        let occurrence = frame
            .instance_body_poses
            .iter()
            .find(|p| p.visible && p.body_id == id)
            .map(|p| p.occurrence_id.0);
        Some((
            target.faces.len(),
            trial::body_volume(&self.engine, id, occurrence)?,
        ))
    }

    pub(super) fn prepare_commit(
        &self,
        operation: &str,
        arguments: &Value,
    ) -> Result<Value, String> {
        if !self.usable.swap(false, Ordering::AcqRel) {
            return Err("Reopen the feature: its prepared model is no longer available".into());
        }
        let result = (|| {
            let input = if operation == "solid_edit_hole" {
                self.cut_input(arguments)
            } else {
                None
            };
            let prior_errors = self.engine.solid_scene_snapshot().errors.clone();
            let result =
                super::super::super::dispatch_inbox_on_engine(&self.engine, operation, arguments)?;
            let at = |index| {
                parse_engine_envelope(
                    self.engine
                        .solid_set_rollback(&json!({"rollback_index":index}).to_string()),
                )
            };
            let result = if let Some((id, faces, volume)) = input {
                // Check this step alone, before a later feature can mask it.
                let cut = at(self.input_index + 1)?;
                let scene = self.engine.solid_scene_snapshot();
                if scene.errors.is_empty()
                    && self.cut_measure(id).is_some_and(|(n, after)| {
                        n == faces && (volume - after).abs() <= 64. * f64::EPSILON * volume
                    })
                {
                    return Err(MISSED_HOLE.into());
                }
                if self.restore_index == self.input_index + 1 {
                    cut
                } else {
                    at(self.restore_index)?
                }
            } else if self.create_split {
                result
            } else {
                at(self.restore_index)?
            };
            let scene = self.engine.solid_scene_snapshot();
            let errors: Vec<_> = scene
                .errors
                .iter()
                .filter(|error| !self.create_split || !prior_errors.contains(error))
                .collect();
            if !errors.is_empty() {
                let messages = errors
                    .into_iter()
                    .map(|error| error.message.as_str())
                    .collect::<Vec<_>>()
                    .join("; ");
                return Err(if self.create_split {
                    messages
                } else {
                    format!("The edited feature could not rebuild: {messages}")
                });
            }
            // The Boolean can succeed with an empty compound. A hole in an
            // existing solid must leave some part of its target to work on.
            if operation == "solid_edit_hole"
                && scene.bodies.iter().any(|body| {
                    Some(body.id.0) == arguments["hole"]["body_id"].as_u64()
                        && body.faces.is_empty()
                        && body.mesh.positions.is_empty()
                })
            {
                return Err(EMPTY_HOLE.into());
            }
            Ok(result)
        })();
        match result {
            Ok(value) => Ok(value),
            Err(error) => match self.reset() {
                Ok(()) => Err(error),
                Err(recovery) => Err(format!(
                    "{error}. Reopen the feature: its preview could not be restored ({recovery})"
                )),
            },
        }
    }
}

impl SessionBridgeState {
    pub(crate) fn apply_native_prepared_split_at(
        &self,
        engine: &AppState,
        (owner, revision): (&DocumentContext, u64),
        arguments: &Value,
        validate: impl FnOnce() -> Result<(), String>,
    ) -> Result<super::super::NativeMutationResult, String> {
        let stage = Stage::new_split(
            engine,
            DocumentReceipt {
                owner: owner.clone(),
                revision,
            },
        )?;
        self.apply_native_prepared_edit_at(
            engine,
            (owner, revision),
            "solid_split_body",
            arguments,
            &stage,
            validate,
        )
    }
    pub(crate) fn apply_native_prepared_edit_at(
        &self,
        engine: &AppState,
        (owner, revision): (&DocumentContext, u64),
        operation: &str,
        arguments: &Value,
        stage: &Stage,
        validate: impl FnOnce() -> Result<(), String>,
    ) -> Result<super::super::NativeMutationResult, String> {
        use crate::session_bridge::{bump_engine_revision, native_history::HistoryState};
        let valid_operation = if stage.create_split {
            operation == "solid_split_body" && arguments.get("feature_id").is_none()
        } else {
            matches!(
                operation,
                "solid_edit_extrude"
                    | "solid_edit_revolve"
                    | "solid_edit_sweep"
                    | "solid_edit_loft"
                    | "solid_edit_rib"
                    | "solid_edit_fillet"
                    | "solid_edit_chamfer"
                    | "solid_edit_shell"
                    | "solid_edit_external_thread"
                    | "solid_edit_hole"
                    | "solid_edit_move_copy"
                    | "solid_edit_combine"
                    | "construction_plane_edit_offset"
                    | "construction_plane_edit_midplane"
                    | "construction_plane_edit_at_angle"
                    | "solid_edit_mirror"
                    | "solid_edit_split_body"
                    | "solid_edit_rectangular_pattern"
                    | "solid_edit_circular_pattern"
            ) && arguments["feature_id"].as_u64() == Some(stage.feature_id)
        };
        if !valid_operation {
            return Err("This prepared model belongs to another feature edit".into());
        }
        let mut publishers = self
            .publishers
            .lock()
            .map_err(|_| "Session publisher lock poisoned")?;
        let publisher = publishers
            .get_mut(&owner.window_id)
            .ok_or("Native window no longer exists")?;
        check_owner(publisher, engine, owner)?;
        let current = DocumentReceipt {
            owner: owner.clone(),
            revision: publisher.active_mut().engine_revision,
        };
        if current != stage.receipt || revision != current.revision {
            return Err("The design changed; reopen the feature before applying".into());
        }
        validate()?;
        let next = revision
            .checked_add(1)
            .ok_or("Session revision exhausted")?;
        let mut history = publisher.active_mut().native_history.clone();
        history.record_edit(
            &HistoryState {
                context: owner.clone(),
                engine_revision: revision,
            },
            stage.source.clone(),
            HistoryState {
                context: owner.clone(),
                engine_revision: next,
            },
        )?;
        let value = stage.prepare_commit(operation, arguments)?;
        engine.install_prepared_document(&stage.engine)?;
        if bump_engine_revision(
            publisher.active_mut(),
            &owner.window_id,
            Some(&owner.document_id),
            &self.process_instance_id,
        )
        .is_err()
        {
            eprintln!("Prepared edit committed; publication needs retry");
        }
        publisher.active_mut().native_history = history;
        Ok(super::super::NativeMutationResult {
            context: owner.clone(),
            engine_revision: next,
            value,
        })
    }
}

struct Prepared {
    stage: Arc<Stage>,
    snapshot: Snapshot,
    original: ViewportModel,
    form: SolidForm,
}
fn prepare(
    engine: &AppState,
    receipt: DocumentReceipt,
    kind: SolidFormKind,
    id: u64,
) -> Result<Prepared, String> {
    let original = model_snapshot(engine);
    if original.document.active_sketch.is_some() {
        return Err("Finish the sketch before editing a solid feature".into());
    }
    let stage = Arc::new(Stage::new(engine, &receipt, id)?);
    let definitions = parse_engine_envelope(stage.engine.engine_call(
        match kind {
            SolidFormKind::Extrude => "extrude_definitions",
            SolidFormKind::Revolve => "revolve_definitions",
            SolidFormKind::Sweep => "sweep_definitions",
            SolidFormKind::Loft => "loft_definitions",
            SolidFormKind::Rib => "rib_definitions",
            SolidFormKind::Hole => "hole_definitions",
            SolidFormKind::Fillet => "fillet_definitions",
            SolidFormKind::Chamfer => "chamfer_definitions",
            SolidFormKind::MoveCopy
            | SolidFormKind::ExternalThread
            | SolidFormKind::Shell
            | SolidFormKind::Combine
            | SolidFormKind::Mirror
            | SolidFormKind::SplitBody
            | SolidFormKind::RectangularPattern
            | SolidFormKind::CircularPattern => "body_feature_definitions",
            SolidFormKind::OffsetPlane | SolidFormKind::Midplane | SolidFormKind::AnglePlane => {
                "datum_plane_definitions"
            }
        },
        "",
    ))?;
    let definition = definitions
        .as_array()
        .and_then(|items| items.iter().find(|d| d["feature_id"].as_u64() == Some(id)))
        .ok_or("The feature no longer exists")?;
    let snapshot = Snapshot::capture(&stage.engine, receipt)?;
    let form = if kind == SolidFormKind::Extrude {
        let definition: ExtrudeDefinitionDto =
            serde_json::from_value(definition.clone()).map_err(|error| error.to_string())?;
        SolidForm::edit(&definition, &snapshot.model(None))?
    } else if kind == SolidFormKind::Revolve {
        let definition: RevolveDefinitionDto =
            serde_json::from_value(definition.clone()).map_err(|error| error.to_string())?;
        SolidForm::edit_revolve(&definition, &snapshot.model(None))?
    } else if kind == SolidFormKind::Sweep {
        let definition: SweepDefinitionDto =
            serde_json::from_value(definition.clone()).map_err(|error| error.to_string())?;
        SolidForm::edit_sweep(&definition, &snapshot.model(None))?
    } else if kind == SolidFormKind::Loft {
        let definition: LoftDefinitionDto =
            serde_json::from_value(definition.clone()).map_err(|error| error.to_string())?;
        SolidForm::edit_loft(&definition, &snapshot.model(None))?
    } else if kind == SolidFormKind::Rib {
        let definition: limo_cad_solid::RibDefinitionDto =
            serde_json::from_value(definition.clone()).map_err(|error| error.to_string())?;
        SolidForm::edit_rib(&definition, &snapshot.model(None))?
    } else if kind == SolidFormKind::MoveCopy {
        SolidForm::edit_move(definition, &snapshot.model(None))?
    } else if kind == SolidFormKind::Hole {
        SolidForm::edit_hole(definition, &snapshot.model(None))?
    } else if kind == SolidFormKind::ExternalThread {
        SolidForm::edit_thread(definition, &snapshot.model(None))?
    } else if kind.is_pattern() {
        SolidForm::edit_pattern(definition, &snapshot.model(None))?
    } else if kind.is_body_plane() {
        SolidForm::edit_body_plane(definition, &snapshot.model(None))?
    } else if kind.is_plane() {
        SolidForm::edit_plane(definition, &snapshot.model(None))?
    } else if kind == SolidFormKind::Combine {
        SolidForm::edit_combine(definition, &snapshot.model(None))?
    } else if kind == SolidFormKind::Shell {
        SolidForm::edit_shell(definition, &snapshot.model(None))?
    } else {
        SolidForm::edit_edges(kind, definition, &snapshot.model(None))?
    };
    Ok(Prepared {
        stage,
        snapshot,
        original,
        form,
    })
}
fn install(
    world: &mut World,
    state: &mut NativeFeature,
    prepared: Prepared,
    post_goal: Option<super::super::controller::measure::PostGoal>,
    hole_edit: Option<super::super::controller::measure::HoleEdit>,
) -> Result<Value, String> {
    if state.editor.is_some() {
        return Err("Finish or cancel the open feature first".into());
    }
    let id = state
        .last_id
        .checked_add(1)
        .ok_or("Feature identities exhausted")?;
    let pick_target = Some(
        if matches!(
            prepared.form.kind(),
            SolidFormKind::Extrude
                | SolidFormKind::Revolve
                | SolidFormKind::Sweep
                | SolidFormKind::Loft
        ) {
            SolidField::Source
        } else if prepared.form.kind() == SolidFormKind::Rib {
            SolidField::Path
        } else if prepared.form.kind().selects_bodies() {
            SolidField::Bodies
        } else if prepared.form.kind().is_plane() {
            SolidField::FirstPlane
        } else if prepared.form.kind() == SolidFormKind::Combine {
            SolidField::TargetBody
        } else if prepared.form.kind() == SolidFormKind::Hole {
            SolidField::HolePositions
        } else if prepared.form.kind() == SolidFormKind::ExternalThread {
            SolidField::Cylinder
        } else if prepared.form.kind() == SolidFormKind::Shell {
            SolidField::Faces
        } else {
            SolidField::Edges
        },
    );
    let mut editor = Editor {
        id,
        post_goal,
        hole_goal: hole_edit.and_then(|pick| pick.goal),
        mass_limit: super::super::controller::body_appearance::trial_limit(
            world,
            &prepared.snapshot.receipt,
        ),
        form: prepared.form,
        snapshot: prepared.snapshot,
        previous_preview: native_viewport::interface_preview_snapshot(world),
        preview_revision: native_viewport::interface_preview_revision(world),
        preview_notice: None,
        interaction_error: None,
        hole_placement: None,
        pick_target,
        choice_field: None,
        stage: Some(prepared.stage),
        original_view: Some(prepared.original),
        trial: None,
        hovered_edge: None,
        hovered_face: None,
        hovered_body: None,
        hovered_occurrence: None,
        hovered_plane: None,
        hovered_point: None,
        hovered_profile: None,
        hovered_path: None,
        move_view: None,
        move_hover: None,
        move_drag: None,
        offset_drag: None,
    };
    native_viewport::apply_interface_edit_model(world, editor.snapshot.viewport.clone())?;
    let preview = (|| {
        if let Some(face) = editor.form.hole_support() {
            editor.hole_placement = Some(if let Some(pick) = hole_edit {
                if pick.body != face.body_id {
                    return Err("The measured rim no longer belongs to this hole support".into());
                }
                hole_placement::Placement::capture(
                    world,
                    &editor.snapshot,
                    face.body_id.0,
                    pick.occurrence,
                )?
            } else {
                hole_placement::Placement::for_body(world, &editor.snapshot, face.body_id.0)?
            });
        } else if hole_edit.is_some() {
            return Err("The measured hole support is no longer available".into());
        }
        update_preview(&mut editor, world)
    })();
    if let Err(error) = preview {
        native_viewport::apply_interface_model(world, editor.original_view.take().unwrap())?;
        return Err(error);
    }
    state.editor = Some(editor);
    state.last_id = id;
    Ok(json!({"form_id":id,"opened":true}))
}
pub(super) fn begin(
    (engine, bridge): (&AppState, &SessionBridgeState),
    world: &mut World,
    owner: &DocumentContext,
    kind: SolidFormKind,
    id: u64,
    validate: impl FnOnce() -> Result<(), String>,
    state: &mut NativeFeature,
) -> Result<Value, String> {
    if state.editor.is_some() {
        return Err("Finish or cancel the open feature first".into());
    }
    let receipt = with_receipt(bridge, engine, owner, |receipt| {
        validate()?;
        Ok(receipt)
    })?;
    // History closes its trace as soon as the async edit is accepted.
    let post_goal = super::super::controller::measure::post_goal(world, &receipt);
    let hole_edit = super::super::controller::measure::hole_edit(world, &receipt, id);
    {
        use super::super::controller::worker;
        if worker::available(world) {
            let transfer = Arc::new(Mutex::new(None));
            let output = transfer.clone();
            return worker::enqueue_document_io(
                world,
                "prepare_feature_edit".into(),
                move |services, guard| {
                    with_receipt(
                        &services.bridge,
                        &services.engine,
                        &receipt.owner,
                        |current| {
                            if current != receipt {
                                return Err("The design changed before the editor opened".into());
                            }
                            guard.validate()?;
                            let prepared = prepare(&services.engine, current.clone(), kind, id)?;
                            *transfer
                                .lock()
                                .map_err(|_| "Edit preparation lock poisoned")? = Some(prepared);
                            Ok(super::super::NativeMutationResult {
                                context: current.owner,
                                engine_revision: current.revision,
                                value: Value::Null,
                            })
                        },
                    )
                },
                move |world, services, result| {
                    let result = result?;
                    let prepared = output
                        .lock()
                        .map_err(|_| "Edit preparation lock poisoned")?
                        .take()
                        .ok_or("Edit preparation was lost")?;
                    let mut state = world.remove_resource::<NativeFeature>().unwrap_or_default();
                    let value = with_receipt(
                        &services.bridge,
                        &services.engine,
                        &result.context,
                        |receipt| {
                            if receipt != prepared.snapshot.receipt {
                                return Err("The design changed before the editor opened".into());
                            }
                            crate::native_editor::support::cancel(world, &receipt.owner)?;
                            install(world, &mut state, prepared, post_goal, hole_edit)
                        },
                    );
                    world.insert_resource(state);
                    value
                },
            );
        }
    }
    with_receipt(bridge, engine, owner, |current| {
        if current != receipt {
            return Err("The design changed before the editor opened".into());
        }
        install(
            world,
            state,
            prepare(engine, current, kind, id)?,
            post_goal,
            hole_edit,
        )
    })
}

#[cfg(test)]
mod composite_tests {
    use super::*;

    #[test]
    fn split_stage_reset_and_cancel_preserve_live_domain_snapshot() {
        let _lock = crate::session_bridge::tests::TEST_LOCK.lock().unwrap();
        let fixture = crate::session_bridge::native_interface::tests::Fixture::new();
        let owner = fixture.owner();
        let revision = fixture
            .bridge
            .engine_revision_for_window("main")
            .unwrap()
            .unwrap();
        let original = fixture.engine.project_snapshot().unwrap();
        let snapshot = limo_cad_project_file::ProjectSnapshot::new(
            original.model_json().to_owned(),
            vec![limo_cad_project_file::SnapshotIntent {
                name: "intent/future-domain.cbor".into(),
                payload: vec![0, 255, 7],
            }],
        )
        .unwrap();
        let loaded = fixture
            .bridge
            .apply_native_snapshot_at(&fixture.engine, &owner, revision, &snapshot, || Ok(()))
            .unwrap();
        let receipt = DocumentReceipt {
            owner: loaded.context,
            revision: loaded.engine_revision,
        };
        let before = fixture.engine.project_snapshot().unwrap();
        let stage = Stage::new_split(&fixture.engine, receipt).unwrap();
        for _ in 0..2 {
            stage.reset().unwrap();
            assert_eq!(
                stage.engine.project_snapshot().unwrap().intents(),
                before.intents()
            );
        }
        drop(stage);
        assert_eq!(fixture.engine.project_snapshot().unwrap(), before);
    }
}
