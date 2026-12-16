use super::*;
use crate::projection::{
    project_sketch_curve, ProjectCurvesRequest, ProjectionBinding, SketchCurveRef, MAX_PROJECTIONS,
    MAX_PROJECTION_ID,
};

impl SketchManager {
    pub(super) fn resolve_projection(
        &self,
        target: FeatureId,
        basis: PlaneBasis,
        binding: &ProjectionBinding,
    ) -> Result<ProjectedEdgeDto, String> {
        let history = &self.document.features().features;
        let position = |id| history.iter().position(|feature| feature.id == id);
        let source_index =
            position(binding.source.feature).ok_or("Projection source feature is missing")?;
        let target_index = position(target).ok_or("Projection target sketch is missing")?;
        if source_index >= target_index {
            return Err("Projection source must precede its target sketch".into());
        }
        let target_session = self
            .finished
            .iter()
            .find(|finished| finished.feature_id == target)
            .map(|finished| &finished.session)
            .or_else(|| {
                (self.active_feature_id == Some(target))
                    .then_some(self.active.as_ref())
                    .flatten()
            });
        if target_session.is_some_and(|session| session.support_has_edge(binding.edge_id())) {
            return Err(
                "Projection identity conflicts with a support edge; recreate the projection".into(),
            );
        }
        if history[source_index].suppressed
            || !matches!(history[source_index].status, FeatureStatus::Ok)
        {
            return Err("Projection source is suppressed or invalid".into());
        }
        let source = self
            .finished
            .iter()
            .find(|source| source.feature_id == binding.source.feature)
            .ok_or("Finish editing the source sketch before using its projection")?;
        project_sketch_curve(
            binding.source,
            source.feature_id,
            source.session.sketch(),
            &source.session.basis(),
            target,
            &basis,
            binding,
        )
        .map_err(|error| format!("Projection source cannot be resolved: {error:?}"))
    }

    /// Resolve a candidate without allocating a binding or changing history.
    pub fn projection_preview(
        &self,
        source: SketchCurveRef,
    ) -> Result<ProjectedEdgeDto, SessionError> {
        let target = self.active_feature_id.ok_or(SessionError::NoActiveSketch)?;
        let active = self.active.as_ref().ok_or(SessionError::NoActiveSketch)?;
        if active.projection_bindings().len() >= MAX_PROJECTIONS
            || active.next_projection_id() > MAX_PROJECTION_ID
            || active
                .projection_bindings()
                .iter()
                .any(|binding| binding.source == source)
        {
            return Err(SessionError::Solid(
                "Projection is already present or its budget is exhausted".into(),
            ));
        }
        self.resolve_projection(
            target,
            active.basis(),
            &ProjectionBinding {
                id: active.next_projection_id(),
                source,
            },
        )
        .map_err(SessionError::Solid)
    }

    pub fn projection_sources(&self) -> Result<serde_json::Value, SessionError> {
        let target = self.active_feature_id.ok_or(SessionError::NoActiveSketch)?;
        let basis = self
            .active
            .as_ref()
            .ok_or(SessionError::NoActiveSketch)?
            .basis();
        let mut sources = Vec::new();
        for finished in &self.finished {
            // Loaded model names can exceed interactive rename limits. Do not
            // duplicate an unbounded name into every source choice.
            let mut name: String = finished.session.name().chars().take(80).collect();
            if finished.session.name().chars().nth(80).is_some() {
                name.push('…');
            }
            for (entity, geometry) in finished.session.sketch().entities() {
                if matches!(geometry, crate::Entity::Point { .. }) {
                    continue;
                }
                let source = SketchCurveRef {
                    feature: finished.feature_id,
                    entity,
                };
                let binding = ProjectionBinding { id: 1, source };
                if self.resolve_projection(target, basis, &binding).is_ok() {
                    let kind = match geometry {
                        crate::Entity::Line { .. } => "line",
                        crate::Entity::Circle { .. } => "circle",
                        crate::Entity::Arc { .. } => "arc",
                        crate::Entity::Spline { .. } => "spline",
                        _ => unreachable!(),
                    };
                    sources.push(serde_json::json!({"source":source,"sketch":&name,"kind":kind,"entity":entity.0}));
                }
                if sources.len() >= 512 {
                    break;
                }
            }
            if sources.len() >= 512 {
                break;
            }
        }
        Ok(serde_json::json!({"sources":sources,"supported":"sketch_curves","maximum":512}))
    }

