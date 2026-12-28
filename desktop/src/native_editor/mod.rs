//! Native interaction state over the shared CAD engine. Unfinished gestures
//! are scoped to one document incarnation, engine revision and active sketch.

pub(crate) mod annotations;
mod arc_travel;
mod measurement;
pub(crate) mod mechanism;
mod solid;
use crate::session_bridge::native_interface::controller::assembly::joint;
mod dynamic;
pub(crate) mod support;
pub(crate) use dynamic::SizeField;
mod modify_preview;
mod palette;
mod projection;
pub(crate) use palette::PaletteCommand;
pub(crate) use projection::{
    question as projection_question, reading as projection_number, LinkQuestion, LinkReading,
};
mod constraints;
pub(crate) use constraints::Relation;
mod forms;
pub(crate) mod mcp;
pub(crate) mod selection;
mod sketch;
mod snapping;
pub(crate) use forms::FormKind;
mod dimension;
mod interaction;
pub(crate) mod panel;
pub(crate) use interaction::{AnnotationTarget, InteractionCommand, ModifyTool};

use crate::{
    native_viewport::{
        self,
        interface_shell::{spawn_button, InterfaceCamera, InterfaceControl, NativeInterfaceHandle},
        ui::ViewportUiAssets,
        winit_host::NativeHostInput,
        ViewportCamera, ViewportPreview,
    },
    session_bridge::{
        native_interface::{
            bind_command,
            controller::{worker, NativeServices},
            finish_mutation, NativeCommand,
        },
        SessionBridgeState,
    },
    state::AppState,
};
use bevy::{ecs::system::SystemState, input::ButtonState, prelude::*, window::WindowEvent};
use limo_cad_core::{PlaneBasis, PlaneRef};
use limo_cad_interface::{DocumentContext, Rect as InterfaceRect};
use limo_cad_sketch::{CircleMode, RectangleMode, SketchDto, SlotMode, Vec2 as SketchPoint};
use serde_json::{json, Value};
pub(crate) use sketch::CreateTool;
use sketch::{Draft, Prepared};
use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum EditorCommand {
    Support(support::Command),
    Begin(PlaneRef),
    Edit(String),
    Finish,
    Tool(CreateTool),
    Cancel,
    Complete,
    Interaction(InteractionCommand),
    Palette(PaletteCommand),
    Projection(projection::Command),
    Size {
        generation: u64,
        field: SizeField,
        text: String,
    },
}

#[derive(Clone, Debug, PartialEq)]
struct Stamp {
    owner: DocumentContext,
    revision: u64,
    sketch: Option<String>,
    basis: Option<PlaneBasis>,
}

#[derive(Resource, Default)]
struct Editor {
    stamp: Option<Stamp>,
    draft: Draft,
    press: Option<(DocumentContext, Vec2)>,
    controls: HashMap<String, Entity>,
    error: String,
    creation_error: Option<String>,
    interaction: interaction::Interaction,
    form_serial: u64,
    support: support::Picker,
    projection: Option<projection::Picker>,
}

fn initialize(world: &mut World) {
    world.init_resource::<Editor>();
}

pub(crate) fn active(engine: &AppState) -> Result<Option<SketchDto>, String> {
    let result: Value = serde_json::from_str(&engine.engine_call("active_sketch", ""))
        .map_err(|e| e.to_string())?;
    if result["ok"] != true {
        return Err(format!("Cannot inspect active sketch: {}", result["error"]));
    }
    serde_json::from_value(result["value"].clone()).map_err(|e| e.to_string())
}

fn stamp(
    engine: &AppState,
    bridge: &SessionBridgeState,
    owner: &DocumentContext,
    prior: Option<&Stamp>,
) -> Result<Stamp, String> {
    bridge.with_native_document_receipt(engine, owner, |revision| {
        if let Some(prior) =
            prior.filter(|prior| prior.owner == *owner && prior.revision == revision)
        {
            return Ok(prior.clone());
        }
        let sketch = active(engine)?;
        Ok(Stamp {
            owner: owner.clone(),
            revision,
            basis: sketch.as_ref().map(|sketch| sketch.basis),
            sketch: sketch.map(|sketch| sketch.name),
        })
    })
}

/// Only checked relationships and numeric observations leave the editor.
/// Do not include model names, typed text or solver diagnostics.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum SizeLink {
    Equal,
    Copy,
    Sum { total: f64, input: f64, result: f64 },
    Dropped,
}

/// The circle is at the origin. The positive first axis runs from it
/// toward the midpoint of the slot. These are solved sketch coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SketchSlot {
    pub(crate) diameter: f64,
    pub(crate) width: f64,
    ends: [bevy::math::DVec2; 2],
}

impl SketchSlot {
    pub(crate) fn travel(self) -> f64 {
        self.ends[0].distance(self.ends[1])
    }

    pub(crate) fn direction(self) -> &'static str {
        let delta = (self.ends[1] - self.ends[0]).abs();
        if delta.y < 1e-6 {
            "along"
        } else if delta.x < 1e-6 {
            "across"
        } else {
            "angled"
        }
    }

    // A disk swept along the segment forms the slot. The signed margin
    // is radial room less the offset to the nearest point on that segment.
    fn offset(self, p: bevy::math::DVec2) -> f64 {
        let [a, b] = self.ends;
        let line = b - a;
        let t = ((p - a).dot(line) / line.length_squared()).clamp(0., 1.);
        p.distance(a + line * t)
    }

    pub(crate) fn margins(self, pin: f64, along: f64, across: f64) -> [f64; 2] {
        let offset = self.offset(bevy::math::DVec2::new(along, across));
        [
            (self.diameter - pin) * 0.5,
            (self.width - pin) * 0.5 - offset,
        ]
    }

    pub(crate) fn web(self) -> f64 {
        self.offset(bevy::math::DVec2::ZERO) - (self.width + self.diameter) * 0.5
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum SizeReading {
    Slot(SketchSlot),
    Circles {
        diameters: [f64; 2],
        spacing: f64,
    },
    Spans {
        before: [f64; 2],
        after: [f64; 2],
        link: Option<SizeLink>,
    },
    Other,
    Cycle,
    UnknownParameter,
    ZeroDivisor,
    Expression,
    Unsolved,
}

pub(crate) struct DimensionInfo {
    pub kind: &'static str,
    pub lines: [String; 2],
}

pub(crate) fn dimension_info<'a>(
    world: &'a World,
    owner: &DocumentContext,
    revision: u64,
) -> Option<&'a DimensionInfo> {
    let e = world.get_resource::<Editor>()?;
    let stamp = e.stamp.as_ref()?;
    if &stamp.owner != owner
        || stamp.revision != revision
        || stamp.sketch.is_none()
        || !e.interaction.dimension_actions
        || e.interaction.dimension_id.is_none()
    {
        return None;
    }
    e.interaction.links.info.as_ref()
}

pub(crate) fn size_question(
    world: &World,
    owner: &DocumentContext,
    revision: u64,
) -> Option<(u64, SizeReading)> {
    size_report(world, owner, revision).map(|(serial, reading, _)| (serial, reading))
}

