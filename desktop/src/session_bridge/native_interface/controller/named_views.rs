//! One CAD view editor for presentation and printing. Draft previews never
//! change source geometry; saved views use the shared document mutation path.
use super::*;
use crate::session_bridge::parse_engine_envelope;
use limo_cad_core::{PrintBedDto, UnitSystem};
use limo_cad_interface::{ControlInput, Field as ControlField};
use limo_cad_sketch::{
    AssemblyDocumentDto, AssemblySolutionDto, AssemblyTransformDto, NamedViewConfigurationDto,
    NamedViewsDto, ViewCameraDto, ViewOccurrenceOffsetDto, ViewPartOffsetDto,
};
use workspace::DocumentReceipt;

mod panel;
mod parts;
pub(super) use panel::printer_choices;

/// Use the same checked mesh extents in Parts and in the local explanation.
/// The corner of the box need not itself be a point on the solid.
fn checked_bounds(item: &Value) -> Option<[[f64; 3]; 2]> {
    if item["included"] != true {
        return None;
    }
    serde_json::from_value(item.get("mesh_bounds_mm")?.clone()).ok()
}

pub(super) fn mesh_spans(item: &Value) -> Option<[[String; 2]; 3]> {
    let [min, max] = checked_bounds(item)?;
    Some(std::array::from_fn(|i| {
        [min[i], max[i]].map(|mm| {
            let rounded = format!("{mm:.3}");
            match rounded.trim_end_matches('0').trim_end_matches('.') {
                "-0" => "0".to_string(),
                v => v.to_string(),
            }
        })
    }))
}
#[cfg(test)]
mod tests;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Field {
    Saved,
    Name,
    Target,
    Translation(usize),
    Rotation(usize),
    PrintLayout,
    Printer,
    VisibleBody,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Command {
    Field(Field),
    Parts(parts::Action),
    Create,
    Capture,
    Save,
    Rename,
    Delete,
    Recall,
    Discard,
    Reset,
    Preview,
    Back,
    Check,
    ApplyCorrections,
    Scroll(i32),
    Close,
    Info,
    PrintSettings,
}

#[derive(Resource, Default)]
struct State {
    owner: Option<DocumentContext>,
    revision: Option<u64>,
    refresh_pending: bool,
    generation: u64,
    visible: bool,
    views: Vec<NamedViewConfigurationDto>,
    selected: Option<String>,
    original: Option<NamedViewConfigurationDto>,
    draft: Option<NamedViewConfigurationDto>,
    draft_baseline: Option<NamedViewConfigurationDto>,
    target: String,
    placement: Option<assembly::TransformDraft>,
    placement_dirty: bool,
    previewing: bool,
    preview_origin: Option<PreviewOrigin>,
    report: Option<Value>,
    reveal_check: bool,
    parts: Option<parts::Page>,
    parts_room: f32,
    error: Option<String>,
    scroll: usize,
    widgets: chrome::Widgets,
}

struct PreviewOrigin {
    receipt: DocumentReceipt,
    camera: native_viewport::ViewportCamera,
    presentation: native_viewport::ViewportPresentation,
}

#[derive(Resource)]
struct PendingRecall {
    owner: DocumentContext,
    name: String,
    control: Option<(limo_cad_interface::ControlKey, u64)>,
    response: Value,
}

#[derive(Resource)]
struct AppliedRecall {
    owner: DocumentContext,
    name: String,
    revision: u64,
    camera: native_viewport::ViewportCamera,
    hidden_body_ids: Vec<u64>,
    body_poses: Arc<Vec<limo_cad_sketch::BodyPoseDto>>,
    instance_body_poses: Arc<Vec<limo_cad_sketch::InstanceBodyPoseDto>>,
}

/// The native pointer continuation can arrive before the worker finishes.
/// Check only retained control identity here; busy input must not query CAD.
pub(super) fn coalesces_native_double_click(world: &World, action: &NativeInterfaceAction) -> bool {
    matches!(action.control.input, ControlInput::DoubleClick)
        && worker::busy(world)
        && world
            .get_resource::<PendingRecall>()
            .is_some_and(|pending| {
                pending.owner == action.context
                    && pending.control == Some((action.control.key, action.control.binding()))
            })
}

pub(crate) fn active(world: &World) -> bool {
    world.get_resource::<State>().is_some_and(|s| s.visible)
}

/// Parts can change without a document edit. A previous check must not
/// be narrated after a different choice, preview or return to Layout.
pub(super) struct Order<'a> {
    pub stamp: (u64, bool, bool),
    pub view: &'a NamedViewConfigurationDto,
    pub report: Option<&'a Value>,
}
pub(super) fn order<'a>(
    world: &'a World,
    owner: &DocumentContext,
    revision: u64,
) -> Option<Order<'a>> {
    let s = world.get_resource::<State>()?;
    (s.visible
        && s.parts.is_some()
        && s.owner.as_ref() == Some(owner)
        && s.revision == Some(revision)
        && s.error.is_none()
        && s.draft.as_ref().is_some_and(|draft| draft.print_layout)
        && !print_intent::active(world)
        && !assembly::active(world))
    .then_some(Order {
        view: s.draft.as_ref()?,
        stamp: (s.generation, s.report.is_some(), s.previewing),
        report: s.report.as_ref(),
    })
}
pub(super) fn uses_sidebar(world: &World, width: f32, height: f32) -> bool {
    (width < 1060. || height < 680.) && !assembly::active(world) && !print_intent::active(world)
}

pub(crate) fn displays_error(world: &World, message: &str) -> bool {
    !message.is_empty()
        && !print_intent::active(world)
        && world
            .get_resource::<State>()
            .is_some_and(|s| s.visible && s.error.as_deref() == Some(message))
}