    /// Run the normal point drag on an isolated sketch. A missed target only
    /// describes this solve, never a global claim about degrees of freedom.
    pub fn projection_slide(
        &self,
        id: u32,
        quarter: u32,
    ) -> Result<serde_json::Value, SessionError> {
        let feature = self.active_feature_id.ok_or(SessionError::NoActiveSketch)?;
        let session = self.active.as_ref().ok_or(SessionError::NoActiveSketch)?;
        let unsupported = || {
            SessionError::InvalidConstraint(
                "Choose a point linked to a straight edge and a quarter along it".into(),
            )
        };
        let link = session
            .projection_bindings()
            .iter()
            .find(|link| link.id == id)
            .ok_or_else(unsupported)?;
        let (_, _, point) = session
            .projection_uses(link)
            .next()
            .filter(|(_, relation, _)| matches!(*relation, "on_edge" | "midpoint"))
            .ok_or_else(unsupported)?;
        if !(1..=3).contains(&quarter)
            || !self.finished.iter().any(|s| {
                s.feature_id == link.source.feature
                    && matches!(
                        s.session.sketch().entity(link.source.entity),
                        Some(crate::Entity::Line { .. })
                    )
            })
        {
            return Err(unsupported());
        }
        let (a, b) = self
            .resolve_projection(feature, session.basis(), link)
            .map_err(SessionError::InvalidConstraint)?
            .straight_line()
            .ok_or_else(unsupported)?;
        let start = session
            .sketch()
            .point_position(point)
            .ok_or(SessionError::NotAPoint(point))?;
        let goal = a + (b - a) * (f64::from(quarter) / 4.);
        let mut copy = SketchSession::from_project_state(session.project_state(feature))?;
        let grid = session.grid_candidate(goal).map(|p| [p.x, p.y]);
        copy.set_grid_snap(false);
        let reached = match copy.move_point(MovePointRequest {
            point_id: point,
            to_raw: goal,
            ctrl_held: true,
            phase: crate::dto::DragPhase::Single,
        }) {
            Ok(_) => copy
                .sketch()
                .point_position(point)
                .is_some_and(|p| p.distance(goal) < 1e-7),
            Err(SessionError::InvalidConstraint(_)) => false,
            Err(error) => return Err(error),
        };
        let others = session
            .sketch()
            .entities()
            .filter(|(id, _)| {
                *id != point
                    && session
                        .sketch()
                        .point_position(*id)
                        .zip(copy.sketch().point_position(*id))
                        .is_some_and(|(before, after)| before.distance(after) > 1e-7)
            })
            .count();
        Ok(
            serde_json::json!({"quarter":quarter, "target":[goal.x,goal.y],
            "ends":[goal.distance(a),goal.distance(b)], "reached":reached,
            "already":start.distance(goal) < 1e-7, "others":others, "grid":grid}),
        )
    }