pub(crate) fn size_report<'a>(
    world: &'a World,
    owner: &DocumentContext,
    revision: u64,
) -> Option<(u64, SizeReading, &'a [String; 2])> {
    let e = world.get_resource::<Editor>()?;
    let stamp = e.stamp.as_ref()?;
    if &stamp.owner != owner
        || stamp.revision != revision
        || stamp.sketch.is_none()
        || e.interaction.dimension_actions
    {
        return None;
    }
    let result = e.interaction.trial.as_ref()?;
    let field = panel::dimension_field(world, e.form_serial)?;
    panel::matches_trial(world, e, field, result).then_some((
        e.form_serial,
        result.reading,
        &result.lines,
    ))
}

fn synchronize_stamp(editor: &mut Editor, next: Stamp) -> bool {
    if editor.stamp.as_ref() == Some(&next) {
        return false;
    }
    editor.draft.select(None);
    editor.press = None;
    editor.error.clear();
    editor.creation_error = None;
    editor.interaction = Default::default();
    editor.support = Default::default();
    editor.projection = None;
    editor.stamp = Some(next);
    true
}

pub(crate) fn cancel_pointer(world: &mut World) {
    if let Some(mut editor) = world.get_resource_mut::<Editor>() {
        editor.press = None;
    }
    mechanism::cancel(world);
    crate::session_bridge::native_interface::feature::cancel_pointer(world);
}

/// Leave the 34 point navigation bar, its 12 point inset and a little
/// breathing room below the editable area. Keep tiny windows usable.
pub(crate) fn navigation_reserve(height: f32) -> f32 {
    52_f32.min((height - 192.).max(0.))
}

pub(crate) fn showing_projection_or_error(world: &World) -> bool {
    world
        .get_resource::<Editor>()
        .is_some_and(|editor| editor.projection.is_some() || !editor.error.is_empty())
}

pub(crate) fn status(world: &World) -> Option<String> {
    let editor = world.get_resource::<Editor>()?;
    if !editor.error.is_empty() {
        Some(editor.error.clone())
    } else if editor.support.active {
        // The plane picker owns the prompt and the cancel action.
        None
    } else if editor.draft.tool.is_some() {
        Some(editor.draft.instruction().into())
    } else {
        if editor.interaction.dimension_id.is_some() {
            // An existing dimension has its own contextual card beside the value.
            return None;
        }
        editor.interaction.instruction()
    }
}

pub(crate) fn creation_context(world: &World) -> Option<(DocumentContext, String)> {
    let editor = world.get_resource::<Editor>()?;
    editor.draft.tool?;
    let stamp = editor.stamp.as_ref()?;
    Some((stamp.owner.clone(), stamp.sketch.clone()?))
}

pub(crate) fn creation_error_context(
    world: &World,
    error: &str,
) -> Option<(DocumentContext, String)> {
    let editor = world.get_resource::<Editor>()?;
    if editor.error != error || editor.creation_error.as_deref() != Some(error) {
        return None;
    }
    creation_context(world)
}

fn creation_failed(editor: &mut Editor, error: &str) {
    editor.error = error.into();
    editor.creation_error = Some(error.into());
}

pub(crate) fn synchronize_selection_readout(world: &mut World, visible: bool) {
    measurement::synchronize(world, visible);
}
pub(crate) fn selection_caption(world: &World) -> Option<String> {
    measurement::caption(world)
}

fn clear_preview(
    world: &mut World,
    engine: &AppState,
    bridge: &SessionBridgeState,
    owner: &DocumentContext,
) -> Result<(), String> {
    // A sketch cursor/focus transition does not own a solid feature's draft.
    // The feature picker removes its own hover while retaining its preview.
    if crate::session_bridge::native_interface::feature::panel(world).is_some() {
        return Ok(());
    }
    bridge.with_native_document_owner(engine, owner, || {
        native_viewport::apply_interface_preview(
            world,
            &owner.document_id,
            ViewportPreview::default(),
        )
    })
}

fn preview(
    world: &mut World,
    engine: &AppState,
    bridge: &SessionBridgeState,
    owner: &DocumentContext,
    editor: &mut Editor,
    raw: SketchPoint,
    ctrl: bool,
) -> Result<(), String> {
    use native_viewport::{
        ViewportColorRole, ViewportLineLayer, ViewportPointLayer, ViewportSnapKind,
        ViewportSnapMarker,
    };
    let Some(basis) = editor.stamp.as_ref().and_then(|stamp| stamp.basis) else {
        return Ok(());
    };
    bridge.with_native_document_owner(engine, owner, || {
        let context = snapping::context(world, basis, raw);
        editor.draft.snap_context = Some(context);
        let acquired = snapping::acquire(engine, &editor.draft, raw, ctrl, context)
            .inspect_err(|error| creation_failed(editor, error))?;
        let mut cursor = acquired.snapped_to;
        let mut snap = acquired.snap;
        if editor.draft.tool == Some(CreateTool::Line) && !editor.draft.points.is_empty() {
            let value = dynamic::line_preview(engine, &editor.draft, raw, ctrl)
                .inspect_err(|error| creation_failed(editor, error))?;
            cursor = value.snapped_to;
            snap = value.snap;
        }
        use limo_cad_sketch::SnapTarget;
        let kind = match snap {
            SnapTarget::None => None,
            SnapTarget::Grid => Some(ViewportSnapKind::Grid),
            SnapTarget::Origin => Some(ViewportSnapKind::Origin),
            SnapTarget::Point { .. } => Some(ViewportSnapKind::Point),
            SnapTarget::Midpoint { .. } => Some(ViewportSnapKind::Midpoint),
            SnapTarget::ReferenceMidpoint { .. } => Some(ViewportSnapKind::ReferenceMidpoint),
            SnapTarget::Curve { .. }
            | SnapTarget::Intersection { .. }
            | SnapTarget::ProjectedEdge { .. } => Some(ViewportSnapKind::Curve),
        };
        let mut marker = kind.map(|kind| ViewportSnapMarker {
            position: basis.to_3d([cursor.x, cursor.y]).map(|v| v as f32),
            kind,
        });
        editor.draft.cursor = Some(raw);
        let resolved = dynamic::preview_points(engine, &editor.draft, raw, ctrl)
            .inspect_err(|error| creation_failed(editor, error))?;
        if let Some(points) = resolved {
            cursor = points[1];
        }
        cursor = dynamic::slot_cursor(&editor.draft, cursor)
            .inspect_err(|error| creation_failed(editor, error))?;
        editor.draft.track_arc_cursor(cursor);
        if marker.as_ref().is_some_and(|marker| {
            let resolved = basis.to_3d([cursor.x, cursor.y]).map(|v| v as f32);
            Vec3::from_array(marker.position).distance(Vec3::from_array(resolved)) > 1e-5
        }) {
            marker = None;
        }
        let color = [1.; 4];
        let color_role = ViewportColorRole::SketchPreview;
        let outline = if let Some(points) = &resolved {
            editor.draft.outline_with_points(&points[..1], cursor)
        } else {
            editor.draft.outline(cursor)
        };
        let segments = outline
            .into_iter()
            .flatten()
            .flat_map(|point| basis.to_3d([point.x, point.y]).map(|v| v as f32))
            .collect::<Vec<_>>()
            .into();
        let (_, camera, _, size) = native_viewport::interface_view(world);
        let distance = Vec3::from_array(camera.position).distance(Vec3::from_array(
            basis.to_3d([cursor.x, cursor.y]).map(|v| v as f32),
        ));
        let radius = (distance * (camera.vertical_fov_degrees.to_radians() * 0.5).tan() * 4.
            / size[1].max(1.))
        .max(0.01);
        let positions = editor
            .draft
            .points
            .iter()
            .chain(std::iter::once(&cursor))
            .flat_map(|p| basis.to_3d([p.x, p.y]).map(|v| v as f32))
            .collect::<Vec<_>>()
            .into();
        native_viewport::apply_interface_preview(
            world,
            &owner.document_id,
            ViewportPreview {
                lines: vec![ViewportLineLayer {
                    color,
                    color_role,
                    width: 2.,
                    segments,
                    ..default()
                }],
                points: vec![ViewportPointLayer {
                    color,
                    color_role,
                    radius,
                    hollow: true,
                    positions,
                }],
                marker,
                ..default()
            },
        )?;
        editor.draft.resolved_preview = Some([
            resolved
                .map(|points| points[0])
                .unwrap_or_else(|| editor.draft.points.first().copied().unwrap_or(cursor)),
            cursor,
        ]);
        if editor.creation_error.as_deref() == Some(editor.error.as_str()) {
            editor.error.clear();
            editor.creation_error = None;
        }
        Ok(())
    })
}