pub(crate) fn cancel(
    world: &mut World,
    engine: &AppState,
    bridge: &SessionBridgeState,
    owner: &DocumentContext,
) -> Result<Value, String> {
    bridge.with_native_document_receipt(engine, owner, |revision| {
        let receipt = DocumentReceipt {
            owner: owner.clone(),
            revision,
        };
        if world
            .get_resource::<State>()
            .is_some_and(|s| s.owner.as_ref() == Some(owner) && s.parts.is_some() && s.previewing)
        {
            let restored = restore_preview(world, &receipt)?;
            return Ok(json!({"preview_restored":restored,"draft_retained":true}));
        }
        if let Some(mut state) = world
            .get_resource_mut::<State>()
            .filter(|s| s.owner.as_ref() == Some(owner) && s.parts.is_some())
        {
            state.parts = None;
            state.generation = state.generation.saturating_add(1);
            return Ok(json!({"layout":true,"draft_retained":true}));
        }
        let restored = restore_preview(world, &receipt)?;
        let mut state = world.resource_mut::<State>();
        state.visible = false;
        state.draft = state.original.clone();
        state.draft_baseline = state.original.clone();
        state.placement_dirty = false;
        state.placement = None;
        state.error = None;
        Ok(json!({"cancelled":true,"preview_restored":restored}))
    })
}

fn restore_preview(world: &mut World, receipt: &DocumentReceipt) -> Result<bool, String> {
    let mut state = world
        .get_resource_mut::<State>()
        .ok_or("Open Named Views")?;
    if state.owner.as_ref() != Some(&receipt.owner) {
        return Err("The named view belongs to a different document".into());
    }
    let origin = state
        .preview_origin
        .take()
        .filter(|origin| origin.receipt == *receipt);
    state.previewing = false;
    let restored = origin.is_some();
    if let Some(origin) = origin {
        native_viewport::apply_interface_view(
            world,
            &receipt.owner.document_id,
            Some(origin.camera),
            Some(origin.presentation),
        )?;
    }
    Ok(restored)
}

pub(crate) fn presentation_locked(world: &World) -> bool {
    feature::panel(world).is_some()
        || assembly::joint::active(world)
        || assembly::motion::active(world)
        || assembly::studies::active(world)
}

pub(crate) fn ensure_exportable(world: &World) -> Result<(), String> {
    if world.get_resource::<State>().is_some_and(|s| s.previewing) {
        Err("Choose Back to view to end the preview, or save and activate the view first.".into())
    } else {
        Ok(())
    }
}

/// Source feature forms consume source coordinates, never presentation picks.
pub(crate) fn ensure_source_ready(
    world: &mut World,
    engine: &AppState,
    bridge: &SessionBridgeState,
    owner: &DocumentContext,
) -> Result<(), String> {
    bridge.with_native_document_owner(engine, owner, || Ok(()))?;
    print_intent::ensure_clean(world)?;
    if world.get_resource::<State>().is_some_and(|s| s.previewing) {
        return Err("Save and recall the draft view, or Reset to assembled placement before editing source geometry".into());
    }
    if read_views(engine)?.active.is_some() {
        let (document, _, selection, _) = native_viewport::interface_view(world);
        if document != owner.document_id {
            return Err("The viewport is still changing documents".into());
        }
        let selected_bodies = selection.selected_body_ids.clone();
        let selected_occurrence = selection.selected_occurrence_id;
        let selected_faces = selection.selected_face_ids.clone();
        let selected_edges = selection.selected_edge_ids.clone();
        let selected_origin = selection.selected_origin_plane;
        let selected_datum = selection.selected_datum_plane_id;
        let result =
            bridge
                .apply_native_mutation(engine, owner, "clear_named_view", &json!({}), || Ok(()))?;
        let refreshed = finish_mutation(engine, bridge, world, "clear_named_view", result);
        if let Some(error) = refreshed["render_error"].as_str() {
            return Err(error.into());
        }
        let (_, _, mut presentation, _) = native_viewport::interface_view_snapshot(world);
        presentation.selected_body_ids = selected_bodies;
        presentation.selected_occurrence_id = selected_occurrence;
        presentation.selected_face_ids = selected_faces;
        presentation.selected_edge_ids = selected_edges;
        presentation.selected_origin_plane = selected_origin;
        presentation.selected_datum_plane_id = selected_datum;
        clear_pick_coordinates(&mut presentation);
        native_viewport::apply_interface_view(world, &owner.document_id, None, Some(presentation))?;
    }
    Ok(())
}

/// Retain the preview baseline across print-only edits that preserve its scene.
pub(crate) fn advance_metadata(world: &mut World, owner: &DocumentContext, revision: u64) {
    if let Some(mut state) = world
        .get_resource_mut::<State>()
        .filter(|s| s.owner.as_ref() == Some(owner))
    {
        let previous_revision = state.revision;
        if previous_revision.and_then(|revision| revision.checked_add(1)) != Some(revision) {
            // A print edit cannot acknowledge changes this editor has not read.
            // Reconcile the saved views after the overlay closes, retaining any
            // unfinished draft until it becomes clean.
            state.refresh_pending = true;
            state.preview_origin = None;
            return;
        }
        if let Some(origin) = state.preview_origin.as_mut().filter(|origin| {
            origin.receipt.owner == *owner && Some(origin.receipt.revision) == previous_revision
        }) {
            origin.receipt.revision = revision;
        } else {
            state.preview_origin = None;
        }
        state.revision = Some(revision);
    }
}

pub(crate) fn after_metadata_history(world: &mut World, owner: &DocumentContext, revision: u64) {
    if let Some(mut state) = world.get_resource_mut::<State>().filter(|s| {
        s.owner.as_ref().is_some_and(|previous| {
            previous.window_id == owner.window_id && previous.document_id == owner.document_id
        }) && !s.previewing
    }) {
        state.preview_origin = None;
        state.owner = Some(owner.clone());
        state.revision = Some(revision);
        // Metadata history preserves saved views, including external edits the
        // covered editor may not have read before this owner was replaced.
        state.refresh_pending = true;
        state.generation = state.generation.saturating_add(1);
    }
}

fn read_views(engine: &AppState) -> Result<NamedViewsDto, String> {
    serde_json::from_value(parse_engine_envelope(
        engine.engine_call("named_views", ""),
    )?)
    .map_err(|e| e.to_string())
}
fn read_assembly(engine: &AppState) -> Result<AssemblyDocumentDto, String> {
    serde_json::from_value(parse_engine_envelope(
        engine.engine_call("assembly_document", ""),
    )?)
    .map_err(|e| e.to_string())
}

