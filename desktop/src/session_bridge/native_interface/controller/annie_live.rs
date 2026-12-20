//! Read-only workbench evidence. Never rebuild geometry or read project files on a UI frame.
use super::*;
use limo_cad_occt::measurement::{MeasurementReport, MeasurementSelection, MeasurementTarget};
use workspace::DocumentReceipt;

#[derive(Resource)]
struct LastMeasurement {
    from_show_me: bool,
    receipt: DocumentReceipt,
    targets: Vec<MeasurementSelection>,
    report: MeasurementReport,
    reading: Option<measure::Reading>,
    generation: u64,
}

pub(super) fn measured(
    world: &mut World,
    receipt: DocumentReceipt,
    targets: Vec<MeasurementSelection>,
    report: MeasurementReport,
) {
    if !annie_cloud::enabled(world) {
        return;
    }
    let from_show_me = measure::tracing(world);
    if let ([target], [properties]) = (targets.as_slice(), report.selections.as_slice()) {
        if matches!(target.target, MeasurementTarget::Body) {
            if let Some(size) = properties.size {
                annie_tutor::measured(world, &receipt, target.body_id.0, size);
            }
        } else if let (MeasurementTarget::Edge { edge_id }, Some(radius)) =
            (&target.target, properties.radius)
        {
            if !from_show_me {
                annie_tutor::ladder::measured(world, &receipt, target.body_id.0, *edge_id, radius);
            }
        }
    }
    let generation = world
        .get_resource::<LastMeasurement>()
        .map_or(1, |last| last.generation.wrapping_add(1));
    let reading = measure::reading(world, &receipt);
    world.insert_resource(LastMeasurement {
        reading,
        from_show_me,
        generation,
        receipt,
        targets,
        report,
    });
}

// A new presentation of the same result is not another learner attempt.
pub(super) fn refresh_reading(world: &mut World, receipt: &DocumentReceipt) {
    let Some(reading) = measure::reading(world, receipt) else {
        return;
    };
    if let Some(mut last) = world.get_resource_mut::<LastMeasurement>() {
        if last.receipt == *receipt {
            last.reading = Some(reading);
            last.generation = last.generation.wrapping_add(1);
        }
    }
}

pub(super) fn last_reading<'a>(
    world: &'a World,
    receipt: &DocumentReceipt,
) -> Option<&'a measure::Reading> {
    let last = world.get_resource::<LastMeasurement>()?;
    (last.receipt == *receipt && !last.from_show_me)
        .then_some(last.reading.as_ref())
        .flatten()
}

pub(super) fn clear(world: &mut World) {
    world.remove_resource::<LastMeasurement>();
    world.remove_resource::<section_review::LastCut>();
}

pub(super) fn last_report<'a>(
    world: &'a World,
    receipt: &DocumentReceipt,
) -> Option<(&'a [MeasurementSelection], &'a MeasurementReport)> {
    let last = world.get_resource::<LastMeasurement>()?;
    (last.receipt == *receipt && !last.from_show_me).then_some((&last.targets, &last.report))
}

fn measurement(world: &World, receipt: &DocumentReceipt) -> Option<Value> {
    let last = world.get_resource::<LastMeasurement>()?;
    (last.receipt == *receipt).then(|| {
        let mut m = json!({"targets":last.targets,"report":last.report,"reading":last.reading});
        if last.from_show_me {
            m["from_show_me"] = json!(true);
        }
        m
    })
}

// The viewport revision counts rendering updates independently of CAD edits.
// Only the installed document receipt ties a scene to the engine revision.
pub(super) fn installed(world: &World, receipt: &DocumentReceipt) -> bool {
    world
        .get_resource::<NativeRenderedDocument>()
        .is_some_and(|doc| doc.owner == receipt.owner && doc.revision == receipt.revision)
}

// Selection and tool changes need not advance the engine revision.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Focus {
    settings: Option<crate::app_preferences::Effective>,
    ground_grid: bool,
    bodies: Vec<u64>,
    faces: Vec<u64>,
    edges: Vec<u64>,
    entities: Vec<u64>,
    occurrence: Option<u64>,
    feature: Option<u64>,
    lesson: Option<annie_tutor::Progress>,
    tool: String,
    editor: Option<(feature::SolidFormKind, u64, u64)>,
    preview: bool,
    rejection: Option<u64>,
    measurement_generation: Option<(u64, bool)>,
    print_zone: Option<String>,
    last_measurement: Option<u64>,
    last_cut: Option<u64>,
    sweep_generation: Option<u64>,
}