    pub fn sketch_projections(&self) -> Result<serde_json::Value, SessionError> {
        let target = self.active_feature_id.ok_or(SessionError::NoActiveSketch)?;
        let session = self.active.as_ref().ok_or(SessionError::NoActiveSketch)?;
        let held = session.sketch().fixed_alignments();
        let projections = session
            .projection_bindings()
            .iter()
            .map(|binding| {
                let resolved = self.resolve_projection(target, session.basis(), binding);
                let origin = self
                    .finished
                    .iter()
                    .find(|s| s.feature_id == binding.source.feature);
                let line = origin
                    .filter(|s| {
                        matches!(
                            s.session.sketch().entity(binding.source.entity),
                            Some(crate::Entity::Line { .. })
                        )
                    })
                    .and_then(|_| resolved.as_ref().ok()?.straight_line());
                let mut uses = session.projection_uses(binding);
                let first = uses.next().map(|(id, relation, entity)| {
                    let point = session.sketch().point_position(entity);
                    let position = point.map(|p| [p.x, p.y]);
                    let ends = point
                        .zip(line)
                        .filter(|_| matches!(relation, "on_edge" | "midpoint"))
                        .map(|(p, (a, b))| [p.distance(a), p.distance(b)])
                        .filter(|distances| distances.iter().all(|d| d.is_finite()));
                    let alignment = held.iter()
                        .find(|(point, _, _)| relation == "on_edge" && *point == entity)
                        .map(|(_, other, axis)| serde_json::json!({"point":other,"coordinate":axis}));
                    serde_json::json!({"constraint": id, "relation": relation, "entity": entity,
                        "position": position, "end_distances_mm": ends, "aligned_with_fixed":alignment})
                });
                let count = usize::from(first.is_some()) + uses.count();
                let sketch = origin.map(|s| s.session.name().chars().take(80).collect::<String>());
                serde_json::json!({
                    "id":binding.id, "source":binding.source, "sketch":sketch,
                    "constrained":count != 0, "constraint_count":count, "first_use":first,
                    "error":resolved.err()
                })
            })
            .collect::<Vec<_>>();
        Ok(serde_json::json!({"projections": projections}))
    }

    pub fn project_curves(
        &mut self,
        request: ProjectCurvesRequest,
    ) -> Result<SketchDto, SessionError> {
        if self.pending_project.is_some() {
            return Err(SessionError::Solid(
                "Finish the pending project open before changing projections".into(),
            ));
        }
        let target = self.active_feature_id.ok_or(SessionError::NoActiveSketch)?;
        let active = self.active.as_ref().ok_or(SessionError::NoActiveSketch)?;
        if request.sources.is_empty()
            || request.sources.len() > MAX_PROJECTIONS
            || active.projection_bindings().len() + request.sources.len() > MAX_PROJECTIONS
        {
            return Err(SessionError::Solid(
                "Select between 1 and 128 projection sources".into(),
            ));
        }
        let mut bindings = active.projection_bindings().to_vec();
        let mut seen = bindings
            .iter()
            .map(|binding| binding.source)
            .collect::<BTreeSet<_>>();
        let first = active.next_projection_id();
        for (index, source) in request.sources.into_iter().enumerate() {
            if !seen.insert(source) {
                return Err(SessionError::Solid(
                    "This source is already projected into the sketch".into(),
                ));
            }
            let id = first
                .checked_add(index as u32)
                .filter(|id| *id <= MAX_PROJECTION_ID)
                .ok_or_else(|| {
                    SessionError::Solid("Projection identity budget exhausted".into())
                })?;
            let binding = ProjectionBinding { id, source };
            let edge = self
                .resolve_projection(target, active.basis(), &binding)
                .map_err(SessionError::Solid)?;
            if active.sketch().reference_edge(edge.edge_id).is_some() {
                return Err(SessionError::Solid(
                    "Projection identity conflicts with an existing reference".into(),
                ));
            }
            bindings.push(binding);
        }
        let edges: Vec<_> = bindings
            .iter()
            .filter_map(|binding| {
                self.resolve_projection(target, active.basis(), binding)
                    .ok()
            })
            .collect();
        self.active
            .as_mut()
            .unwrap()
            .install_projections(bindings, &edges)?;
        self.refresh_projection_references();
        Ok(self.active.as_ref().unwrap().dto())
    }

    pub fn remove_projection(&mut self, id: u32) -> Result<SketchDto, SessionError> {
        if self.pending_project.is_some() {
            return Err(SessionError::Solid(
                "Finish the pending project open before changing projections".into(),
            ));
        }
        let target = self.active_feature_id.ok_or(SessionError::NoActiveSketch)?;
        let active = self.active.as_ref().ok_or(SessionError::NoActiveSketch)?;
        let binding = active
            .projection_bindings()
            .iter()
            .find(|binding| binding.id == id)
            .ok_or_else(|| SessionError::Solid("Projection no longer exists".into()))?;
        if active.projection_uses(binding).next().is_some() {
            return Err(SessionError::Solid(
                "Remove constraints using this projection before deleting it".into(),
            ));
        }
        let bindings: Vec<_> = active
            .projection_bindings()
            .iter()
            .filter(|binding| binding.id != id)
            .cloned()
            .collect();
        let edges: Vec<_> = bindings
            .iter()
            .filter_map(|binding| {
                self.resolve_projection(target, active.basis(), binding)
                    .ok()
            })
            .collect();
        self.active
            .as_mut()
            .unwrap()
            .install_projections(bindings, &edges)?;
        self.refresh_projection_references();
        Ok(self.active.as_ref().unwrap().dto())
    }