pub(super) fn issue_message(engine: &AppState, issue: &Value) -> Result<String, String> {
    let mut message = issue["message"].as_str().unwrap_or("").to_string();
    if let Some(ids) = issue["occurrence_ids"]
        .as_array()
        .filter(|ids| !ids.is_empty())
    {
        let names: Vec<_> = engine.with_assembly(|assembly| {
            ids.iter()
                .filter_map(Value::as_u64)
                .map(|id| {
                    assembly
                        .component_structure
                        .occurrences
                        .iter()
                        .find(|o| o.id.0 == id)
                        .map(|o| format!("{} (occurrence {id})", o.name))
                        .unwrap_or_else(|| format!("Occurrence {id}"))
                })
                .collect()
        });
        // The mesh diagnostic may already include the exact occurrence.
        // Still identify a renamed instance if it differs from the body.
        let missing: Vec<_> = names
            .iter()
            .filter(|name| !message.starts_with(name.as_str()))
            .map(String::as_str)
            .collect();
        if !missing.is_empty() {
            message.push_str(" — ");
            message.push_str(&missing.join(", "));
        }
    }
    Ok(message)
}

fn capture(
    world: &World,
    engine: &AppState,
    name: String,
) -> Result<NamedViewConfigurationDto, String> {
    let scene = engine.solid_scene_snapshot();
    capture_with_body_ids(
        world,
        engine,
        name,
        scene.bodies.iter().map(|body| body.id.0),
    )
}

fn capture_with_body_ids(
    world: &World,
    engine: &AppState,
    name: String,
    body_ids: impl Iterator<Item = u64>,
) -> Result<NamedViewConfigurationDto, String> {
    let (document, camera, presentation, _) = native_viewport::interface_view(world);
    if document != engine.active_project_session_id() {
        return Err("The viewport is still changing documents".into());
    }
    let saved = read_views(engine)?;
    let current = world
        .get_resource::<State>()
        .filter(|s| {
            s.previewing
                && s.owner
                    .as_ref()
                    .is_some_and(|owner| owner.document_id == document)
        })
        .and_then(|s| s.draft.clone())
        .or_else(|| {
            saved
                .active
                .as_ref()
                .and_then(|name| saved.views.iter().find(|v| &v.name == name))
                .cloned()
        });
    Ok(NamedViewConfigurationDto {
        id: None,
        name,
        camera: ViewCameraDto {
            position: camera.position.map(f64::from),
            target: camera.target.map(f64::from),
            up: camera.up.map(f64::from),
        },
        visible_body_ids: body_ids
            .filter(|id| !presentation.hidden_body_ids.contains(id))
            .collect(),
        copy_selections: current
            .as_ref()
            .map(|v| v.copy_selections.clone())
            .unwrap_or_default(),
        part_offsets: current
            .as_ref()
            .map(|v| v.part_offsets.clone())
            .unwrap_or_default(),
        occurrence_offsets: current
            .as_ref()
            .map(|v| v.occurrence_offsets.clone())
            .unwrap_or_default(),
        print_layout: false,
        print_bed: current.map(|v| v.print_bed).unwrap_or_default(),
    })
}

pub(super) fn inspect(
    world: &World,
    engine: &AppState,
    body_ids: impl Iterator<Item = u64>,
) -> Result<Value, String> {
    let view = capture_with_body_ids(world, engine, String::new(), body_ids)?;
    let saved = read_views(engine)?;
    let workspace = workbench::workspace(world);
    let camera = if workspace == workbench::Workspace::Drawing {
        Value::Null
    } else {
        serde_json::to_value(view.camera).map_err(|error| error.to_string())?
    };
    Ok(json!({
        "camera":camera,
        "visible_body_ids":view.visible_body_ids,
        "copy_selections":view.copy_selections,
        "part_offsets":view.part_offsets,
        "occurrence_offsets":view.occurrence_offsets,
        "active_named_view":saved.active,
        "mode":match workspace {
            workbench::Workspace::Solid => match native_viewport::interface_navigation_source(world).1.mode {
                native_viewport::ViewportMode::Solid => "solid",
                native_viewport::ViewportMode::PickPlane => "pick_plane",
                native_viewport::ViewportMode::Sketch => "sketch",
            },
            workbench::Workspace::Drawing => "drawing",
            workbench::Workspace::Cam => "cam",
        }
    }))
}

fn select(state: &mut State, view: NamedViewConfigurationDto, saved: bool) {
    state.selected = saved.then(|| view.name.clone());
    state.original = saved.then(|| view.clone());
    state.draft_baseline = Some(view.clone());
    state.draft = Some(view);
    state.placement = None;
    state.target.clear();
    state.placement_dirty = false;
    state.report = None;
    state.error = None;
    state.refresh_pending = false;
    state.scroll = 0;
    state.parts = None;
    state.reveal_check = false;
    state.generation = state.generation.saturating_add(1);
}

fn has_unsaved_changes(state: &State) -> bool {
    state.previewing || state.placement_dirty || state.draft != state.draft_baseline
}

fn ensure_switchable(world: &mut World, owner: &DocumentContext) -> Result<(), String> {
    if world
        .get_resource::<State>()
        .is_some_and(|state| state.owner.as_ref() == Some(owner) && has_unsaved_changes(state))
    {
        let message =
            native_viewport::localization::translate(world, "namedViews.finishEdits").to_owned();
        let mut state = world.resource_mut::<State>();
        state.visible = true;
        state.error = Some(message.clone());
        return Err(message);
    }
    Ok(())
}