impl Focus {
    pub(super) fn read(world: &World, receipt: &DocumentReceipt) -> Option<Self> {
        let (document, _, view, _) = native_viewport::interface_view(world);
        if document != receipt.owner.document_id || !installed(world, receipt) {
            return None;
        }
        let editor = feature::editor_focus(world, receipt);
        let tool = if measure::active(world) {
            "measure".into()
        } else if let Some((kind, _, _)) = editor {
            format!("{kind:?}")
        } else if section_review::active(world) {
            "section".into()
        } else if print_intent::active(world) {
            "print".into()
        } else if assembly::active(world) {
            "assembly".into()
        } else {
            match workbench::workspace(world) {
                workbench::Workspace::Solid => format!("{:?}", view.mode).to_lowercase(),
                workbench::Workspace::Drawing => "drawing".into(),
                workbench::Workspace::Cam => "cam".into(),
            }
        };
        Some(Self {
            settings: app_settings::coaching_settings(world),
            ground_grid: !view.hide_ground_grid,
            bodies: view.selected_body_ids.clone(),
            faces: view.selected_face_ids.clone(),
            edges: view.selected_edge_ids.clone(),
            entities: view.selected_sketch_entity_ids.clone(),
            occurrence: view.selected_occurrence_id,
            feature: history::annie_selection(world, receipt),
            lesson: annie_tutor::active(world, &receipt.owner),
            tool,
            editor,
            preview: native_viewport::interface_transient(world),
            rejection: annie::rejection_id(world, receipt),
            measurement_generation: measure::annie_generation(world, receipt),
            print_zone: print_intent::zone_focus(world),
            last_cut: section_review::last_cut(world, receipt).map(|c| c.generation),
            sweep_generation: assembly::sweep(world, &receipt.owner, receipt.revision)
                .map(|s| s.generation),
            last_measurement: world
                .get_resource::<LastMeasurement>()
                .filter(|last| last.receipt == *receipt)
                .map(|last| last.generation),
        })
    }

    pub(super) fn evidence(&self, world: &World, receipt: &DocumentReceipt) -> Value {
        let geometry = native_viewport::interface_geometry(world);
        let ids = |values: &[u64]| values.iter().take(32).copied().collect::<Vec<_>>();
        let mut result = json!({
            "tool":self.tool,"selected_bodies":ids(&self.bodies),"selected_faces":ids(&self.faces),
            "selected_edges":ids(&self.edges),"selected_sketch_entities":ids(&self.entities),
            "selection_truncated":([&self.bodies,&self.faces,&self.edges,&self.entities].iter().any(|v|v.len()>32)),
            "selected_occurrence":self.occurrence,"selected_feature":self.feature,
            "ground_grid_visible":self.ground_grid,
            "history":history::annie_history(world,receipt),
            "last_measurement":measurement(world,receipt),
            "measure":measure::annie_state(world,receipt),
            "lesson":self.lesson.map(|(activity, phase)|json!({"recipe":activity.recipe(),"phase":phase,"help":activity.help_query()})),
            "finished_sketch_count":geometry.finished_sketches.len(),
            "active_sketch":geometry.active_sketch.map(|sketch|json!({
                "entities":sketch.entities.len(),"constraints":sketch.constraints.len(),
                "dof":sketch.dof, "grid_snap":sketch.grid_snap,
                "relations":sketch.constraints.iter().take(24).collect::<Vec<_>>(),
                "relations_truncated":sketch.constraints.len()>24,
                "dimension_count":sketch.dimensions.len(),
                "dimensions":sketch.dimensions.iter().take(12).map(|d|json!({"id":d.constraint_id,"kind":d.kind,"mode":d.mode,"value":d.value,"entities":d.entities.iter().take(4).collect::<Vec<_>>() })).collect::<Vec<_>>()
            })),
        });
        if let Some(panel) = self.editor.and_then(|_| feature::panel(world)) {
            // Only pass numeric inputs, never names, expressions or arbitrary field text.
            let values = panel.fields.iter().filter(|field| field.visible).filter_map(|field| {
                let limo_cad_interface::Field::Text { value, .. } = &field.value else { return None; };
                let number = value.trim().parse::<f64>().ok().filter(|n| n.is_finite())?;
                Some(json!({"field":format!("{:?}",field.field),"input":number,"invalid":field.error.is_some()}))
            }).take(16).collect::<Vec<_>>();
            result["draft"] = json!({"can_apply":panel.can_apply,"busy":panel.busy,"has_error":panel.error.is_some(),"display_length_unit":feature::display_units(world),"numeric_inputs":values});
        }
        if self.preview {
            result["geometry_status"] = json!("preview");
            return result;
        }
        let scene = geometry.scene;
        let selected = |ids: &[u64]| {
            ids.iter()
                .take(32)
                .copied()
                .collect::<std::collections::HashSet<_>>()
        };
        let body_ids = selected(&self.bodies);
        let face_ids = selected(&self.faces);
        let relevant = scene
            .bodies
            .iter()
            .filter(|b| body_ids.is_empty() || body_ids.contains(&b.id.0));
        let bodies = relevant.clone().take(8).map(|body| {
            json!({"id":body.id,"feature":body.feature_id,"face_count":body.faces.len(),"edge_count":body.edges.len()})
        }).collect::<Vec<_>>();
        let cylinders = relevant.flat_map(|body| {
            let face_ids = &face_ids;
            body.faces.iter().filter_map(move |face| {
                if !face_ids.is_empty() && !face_ids.contains(&face.id.0) { return None; }
                let c = face.cylinder.as_ref()?;
                Some(json!({"body":body.id,"face":face.id,"diameter_mm":2.*c.radius,"axis":c.axis,"origin":c.origin}))
            })
        }).take(8).collect::<Vec<_>>();
        result["scene"] = json!({"body_count":scene.bodies.len(),"bodies":bodies,"cylindrical_faces":cylinders,
            "error_count":scene.errors.len(),"first_error_feature":scene.errors.first().map(|e|e.feature_id)});
        result["geometry_status"] = json!("current");
        result
    }
}