fn committed_feedback(output: &mut Value, editor: &mut Editor, followup: Result<(), String>) {
    output["committed"] = json!(true);
    if let Err(error) = followup {
        editor.error = error.clone();
        editor.creation_error = None;
        editor.stamp = None;
        editor.draft.select(None);
        editor.press = None;
        output["presentation_pending"] = json!(true);
        output["presentation_error"] = json!(error);
    } else {
        editor.error.clear();
    }
}

/// Controls and the native canvas share this exact owner-checked action path.
pub(crate) fn execute(
    world: &mut World,
    engine: &AppState,
    bridge: &SessionBridgeState,
    owner: &DocumentContext,
    command: EditorCommand,
    validate: impl FnOnce() -> Result<(), String>,
) -> Result<Value, String> {
    if worker::busy(world) {
        return Err("Wait for the current modeling operation to finish".into());
    }
    let mut validate = Some(validate);
    if matches!(
        &command,
        EditorCommand::Begin(_) | EditorCommand::Edit(_) | EditorCommand::Support(_)
    ) {
        bridge.with_native_document_owner(engine, owner, || validate.take().unwrap()())?;
        crate::session_bridge::native_interface::controller::named_views::ensure_source_ready(
            world, engine, bridge, owner,
        )?;
    }
    let mut validate = || validate.take().map_or(Ok(()), |validate| validate());
    initialize(world);
    let next = stamp(
        engine,
        bridge,
        owner,
        world.resource::<Editor>().stamp.as_ref(),
    )?;
    world.resource_scope(|world, mut editor: Mut<Editor>| {
        let had_projection = editor.projection.is_some();
        if synchronize_stamp(&mut editor, next) && had_projection {
            clear_preview(world, engine, bridge, owner)?;
        }
        match command {
            EditorCommand::Support(command) => {
                support::execute(world, engine, bridge, owner, &mut editor, command, validate)
            }
            EditorCommand::Edit(name) => {
                if editor
                    .stamp
                    .as_ref()
                    .is_some_and(|stamp| stamp.sketch.is_some())
                {
                    return Err("Finish the current sketch before editing another".into());
                }
                validate()?;
                let occurrence_id = native_viewport::interface_navigation_source(world)
                    .1
                    .selected_occurrence_id;
                let expected = editor.stamp.as_ref().unwrap();
                crate::session_bridge::native_interface::controller::files::begin_clean_sketch(
                    world,
                    engine,
                    bridge,
                    &crate::session_bridge::native_interface::workspace::DocumentReceipt {
                        owner: expected.owner.clone(),
                        revision: expected.revision,
                    },
                )?;
                queue_mutation(
                    world,
                    editor.stamp.as_ref().unwrap().clone(),
                    "sketch_edit",
                    json!({"name":name,"occurrence_id":occurrence_id}),
                    Completion::Begin,
                )
            }
            EditorCommand::Begin(plane) => {
                if editor
                    .stamp
                    .as_ref()
                    .is_some_and(|stamp| stamp.sketch.is_some())
                {
                    return Err("Finish the current sketch before starting another".into());
                }
                validate()?;
                queue_mutation(
                    world,
                    editor.stamp.as_ref().unwrap().clone(),
                    "sketch_begin",
                    json!({"plane":plane}),
                    Completion::Begin,
                )
            }
            EditorCommand::Finish => {
                if editor
                    .stamp
                    .as_ref()
                    .is_none_or(|stamp| stamp.sketch.is_none())
                {
                    return Err("There is no sketch to finish".into());
                }
                validate()?;
                if panel::pending_dimension(world, &editor) {
                    panel::retry_dimension_focus(world);
                    let hint =
                        native_viewport::localization::translate(world, "sketch.dimensionPending");
                    if editor.error.is_empty() {
                        editor.error = hint.to_owned();
                    }
                    return Err(hint.to_owned());
                }
                queue_mutation(
                    world,
                    editor.stamp.as_ref().unwrap().clone(),
                    "sketch_finish",
                    json!({}),
                    Completion::Finish,
                )
            }
            EditorCommand::Tool(tool) => {
                bridge.with_native_document_owner(engine, owner, validate)?;
                if editor
                    .stamp
                    .as_ref()
                    .is_none_or(|stamp| stamp.sketch.is_none())
                {
                    return Err("Start or edit a sketch to draw geometry".into());
                }
                editor.draft.select(Some(tool));
                editor.projection = None;
                editor.interaction = Default::default();
                editor.error.clear();
                clear_preview(world, engine, bridge, owner)?;
                Ok(json!({"active_tool":tool.label(),"instruction":editor.draft.instruction()}))
            }
            EditorCommand::Cancel => {
                bridge.with_native_document_owner(engine, owner, validate)?;
                editor.draft.escape();
                if editor
                    .stamp
                    .as_ref()
                    .is_none_or(|stamp| stamp.sketch.is_none())
                {
                    solid::clear(world, owner)?;
                }
                editor.error.clear();
                editor.press = None;
                editor.support = Default::default();
                editor.projection = None;
                support::present(world, owner, &editor.support)?;
                editor.interaction = Default::default();
                interaction::present(world, owner, &editor.interaction)?;
                clear_preview(world, engine, bridge, owner)?;
                Ok(json!({"active_tool":editor.draft.tool.map(CreateTool::label)}))
            }
            EditorCommand::Complete => {
                if let Some(command) = editor.draft.complete()? {
                    commit(world, engine, bridge, &mut editor, command, validate)
                } else {
                    bridge.with_native_document_owner(engine, owner, validate)?;
                    let tool = editor.draft.tool;
                    editor.draft.select(tool);
                    clear_preview(world, engine, bridge, owner)?;
                    Ok(json!({"complete":true}))
                }
            }
            EditorCommand::Interaction(command) => {
                interaction::execute(world, engine, bridge, owner, &mut editor, command, validate)
            }
            EditorCommand::Palette(command) => {
                palette::execute(world, engine, bridge, owner, &mut editor, command, validate)
            }
            EditorCommand::Projection(command) => {
                projection::execute(world, engine, bridge, owner, &mut editor, command, validate)
            }
            EditorCommand::Size {
                generation,
                field,
                text,
            } => dynamic::set(
                world,
                (engine, bridge, owner),
                &mut editor,
                generation,
                field,
                text,
                validate,
            ),
        }
    })
}