/// Browser rows and the editor share one ordered, owner-fenced recall operation.
/// There is no per-frame engine query or alternate camera/visibility path.
pub(crate) fn activate(
    world: &mut World,
    engine: &AppState,
    bridge: &SessionBridgeState,
    owner: &DocumentContext,
    name: &str,
) -> Result<Value, String> {
    let receipt = bridge.native_document_receipt(engine, owner)?;
    if worker::busy(world) {
        if let Some(pending) = world
            .get_resource::<PendingRecall>()
            .filter(|pending| &pending.owner == owner && pending.name == name)
        {
            return Ok(pending.response.clone());
        }
    }
    if presentation_locked(world) || crate::native_editor::active(engine)?.is_some() {
        return Err(
            native_viewport::localization::translate(world, "namedViews.finishOperation").into(),
        );
    }
    ensure_switchable(world, owner)?;
    let (document, camera, presentation, _) = native_viewport::interface_view(world);
    let applied_revision = world
        .get_resource::<AppliedRecall>()
        .filter(|applied| {
            &applied.owner == owner
                && applied.name == name
                && document == owner.document_id
                && applied.camera == camera
                // CAM and presentation tools can change these without an
                // engine revision or camera change.
                && applied.hidden_body_ids == presentation.hidden_body_ids
                && applied.body_poses == presentation.body_poses
                && applied.instance_body_poses == presentation.instance_body_poses
        })
        .map(|applied| applied.revision);
    if let Some(applied_revision) = applied_revision {
        let unchanged = bridge.with_native_document_receipt(engine, owner, |revision| {
            if revision != applied_revision {
                return Ok(false);
            }
            refresh_recalled_editor(world, engine, owner, revision, name)?;
            Ok(true)
        })?;
        if unchanged {
            return Ok(json!({"already_active":true}));
        }
    }
    let name = name.to_owned();
    let editor = world
        .get_resource::<State>()
        .filter(|state| state.owner.as_ref() == Some(owner))
        .map(|state| (state.generation, state.draft.clone()));
    let pending_owner = owner.clone();
    let pending_name = name.clone();
    let control = world
        .get_resource::<worker::ActiveControl>()
        .map(|action| (action.0.control.key, action.0.control.binding()));
    let response = worker::enqueue_operation(
        world,
        receipt.owner,
        receipt.revision,
        "recall_named_view".into(),
        json!({"name":name}),
        move |world, services, result| {
            world.remove_resource::<PendingRecall>();
            let result = result?;
            let owner = result.context.clone();
            let recalled_revision = result.engine_revision;
            let value = finish_mutation(
                &services.engine,
                &services.bridge,
                world,
                "recall_named_view",
                result,
            );
            if value["render_error"].is_null()
                && world.get_resource::<State>().is_some_and(|state| {
                    state.owner.as_ref() == Some(&owner)
                        && editor.as_ref().is_some_and(|(generation, draft)| {
                            state.generation == *generation && state.draft == *draft
                        })
                        && !has_unsaved_changes(state)
                })
            {
                services.bridge.with_native_document_receipt(
                    &services.engine,
                    &owner,
                    |revision| {
                        if revision != recalled_revision {
                            return Ok(());
                        }
                        refresh_recalled_editor(world, &services.engine, &owner, revision, &name)
                    },
                )?;
            }
            if value["render_error"].is_null() && value["publication_error"].is_null() {
                let (_, camera, presentation, _) = native_viewport::interface_view(world);
                let applied = AppliedRecall {
                    owner,
                    name,
                    revision: recalled_revision,
                    camera,
                    hidden_body_ids: presentation.hidden_body_ids.clone(),
                    body_poses: presentation.body_poses.clone(),
                    instance_body_poses: presentation.instance_body_poses.clone(),
                };
                world.insert_resource(applied);
            }
            Ok(value)
        },
    )?;
    world.insert_resource(PendingRecall {
        owner: pending_owner,
        name: pending_name,
        control,
        response: response.clone(),
    });
    Ok(response)
}

/// Caller holds the matching document receipt. Hidden editors need the fresh
/// list too, but no editor is opened and no dirty draft is replaced.
fn refresh_recalled_editor(
    world: &mut World,
    engine: &AppState,
    owner: &DocumentContext,
    revision: u64,
    name: &str,
) -> Result<(), String> {
    if world
        .get_resource::<State>()
        .is_none_or(|state| state.owner.as_ref() != Some(owner) || has_unsaved_changes(state))
    {
        return Ok(());
    }
    let views = read_views(engine)?;
    let mut state = world.resource_mut::<State>();
    if let Some(view) = views.views.iter().find(|view| view.name == name).cloned() {
        select(&mut state, view, true);
    }
    state.views = views.views;
    state.revision = Some(revision);
    Ok(())
}

pub(crate) fn open(
    world: &mut World,
    engine: &AppState,
    owner: &DocumentContext,
    name: Option<&str>,
) -> Result<Value, String> {
    if feature::panel(world).is_some() || assembly::joint::active(world) {
        return Err(
            "Apply or cancel the source feature or joint editor before editing named views".into(),
        );
    }
    if assembly::motion::active(world) || assembly::studies::active(world) {
        return Err("Stop and close the motion or study editor before editing named views".into());
    }
    if crate::native_editor::active(engine)?.is_some() {
        return Err("Finish the sketch before editing named views".into());
    }
    world.init_resource::<State>();
    if let Some(mut state) = world.get_resource_mut::<State>().filter(|state| {
        state.owner.as_ref() == Some(owner)
            && state.draft.is_some()
            && has_unsaved_changes(state)
            && (name.is_none() || name == state.selected.as_deref())
    }) {
        state.visible = true;
        return Ok(json!({"named_views_visible":true}));
    }
    ensure_switchable(world, owner)?;
    let views = read_views(engine)?;
    let selected = name
        .or(views.active.as_deref())
        .and_then(|name| views.views.iter().find(|v| v.name == name))
        .cloned();
    let mut view = if let Some(view) = selected.clone() {
        view
    } else {
        capture(world, engine, "View 1".into())?
    };
    if selected.is_none() {
        let mut index = 1;
        while views.views.iter().any(|v| v.name == view.name) {
            index += 1;
            view.name = format!("View {index}");
        }
    }
    let mut state = world.resource_mut::<State>();
    if state.owner.as_ref() != Some(owner) {
        state.preview_origin = None;
        state.previewing = false;
        state.revision = None;
    }
    state.owner = Some(owner.clone());
    state.views = views.views;
    state.visible = true;
    select(&mut state, view, selected.is_some());
    Ok(json!({"named_views_visible":true}))
}

fn target_pose(view: &NamedViewConfigurationDto, target: &str) -> AssemblyTransformDto {
    if let Some(id) = target
        .strip_prefix("occurrence:")
        .and_then(|v| v.parse::<u64>().ok())
    {
        if let Some(offset) = view
            .occurrence_offsets
            .iter()
            .find(|o| o.occurrence_id.0 == id)
        {
            return AssemblyTransformDto {
                translation: offset.translation,
                rotation: offset.rotation,
            };
        }
    } else if let Some(id) = target
        .strip_prefix("body:")
        .and_then(|v| v.parse::<u64>().ok())
    {
        if let Some(offset) = view.part_offsets.iter().find(|o| o.body_id == id) {
            return AssemblyTransformDto {
                translation: offset.translation,
                ..default()
            };
        }
    }
    AssemblyTransformDto::default()
}