pub(super) fn inspect(world: &World, receipt: &DocumentReceipt) -> Value {
    let Some(focus) = Focus::read(world, receipt) else {
        return json!({"status":"refreshing"});
    };
    let mut workbench = focus.evidence(world, receipt);
    // Keep first attempts and audio preferences local to the supervised session.
    workbench["lesson"] = annie_tutor::inspection(world, receipt).unwrap_or(Value::Null);
    // Names and titles come from the same registry used to dispatch MCP calls.
    // These are lookup suggestions. Inspection never executes a modeling command.
    let sketch = !workbench["active_sketch"].is_null();
    let tools: Vec<_> = limo_cad_mcp::coaching_tool_index()
        .filter(|(name, _)| {
            matches!(*name, "cad_project_model" | "cad_interface" | "cad_help")
                || if sketch {
                    matches!(
                        *name,
                        "sketch_add_constraint"
                            | "sketch_add_dimension"
                            | "sketch_edit_dimension"
                            | "sketch_finish"
                    )
                } else {
                    matches!(*name, "solid_scene" | "cad_compare_solids")
                }
        })
        .map(|(name, title)| json!({"name":name,"title":title}))
        .collect();
    json!({"status":"current","document_id":receipt.owner.document_id,"epoch":receipt.owner.epoch,"revision":receipt.revision,
        "length_unit":"mm","workbench":workbench,"related_tools":tools,
        "operation":annie_cloud::last_operation(world,receipt),
        "rejected":focus.rejection.is_some(),"rejection_event":annie::rejection_event(world,receipt),"settings":focus.settings})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn annie_live_focus_follows_selection_without_an_engine_edit() {
        let mut app = native_viewport::interface_scene_fixture();
        let world = app.world_mut();
        let (document_id, _, mut view, _) = native_viewport::interface_view_snapshot(world);
        let receipt = DocumentReceipt {
            owner: DocumentContext {
                window_id: "qa".into(),
                document_id: document_id.clone(),
                epoch: 1,
            },
            revision: 1234,
        };
        assert_eq!(inspect(world, &receipt)["status"], "refreshing");
        world.insert_resource(NativeRenderedDocument {
            owner: receipt.owner.clone(),
            revision: receipt.revision,
            bodies: vec![],
        });
        let prior = Focus::read(world, &receipt).unwrap();
        view.hide_ground_grid = !view.hide_ground_grid;
        native_viewport::apply_interface_view(world, &document_id, None, Some(view.clone()))
            .unwrap();
        let grid = Focus::read(world, &receipt).unwrap();
        assert_ne!(grid, prior);
        annie_tutor::start(
            world,
            &receipt.owner,
            annie_tutor::Activity::for_recipe("annie-select").unwrap(),
        );
        let lesson = Focus::read(world, &receipt).unwrap();
        assert!(lesson.evidence(world, &receipt)["lesson"]
            .get("first_prediction_correct")
            .is_none());
        assert!(inspect(world, &receipt)["workbench"]["lesson"]
            .get("first_prediction_correct")
            .is_some());
        annie_tutor::requested_demo(world, &receipt.owner);
        assert!(lesson.evidence(world, &receipt)["lesson"]
            .get("guided_attempts")
            .is_none());
        assert_eq!(
            inspect(world, &receipt)["workbench"]["lesson"]["guided_attempts"]["support"]
                ["show_me_requested"],
            true
        );
        annie_tutor::finish(world);
        view.selected_face_ids = (1..=34).collect();
        native_viewport::apply_interface_view(world, &document_id, None, Some(view)).unwrap();
        assert_ne!(Focus::read(world, &receipt).unwrap(), grid);
        let state = inspect(world, &receipt);
        assert_eq!(state["revision"], 1234);
        assert_eq!(state["workbench"]["selection_truncated"], true);
        assert_eq!(
            state["workbench"]["selected_faces"]
                .as_array()
                .unwrap()
                .len(),
            32
        );
        let mut next = receipt.clone();
        next.revision += 1;
        assert_eq!(inspect(world, &next), json!({"status":"refreshing"}));
    }
}
