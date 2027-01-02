//! Native forms over the existing drawing document and guarded engine commands.
use super::*;
use limo_cad_interface::{ChoiceOption, ControlInput};
use limo_cad_sketch::DrawingDocumentDto;
use model::{Draft, Selection};
mod model;
mod panel;
mod paper;
pub(crate) use paper::{number as paper_number, pair as paper_size, Review as PaperCheck};

pub(crate) fn edits_view(world: &World, cmd: &Command) -> bool {
    match cmd {
        Command::Edit(Selection::View(_), _) => true,
        Command::Fields(_) | Command::Apply | Command::Reset => world
            .get_resource::<Editor>()
            .and_then(|e| e.draft.as_ref())
            .is_some_and(|d| matches!(d.selection, Selection::View(_))),
        _ => false,
    }
}

/// The renderer gets a temporary sheet. Export and history continue to read
/// the applied document until the single guarded Apply swap operation.
pub(super) fn preview_order(
    world: &World,
    owner: &DocumentContext,
    revision: u64,
    sheet: &mut std::borrow::Cow<'_, limo_cad_sketch::DrawingSheetDto>,
) -> Result<(), String> {
    let Some(editor) = world.get_resource::<Editor>().filter(|e| {
        e.swapping
            && e.owner.as_ref() == Some(owner)
            && e.revision == revision
            && e.document.active_sheet_id == Some(sheet.id)
            && !e.draft.as_ref().is_some_and(Draft::dirty)
            && !drawing_authoring::owns_panel(world)
    }) else {
        return Ok(());
    };
    if let Some(index) = editor.paper_view {
        paper::swap(sheet.to_mut(), index)?;
    }
    Ok(())
}

pub(crate) fn on_paper(
    world: &World,
    owner: &DocumentContext,
    revision: u64,
) -> Option<PaperCheck> {
    let editor = world.get_resource::<Editor>()?;
    if editor.owner.as_ref() != Some(owner)
        || editor.revision != revision
        || workspace(world) != Workspace::Drawing
        || drawing_authoring::owns_panel(world)
    {
        return None;
    }
    let index = editor.paper_view?;
    editor.reading.filter(|r| r.index == index)
}
mod tables;
#[cfg(test)]
mod tests;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Command {
    Annotation(u64, drawing_authoring::Command),
    SheetChoice,
    ViewChoice,
    Sheet,
    Table(tables::Table),
    TableRow(tables::Table),
    NewRow(tables::Table),
    DeleteRow,
    Edit(Selection, usize),
    Apply,
    Reset,
    AutoLayout,
    Fields(i32),
    Paper,
    PaperView(i32),
    EditPaperView,
    TryFullSize,
    SlideView(usize),
    RestoreSlide,
    SwapPreview,
    ApplySwap,
}
#[derive(Resource, Default)]
struct Editor {
    owner: Option<DocumentContext>,
    revision: u64,
    document: Arc<DrawingDocumentDto>,
    draft: Option<Draft>,
    pending_selection: Option<Selection>,
    page: usize,
    paper_view: Option<usize>,
    swapping: bool,
    start_at_scale: bool,
    reading: Option<PaperCheck>,
    message: String,
    widgets: Widgets,
}
pub(super) fn retire_document(world: &mut World, owner: &DocumentContext, closed: bool) {
    let retire = world.get_resource::<Editor>().is_some_and(|editor| {
        super::same_document(editor.owner.as_ref(), owner)
            && (closed || !editor.draft.as_ref().is_some_and(Draft::dirty))
    });
    if retire {
        let mut editor = world.remove_resource::<Editor>().unwrap();
        editor.widgets.begin();
        editor.widgets.finish(world);
    }
}