fn apply_placement(state: &mut State, units: UnitSystem) -> Result<(), String> {
    if !state.placement_dirty {
        return Ok(());
    }
    let pose = state
        .placement
        .as_ref()
        .ok_or("Choose a CAD occurrence or body")?
        .value(units)?;
    let view = state
        .draft
        .as_mut()
        .ok_or("Create or select a named view")?;
    if let Some(id) = state
        .target
        .strip_prefix("occurrence:")
        .and_then(|v| v.parse::<u64>().ok())
    {
        view.occurrence_offsets.retain(|o| o.occurrence_id.0 != id);
        view.occurrence_offsets.push(ViewOccurrenceOffsetDto {
            occurrence_id: limo_cad_sketch::OccurrenceId(id),
            translation: pose.translation,
            rotation: pose.rotation,
        });
    } else if let Some(id) = state
        .target
        .strip_prefix("body:")
        .and_then(|v| v.parse::<u64>().ok())
    {
        view.part_offsets.retain(|o| o.body_id != id);
        view.part_offsets.push(ViewPartOffsetDto {
            body_id: id,
            translation: pose.translation,
        });
    } else {
        return Err("Choose a CAD occurrence or body".into());
    }
    state.placement_dirty = false;
    state.report = None;
    Ok(())
}

fn apply_corrections(view: &mut NamedViewConfigurationDto, report: &Value) -> Result<(), String> {
    if report["proposal_fits"] != true {
        return Err("The proposed arrangement does not fit the selected bed".into());
    }
    let translations: Vec<limo_cad_export::LayoutTranslation> =
        serde_json::from_value(report["proposed_translations"].clone())
            .map_err(|e| e.to_string())?;
    if translations.is_empty() {
        return Err("No layout corrections are needed".into());
    }
    for proposed in translations {
        if let Some(offset) = view
            .occurrence_offsets
            .iter_mut()
            .find(|o| o.occurrence_id.0 == proposed.occurrence_id)
        {
            for axis in 0..3 {
                offset.translation[axis] += proposed.translation[axis];
            }
        } else {
            view.occurrence_offsets.push(ViewOccurrenceOffsetDto {
                occurrence_id: limo_cad_sketch::OccurrenceId(proposed.occurrence_id),
                translation: proposed.translation,
                rotation: [0., 0., 0., 1.],
            });
        }
    }
    Ok(())
}

fn apply_preview(
    world: &mut World,
    engine: &AppState,
    receipt: &DocumentReceipt,
    view: &NamedViewConfigurationDto,
    solution: AssemblySolutionDto,
) -> Result<(), String> {
    let (document, mut camera, mut presentation, _) =
        native_viewport::interface_view_snapshot(world);
    if document != receipt.owner.document_id {
        return Err("The viewport is still changing documents".into());
    }
    let origin = world
        .resource::<State>()
        .preview_origin
        .as_ref()
        .is_none_or(|origin| &origin.receipt != receipt)
        .then(|| PreviewOrigin {
            receipt: receipt.clone(),
            camera,
            presentation: presentation.clone(),
        });
    presentation.body_poses = solution.body_poses.into();
    presentation.instance_body_poses = solution.instance_body_poses.into();
    presentation.hidden_body_ids = engine
        .solid_scene_snapshot()
        .bodies
        .iter()
        .filter(|b| !view.visible_body_ids.contains(&b.id.0))
        .map(|b| b.id.0)
        .collect();
    // A visible source sketch can look exactly like a body that was left
    // off the plate. The preview origin above retains the real visibility.
    if view.print_layout || world.resource::<State>().parts.is_some() {
        (
            presentation.hidden_sketch_names,
            presentation.hidden_datum_plane_ids,
        ) = workbench::reference_geometry(engine);
    }
    clear_pick_coordinates(&mut presentation);
    camera.position = view.camera.position.map(|v| v as f32);
    camera.target = view.camera.target.map(|v| v as f32);
    camera.up = view.camera.up.map(|v| v as f32);
    let current = world.resource::<State>();
    if let Some(report) = current.report.as_ref().filter(|_| current.parts.is_some()) {
        let boxes = report["instances"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(checked_bounds);
        camera = view::fit_placements(
            boxes,
            camera,
            native_viewport::interface_view(world).3,
            current.parts_room,
        )?;
    }
    native_viewport::apply_interface_view(world, &document, Some(camera), Some(presentation))?;
    let mut state = world.resource_mut::<State>();
    if let Some(origin) = origin {
        state.preview_origin = Some(origin);
    }
    state.previewing = true;
    Ok(())
}

pub(super) fn clear_pick_coordinates(presentation: &mut native_viewport::ViewportPresentation) {
    presentation.selected_surface_point = None;
    presentation.hovered_surface_point = None;
    presentation.sketch_point_support_plane = None;
    presentation.selected_sketch_points.clear();
    presentation.hovered_sketch_point = None;
}

pub(crate) fn after_mutation(
    world: &mut World,
    operation: &str,
    result: &Value,
) -> Result<(), String> {
    // Attached MCP operations arrive as an applied inbox receipt. The engine
    // updates visibility and poses, but its camera still needs the same native
    // presentation update as a Recall activated in the Named Views editor.
    let (operation, result) = if operation == "inbox" && result["applied"] == true {
        match (result["name"].as_str(), result.get("result")) {
            (Some(operation), Some(result)) => (operation, result),
            _ => (operation, result),
        }
    } else {
        (operation, result)
    };
    let was_previewing = world.get_resource::<State>().is_some_and(|s| s.previewing);
    if let Some(mut state) = world.get_resource_mut::<State>() {
        state.previewing = false;
        state.preview_origin = None;
    }
    let (document, mut camera, mut presentation, _) =
        native_viewport::interface_view_snapshot(world);
    if was_previewing
        || matches!(
            operation,
            "recall_named_view"
                | "clear_named_view"
                | "upsert_named_view"
                | "set_named_views"
                | "rename_named_view"
                | "delete_named_view"
        )
    {
        clear_pick_coordinates(&mut presentation);
    }
    if operation == "recall_named_view" {
        if let Some(view) = result.get("view") {
            let view: NamedViewConfigurationDto =
                serde_json::from_value(view.clone()).map_err(|e| e.to_string())?;
            camera.position = view.camera.position.map(|v| v as f32);
            camera.target = view.camera.target.map(|v| v as f32);
            camera.up = view.camera.up.map(|v| v as f32);
        }
    }
    native_viewport::apply_interface_view(world, &document, Some(camera), Some(presentation))?;
    Ok(())
}

fn saved_action_error(state: &State, command: &Command) -> Option<&'static str> {
    let message = match command {
        Command::Recall => "Save this draft or select a saved view before recalling it",
        Command::Rename => "Save this draft or select a saved view before renaming it",
        Command::Delete => "Save this draft or select a saved view before deleting it",
        _ => return None,
    };
    let saved = state.draft.is_some()
        && state.selected.as_ref().is_some_and(|name| {
            state
                .original
                .as_ref()
                .is_some_and(|view| &view.name == name)
                && state.views.iter().any(|view| &view.name == name)
        });
    (!saved).then_some(message)
}