pub(crate) fn confirm_size(
    world: &mut World,
    engine: &AppState,
    bridge: &SessionBridgeState,
    owner: &DocumentContext,
    generation: u64,
    validate: impl FnOnce() -> Result<(), String>,
) -> Result<Value, String> {
    bridge.with_native_document_owner(engine, owner, || {
        if world
            .get_resource::<Editor>()
            .is_none_or(|editor| editor.draft.generation != generation)
        {
            return Err("This drawing gesture changed".into());
        }
        Ok(())
    })?;
    execute(
        world,
        engine,
        bridge,
        owner,
        EditorCommand::Complete,
        validate,
    )
}

fn commit(
    world: &mut World,
    _engine: &AppState,
    _bridge: &SessionBridgeState,
    editor: &mut Editor,
    mut command: Prepared,
    validate: impl FnOnce() -> Result<(), String>,
) -> Result<Value, String> {
    let expected = editor
        .stamp
        .as_ref()
        .ok_or("Sketch gesture has no document owner")?
        .clone();
    validate()?;
    snapping::attach(&mut command.arguments, editor.draft.snap_context);
    queue_mutation(
        world,
        expected,
        command.operation,
        command.arguments,
        Completion::Primitive,
    )
}

#[derive(Clone, Copy)]
enum Completion {
    Begin,
    Finish,
    Primitive,
    Modify,
    Settings,
    Projection,
}

// The first worker already closed the sketch. A successful second transaction
// can still contain failed features, so keep the scene and report the failure.
fn finish_rebuild_feedback(world: &World, result: Result<Value, String>) -> Value {
    let (mut value, failure) = match result {
        Ok(value) => {
            let failure = value.pointer("/result/scene/errors/0").map(|error| {
                let message = error["message"].as_str().unwrap_or_default();
                match error["feature_id"].as_u64() {
                    Some(id) => format!("#{id} {message}"),
                    None => message.to_owned(),
                }
            });
            (value, failure)
        }
        Err(error) => (json!({}), Some(error)),
    };
    value["committed"] = json!(true);
    if let Some(reason) = failure {
        let hint = native_viewport::localization::translate(world, "sketch.rebuildFailed");
        value["model_error"] = json!(format!("{hint} {reason}").trim_end());
    }
    value
}

fn queue_mutation(
    world: &mut World,
    expected: Stamp,
    operation: &'static str,
    arguments: Value,
    kind: Completion,
) -> Result<Value, String> {
    let failure_owner = expected.owner.clone();
    let queued = worker::enqueue_operation(
        world,
        expected.owner.clone(),
        expected.revision,
        operation.into(),
        arguments,
        move |world, services, result| {
            let engine = &services.engine;
            let bridge = &services.bridge;
            world.resource_scope(|world, mut editor: Mut<Editor>| {
                let result = match result {
                    Ok(result) => result,
                    Err(error) => {
                        crate::session_bridge::native_interface::controller::files::invalidate_clean_sketch(world, &expected.owner);
                        editor.error = error.clone();
                        editor.creation_error = matches!(kind, Completion::Primitive)
                            .then(|| error.clone());
                        if editor.stamp.as_ref() == Some(&expected)
                            && matches!(operation, "sketch_add_dimension" | "sketch_edit_dimension")
                        {
                            panel::retry_dimension_focus(world);
                        }
                        return Err(error);
                    }
                };
                let owner = result.context.clone();
                let same_gesture = editor.stamp.as_ref() == Some(&expected);
                let accepted = if same_gesture {
                    match kind {
                        Completion::Settings => Ok(()),
                        Completion::Projection => {
                            editor.projection = None;
                            Ok(())
                        }
                        Completion::Primitive => editor.draft.accepted(&result.value),
                        Completion::Begin | Completion::Finish => {
                            editor.draft.select(None);
                            editor.projection = None;
                            editor.interaction = Default::default();
                            editor.support = Default::default();
                            Ok(())
                        }
                        Completion::Modify => {
                            editor.interaction.selection.clear();
                            editor.interaction.relation = None;
                            editor.interaction.form = None;
                            editor.interaction.dimension = None;
                            editor.interaction.dimension_position = None;
                            editor.interaction.dimension_id = None;
                            editor.interaction.dimension_reference = false;
                            editor.interaction.links = default();
                            editor.interaction.dimension_actions = false;
                            editor.interaction.dimension_tool = false;
                            editor.interaction.dimension_edge = None;
                            editor.interaction.dimension_preview = None;
                            editor.interaction.reposition_dimension = None;
                            editor.interaction.constraint = None;
                            editor.interaction.annotation_menu = None;
                            Ok(())
                        }
                    }
                } else {
                    Err("The sketch interaction changed while modeling finished".into())
                };
                let mut output = finish_mutation(engine, bridge, world, operation, result);
                let followup = (|| {
                    accepted?;
                    editor.stamp = Some(stamp(engine, bridge, &owner, None)?);
                    interaction::present(world,&owner,&editor.interaction)?;
                    support::present(world, &owner, &editor.support)?;
                    if matches!(kind, Completion::Begin) {
                        look_at_sketch(world, engine, bridge, &owner)?;
                    } else if matches!(kind, Completion::Finish) {
                        let receipt = bridge.native_document_receipt(engine, &owner)?;
                        crate::session_bridge::native_interface::restore_model_view(world, &owner, receipt.revision)?;
                    }
                    clear_preview(world, engine, bridge, &owner)
                })();
                let followed_up = followup.is_ok() && output["render_error"].is_null();
                committed_feedback(&mut output, &mut editor, followup);
                let recompute = matches!(kind, Completion::Finish)
                    && engine.with_document(|document| document.features().features.iter().any(|f| !matches!(f.kind, limo_cad_core::FeatureKind::Sketch | limo_cad_core::FeatureKind::ConstructionPlane)));
                if matches!(kind, Completion::Finish) {
                    if followed_up {
                        let receipt = bridge.native_document_receipt(engine, &owner)?;
                        crate::session_bridge::native_interface::controller::files::finish_clean_sketch(world, engine, bridge, &receipt, recompute)?;
                    } else {
                        crate::session_bridge::native_interface::controller::files::invalidate_clean_sketch(world, &owner);
                    }
                }
                if recompute {
                    let receipt = bridge.native_document_receipt(engine, &owner)?;
                    let recompute_owner = owner.clone();
                    let pending = worker::enqueue_operation(world, receipt.owner, receipt.revision, "solid_recompute".into(), json!({}), move |world, services, result| {
                        match result {
                            Ok(result) => {
                                let owner = result.context.clone();
                                let value = finish_mutation(&services.engine, &services.bridge, world, "solid_recompute", result);
                                let value = finish_rebuild_feedback(world, Ok(value));
                                let receipt = services.bridge.native_document_receipt(&services.engine, &owner)?;
                                crate::session_bridge::native_interface::restore_model_view(world, &owner, receipt.revision)?;
                                if value["render_error"].is_null() && value["model_error"].is_null() {
                                    crate::session_bridge::native_interface::controller::files::finish_clean_sketch(world, &services.engine, &services.bridge, &receipt, false)?;
                                } else {
                                    crate::session_bridge::native_interface::controller::files::invalidate_clean_sketch(world, &owner);
                                }
                                Ok(value)
                            }
                            Err(error) => {
                                crate::session_bridge::native_interface::controller::files::invalidate_clean_sketch(world, &recompute_owner);
                                Ok(finish_rebuild_feedback(world, Err(error)))
                            },
                        }
                    }).inspect_err(|_| crate::session_bridge::native_interface::controller::files::invalidate_clean_sketch(world, &owner))?;
                    output["mutation_pending"] = json!(true);
                    output["mutation_id"] = pending["mutation_id"].clone();
                }
                Ok(output)
            })
        },
    );
    if queued.is_err() {
        crate::session_bridge::native_interface::controller::files::invalidate_clean_sketch(
            world,
            &failure_owner,
        );
    }
    queued
}