fn options(rows: Vec<(u64, String)>) -> Vec<ChoiceOption> {
    rows.into_iter()
        .map(|(id, label)| ChoiceOption {
            value: id.to_string(),
            label,
            disabled: false,
        })
        .collect()
}
fn choose(options: &[ChoiceOption], current: &str, input: &ControlInput) -> Result<String, String> {
    cam::choose(options, current, input).map_err(|_| "Choose an available drawing value".into())
}
fn native(command: Command) -> NativeCommand {
    NativeCommand::Drawing(command)
}
pub(crate) fn guard_ribbon_edit(world: &World, operation: &str) -> Result<(), String> {
    if operation.starts_with("drawing_") && workspace(world) == Workspace::Drawing {
        drawing_authoring::guard(world)?;
        guard_sheet_edit(world)?;
    }
    Ok(())
}
/// Tab/file transitions must not discard unapplied drawing or annotation fields.
/// Keep this owner-scoped so an unrelated window cannot block the transition.
pub(crate) fn guard_document_switch(world: &World, owner: &DocumentContext) -> Result<(), String> {
    drawing_authoring::guard_document_switch(world, owner)?;
    if world.get_resource::<Editor>().is_some_and(|editor| {
        super::same_document(editor.owner.as_ref(), owner)
            && editor.draft.as_ref().is_some_and(Draft::dirty)
    }) {
        return Err("Apply or reset the drawing edit before switching documents".into());
    }
    Ok(())
}