pub(crate) fn reduce(
    world: &mut World,
    handle: &NativeInterfaceHandle,
    engine: &AppState,
    bridge: &SessionBridgeState,
    action: &NativeInterfaceAction,
    generation: u64,
    command: &Command,
) -> Result<Value, String> {
    let result = reduce_inner(world, handle, engine, bridge, action, generation, command);
    if let Err(error) = &result {
        if let Some(mut state) = world.get_resource_mut::<State>().filter(|state| {
            state.visible
                && state.owner.as_ref() == Some(&action.context)
                && state.generation == generation
        }) {
            state.error = Some(error.clone());
        }
    }
    result
}

fn reduce_inner(
    world: &mut World,
    handle: &NativeInterfaceHandle,
    engine: &AppState,
    bridge: &SessionBridgeState,
    action: &NativeInterfaceAction,
    generation: u64,
    command: &Command,
) -> Result<Value, String> {
    let receipt = bridge.native_document_receipt(engine, &action.context)?;
    handle.validate_action(action)?;
    if matches!(
        command,
        Command::Recall
            | Command::Discard
            | Command::Preview
            | Command::Back
            | Command::Save
            | Command::Rename
            | Command::Delete
            | Command::Reset
    ) && presentation_locked(world)
    {
        return Err(
            "Apply or cancel the source feature or joint editor before changing its presentation"
                .into(),
        );
    }
    let state = world.get_resource::<State>().ok_or("Open Named Views")?;
    if !state.visible
        || state.owner.as_ref() != Some(&action.context)
        || state.generation != generation
    {
        return Err("The named-view controls have changed".into());
    }
    let units = engine.document_units();
    if let Command::Field(field) = command {
        if matches!(&action.control.input, ControlInput::Key(k) if k == &limo_cad_interface::KeyChord::plain("Enter"))
            && panel::choices(state, engine, *field)?.is_none()
        {
            return reduce_inner(
                world,
                handle,
                engine,
                bridge,
                action,
                generation,
                &Command::Save,
            );
        }
        let value = if let ControlInput::SetValue(value) = &action.control.input {
            value.clone()
        } else if let Some(options) = panel::choices(state, engine, *field)? {
            workbench::cam::choose(
                &options,
                &panel::field_text(state, *field),
                &action.control.input,
            )?
        } else if matches!(action.control.input, ControlInput::Key(_))
            || super::super::is_activation(&action.control.input)
        {
            return Ok(json!({"focused":true}));
        } else {
            return Err("Enter a named-view value".into());
        };
        return edit(world, engine, *field, &value, units).map(|_| json!({"handled":true}));
    }
    if !super::super::is_activation(&action.control.input) {
        return Err("Activate a named-view control".into());
    }
    if let Some(error) = saved_action_error(state, command) {
        return Err(error.into());
    }
    match command {
        Command::Back => {
            return bridge.with_native_document_receipt(engine, &action.context, |revision| {
                let state = world.resource::<State>();
                if !state.previewing
                    || state.preview_origin.as_ref().is_none_or(|p| {
                        p.receipt.owner != action.context || p.receipt.revision != revision
                    })
                {
                    return Err("This preview has ended. Preview the current draft again.".into());
                }
                restore_preview(
                    world,
                    &DocumentReceipt {
                        owner: action.context.clone(),
                        revision,
                    },
                )?;
                world.resource_mut::<State>().error = None;
                Ok(json!({"preview_restored":true,"draft_retained":true}))
            });
        }
        Command::Close => {
            if world.resource::<State>().previewing {
                return Err(
                    "Choose Back to view to keep editing, or Discard edits to start over.".into(),
                );
            }
            world.resource_mut::<State>().visible = false;
            return Ok(json!({"closed":true}));
        }
        Command::Parts(choice) => {
            if state.revision != Some(receipt.revision) {
                return Err("The document changed. Reopen the parts list.".into());
            }
            parts::choose(&mut world.resource_mut::<State>(), engine, *choice)?;
            return Ok(json!({"draft":true}));
        }
        Command::Info => return Ok(json!({"read_only":true})),
        Command::PrintSettings => {
            let body = world
                .resource::<State>()
                .target
                .strip_prefix("body:")
                .and_then(|id| id.parse().ok());
            return print_intent::open(world, engine, &receipt.owner, body);
        }
        Command::Scroll(delta) => {
            let mut state = world.resource_mut::<State>();
            state.scroll = state.scroll.saturating_add_signed(*delta as isize);
            return Ok(json!({"handled":true}));
        }
        Command::Create => {
            return open(world, engine, &action.context, Some(""));
        }
        Command::Discard => {
            return bridge.with_native_document_receipt(engine, &action.context, |revision| {
                let baseline = world
                    .resource::<State>()
                    .draft_baseline
                    .clone()
                    .ok_or("Create a named view")?;
                let saved = world.resource::<State>().selected.is_some();
                restore_preview(
                    world,
                    &DocumentReceipt {
                        owner: action.context.clone(),
                        revision,
                    },
                )?;
                let mut state = world.resource_mut::<State>();
                select(&mut state, baseline, saved);
                // An external update may have been observed while the draft
                // was protected. Reconcile it now that the draft is clean.
                state.revision = None;
                Ok(json!({"discarded":true}))
            });
        }
        Command::Recall => {
            let name = state.selected.clone().ok_or("Select a saved view")?;
            return activate(world, engine, bridge, &action.context, &name);
        }
        Command::Capture => {
            let name = world
                .resource::<State>()
                .draft
                .as_ref()
                .ok_or("Create a named view")?
                .name
                .clone();
            let current = capture(world, engine, name)?;
            let mut state = world.resource_mut::<State>();
            let draft = state.draft.as_mut().unwrap();
            draft.camera = current.camera;
            draft.visible_body_ids = current.visible_body_ids;
            draft.copy_selections = current.copy_selections;
            state.error = None;
            state.report = None;
            return Ok(json!({"captured":true}));
        }
        _ => {}
    }
    let operation;
    let arguments;
    {
        let mut state = world.resource_mut::<State>();
        if matches!(
            command,
            Command::Save | Command::Preview | Command::Check | Command::ApplyCorrections
        ) {
            apply_placement(&mut state, units)?;
        }
        state.error = None;
        match command {
            Command::Check | Command::Preview => {
                let draft = state.draft.clone().ok_or("Create a named view")?;
                let checking = matches!(command, Command::Check);
                let args = if checking {
                    json!({"view":draft})
                } else {
                    serde_json::to_value(&draft).map_err(|e| e.to_string())?
                };

                let owner = receipt.owner.clone();
                let revision = receipt.revision;
                return worker::enqueue_query(
                    world,
                    receipt.owner,
                    revision,
                    if checking {
                        "print_layout_check"
                    } else {
                        "named_view_resolve"
                    }
                    .into(),
                    args,
                    move |world, services, result| {
                        services.bridge.with_native_document_receipt(
                            &services.engine,
                            &owner,
                            |current| {
                                let state = world
                                    .get_resource::<State>()
                                    .ok_or("Named view editor closed")?;
                                if current != revision
                                    || !state.visible
                                    || state.owner.as_ref() != Some(&owner)
                                    || state.generation != generation
                                    || state.draft.as_ref() != Some(&draft)
                                {
                                    return Err(
                                        "The named view changed; run the preview or check again"
                                            .into(),
                                    );
                                }
                                let value = match result {
                                    Ok(result) => result.value,
                                    Err(error) => {
                                        world.resource_mut::<State>().error = Some(error.clone());
                                        return Err(error);
                                    }
                                };
                                if checking {
                                    let mut state = world.resource_mut::<State>();
                                    state.report = Some(value.clone());
                                    state.reveal_check = true;
                                    Ok(json!({"checked":true,"report":value}))
                                } else {
                                    apply_preview(
                                        world,
                                        &services.engine,
                                        &DocumentReceipt {
                                            owner: owner.clone(),
                                            revision: current,
                                        },
                                        &draft,
                                        serde_json::from_value(value).map_err(|e| e.to_string())?,
                                    )?;
                                    Ok(json!({"previewed":true,"saved":false}))
                                }
                            },
                        )
                    },
                );
            }
            Command::ApplyCorrections => {
                let report = state.report.clone().ok_or("Check the layout first")?;
                apply_corrections(state.draft.as_mut().ok_or("Create a named view")?, &report)?;
                state.placement = None;
                state.target.clear();
                state.report = None;
                state.reveal_check = true;
                return Ok(json!({"corrected_draft":true}));
            }
            Command::Save => {
                let draft = state.draft.as_ref().ok_or("Create a named view")?;
                if state
                    .selected
                    .as_ref()
                    .is_some_and(|name| name != &draft.name)
                {
                    return Err(
                        "Use Rename saved view for a name change. To keep both, start a new view."
                            .into(),
                    );
                }
                if state.selected.is_none() && state.views.iter().any(|v| v.name == draft.name) {
                    return Err("Name taken. Enter a different view name or discard edits and select the saved view.".into());
                }
                operation = "upsert_named_view";
                arguments = serde_json::to_value(draft).map_err(|e| e.to_string())?;
            }
            Command::Rename => {
                let name = state
                    .selected
                    .as_ref()
                    .ok_or("Select a saved view to rename")?;
                let draft = state.draft.as_ref().unwrap();
                let mut original = state.original.clone().unwrap();
                original.name = draft.name.clone();
                if state.placement_dirty || original != *draft {
                    return Err("Save other layout edits before renaming".into());
                }
                operation = "rename_named_view";
                arguments = json!({"name":name,"new_name":draft.name});
            }
            Command::Delete => {
                operation = "delete_named_view";
                arguments =
                    json!({"name":state.selected.as_ref().ok_or("Select a saved view to delete")?});
            }
            Command::Reset => {
                operation = "clear_named_view";
                arguments = json!({});
            }
            _ => unreachable!(),
        }
    }
    let saved_name = match operation {
        "upsert_named_view" => arguments["name"].as_str().map(str::to_string),
        "rename_named_view" => arguments["new_name"].as_str().map(str::to_string),
        _ => None,
    };
    let submitted_draft = world.resource::<State>().draft.clone();
    worker::enqueue_operation(
        world,
        receipt.owner,
        receipt.revision,
        operation.into(),
        arguments,
        move |world, services, result| {
            if let Ok(result) = &result {
                let stored = saved_name.as_ref().and_then(|name| {
                    serde_json::from_value::<NamedViewsDto>(result.value.clone())
                        .ok()?
                        .views
                        .into_iter()
                        .find(|view| &view.name == name)
                });
                if let Some(mut state) = world.get_resource_mut::<State>().filter(|state| {
                    state.owner.as_ref() == Some(&result.context) && state.generation == generation
                }) {
                    if let Some(name) = saved_name {
                        if let (Some(draft), Some(stored)) = (submitted_draft, stored) {
                            if state.draft.as_ref() == Some(&draft) && !state.placement_dirty {
                                select(&mut state, stored, true);
                            } else {
                                // A successful save acknowledges the submitted
                                // baseline, not edits made while it was pending.
                                if let Some(current) = state.draft.as_mut() {
                                    if current.id == draft.id {
                                        current.id = stored.id.clone();
                                    }
                                    // Match the engine's canonical ordering
                                    // without replacing edits made during Save.
                                    current.visible_body_ids.sort_unstable();
                                    current.visible_body_ids.dedup();
                                    current.part_offsets.sort_by_key(|offset| offset.body_id);
                                    current
                                        .occurrence_offsets
                                        .sort_by_key(|offset| offset.occurrence_id.0);
                                }
                                state.selected = Some(name);
                                state.original = Some(stored.clone());
                                state.draft_baseline = Some(stored);
                            }
                        }
                    }
                    if operation == "delete_named_view" {
                        state.selected = None;
                        state.original = None;
                        state.draft = None;
                        state.draft_baseline = None;
                        state.placement = None;
                        state.placement_dirty = false;
                        state.target.clear();
                        state.report = None;
                    }
                }
            }
            Ok(finish_mutation(
                &services.engine,
                &services.bridge,
                world,
                operation,
                result?,
            ))
        },
    )
}