fn look_at_sketch(
    world: &mut World,
    engine: &AppState,
    bridge: &SessionBridgeState,
    owner: &DocumentContext,
) -> Result<(), String> {
    bridge.with_native_document_owner(engine, owner, || {
        let Some(sketch) = active(engine)? else {
            return Err("The new sketch is no longer active".into());
        };
        let (_, camera, _, size) = native_viewport::interface_view(world);
        let center = Vec3::from_array(sketch.basis.origin.map(|v| v as f32));
        let normal = Vec3::from_array(sketch.basis.normal.map(|v| v as f32));
        let distance = Vec3::from_array(camera.position)
            .distance(Vec3::from_array(camera.target))
            .max(100.);
        let mut camera = ViewportCamera {
            position: (center + normal * distance).to_array(),
            target: center.to_array(),
            up: sketch.basis.v.map(|v| v as f32),
            ..camera
        };
        if let Some(fitted) = crate::session_bridge::native_interface::fit_sketch_begin_camera(
            &sketch,
            camera,
            size,
            palette::WIDTH,
        )? {
            camera = fitted;
        }
        native_viewport::apply_interface_view(world, &owner.document_id, Some(camera), None)
    })
}

/// Called by the central controller in original OS event order, interleaved
/// with the exact native control actions generated by those events.
pub(crate) fn process_one(
    world: &mut World,
    handle: &NativeInterfaceHandle,
    services: &NativeServices,
    event: &NativeHostInput,
) -> Result<Value, String> {
    if worker::busy(world) {
        return Err("Wait for the current modeling operation to finish".into());
    }
    initialize(world);
    let Some((presented_owner, modal_empty, viewport_bounds)) = handle.presented_pointer_context()
    else {
        return Ok(json!({"handled":false}));
    };
    if mechanism::pointer(world, handle, services, event)? {
        world.resource_mut::<Editor>().press = None;
        return Ok(json!({"handled":true,"mechanism_drag":true}));
    }
    if modal_empty && event.context.as_ref() == Some(&presented_owner) {
        if matches!(&event.event, WindowEvent::KeyboardInput(key)
            if key.state == ButtonState::Pressed && key.logical_key == bevy::input::keyboard::Key::Escape)
            && !event.modifiers.ctrl
            && !event.modifiers.meta
            && !event.modifiers.alt
        {
            if let Some(panel) = crate::session_bridge::native_interface::feature::panel(world) {
                return crate::session_bridge::native_interface::feature::reduce(
                    &services.engine,
                    &services.bridge,
                    world,
                    &presented_owner,
                    &crate::session_bridge::native_interface::feature::FeatureCommand::Control {
                        form_id: panel.form_id,
                        action: panel.choice_field.map_or(
                            crate::session_bridge::native_interface::feature::FeatureControl::Cancel,
                            crate::session_bridge::native_interface::feature::FeatureControl::Field,
                        ),
                    },
                    &limo_cad_interface::ControlInput::Click,
                    || Ok(()),
                );
            }
            use crate::session_bridge::native_interface::controller::{named_views, print_intent};
            if print_intent::active(world) {
                return print_intent::cancel(
                    world,
                    &services.engine,
                    &services.bridge,
                    &presented_owner,
                );
            }
            if named_views::active(world) {
                return named_views::cancel(
                    world,
                    &services.engine,
                    &services.bridge,
                    &presented_owner,
                );
            }
        }
        use crate::session_bridge::native_interface::feature::manipulator::{self, Pointer};
        let phase = match &event.event {
            WindowEvent::CursorMoved(_) => Some(Pointer::Move),
            WindowEvent::MouseButtonInput(b) if b.button == MouseButton::Left => {
                Some(if b.state == ButtonState::Pressed {
                    Pointer::Press
                } else {
                    Pointer::Release
                })
            }
            WindowEvent::CursorLeft(_) => Some(Pointer::Cancel),
            WindowEvent::WindowFocused(e) if !e.focused => Some(Pointer::Cancel),
            _ => None,
        };
        if let Some(phase) = phase {
            let point = event.cursor.and_then(|p| {
                let canvas = viewport_bounds?;
                let a = canvas;
                if matches!(phase, Pointer::Press)
                    && (handle.owns_pointer([p.x as f64, p.y as f64])
                        || p.x < a.x as f32
                        || p.y < a.y as f32
                        || p.x >= (a.x + a.width) as f32
                        || p.y >= (a.y + a.height) as f32)
                {
                    return None;
                }
                Some([p.x - a.x as f32, p.y - a.y as f32])
            });
            if manipulator::pointer(world, services, &presented_owner, phase, point)? {
                return Ok(json!({"handled":true,"offset_drag":true}));
            }
        }
    }
    if modal_empty && event.context.as_ref() == Some(&presented_owner) && joint::active(world) {
        if matches!(&event.event, WindowEvent::KeyboardInput(k) if k.state==ButtonState::Pressed && k.key_code==KeyCode::Escape)
        {
            return joint::cancel(world, &services.engine, &services.bridge, &presented_owner);
        }
        if let WindowEvent::CursorMoved(moved) = &event.event {
            if let Some(c) = viewport_bounds {
                let p = moved.position;
                let a = c;
                let inside = p.x >= a.x as f32
                    && p.y >= a.y as f32
                    && p.x < (a.x + a.width) as f32
                    && p.y < (a.y + a.height) as f32
                    && !handle.owns_pointer([p.x as f64, p.y as f64]);
                if let Some(value) = joint::canvas(
                    world,
                    services,
                    &presented_owner,
                    inside.then_some([p.x - a.x as f32, p.y - a.y as f32]),
                    false,
                )? {
                    return Ok(value);
                }
            }
        }
    }
    let next = stamp(
        &services.engine,
        &services.bridge,
        &presented_owner,
        world.resource::<Editor>().stamp.as_ref(),
    )?;
    world.resource_scope(|world, mut editor: Mut<Editor>| {
        let had_projection = editor.projection.is_some();
        if synchronize_stamp(&mut editor, next) && had_projection {
            clear_preview(world, &services.engine, &services.bridge, &presented_owner)?;
        }
        let mut result = json!({"handled":false});
        if !modal_empty {
            editor.press = None;
            return Ok(result);
        }
        if event.context.as_ref() != Some(&presented_owner) {
            editor.press = None;
            return Ok(result);
        }
        if editor.projection.is_some() {
            if matches!(&event.event, WindowEvent::KeyboardInput(key)
                if key.state == ButtonState::Pressed && key.key_code == KeyCode::Escape)
                && !event.modifiers.ctrl && !event.modifiers.meta && !event.modifiers.alt {
                clear_preview(world, &services.engine, &services.bridge, &presented_owner)?;
                editor.projection = None;
                return Ok(json!({"handled":true,"cancelled":true}));
            }
            // A read-only candidate owns its preview until Confirm or Cancel;
            // ordinary canvas hover must not replace it or edit geometry.
            editor.press = None;
            return Ok(result);
        }
        match &event.event {
            WindowEvent::WindowFocused(event) if !event.focused => {
                editor.press = None;
                clear_preview(world, &services.engine, &services.bridge, &presented_owner)?;
            }
            WindowEvent::CursorLeft(_) => {
                editor.press = None;
                clear_preview(world, &services.engine, &services.bridge, &presented_owner)?;
                support::hover(world, &presented_owner, &mut editor.support, None)?;
                crate::session_bridge::native_interface::feature::hover_references(world,services,&presented_owner,None)?;
                solid::hover(world, services, &presented_owner, None)?;
                crate::session_bridge::native_interface::controller::measure::canvas(world, services, &presented_owner, None, false, false, false)?;
            }
            WindowEvent::CursorMoved(moved) if editor.support.active => {
                if let Some(canvas) = viewport_bounds {
                    let p = moved.position;
                    let a = canvas;
                    let inside = f64::from(p.x) >= a.x && f64::from(p.x) < a.x+a.width &&
                        f64::from(p.y) >= a.y && f64::from(p.y) < a.y+a.height && !handle.owns_pointer([f64::from(p.x),f64::from(p.y)]);
                    support::hover(world, &presented_owner, &mut editor.support, inside.then_some([p.x-a.x as f32,p.y-a.y as f32]))?;
                    result = json!({"handled":true,"hover":inside});
                }
            }
            WindowEvent::CursorMoved(moved) if editor.draft.tool.is_none() && editor.stamp.as_ref().is_none_or(|s|s.sketch.is_none()) => {
                if let Some(canvas)=viewport_bounds {
                    let p=moved.position;let a=canvas;
                    let inside=f64::from(p.x)>=a.x&&f64::from(p.x)<a.x+a.width&&f64::from(p.y)>=a.y&&f64::from(p.y)<a.y+a.height&&!handle.owns_pointer([f64::from(p.x),f64::from(p.y)]);
                    let handled=crate::session_bridge::native_interface::feature::hover_references(world,services,&presented_owner,inside.then_some([p.x-a.x as f32,p.y-a.y as f32]))?;
                    let measuring = crate::session_bridge::native_interface::controller::measure::canvas(
                        world,services,&presented_owner,inside.then_some([p.x-a.x as f32,p.y-a.y as f32]),false,
                        event.modifiers.ctrl || event.modifiers.meta,event.modifiers.shift,
                    )?.is_some();
                    if !handled && !measuring {
                        solid::hover(world, services, &presented_owner, inside.then_some([p.x-a.x as f32,p.y-a.y as f32]))?;
                    }
                    result=json!({"handled":true,"hover":inside});
                }
            }
            WindowEvent::CursorMoved(moved) if editor.draft.tool.is_some() || editor.interaction.form.as_ref().is_some_and(|form| form.kind == FormKind::Polygon) => {
                let Some(basis) = editor.stamp.as_ref().and_then(|stamp| stamp.basis) else { return Ok(result); };
                let Some(canvas) = viewport_bounds else { return Ok(result); };
                let cursor = moved.position;
                if handle.owns_pointer([f64::from(cursor.x),f64::from(cursor.y)]) {return Ok(result);}
                if f64::from(cursor.x) < canvas.x || f64::from(cursor.x) >= canvas.x+canvas.width
                    || f64::from(cursor.y) < canvas.y || f64::from(cursor.y) >= canvas.y+canvas.height {
                    clear_preview(world, &services.engine, &services.bridge, &presented_owner)?;
                    return Ok(result);
                }
                if let Some(point) = native_viewport::interface_sketch_point(world, &presented_owner.document_id,
                    [cursor.x-canvas.x as f32,cursor.y-canvas.y as f32],basis)? {
                    preview(world,&services.engine,&services.bridge,&presented_owner,&mut editor,point,event.modifiers.ctrl)?;
                    result = json!({"handled":true,"preview":true,"instruction":editor.draft.instruction()});
                }
            }
            WindowEvent::CursorMoved(moved) if editor.stamp.as_ref().is_some_and(|s|s.sketch.is_some()) => {
                if let Some(canvas) = viewport_bounds {
                    let p = moved.position;
                    let a = canvas;
                    let inside = f64::from(p.x) >= a.x && f64::from(p.x) < a.x+a.width &&
                        f64::from(p.y) >= a.y && f64::from(p.y) < a.y+a.height && !handle.owns_pointer([f64::from(p.x),f64::from(p.y)]);
                    interaction::hover(world, services, &presented_owner, &mut editor, inside.then_some(p), a)?;
                    result = json!({"handled":true,"hover":inside});
                }
            }
            WindowEvent::KeyboardInput(key)
                if key.state == ButtonState::Pressed
                    && !key.repeat
                    && !event.modifiers.ctrl
                    && !event.modifiers.meta
                    && !event.modifiers.alt =>
            {
                match key.key_code {
                    KeyCode::Escape => {
                        if crate::session_bridge::native_interface::controller::measure::escape(world, &presented_owner)? {
                            editor.press = None;
                            return Ok(json!({"handled":true,"closed_measure":true}));
                        }
                        editor.draft.escape();
                        editor.projection = None;
                        if editor.stamp.as_ref().is_none_or(|stamp| stamp.sketch.is_none()) {
                            solid::clear(world, &presented_owner)?;
                        }
                        editor.interaction=Default::default();
                        interaction::present(world,&presented_owner,&editor.interaction)?;
                        editor.error.clear();
                        editor.press = None;
                        editor.support = Default::default();
                        support::present(world, &presented_owner, &editor.support)?;
                        clear_preview(world, &services.engine, &services.bridge, &presented_owner)?;
                        result = json!({"handled":true,"cancelled":true});
                    }
                    KeyCode::Delete | KeyCode::Backspace if !editor.interaction.selection.is_empty() => {
                        return interaction::execute(world,&services.engine,&services.bridge,&presented_owner,&mut editor,InteractionCommand::Delete,||Ok(()));
                    }
                    KeyCode::Enter | KeyCode::NumpadEnter => match editor.draft.complete() {
                        Ok(Some(command)) => {
                            match commit(
                                world,
                                &services.engine,
                                &services.bridge,
                                &mut editor,
                                command,
                                || Ok(()),
                            ) {
                                Ok(value) => result = value,
                                Err(error) => { editor.creation_error = None; editor.error = error.clone(); return Err(error); }
                            }
                        }
                        Err(error) => { creation_failed(&mut editor, &error); return Err(error); }
                        _ => {}
                    },
                    _ => {}
                }
            }
            WindowEvent::MouseButtonInput(button) if button.button == MouseButton::Left => {
                let Some(cursor) = event.cursor else {
                    editor.press = None;
                    return Ok(result);
                };
                let Some(canvas) = viewport_bounds
                else {
                    return Ok(result);
                };
                let in_canvas = f64::from(cursor.x) >= canvas.x
                    && f64::from(cursor.x) < canvas.x + canvas.width
                    && f64::from(cursor.y) >= canvas.y
                    && f64::from(cursor.y) < canvas.y + canvas.height;
                if button.state == ButtonState::Pressed {
                    editor.press = in_canvas.then(|| (presented_owner.clone(), cursor));
                } else {
                    let Some((owner, start)) = editor.press.take() else {
                        return Ok(result);
                    };
                    if owner != presented_owner || !in_canvas {
                        return Ok(result);
                    }
                    if editor.draft.tool.is_none() && editor.stamp.as_ref().is_some_and(|s|s.sketch.is_some()) {
                        return interaction::pointer(world,
        (services, &owner),
        &mut editor,
        (start, cursor, canvas),
        event.modifiers.shift,
        event.modifiers.ctrl);
                    }
                    if start.distance(cursor)>3. {return Ok(result);}
                    if editor.support.active {
                        return support::pick(world, services, &owner, &mut editor,
                            [cursor.x-canvas.x as f32,cursor.y-canvas.y as f32]);
                    }
                    if let Some(value)=crate::session_bridge::native_interface::controller::measure::canvas(
                        world,services,&owner,Some([cursor.x-canvas.x as f32,cursor.y-canvas.y as f32]),true,
                        event.modifiers.ctrl || event.modifiers.meta,event.modifiers.shift,
                    )? {return Ok(value);}
                    if let Some(value)=joint::canvas(world,services,&owner,Some([cursor.x-canvas.x as f32,cursor.y-canvas.y as f32]),true)? {return Ok(value);}
                    if let Some(value) = crate::session_bridge::native_interface::feature::handle_canvas_pick(
                        world, services, &owner,
                        [cursor.x-canvas.x as f32,cursor.y-canvas.y as f32],
                    )? {
                        return Ok(value);
                    }
                    let Some(basis) = editor.stamp.as_ref().and_then(|stamp| stamp.basis) else {
                        return solid::select(world, services, &owner, [cursor.x-canvas.x as f32,cursor.y-canvas.y as f32], event.modifiers.shift || event.modifiers.ctrl || event.modifiers.meta);
                    };
                    if editor.draft.tool.is_none() {
                        return Ok(result);
                    }
                    let point = native_viewport::interface_sketch_point(
                        world,
                        &owner.document_id,
                        [
                            cursor.x - canvas.x as f32,
                            cursor.y - canvas.y as f32,
                        ],
                        basis,
                    )?;
                    if let Some(raw) = point {
                        let context = snapping::context(world, basis, raw);
                        let acquired = services.bridge.with_native_document_owner(&services.engine, &owner, || {
                            snapping::acquire(&services.engine, &editor.draft, raw, event.modifiers.ctrl, context)
                        })?;
                        editor.draft.snap_context = Some(context);
                        let point = snapping::pick(&editor.draft, raw, &acquired);
                        match editor.draft.prepare(point, event.modifiers.ctrl) {
                            Ok(Some(command)) => {
                                match commit(
                                    world,
                                    &services.engine,
                                    &services.bridge,
                                    &mut editor,
                                    command,
                                    || Ok(()),
                                ) {
                                    Ok(value) => result = value,
                                    Err(error) => { editor.creation_error = None; editor.error = error.clone(); return Err(error); }
                                }
                            }
                            Ok(None) => {
                                editor.error.clear();
                                preview(world,&services.engine,&services.bridge,&owner,&mut editor,point,event.modifiers.ctrl)?;
                                result = json!({"handled":true,"picks":editor.draft.points.len(),"instruction":editor.draft.instruction()});
                            }
                            Err(error) => { creation_failed(&mut editor, &error); return Err(error); }
                        }
                    }
                }
            }
            _ => {}
        }
        Ok(result)
    })
}