pub(super) fn guard_sheet_edit(world: &World) -> Result<(), String> {
    if world
        .get_resource::<Editor>()
        .and_then(|e| e.draft.as_ref())
        .is_some_and(Draft::dirty)
    {
        return Err("Apply or reset the drawing edit first".into());
    }
    Ok(())
}
pub(crate) fn reduce(
    world: &mut World,
    handle: &NativeInterfaceHandle,
    engine: &AppState,
    bridge: &SessionBridgeState,
    action: &NativeInterfaceAction,
    command: &Command,
) -> Result<Value, String> {
    if let Command::Annotation(serial, command) = command {
        return drawing_authoring::reduce(world, handle, engine, bridge, action, *serial, command);
    }
    drawing_authoring::guard(world)?;
    let receipt = bridge.native_document_receipt(engine, &action.context)?;
    bridge
        .with_native_document_owner(engine, &action.context, || handle.validate_action(action))?;
    let mut editor = world
        .remove_resource::<Editor>()
        .ok_or("Open the Drawing workspace")?;
    let result = (|| {
        if workspace(world) != Workspace::Drawing
            || editor.owner.as_ref() != Some(&receipt.owner)
            || editor.revision != receipt.revision
        {
            return Err("Drawing changed; use the refreshed controls".into());
        }
        if let Command::Edit(selection, index) = command {
            let draft = editor
                .draft
                .as_mut()
                .filter(|d| d.selection == *selection)
                .ok_or("Drawing selection changed")?;
            let field = draft
                .fields
                .get(*index)
                .ok_or("Drawing field was removed")?;
            let text = if matches!(field.kind, model::Kind::Body) {
                choose(
                    &panel::body_options(world, &field.text),
                    &field.text,
                    &action.control.input,
                )?
            } else if let model::Kind::Choice(values) = field.kind {
                choose(
                    &values
                        .iter()
                        .map(|(value, label)| ChoiceOption {
                            value: (*value).into(),
                            label: (*label).into(),
                            disabled: false,
                        })
                        .collect::<Vec<_>>(),
                    &field.text,
                    &action.control.input,
                )?
            } else {
                match &action.control.input {
                    ControlInput::SetValue(text) => text.clone(),
                    ControlInput::Key(_) => return Ok(json!({"handled":true})),
                    input if super::super::super::is_activation(input) => {
                        return Ok(json!({"focused":true}));
                    }
                    _ => return Err("Edit the drawing field with text".into()),
                }
            };
            draft.set(*index, text)?;
            editor.message.clear();
            return Ok(json!({"changed":true}));
        }
        if matches!(
            command,
            Command::Paper
                | Command::PaperView(_)
                | Command::EditPaperView
                | Command::TryFullSize
                | Command::SlideView(_)
                | Command::RestoreSlide
                | Command::SwapPreview
        ) {
            if !super::super::super::is_activation(&action.control.input) {
                return Err("Activate an On paper control".into());
            }
            let sheet = editor
                .document
                .sheets
                .iter()
                .find(|s| Some(s.id) == editor.document.active_sheet_id)
                .ok_or("Select a sheet to review")?;
            if matches!(command, Command::SwapPreview) {
                if !editor.reading.is_some_and(|r| {
                    Some(r.index) == editor.paper_view
                        && r.order.is_some_and(|p| p.offer || p.preview)
                }) {
                    return Err("Review the pair on this sheet again".into());
                }
                editor.swapping = !editor.swapping;
                editor.message.clear();
                return Ok(json!({"updated":true}));
            }
            editor.swapping = false;
            editor.paper_view = match (editor.paper_view, command) {
                (None, Command::Paper) => Some(
                    sheet
                        .views
                        .iter()
                        .position(|v| {
                            editor
                                .draft
                                .as_ref()
                                .is_some_and(|d| d.selection == Selection::View(v.id))
                        })
                        .unwrap_or(0),
                ),
                (Some(i), Command::SlideView(_) | Command::RestoreSlide) => {
                    let view = sheet.views.get(i).ok_or("Select a drawing view")?;
                    let check = editor
                        .reading
                        .filter(|r| r.index == i)
                        .ok_or("Review the current view first")?;
                    let draft = editor
                        .draft
                        .as_mut()
                        .filter(|d| d.selection == Selection::View(view.id))
                        .ok_or("Return to the edited view first")?;
                    if let Command::SlideView(axis) = command {
                        let position = check
                            .slides
                            .get(*axis)
                            .copied()
                            .flatten()
                            .ok_or("No clear slide in that direction")?;
                        let path = ["/position/0", "/position/1"][*axis];
                        let field = draft
                            .fields
                            .iter()
                            .position(|f| f.path == path)
                            .ok_or("Missing view position")?;
                        let old = draft.fields[field].text.clone();
                        draft.set(field, position.to_string())?;
                        draft.previous_position = Some((field, old));
                    } else {
                        let (field, text) = draft
                            .previous_position
                            .clone()
                            .ok_or("No slide to restore")?;
                        draft.set(field, text)?;
                    }
                    editor.message.clear();
                    Some(i)
                }
                (Some(i), Command::EditPaperView | Command::TryFullSize) => {
                    if editor.draft.as_ref().is_some_and(Draft::dirty) {
                        return Err("Apply or reset the drawing edit first".into());
                    }
                    let view = sheet.views.get(i).ok_or("Select a view first")?;
                    let mut draft = Draft::new(&editor.document, Selection::View(view.id))?;
                    let preview = matches!(command, Command::TryFullSize);
                    if preview {
                        if !editor
                            .reading
                            .is_some_and(|r| r.index == i && r.can_try_full_size())
                        {
                            return Err("Choose a scaled orthographic view first".into());
                        }
                        let field = draft
                            .fields
                            .iter()
                            .position(|f| f.path == "/scale")
                            .ok_or("Select a view first")?;
                        draft.set(field, "1".into())?;
                    }
                    editor.draft = Some(draft);
                    editor.start_at_scale = true;
                    editor.message.clear();
                    preview.then_some(i)
                }
                (Some(i), Command::PaperView(step)) => Some(
                    i.saturating_add_signed(*step as isize)
                        .min(sheet.views.len().saturating_sub(1)),
                ),
                _ => None,
            };
            return Ok(json!({"updated":true}));
        }
        let dirty = editor.draft.as_ref().is_some_and(Draft::dirty);
        if dirty
            && matches!(
                command,
                Command::SheetChoice
                    | Command::ViewChoice
                    | Command::Sheet
                    | Command::AutoLayout
                    | Command::ApplySwap
                    | Command::Table(_)
                    | Command::TableRow(_)
                    | Command::NewRow(_)
                    | Command::DeleteRow
            )
        {
            return Err("Apply or reset the drawing edit first".into());
        }
        let mut request = None;
        match command {
            Command::TableRow(table) => {
                let sheet = editor
                    .document
                    .active_sheet_id
                    .ok_or("Create a sheet first")?;
                let current = editor
                    .draft
                    .as_ref()
                    .and_then(|d| match d.selection {
                        Selection::Row(_, t, id) if t == *table => Some(id.to_string()),
                        _ => None,
                    })
                    .unwrap_or_else(|| "0".into());
                let row = choose(
                    &options(tables::rows(&editor.document, sheet, *table)?),
                    &current,
                    &action.control.input,
                )?
                .parse::<u64>()
                .map_err(|_| "Invalid drawing row")?;
                editor.draft = Some(Draft::new(
                    &editor.document,
                    if row == 0 {
                        Selection::Table(sheet, *table)
                    } else {
                        Selection::Row(sheet, *table, row)
                    },
                )?);
                editor.page = 0;
            }
            Command::SheetChoice => {
                let id = choose(
                    &options(model::sheets(&editor.document)),
                    &editor
                        .document
                        .active_sheet_id
                        .map_or(String::new(), |id| id.to_string()),
                    &action.control.input,
                )?
                .parse::<u64>()
                .map_err(|_| "Invalid sheet")?;
                editor.pending_selection = Some(Selection::Sheet(id));
                request = Some(("drawing_select_sheet", json!({"sheet_id":id})));
            }
            Command::ViewChoice => {
                let current = editor
                    .draft
                    .as_ref()
                    .and_then(|d| match d.selection {
                        Selection::View(id) => Some(id.to_string()),
                        _ => None,
                    })
                    .unwrap_or_default();
                let id = choose(
                    &options(model::views(&editor.document)),
                    &current,
                    &action.control.input,
                )?
                .parse::<u64>()
                .map_err(|_| "Invalid view")?;
                editor.draft = Some(Draft::new(&editor.document, Selection::View(id))?);
                editor.page = 0;
            }
            _ => {
                if !super::super::super::is_activation(&action.control.input) {
                    return Err("Activate a drawing control".into());
                }
                match command {
                    Command::Table(table) | Command::NewRow(table) => {
                        let sheet = editor
                            .document
                            .active_sheet_id
                            .ok_or("Create a sheet first")?;
                        let selection = if matches!(command, Command::NewRow(_)) {
                            Selection::NewRow(sheet, *table)
                        } else {
                            Selection::Table(sheet, *table)
                        };
                        let mut draft = Draft::new(&editor.document, selection)?;
                        if matches!(selection, Selection::NewRow(_, tables::Table::Bom)) {
                            let existing = tables::sheet(&editor.document, sheet)?;
                            if let Some((id, name)) = world
                                .get_resource::<NativeRenderedDocument>()
                                .and_then(|rendered| {
                                    rendered.bodies.iter().find(|(id, _)| {
                                        !existing.bom.iter().any(|row| {
                                            row.body_id.is_some_and(|body| body.0 == *id)
                                        })
                                    })
                                })
                            {
                                for (path, text) in
                                    [("/body_id", id.to_string()), ("/description", name.clone())]
                                {
                                    let index = draft
                                        .fields
                                        .iter()
                                        .position(|field| field.path == path)
                                        .ok_or("BOM field was removed")?;
                                    draft.set(index, text)?;
                                }
                            }
                        }
                        editor.draft = Some(draft);
                        editor.page = 0;
                    }
                    Command::DeleteRow => {
                        let selection =
                            editor.draft.as_ref().ok_or("Select a table row")?.selection;
                        let next = tables::delete(&editor.document, selection)?;
                        let (sheet, table) =
                            tables::context(selection).ok_or("Select a table row")?;
                        editor.pending_selection = Some(Selection::Table(sheet, table));
                        request = Some((
                            "drawing_set_document",
                            serde_json::to_value(next).map_err(|e| e.to_string())?,
                        ));
                    }
                    Command::Sheet => {
                        let id = editor
                            .document
                            .active_sheet_id
                            .ok_or("Create a sheet first")?;
                        editor.draft = Some(Draft::new(&editor.document, Selection::Sheet(id))?);
                        editor.page = 0;
                    }
                    Command::Apply => {
                        if !dirty {
                            return Ok(json!({"unchanged":true}));
                        }
                        let draft = editor.draft.as_ref().ok_or("Select a sheet or view")?;
                        editor.pending_selection = Some(draft.committed_selection());
                        request = Some(if matches!(draft.selection, Selection::View(_)) {
                            (
                                "drawing_update_view",
                                serde_json::to_value(draft.view_edit(&editor.document)?)
                                    .map_err(|e| e.to_string())?,
                            )
                        } else {
                            (
                                "drawing_set_document",
                                serde_json::to_value(draft.apply(&editor.document)?)
                                    .map_err(|e| e.to_string())?,
                            )
                        });
                    }
                    Command::Reset => {
                        editor.draft = editor
                            .draft
                            .as_ref()
                            .map(|d| {
                                Draft::new(
                                    &editor.document,
                                    match d.selection {
                                        Selection::NewRow(sheet, table) => {
                                            Selection::Table(sheet, table)
                                        }
                                        selection => selection,
                                    },
                                )
                            })
                            .transpose()?;
                    }
                    Command::ApplySwap => {
                        let review = editor
                            .reading
                            .filter(|r| {
                                Some(r.index) == editor.paper_view
                                    && r.order.is_some_and(|p| p.preview && p.offer)
                                    && editor.swapping
                            })
                            .ok_or("Preview the two positions first")?;
                        let mut next = (*editor.document).clone();
                        let sheet = next
                            .sheets
                            .get_mut(review.sheet - 1)
                            .filter(|s| Some(s.id) == next.active_sheet_id)
                            .ok_or("Review the current sheet again")?;
                        paper::swap(sheet, review.index)?;
                        model::return_released_sheets_to_draft(&editor.document, &mut next);
                        next.validate()?;
                        request = Some((
                            "drawing_set_document",
                            serde_json::to_value(next).map_err(|e| e.to_string())?,
                        ));
                    }
                    Command::AutoLayout => {
                        let next = model::auto_layout(
                            &editor.document,
                            native_viewport::interface_geometry(world).scene,
                        )?;
                        editor.pending_selection = next
                            .sheets
                            .iter()
                            .find(|s| Some(s.id) == next.active_sheet_id)
                            .and_then(|s| s.views.first())
                            .map(|v| Selection::View(v.id));
                        request = Some((
                            "drawing_set_document",
                            serde_json::to_value(next).map_err(|e| e.to_string())?,
                        ));
                    }
                    Command::Fields(delta) => {
                        editor.page = editor.page.saturating_add_signed(*delta as isize)
                    }
                    _ => unreachable!(),
                }
            }
        }
        editor.message.clear();
        if let Some((operation, args)) = request {
            if worker::available(world) {
                let expected_owner = receipt.owner.clone();
                return worker::enqueue_operation(
                    world,
                    receipt.owner.clone(),
                    receipt.revision,
                    operation.into(),
                    args,
                    move |world, services, result| {
                        let result = result.inspect_err(|error| {
                            if let Some(mut editor) = world.get_resource_mut::<Editor>() {
                                if editor.owner.as_ref() == Some(&expected_owner) {
                                    editor.message = error.clone();
                                }
                            }
                        })?;
                        Ok(finish_mutation(
                            &services.engine,
                            &services.bridge,
                            world,
                            operation,
                            result,
                        ))
                    },
                );
            }
            let result = bridge.apply_native_mutation_at(
                engine,
                &receipt.owner,
                receipt.revision,
                operation,
                &args,
                || handle.validate_action(action),
            )?;
            return Ok(finish_mutation(engine, bridge, world, operation, result));
        }
        Ok(json!({"updated":true}))
    })();
    if let Err(error) = &result {
        editor.message = error.clone();
    }
    world.insert_resource(editor);
    result
}