    pub(crate) fn refresh_projection_references(&mut self) {
        // Source sketches precede targets. Updating in history order makes
        // longer reference chains deterministic; external projections are not
        // authored entities, so a link cannot impersonate another source line.
        let targets: Vec<_> = self
            .finished
            .iter()
            .map(|finished| {
                (
                    finished.feature_id,
                    finished.session.basis(),
                    finished.session.all_projection_bindings(),
                )
            })
            .chain(self.active.iter().filter_map(|session| {
                self.active_feature_id
                    .map(|id| (id, session.basis(), session.all_projection_bindings()))
            }))
            .collect();
        for (target, basis, bindings) in targets {
            if bindings.is_empty() {
                continue;
            }
            let mut resolved = BTreeMap::new();
            let mut errors = BTreeMap::new();
            for binding in bindings {
                match self.resolve_projection(target, basis, &binding) {
                    Ok(edge) => {
                        resolved.insert(binding.id, edge);
                    }
                    Err(error) => {
                        errors.insert(binding.id, error);
                    }
                }
            }
            let session = if self.active_feature_id == Some(target) {
                self.active.as_mut()
            } else {
                self.finished
                    .iter_mut()
                    .find(|finished| finished.feature_id == target)
                    .map(|finished| &mut finished.session)
            };
            if let Some(session) = session {
                let error = session
                    .projection_bindings()
                    .iter()
                    .find_map(|binding| errors.get(&binding.id))
                    .cloned();
                session.refresh_projection_geometry(&resolved);
                if let Some(error) = error {
                    self.document.set_feature_status(target, FeatureStatus::Error {message:format!("Projection: {error}")});
                } else if self.document.features().features.iter().any(|feature|feature.id == target && matches!(&feature.status,FeatureStatus::Error {message} if message.starts_with("Projection:"))) {
                    self.document.set_feature_status(target,FeatureStatus::Ok);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{DragPhase, Vec2};
    use limo_cad_core::OriginPlane;
    use limo_cad_solid::{CommitKernelRequest, KernelSceneDto};

    #[test]
    fn projection_preview_does_not_allocate_bindings_or_history() {
        let (mut manager, source, _) = fixture();
        let state = |manager: &SketchManager| {
            serde_json::to_value((manager.document_dto(), manager.active_snapshot().unwrap()))
                .unwrap()
        };
        let before = state(&manager);
        let undo = manager.active.as_ref().unwrap().can_undo();
        let next = manager.active.as_ref().unwrap().next_projection_id();
        let edge = manager.projection_preview(source).unwrap();
        assert!(!edge.points.is_empty());
        assert_eq!(state(&manager), before);
        assert_eq!(manager.active.as_ref().unwrap().can_undo(), undo);
        assert_eq!(manager.active.as_ref().unwrap().next_projection_id(), next);
        assert!(manager
            .projection_preview(SketchCurveRef {
                entity: EntityId(u64::MAX),
                ..source
            })
            .is_err());
        assert_eq!(state(&manager), before);
        manager
            .project_curves(ProjectCurvesRequest {
                sources: vec![source],
            })
            .unwrap();
        assert!(manager.projection_preview(source).is_err());
    }

    #[test]
    fn projection_origin_roundtrips_and_legacy_support_remains_passive() {
        let (mut manager, source, _) = fixture();
        let dto = manager
            .project_curves(ProjectCurvesRequest {
                sources: vec![source],
            })
            .unwrap();
        let explicit = &dto.projected_edges[0];
        assert_eq!(
            explicit.origin,
            crate::ProjectedEdgeOrigin::ExplicitProjection
        );
        let mut wire = serde_json::to_value(explicit).unwrap();
        assert_eq!(wire["origin"], "explicit_projection");
        assert_eq!(
            serde_json::from_value::<ProjectedEdgeDto>(wire.clone()).unwrap(),
            *explicit
        );
        wire.as_object_mut().unwrap().remove("origin");
        let legacy: ProjectedEdgeDto = serde_json::from_value(wire.clone()).unwrap();
        assert_eq!(legacy.origin, crate::ProjectedEdgeOrigin::SupportBoundary);
        assert_eq!(serde_json::to_value(legacy).unwrap(), wire);
        assert_eq!(manager.undo().unwrap().sketch.projected_edges.len(), 0);
        assert_eq!(
            manager.redo().unwrap().sketch.projected_edges,
            dto.projected_edges
        );
    }

    #[test]
    fn circular_contacts_cannot_cross_projected_segment_identity_ranges() {
        let (mut manager, source, _) = fixture();
        manager
            .project_curves(ProjectCurvesRequest {
                sources: vec![source],
            })
            .unwrap();
        let mut sketch = manager.active_snapshot().unwrap();
        let edge = &mut sketch.projected_edges[0];
        edge.circle = Some(crate::ProjectedCircleDto {
            center: Vec2::ZERO,
            radius: 10.,
            closed: true,
        });
        edge.points = (0..=128)
            .map(|index| {
                let angle = std::f64::consts::TAU * index as f64 / 128.;
                Vec2::new(10. * angle.cos(), 10. * angle.sin())
            })
            .collect();
        sketch.entities = (0..1009)
            .map(|index| {
                let angle = std::f64::consts::TAU * index as f64 / 1009.;
                crate::EntityDto::Point {
                    id: EntityId(index + 1),
                    position: Vec2::new(10. * angle.cos(), 10. * angle.sin()),
                    fully_defined: false,
                }
            })
            .collect();
        sketch.entities.push(crate::EntityDto::Line {
            id: EntityId(2000),
            start_id: EntityId(1),
            end_id: EntityId(2),
            start: Vec2::new(-10., 0.),
            end: Vec2::new(10., 0.),
            fully_defined: false,
            consumed: false,
        });
        let catalog = profile_catalog_item(&sketch, FeatureId(2));
        assert!(catalog.profiles.is_empty());
        assert!(catalog
            .profile_error
            .as_deref()
            .unwrap()
            .contains("too many contact segments"));
    }

    #[test]
    fn projection_load_rebuilds_chains_from_sources_with_shuffled_records() {
        let (mut manager, source, _) = fixture();
        manager
            .project_curves(ProjectCurvesRequest {
                sources: vec![source],
            })
            .unwrap();
        manager
            .set_grid_snap(crate::SetGridSnapRequest { enabled: true })
            .unwrap();
        let point = manager
            .add_point(crate::PointRequest {
                position: Vec2::new(3., 22. / 7.),
                coincident_with: None,
                ctrl_held: false,
            })
            .unwrap();
        let attached = point.entities[0];
        assert!(point.sketch.constraints.iter().any(|constraint|matches!(constraint.constraint,Constraint::ReferenceOnEdge{point,..} if point==attached)));
        let start = manager
            .active
            .as_ref()
            .unwrap()
            .sketch()
            .point_position(attached)
            .unwrap();
        let line = manager
            .active_mut()
            .unwrap()
            .add_line(start, Vec2::new(3., 10.), false)
            .unwrap();
        assert_eq!(line.start_point_id, attached);
        let middle = SketchCurveRef {
            feature: manager.active_feature_id.unwrap(),
            entity: line.entity_id,
        };
        manager.end_sketch().unwrap();
        manager
            .begin_sketch(PlaneRef::OriginPlane {
                plane: OriginPlane::Xy,
            })
            .unwrap();
        manager
            .project_curves(ProjectCurvesRequest {
                sources: vec![middle],
            })
            .unwrap();
        manager.end_sketch().unwrap();
        let mut model: serde_json::Value =
            serde_json::from_str(&manager.export_project_model().unwrap()).unwrap();
        let sketches = model["sketches"].as_array_mut().unwrap();
        for entry in sketches[0]["snapshot"]["entities"].as_array_mut().unwrap() {
            if entry[1]["type"] == "point" {
                let y = entry[1]["position"]["y"].as_f64().unwrap();
                entry[1]["position"]["y"] = (y + 5.).into();
            }
        }
        sketches.reverse();
        let mut reopened = SketchManager::new();
        reopened.prepare_load_project(model.to_string()).unwrap();
        let candidate = &reopened.pending_project.as_ref().unwrap().manager;
        let middle_session = &candidate
            .finished
            .iter()
            .find(|finished| finished.feature_id == middle.feature)
            .unwrap()
            .session;
        let expected = middle_session
            .sketch()
            .resolved_line(middle.entity)
            .unwrap();
        let target = &candidate
            .finished
            .iter()
            .find(|finished| finished.session.name() == "Sketch3")
            .unwrap()
            .session;
        let points = &target.dto().projected_edges[0].points;
        assert!(points[0].distance(expected.0) < 1e-8);
        assert!(points[1].distance(expected.1) < 1e-8);
    }

    #[test]
    fn projection_source_choices_bound_loaded_names_without_changing_identity() {
        let (mut manager, source, _) = fixture();
        manager.end_sketch().unwrap();
        let mut model: serde_json::Value =
            serde_json::from_str(&manager.export_project_model().unwrap()).unwrap();
        let name = "源草图".repeat(4096);
        model["sketches"][0]["name"] = name.clone().into();
        model["document"]["history"]["features"][0]["name"] = name.clone().into();
        let mut reopened = SketchManager::new();
        let plan = reopened.prepare_load_project(model.to_string()).unwrap();
        reopened
            .commit_solid(CommitKernelRequest {
                transaction_id: plan.transaction_id,
                scene: KernelSceneDto::default(),
            })
            .unwrap();
        reopened.edit_sketch("Sketch2").unwrap();
        let choices = reopened.projection_sources().unwrap();
        assert_eq!(
            choices["sources"][0]["source"],
            serde_json::to_value(source).unwrap()
        );
        let display = choices["sources"][0]["sketch"].as_str().unwrap();
        assert_eq!(display.chars().count(), 81);
        assert!(display.ends_with('…'));
        assert!(choices.to_string().len() < 1024);
        assert_eq!(reopened.finished[0].session.name(), name);
    }

    fn fixture() -> (SketchManager, SketchCurveRef, EntityId) {
        let mut manager = SketchManager::new();
        let plane = PlaneRef::OriginPlane {
            plane: OriginPlane::Xy,
        };
        manager.begin_sketch(plane).unwrap();
        manager
            .set_grid_snap(crate::SetGridSnapRequest { enabled: false })
            .unwrap();
        let line = manager
            .active_mut()
            .unwrap()
            .add_line(Vec2::new(1., 2.), Vec2::new(8., 6.), true)
            .unwrap();
        let source = SketchCurveRef {
            feature: manager.active_feature_id.unwrap(),
            entity: line.entity_id,
        };
        manager.end_sketch().unwrap();
        manager.begin_sketch(plane).unwrap();
        (manager, source, line.end_point_id)
    }

    #[test]
    fn projection_binding_is_undoable_read_only_geometry_and_ids_are_not_reused() {
        let (mut manager, source, _) = fixture();
        let before = manager.active_snapshot().unwrap();
        let projected = manager
            .project_curves(ProjectCurvesRequest {
                sources: vec![source],
            })
            .unwrap();
        assert_eq!(projected.entities, before.entities);
        assert_eq!(projected.dof, before.dof);
        assert_eq!(projected.projected_edges.len(), 1);
        assert_eq!(
            projected.projected_edges[0].points,
            vec![Vec2::new(1., 2.), Vec2::new(8., 6.)]
        );
        let original = manager.active.as_ref().unwrap().projection_bindings()[0].id;
        assert!(manager.undo().unwrap().sketch.projected_edges.is_empty());
        assert_eq!(
            manager.redo().unwrap().sketch.projected_edges,
            projected.projected_edges
        );
        assert!(manager
            .remove_projection(original)
            .unwrap()
            .projected_edges
            .is_empty());
        manager
            .project_curves(ProjectCurvesRequest {
                sources: vec![source],
            })
            .unwrap();
        assert!(manager.active.as_ref().unwrap().projection_bindings()[0].id > original);
    }

    #[test]
    fn projection_refreshes_after_source_edit_and_missing_source_never_uses_cached_geometry() {
        let (mut manager, source, end) = fixture();
        manager
            .project_curves(ProjectCurvesRequest {
                sources: vec![source],
            })
            .unwrap();
        manager.end_sketch().unwrap();
        manager.edit_sketch("Sketch1").unwrap();
        manager
            .active_mut()
            .unwrap()
            .move_point(MovePointRequest {
                point_id: end,
                to_raw: Vec2::new(12., 9.),
                ctrl_held: true,
                phase: DragPhase::Single,
            })
            .unwrap();
        manager.end_sketch().unwrap();
        assert_eq!(
            manager.finished_sketches()[1].projected_edges[0].points[1],
            Vec2::new(12., 9.)
        );
        manager.edit_sketch("Sketch1").unwrap();
        manager
            .active_mut()
            .unwrap()
            .delete_entity(source.entity)
            .unwrap();
        manager.end_sketch().unwrap();
        assert!(manager.finished_sketches()[1].projected_edges.is_empty());
        assert!(
            matches!(&manager.document.features().features[1].status,FeatureStatus::Error {message} if message.starts_with("Projection:"))
        );
        manager.edit_sketch("Sketch1").unwrap();
        manager.undo().unwrap();
        manager.end_sketch().unwrap();
        assert_eq!(
            manager.finished_sketches()[1].projected_edges[0].points[1],
            Vec2::new(12., 9.)
        );
        assert!(matches!(
            manager.document.features().features[1].status,
            FeatureStatus::Ok
        ));
    }

    #[test]
    fn projection_cold_model_reopen_rebuilds_association_and_old_schema_rejects_it() {
        let (mut manager, source, _) = fixture();
        let expected = manager
            .project_curves(ProjectCurvesRequest {
                sources: vec![source],
            })
            .unwrap()
            .projected_edges;
        manager.end_sketch().unwrap();
        let model = manager.export_project_model().unwrap();
        let mut reopened = SketchManager::new();
        let plan = reopened.prepare_load_project(model.clone()).unwrap();
        assert!(plan.jobs.is_empty());
        reopened
            .commit_solid(CommitKernelRequest {
                transaction_id: plan.transaction_id,
                scene: KernelSceneDto::default(),
            })
            .unwrap();
        assert_eq!(
            reopened.edit_sketch("Sketch2").unwrap().projected_edges,
            expected
        );
        let mut old: serde_json::Value = serde_json::from_str(&model).unwrap();
        old["schema_version"] = 16.into();
        assert!(SketchManager::new()
            .prepare_load_project(old.to_string())
            .is_err());
    }

    #[test]
    fn projection_bad_batch_duplicates_and_reverse_dependency_are_atomic() {
        let (mut manager, source, _) = fixture();
        let before = serde_json::to_value(manager.active_snapshot()).unwrap();
        for sources in [
            vec![],
            vec![source, source],
            vec![
                source,
                SketchCurveRef {
                    entity: EntityId(999),
                    ..source
                },
            ],
        ] {
            assert!(manager
                .project_curves(ProjectCurvesRequest { sources })
                .is_err());
            assert_eq!(
                serde_json::to_value(manager.active_snapshot()).unwrap(),
                before
            );
        }
        manager.end_sketch().unwrap();
        manager.edit_sketch("Sketch1").unwrap();
        let before = serde_json::to_value(manager.active_snapshot()).unwrap();
        assert!(manager
            .project_curves(ProjectCurvesRequest {
                sources: vec![source]
            })
            .is_err());
        assert!(manager
            .project_curves(ProjectCurvesRequest {
                sources: vec![SketchCurveRef {
                    feature: FeatureId(2),
                    entity: EntityId(1)
                }]
            })
            .is_err());
        assert_eq!(
            serde_json::to_value(manager.active_snapshot()).unwrap(),
            before
        );
    }

    #[test]
    fn missing_projection_blocks_profile_replay_and_survives_cold_reopen_for_repair() {
        let (mut manager, source, _) = fixture();
        manager
            .project_curves(ProjectCurvesRequest {
                sources: vec![source],
            })
            .unwrap();
        manager.end_sketch().unwrap();
        let target = manager.finished[1].feature_id;
        assert!(manager
            .profile_catalog_at(2)
            .iter()
            .any(|item| item.feature_id == target));
        manager.edit_sketch("Sketch1").unwrap();
        manager
            .active_mut()
            .unwrap()
            .delete_entity(source.entity)
            .unwrap();
        manager.end_sketch().unwrap();
        assert!(!manager
            .profile_catalog_at(2)
            .iter()
            .any(|item| item.feature_id == target));
        let model = manager.export_project_model().unwrap();
        let mut reopened = SketchManager::new();
        let plan = reopened.prepare_load_project(model).unwrap();
        reopened
            .commit_solid(CommitKernelRequest {
                transaction_id: plan.transaction_id,
                scene: KernelSceneDto::default(),
            })
            .unwrap();
        assert!(reopened
            .edit_sketch("Sketch2")
            .unwrap()
            .projected_edges
            .is_empty());
        assert_eq!(
            reopened.sketch_projections().unwrap()["projections"]
                .as_array()
                .unwrap()
                .len(),
            1
        );
        assert!(reopened.sketch_projections().unwrap()["projections"][0]["error"].is_string());
        assert!(reopened
            .remove_projection(1)
            .unwrap()
            .projected_edges
            .is_empty());
    }

    #[test]
    fn projected_curve_snaps_and_constraints_follow_source_and_fence_removal() {
        let (mut manager, source, end) = fixture();
        let result = manager
            .project_curves(ProjectCurvesRequest {
                sources: vec![source],
            })
            .unwrap();
        let edge = result.projected_edges[0].edge_id;
        manager
            .set_grid_snap(crate::SetGridSnapRequest { enabled: true })
            .unwrap();
        let point = manager
            .add_point(crate::PointRequest {
                position: Vec2::new(3., 22. / 7.),
                coincident_with: None,
                ctrl_held: false,
            })
            .unwrap();
        let attached = point
            .sketch
            .constraints
            .iter()
            .find_map(|constraint| match constraint.constraint {
                Constraint::ReferenceOnEdge {
                    point,
                    edge: actual,
                } if actual == edge => Some(point),
                _ => None,
            })
            .expect("explicit projection must use production curve snapping");
        assert!(manager.remove_projection(1).is_err());
        manager.end_sketch().unwrap();
        manager.edit_sketch("Sketch1").unwrap();
        manager
            .set_grid_snap(crate::SetGridSnapRequest { enabled: false })
            .unwrap();
        manager
            .active_mut()
            .unwrap()
            .move_point(MovePointRequest {
                point_id: end,
                to_raw: Vec2::new(12., 9.),
                ctrl_held: true,
                phase: DragPhase::Single,
            })
            .unwrap();
        manager.end_sketch().unwrap();
        let target = manager
            .finished
            .iter()
            .find(|finished| finished.session.name() == "Sketch2")
            .unwrap();
        let position = target.session.sketch().point_position(attached).unwrap();
        let line = target.session.sketch().projection_edges()[0].clone();
        assert!(line.closest_point(position).unwrap().distance(position) < 1e-7);
        let model = manager.export_project_model().unwrap();
        let mut reopened = SketchManager::new();
        let plan = reopened.prepare_load_project(model).unwrap();
        reopened
            .commit_solid(CommitKernelRequest {
                transaction_id: plan.transaction_id,
                scene: KernelSceneDto::default(),
            })
            .unwrap();
        let dto = reopened.edit_sketch("Sketch2").unwrap();
        assert!(dto.constraints.iter().any(|constraint|matches!(constraint.constraint,Constraint::ReferenceOnEdge{point,edge:actual} if point==attached && actual==edge)));
        assert!(reopened.remove_projection(1).is_err());
    }
}