fn edit(
    world: &mut World,
    engine: &AppState,
    field: Field,
    value: &str,
    units: UnitSystem,
) -> Result<(), String> {
    if field == Field::Saved {
        let state = world.resource::<State>();
        if state.selected.as_deref() == Some(value) {
            return Ok(());
        }
        let owner = state.owner.clone().ok_or("Open Named Views")?;
        ensure_switchable(world, &owner)?;
    }
    let mut state = world.resource_mut::<State>();
    state.error = None;
    match field {
        Field::Saved => {
            let view = state
                .views
                .iter()
                .find(|v| v.name == value)
                .cloned()
                .ok_or("Choose a saved named view")?;
            select(&mut state, view, true);
        }
        Field::Name => state.draft.as_mut().ok_or("Create a named view")?.name = value.into(),
        Field::Target => {
            apply_placement(&mut state, units)?;
            let options = panel::choices(&state, engine, Field::Target)?.unwrap();
            if !options.iter().any(|o| o.value == value) {
                return Err("Choose a CAD occurrence or body".into());
            }
            let pose = target_pose(state.draft.as_ref().ok_or("Create a named view")?, value);
            state.placement = Some(assembly::TransformDraft::new(pose, units));
            state.target = value.into();
        }
        Field::Translation(axis) | Field::Rotation(axis) => {
            if axis >= 3 {
                return Err("Unknown placement axis".into());
            }
            if matches!(field, Field::Rotation(_)) && state.target.starts_with("body:") {
                return Err("Choose a CAD occurrence to rotate a part".into());
            }
            let placement = state
                .placement
                .as_mut()
                .ok_or("Choose a CAD occurrence or body")?;
            if matches!(field, Field::Translation(_)) {
                placement.translation[axis].set_text(value.into());
            } else {
                placement.rotation[axis].set_text(value.into());
                placement.exact_rotation = None;
            }
            state.placement_dirty = true;
        }
        Field::PrintLayout => {
            let v = match value {
                "true" => true,
                "false" => false,
                _ => return Err("Choose presentation or print layout".into()),
            };
            state
                .draft
                .as_mut()
                .ok_or("Create a named view")?
                .print_layout = v;
        }
        Field::Printer => {
            let bed = panel::printer_choices()
                .into_iter()
                .find(|(key, _, _)| key == value)
                .map(|(_, _, bed)| bed)
                .ok_or("Choose an embedded printer bed")?;
            state.draft.as_mut().ok_or("Create a named view")?.print_bed = bed;
        }
        Field::VisibleBody => {
            let included = match value {
                "true" => true,
                "false" => false,
                _ => return Err("Choose included or excluded".into()),
            };
            let id = state
                .target
                .strip_prefix("body:")
                .and_then(|s| s.parse::<u64>().ok())
                .ok_or("Choose a body to edit its visibility in this view")?;
            let view = state.draft.as_mut().ok_or("Create a named view")?;
            view.copy_selections.retain(|order| order.body_id != id);
            view.visible_body_ids.retain(|v| *v != id);
            if included {
                view.visible_body_ids.push(id);
            }
        }
    }
    state.report = None;
    Ok(())
}