pub(super) fn synchronize(
    world: &mut World,
    camera: Entity,
    services: &NativeServices,
    owner: &DocumentContext,
    (height, side): (f32, f32),
    active: bool,
    state: &Workbench,
) -> Result<(), String> {
    let mut editor = world.remove_resource::<Editor>().unwrap_or_default();
    editor.widgets.begin();
    editor.reading = None;
    let result = (|| {
        if !active {
            editor.paper_view = None;
            if editor
                .owner
                .as_ref()
                .is_some_and(|previous| previous != owner)
                && (super::same_document(editor.owner.as_ref(), owner)
                    || !editor.draft.as_ref().is_some_and(Draft::dirty))
            {
                // Retire replaced incarnations and clean inactive snapshots.
                // A different live tab must never silently discard a dirty
                // draft; ordinary tab/file switches are guarded before enqueue.
                editor.owner = None;
                editor.document = Arc::default();
                editor.draft = None;
                editor.pending_selection = None;
                editor.message.clear();
            }
            return Ok(());
        }
        let receipt = services
            .bridge
            .native_document_receipt(&services.engine, owner)?;
        if editor.owner.as_ref() != Some(owner) || editor.revision != receipt.revision {
            let same_document = super::same_document(editor.owner.as_ref(), owner);
            if editor.owner.as_ref() != Some(owner) {
                editor.pending_selection = None;
            }
            let selected = same_document
                .then(|| {
                    editor
                        .pending_selection
                        .take()
                        .or_else(|| editor.draft.as_ref().map(|d| d.selection))
                })
                .flatten();
            editor.document = state
                .paper_document
                .as_ref()
                .filter(|(previous, _)| previous == &receipt)
                .map(|(_, document)| Arc::clone(document))
                .unwrap_or_else(|| services.engine.shared_drawing_snapshot());
            editor.paper_view = None;
            editor.swapping = false;
            editor.owner = Some(owner.clone());
            editor.revision = receipt.revision;
            let selected = selected
                .filter(|s| match s {
                    Selection::Sheet(id) => Some(*id) == editor.document.active_sheet_id,
                    Selection::View(id) => model::views(&editor.document)
                        .iter()
                        .any(|(view, _)| view == id),
                    selection => tables::context(*selection).is_some_and(|(id, _)| {
                        Some(id) == editor.document.active_sheet_id
                            && !matches!(selection, Selection::NewRow(..))
                            && tables::record(&editor.document, *selection).is_ok()
                    }),
                })
                .or_else(|| editor.document.active_sheet_id.map(Selection::Sheet));
            editor.draft = selected
                .map(|s| Draft::new(&editor.document, s))
                .transpose()?;
            editor.page = 0;
            editor.message.clear();
        }
        if drawing_authoring::owns_panel(world) {
            editor.paper_view = None;
            Ok(())
        } else if let Some(index) = editor.paper_view {
            let reading =
                PaperCheck::read(world, &editor, state, index).ok_or("Select a sheet to review")?;
            editor.reading = Some(reading);
            reading.mark(world, camera, state, &mut editor.widgets);
            if annie::answering_paper(world) {
                Ok(())
            } else {
                paper::paint(world, camera, &mut editor, reading, height, side)
            }
        } else {
            panel::paint(world, camera, &mut editor, height, side, state)
        }
    })();
    if !editor
        .reading
        .is_some_and(|r| r.order.is_some_and(|p| p.preview))
    {
        editor.swapping = false;
    }
    editor.widgets.finish(world);
    world.insert_resource(editor);
    result
}