pub(crate) fn synchronize_controls(
    world: &mut World,
    _handle: &NativeInterfaceHandle,
    services: &NativeServices,
    owner: &DocumentContext,
    area: InterfaceRect,
    canvas: InterfaceRect,
) -> Result<(), String> {
    if worker::busy(world) {
        return Ok(());
    }
    initialize(world);
    let next = stamp(
        &services.engine,
        &services.bridge,
        owner,
        world.resource::<Editor>().stamp.as_ref(),
    )?;
    let mut cameras = world.query_filtered::<Entity, With<InterfaceCamera>>();
    let Ok(camera) = cameras.single(world) else {
        return Ok(());
    };
    let assets = world.resource::<ViewportUiAssets>().clone();
    let theme = crate::native_viewport::ui::theme(world);
    world.resource_scope(|world, mut editor: Mut<Editor>| {
        let had_projection = editor.projection.is_some();
        if synchronize_stamp(&mut editor, next) && had_projection {
            clear_preview(world, &services.engine, &services.bridge, owner)?;
        }
        support::present(world, owner, &editor.support)?;
        interaction::present(world, owner, &editor.interaction)?;
        let rows: Vec<(String, EditorCommand)> =
            if editor.stamp.as_ref().is_some_and(|s| s.sketch.is_some()) {
                let mut rows = [
                    CreateTool::Line,
                    CreateTool::Rectangle(RectangleMode::TwoPoint),
                    CreateTool::Circle(CircleMode::CenterDiameter),
                    CreateTool::Arc3Point,
                    CreateTool::Spline,
                    CreateTool::Slot(SlotMode::CenterToCenter),
                ]
                .into_iter()
                .map(|tool| tool.primary_variant(editor.draft.tool))
                .map(|tool| (tool.label().to_owned(), EditorCommand::Tool(tool)))
                .collect::<Vec<_>>();
                for command in [
                    InteractionCommand::Form(FormKind::MoveCopy),
                    InteractionCommand::Modify(ModifyTool::Trim),
                    InteractionCommand::Modify(ModifyTool::Extend),
                    InteractionCommand::Form(FormKind::Offset),
                    InteractionCommand::Form(FormKind::Fillet),
                    InteractionCommand::Dimension,
                    InteractionCommand::Form(FormKind::Mirror),
                    InteractionCommand::Form(FormKind::RectangularPattern),
                    InteractionCommand::Form(FormKind::CircularPattern),
                    InteractionCommand::Relation(constraints::Relation::Coincident),
                    InteractionCommand::Relation(constraints::Relation::Align),
                    InteractionCommand::Relation(constraints::Relation::Tangent),
                    InteractionCommand::Relation(constraints::Relation::Parallel),
                    InteractionCommand::Relation(constraints::Relation::Perpendicular),
                    InteractionCommand::Select,
                ] {
                    let label = match &command {
                        InteractionCommand::Form(t) => t.label(),
                        InteractionCommand::Modify(t) => t.label(),
                        InteractionCommand::Relation(t) => t.label(),
                        InteractionCommand::Dimension => "Sketch Dimension",
                        _ => "Select",
                    };
                    rows.push((label.into(), EditorCommand::Interaction(command)));
                }
                rows.push(("Finish sketch".into(), EditorCommand::Finish));
                rows.push((
                    "Project".into(),
                    EditorCommand::Projection(projection::Command::Open),
                ));
                if editor.draft.tool.is_some() {
                    rows.push(("Cancel tool".into(), EditorCommand::Cancel));
                }
                if editor.draft.tool == Some(CreateTool::Spline) {
                    rows.push(("Finish spline".into(), EditorCommand::Complete));
                }
                rows
            } else {
                vec![(
                    "Create Sketch".into(),
                    EditorCommand::Support(support::Command::Start),
                )]
            };
        editor.controls.retain(|label, entity| {
            if rows.iter().any(|row| &row.0 == label) {
                true
            } else {
                world.despawn(*entity);
                false
            }
        });
        let completion_reserve = panel::completion_reserve(editor.draft.tool);
        let groups = panel::ribbon_groups(area, completion_reserve);
        let mut slots: HashMap<&str, usize> = HashMap::new();
        let active_sketch = editor
            .stamp
            .as_ref()
            .is_some_and(|stamp| stamp.sketch.is_some());
        for (label, command) in rows {
            let finish = matches!(command, EditorCommand::Finish | EditorCommand::Complete);
            let width = 48.;
            let group_key = panel::group(&command)
                .strip_prefix("sketch/")
                .unwrap_or("draw");
            let group = groups
                .iter()
                .find(|group| group.key == group_key)
                .unwrap_or(&groups[0]);
            let slot = slots.entry(group_key).or_default();
            let x = if active_sketch {
                group.left + (group.width - group.count as f32 * 50.) / 2. + *slot as f32 * 50.
            } else {
                area.x as f32
            };
            let y = area.y as f32;
            let visible = finish
                || !active_sketch
                || (*slot < group.count
                    && x + width <= (area.x + area.width - f64::from(completion_reserve)) as f32);
            *slot += 1;
            use crate::native_viewport::interface_shell::ribbon;
            let node = if finish {
                ribbon::finish_node(
                    if matches!(command, EditorCommand::Complete) {
                        156.
                    } else if area.x + area.width <= 1400. {
                        8.
                    } else {
                        12.
                    },
                    area.y as f32 + 23.5,
                    area.x + area.width <= 1400.,
                )
            } else {
                ribbon::node(x, y, width)
            };
            let entity = if let Some(entity) = editor.controls.get(&label) {
                *entity
            } else {
                let mut system = SystemState::<Commands>::new(world);
                let entity = {
                    let mut commands = system.get_mut(world).map_err(|e| e.to_string())?;
                    spawn_button(
                        &mut commands,
                        camera,
                        node.clone(),
                        InterfaceControl::button(panel::group(&command), &label),
                        theme,
                        &assets,
                    )
                };
                system.apply(world);
                let icon = panel::icon(&command);
                ribbon::decorate(world, entity, icon);
                bind_command(world, entity, NativeCommand::Sketch(command.clone()))?;
                editor.controls.insert(label.clone(), entity);
                entity
            };
            if world.get::<Node>(entity) != Some(&node) {
                world.entity_mut(entity).insert(node);
            }
            let build_open = crate::session_bridge::native_interface::feature::panel(world)
                .is_some()
                || joint::active(world);
            let mut control = world
                .get_mut::<InterfaceControl>(entity)
                .ok_or("Sketch control was removed")?;
            control.visible = visible;
            control.selected = match command {
                EditorCommand::Support(support::Command::Start) => Some(editor.support.active),
                EditorCommand::Tool(tool) => Some(editor.draft.tool == Some(tool)),
                EditorCommand::Interaction(InteractionCommand::Modify(tool)) => {
                    Some(editor.interaction.modify == Some(tool))
                }
                EditorCommand::Interaction(InteractionCommand::Relation(relation)) => {
                    Some(editor.interaction.relation == Some(relation))
                }
                EditorCommand::Interaction(InteractionCommand::Form(kind)) => Some(
                    editor
                        .interaction
                        .form
                        .as_ref()
                        .is_some_and(|f| f.kind == kind),
                ),
                _ => None,
            };
            control.disabled = (matches!(command, EditorCommand::Complete)
                && editor.draft.points.len() < 2)
                || (matches!(command, EditorCommand::Support(_) | EditorCommand::Begin(_))
                    && build_open);
        }
        panel::synchronize(world, camera, &mut editor, area, canvas)?;
        support::synchronize(world, camera, &editor, canvas)?;
        dynamic::synchronize(world, camera, &services.engine, owner, &editor, canvas)?;
        palette::synchronize(world, camera, services, owner, &editor, canvas)?;
        projection::synchronize(world, camera, &editor, canvas)?;
        annotations::synchronize(world, camera, services, owner, &editor, canvas)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finish_keeps_the_committed_edit_and_reports_the_first_rebuild_failure() {
        let world = World::new();
        let scene = json!({"bodies":[],"errors":[{"feature_id":17,"message":"Profile missing"}]});
        let value = finish_rebuild_feedback(&world, Ok(json!({"result":{"scene":scene}})));
        assert_eq!(value["result"]["scene"], scene);
        assert_eq!(value["committed"], true);
        assert!(value["model_error"]
            .as_str()
            .unwrap()
            .contains("#17 Profile missing"));
        let failed = finish_rebuild_feedback(&world, Err("Kernel stopped".into()));
        assert_eq!(failed["committed"], true);
        assert!(failed["model_error"]
            .as_str()
            .unwrap()
            .contains("Kernel stopped"));
        let clean = finish_rebuild_feedback(&world, Ok(json!({"result":{"scene":{"errors":[]}}})));
        assert!(clean["model_error"].is_null());
    }

    #[test]
    fn a_successful_commit_clears_a_stale_gesture_error() {
        let owner = DocumentContext {
            window_id: "main".into(),
            document_id: "a".into(),
            epoch: 1,
        };
        let mut editor = Editor::default();
        let current = Stamp {
            owner,
            revision: 2,
            sketch: Some("Sketch1".into()),
            basis: None,
        };
        synchronize_stamp(&mut editor, current.clone());
        editor.error = "This segment has no length".into();
        assert!(!synchronize_stamp(&mut editor, current.clone()));
        assert!(!editor.error.is_empty());

        let mut output = json!({});
        committed_feedback(&mut output, &mut editor, Ok(()));
        assert_eq!(output["committed"], json!(true));
        assert!(
            editor.error.is_empty(),
            "a committed gesture must not keep reporting an earlier failure"
        );
    }

    #[test]
    fn replacing_or_mutating_a_document_retires_unfinished_gestures() {
        let owner = DocumentContext {
            window_id: "main".into(),
            document_id: "a".into(),
            epoch: 1,
        };
        let mut editor = Editor::default();
        let original = Stamp {
            owner: owner.clone(),
            revision: 2,
            sketch: Some("Sketch1".into()),
            basis: None,
        };
        synchronize_stamp(&mut editor, original.clone());
        editor.draft.select(Some(CreateTool::Line));
        editor.draft.prepare(SketchPoint::ZERO, false).unwrap();
        assert!(!synchronize_stamp(&mut editor, original.clone()));
        assert_eq!(editor.draft.points.len(), 1);
        let newer = Stamp {
            revision: 3,
            ..original.clone()
        };
        assert!(synchronize_stamp(&mut editor, newer));
        assert!(editor.draft.points.is_empty());
        assert!(editor.draft.tool.is_none());
        let replaced = Stamp {
            owner: DocumentContext { epoch: 2, ..owner },
            ..original
        };
        assert!(synchronize_stamp(&mut editor, replaced));
    }
}