pub(super) fn synchronize(
    world: &mut World,
    camera: Entity,
    services: &NativeServices,
    owner: &DocumentContext,
    width: f32,
    height: f32,
) -> Result<(), String> {
    let mut state = world.remove_resource::<State>().unwrap_or_default();
    state.widgets.begin();
    let result = (|| {
        if state.owner.as_ref() != Some(owner) {
            state.visible = false;
            state.selected = None;
            state.original = None;
            state.draft = None;
            state.draft_baseline = None;
            state.placement = None;
            state.placement_dirty = false;
            state.target.clear();
            state.previewing = false;
            state.preview_origin = None;
            state.owner = Some(owner.clone());
            state.revision = None;
            state.refresh_pending = false;
        }
        if !state.visible || print_intent::active(world) {
            return Ok(());
        }
        let receipt = services
            .bridge
            .native_document_receipt(&services.engine, owner)?;
        if state.revision != Some(receipt.revision)
            || (state.refresh_pending && !has_unsaved_changes(&state))
        {
            let views = read_views(&services.engine)?;
            state.refresh_pending = state.selected.is_some() && has_unsaved_changes(&state);
            if let Some(name) = state
                .selected
                .clone()
                .filter(|_| !has_unsaved_changes(&state))
            {
                if let Some(view) = views.views.iter().find(|v| v.name == name).cloned() {
                    if state.original.as_ref() != Some(&view) {
                        select(&mut state, view, true);
                    }
                } else {
                    state.selected = None;
                    state.original = None;
                    state.draft = None;
                    state.draft_baseline = None;
                    state.placement = None;
                    state.placement_dirty = false;
                    state.target.clear();
                    state.generation = state.generation.saturating_add(1);
                }
            }
            state.views = views.views;
            state.revision = Some(receipt.revision);
            state.parts = None;
            state.previewing = false;
            state.preview_origin = None;
            state.report = None;
        }
        // The panel covers the answer on narrow windows and Annie herself
        // on wide ones. Restore the page and preview when the answer closes.
        if state.parts.is_some() && annie::answering_order(world) {
            return Ok(());
        }
        panel::paint(world, camera, &mut state, &services.engine, width, height)
    })();
    state.widgets.finish(world);
    world.insert_resource(state);
    result
}
