//! Sketch groups and contextual editors use the same retained controls as
//! the rest of the application. Geometry is never edited through JSON text.
use super::*;
use crate::native_viewport::interface_shell::{self, fields, ribbon::Icon};
use crate::session_bridge::native_interface::controller::chrome::{rect, Widgets};
use limo_cad_interface::{Field, KeyChord};

#[derive(Resource, Default)]
struct Panel {
    widgets: Widgets,
    field: Option<Entity>,
    dimension_generation: Option<u64>,
    dimension_focused: bool,
    form_fields: HashMap<usize, (Entity, u64, u64)>,
    form_id: Option<u64>,
    scroll: f32,
    max_scroll: f32,
    form_area: Option<InterfaceRect>,
}

pub(super) fn retry_dimension_focus(world: &mut World) {
    if let Some(mut panel) = world.get_resource_mut::<Panel>() {
        // Modeling's busy frame disables controls and retires field focus.
        // Let the next enabled presentation focus the surviving editor again.
        panel.dimension_focused = false;
    }
}

pub(super) fn dimension_field(world: &World, generation: u64) -> Option<Entity> {
    let p = world.get_resource::<Panel>()?;
    if p.dimension_generation != Some(generation) {
        return None;
    }
    p.field
}

pub(super) fn matches_trial(
    world: &World,
    editor: &Editor,
    field: Entity,
    trial: &dimension::Trial,
) -> bool {
    editor.interaction.dimension.as_ref() == Some(&trial.draft)
        && world
            .get::<bevy::text::EditableText>(field)
            .is_some_and(|b| !b.is_composing() && b.value().to_string() == trial.draft)
}

pub(super) fn dimension_value_edited(world: &World, generation: u64) -> bool {
    dimension_field(world, generation)
        .and_then(|field| world.get::<fields::ValueEdited>(field))
        .is_some_and(|edited| edited.0)
}

// Text can still be in the widget, queued on blur, or already accepted by
// the field reducer. None of those states commits the value to the sketch.
pub(super) fn pending_dimension(world: &World, editor: &Editor) -> bool {
    let edit = &editor.interaction;
    edit.dimension.is_some()
        && !edit.dimension_reference
        && (edit.dimension_edited
            || dimension_value_edited(world, editor.form_serial)
            || dimension_field(world, editor.form_serial)
                .is_some_and(|field| fields::has_pending_input(world, field)))
}

#[derive(Clone, Copy)]
pub(super) struct RibbonGroup {
    pub key: &'static str,
    pub label: &'static str,
    pub left: f32,
    pub width: f32,
    pub count: usize,
    pub menu: bool,
}
pub(super) fn completion_reserve(tool: Option<CreateTool>) -> f32 {
    if tool == Some(CreateTool::Spline) {
        312.
    } else {
        156.
    }
}

pub(crate) fn focus_adjacent_form_field(
    world: &mut World,
    handle: &NativeInterfaceHandle,
    current: Entity,
    backwards: bool,
) -> Result<bool, String> {
    let Some(editor) = world.get_resource::<Editor>() else {
        return Ok(false);
    };
    let Some(form) = editor.interaction.form.as_ref() else {
        return Ok(false);
    };
    let Some(stamp) = editor.stamp.as_ref().filter(|stamp| stamp.sketch.is_some()) else {
        return Ok(false);
    };
    let Some(panel) = world.get_resource::<Panel>() else {
        return Ok(false);
    };
    let Some((&index, &(_, id, binding))) = panel
        .form_fields
        .iter()
        .find(|(_, (entity, id, _))| *entity == current && *id == form.id)
    else {
        return Ok(false);
    };
    let next = if backwards {
        index.checked_sub(1)
    } else {
        index
            .checked_add(1)
            .filter(|next| *next < form.values.len())
    };
    let Some((target, target_id, target_binding)) =
        next.and_then(|next| panel.form_fields.get(&next)).copied()
    else {
        return Ok(false);
    };
    if id != target_id
        || handle.focused_key() != Some(limo_cad_interface::ControlKey(current.to_bits()))
    {
        return Ok(false);
    }
    for (entity, expected_binding) in [(current, binding), (target, target_binding)] {
        if world.get::<InterfaceControl>(entity).is_none_or(|control| {
            control.binding != expected_binding
                || !control.visible
                || control.disabled
                || !matches!(
                    control.field,
                    Field::Text {
                        read_only: false,
                        ..
                    }
                )
        }) {
            return Ok(false);
        }
    }
    let source = handle.resolve_retained(limo_cad_interface::ControlKey(current.to_bits()))?;
    if source.context != stamp.owner || source.control.binding() != binding {
        return Err("The sketch form field changed before focus could move".into());
    }
    let Ok(target) = handle.resolve_retained(limo_cad_interface::ControlKey(target.to_bits()))
    else {
        return Ok(false);
    };
    if target.context != source.context || target.control.binding() != target_binding {
        return Err("The sketch form field changed before focus could move".into());
    }
    handle.prepare_activation(&target)?;
    fields::after_window_input(world, handle)?;
    Ok(true)
}

pub(super) fn ribbon_groups(area: InterfaceRect, completion_reserve: f32) -> Vec<RibbonGroup> {
    let mut groups: Vec<_> = [
        ("draw", "DRAW", 6, true),
        ("edit", "EDIT", 5, true),
        ("dimension", "DIMENSION", 1, false),
        ("repeat", "REPEAT", 3, true),
        ("constrain", "CONSTRAIN", 5, true),
        ("selection", "SELECT", 1, false),
    ]
    .into_iter()
    .map(|(key, label, count, menu)| RibbonGroup {
        key,
        label,
        count,
        menu,
        left: 0.,
        width: 0.,
    })
    .collect();
    let available = (area.width as f32 - completion_reserve).max(0.);
    let width = |group: &RibbonGroup| {
        group.count as f32 * 50. + if group.key == "dimension" { 20. } else { 8. }
    };
    let total = |groups: &[RibbonGroup]| groups.iter().map(width).sum::<f32>();
    for slot in (1..6).rev() {
        for index in (0..groups.len()).rev() {
            if total(&groups) <= available {
                break;
            }
            if groups[index].count > slot {
                groups[index].count -= 1;
            }
        }
    }
    let mut left = area.x as f32 - 4.;
    for group in &mut groups {
        group.left = left;
        group.width = width(group);
        left += group.width;
    }
    groups
}
pub(super) fn icon(command: &EditorCommand) -> Icon {
    match command {
        EditorCommand::Support(_) | EditorCommand::Begin(_) | EditorCommand::Edit(_) => {
            Icon::Sketch
        }
        EditorCommand::Finish | EditorCommand::Complete => Icon::Finish,
        EditorCommand::Cancel => Icon::Cancel,
        EditorCommand::Palette(_) => Icon::Settings,
        EditorCommand::Interaction(command) => match command {
            InteractionCommand::Modify(ModifyTool::Trim) => Icon::Trim,
            InteractionCommand::Modify(ModifyTool::Extend) => Icon::Extend,
            InteractionCommand::Modify(ModifyTool::Break) => Icon::Break,
            InteractionCommand::Relation(relation) => Icon::Relation(relation.icon()),
            InteractionCommand::Dimension => Icon::Dimension,
            InteractionCommand::Form(kind) => match kind {
                FormKind::MoveCopy => Icon::MoveCopy,
                FormKind::Offset => Icon::Offset,
                FormKind::Fillet => Icon::Fillet,
                FormKind::Mirror => Icon::Mirror,
                FormKind::RectangularPattern => Icon::RectangularPattern,
                FormKind::CircularPattern => Icon::CircularPattern,
                FormKind::Polygon => Icon::Polygon,
                _ => Icon::Pencil,
            },
            _ => Icon::Select,
        },
        EditorCommand::Size { .. } => Icon::Dimension,
        EditorCommand::Projection(_) => Icon::Layers,
        EditorCommand::Tool(tool) => match tool {
            CreateTool::Line => Icon::Line,
            CreateTool::MidpointLine => Icon::MidpointLine,
            CreateTool::Rectangle(_) => Icon::Rectangle,
            CreateTool::Circle(_) => Icon::Circle,
            CreateTool::Arc3Point | CreateTool::ArcCenter => Icon::Arc,
            CreateTool::Slot(_) => Icon::Slot,
            CreateTool::Point => Icon::Point,
            CreateTool::Spline => Icon::Spline,
        },
    }
}

pub(super) fn group(command: &EditorCommand) -> &'static str {
    match command {
        EditorCommand::Projection(_) => "sketch/edit",
        EditorCommand::Palette(_) => "sketch/selection",
        EditorCommand::Interaction(
            InteractionCommand::Relation(_)
            | InteractionCommand::ConstraintInfo(_)
            | InteractionCommand::DeleteConstraint,
        ) => "sketch/constrain",
        EditorCommand::Interaction(
            InteractionCommand::Dimension
            | InteractionCommand::EditDimension(_)
            | InteractionCommand::FollowDimension { .. }
            | InteractionCommand::DeleteDimension
            | InteractionCommand::DimensionReference
            | InteractionCommand::RepositionDimension
            | InteractionCommand::DimensionText(_)
            | InteractionCommand::TryDimension
            | InteractionCommand::ApplyDimension
            | InteractionCommand::CancelDimension,
        ) => "sketch/dimension",
        EditorCommand::Interaction(InteractionCommand::Select) => "sketch/selection",
        EditorCommand::Interaction(InteractionCommand::Form(kind)) => kind.group(),
        EditorCommand::Interaction(_) => "sketch/edit",
        _ => "sketch/draw",
    }
}
pub(super) fn synchronize(
    world: &mut World,
    camera: Entity,
    editor: &mut Editor,
    area: InterfaceRect,
    canvas: InterfaceRect,
) -> Result<(), String> {
    let mut panel = world.remove_resource::<Panel>().unwrap_or_default();
    let result = (|| {
        let active = editor.stamp.as_ref().is_some_and(|s| s.sketch.is_some());
        let completion_reserve = completion_reserve(editor.draft.tool);
        panel.widgets.begin();
        let window_height = interface_shell::window_ui_size(world).map_or(860., |size| size.y);
        if active {
            for group in ribbon_groups(area, completion_reserve) {
                let RibbonGroup {
                    key,
                    label,
                    left,
                    width,
                    menu,
                    ..
                } = group;
                let mut c =
                    InterfaceControl::button(format!("sketch/{key}"), format!("{label} tools"));
                c.expanded = menu.then_some(editor.interaction.menu == Some(key));
                c.disabled = !menu;
                if !menu {
                    c.role = "heading".into();
                }
                let mut bounds = rect(left, area.y as f32 + 54., width, 18.);
                bounds.justify_content = JustifyContent::Center;
                let entity = panel.widgets.button(
                    world,
                    camera,
                    &format!("group-{key}"),
                    c,
                    Some(label),
                    NativeCommand::Sketch(EditorCommand::Interaction(InteractionCommand::Menu(
                        if editor.interaction.menu == Some(key) {
                            None
                        } else {
                            Some(key)
                        },
                    ))),
                    bounds,
                    None,
                    24,
                )?;
                interface_shell::caption_size(world, entity, 10.);
                interface_shell::center_caption(world, entity);
                interface_shell::ribbon::group_caption(
                    world,
                    entity,
                    width - if menu { 12. } else { 0. },
                );
                if menu {
                    let ink = crate::native_viewport::ui::theme(world).mute;
                    panel.widgets.glyph(
                        (world, camera),
                        &format!("chevron-{key}"),
                        Node {
                            width: px(10.),
                            height: px(10.),
                            margin: UiRect::left(px(2.)),
                            flex_shrink: 0.,
                            ..default()
                        },
                        Icon::ChevronDown,
                        ink,
                        1,
                    );
                    panel
                        .widgets
                        .parent(world, &format!("chevron-{key}"), entity);
                }
                panel.widgets.panel(
                    world,
                    camera,
                    &format!("divider-{key}"),
                    rect(left + width - 1., area.y as f32 - 6., 1., 92.),
                    crate::native_viewport::ui::theme(world).edge,
                    24,
                );
            }
            if let Some(menu) = editor.interaction.menu {
                let mut rows: Vec<(String, EditorCommand)> = match menu {
                    "draw" => [
                        CreateTool::Line,
                        CreateTool::Arc3Point,
                        CreateTool::ArcCenter,
                        CreateTool::Spline,
                        CreateTool::Rectangle(RectangleMode::TwoPoint),
                        CreateTool::Rectangle(RectangleMode::Center),
                        CreateTool::Circle(CircleMode::CenterDiameter),
                        CreateTool::Circle(CircleMode::TwoPoint),
                        CreateTool::Slot(SlotMode::CenterToCenter),
                        CreateTool::Slot(SlotMode::Overall),
                        CreateTool::Slot(SlotMode::CenterPoint),
                        CreateTool::MidpointLine,
                        CreateTool::Point,
                    ]
                    .into_iter()
                    .map(|t| (t.label().into(), EditorCommand::Tool(t)))
                    .chain(std::iter::once((
                        "Polygon".into(),
                        EditorCommand::Interaction(InteractionCommand::Form(FormKind::Polygon)),
                    )))
                    .collect(),
                    "constrain" => constraints::Relation::ALL
                        .into_iter()
                        .map(|t| {
                            (
                                t.label().into(),
                                EditorCommand::Interaction(InteractionCommand::Relation(t)),
                            )
                        })
                        .collect(),
                    "repeat" => [
                        FormKind::Mirror,
                        FormKind::RectangularPattern,
                        FormKind::CircularPattern,
                    ]
                    .into_iter()
                    .map(|kind| {
                        (
                            kind.label().into(),
                            EditorCommand::Interaction(InteractionCommand::Form(kind)),
                        )
                    })
                    .collect(),
                    _ => {
                        let mut rows = vec![
                            (
                                "Trim".into(),
                                EditorCommand::Interaction(InteractionCommand::Modify(
                                    ModifyTool::Trim,
                                )),
                            ),
                            (
                                "Extend".into(),
                                EditorCommand::Interaction(InteractionCommand::Modify(
                                    ModifyTool::Extend,
                                )),
                            ),
                            (
                                "Break".into(),
                                EditorCommand::Interaction(InteractionCommand::Modify(
                                    ModifyTool::Break,
                                )),
                            ),
                        ];
                        rows.extend(
                            [
                                FormKind::Fillet,
                                FormKind::Chamfer,
                                FormKind::Offset,
                                FormKind::MoveCopy,
                                FormKind::Scale,
                            ]
                            .into_iter()
                            .map(|kind| {
                                (
                                    kind.label().into(),
                                    EditorCommand::Interaction(InteractionCommand::Form(kind)),
                                )
                            }),
                        );
                        rows.push((
                            "Delete selected".into(),
                            EditorCommand::Interaction(InteractionCommand::Delete),
                        ));
                        rows.push((
                            "Sketch Dimension".into(),
                            EditorCommand::Interaction(InteractionCommand::Dimension),
                        ));
                        rows.push((
                            "Select".into(),
                            EditorCommand::Interaction(InteractionCommand::Select),
                        ));
                        rows.push((
                            "Project".into(),
                            EditorCommand::Projection(projection::Command::Open),
                        ));
                        rows
                    }
                };
                if menu == "draw" {
                    let polygon = rows.pop().unwrap();
                    rows.insert(8, polygon);
                }
                let top = area.y as f32 + 86.;
                let separator_before = |command: &EditorCommand| {
                    menu == "draw"
                        && matches!(
                            command,
                            EditorCommand::Tool(
                                CreateTool::Rectangle(RectangleMode::TwoPoint)
                                    | CreateTool::MidpointLine
                            )
                        )
                };
                let extra = rows
                    .iter()
                    .filter(|(_, command)| separator_before(command))
                    .count() as f32
                    * 9.;
                let columns = if top + rows.len() as f32 * 28. + extra + 8. > window_height {
                    2
                } else {
                    1
                };
                let rows_per_column = rows.len().div_ceil(columns).max(1);
                let menu_width = 240. * columns as f32;
                let left = ribbon_groups(area, completion_reserve)
                    .iter()
                    .find(|group| group.key == menu)
                    .map_or(area.x as f32, |group| group.left)
                    .min((area.x + area.width) as f32 - menu_width)
                    .max(0.);
                let theme = crate::native_viewport::ui::theme(world);
                panel.widgets.backdrop(
                    (world, camera),
                    "menu-backdrop",
                    "sketch-menu",
                    NativeCommand::Sketch(EditorCommand::Interaction(InteractionCommand::Menu(
                        None,
                    ))),
                    rect(0., 0., (area.x + area.width) as f32, window_height),
                    59,
                )?;
                let mut menu_bounds = rect(
                    left,
                    top,
                    menu_width,
                    rows_per_column as f32 * 28. + extra + 8.,
                );
                menu_bounds.border = UiRect::all(px(1.));
                menu_bounds.border_radius = BorderRadius::all(px(4.));
                panel.widgets.panel(
                    world,
                    camera,
                    "menu",
                    menu_bounds,
                    theme.header.with_alpha(1.),
                    60,
                );
                world
                    .entity_mut(panel.widgets.entity("menu").unwrap())
                    .insert(bevy::ui::BoxShadow::new(
                        Color::BLACK.with_alpha(0.4),
                        px(0.),
                        px(12.),
                        px(0.),
                        px(32.),
                    ));
                let mut y = top + 4.;
                for (index, (label, command)) in rows.into_iter().enumerate() {
                    let left = left + (index / rows_per_column) as f32 * 240.;
                    let row = index % rows_per_column;
                    if row == 0 {
                        y = top + 4.;
                    } else if separator_before(&command) {
                        panel.widgets.panel(
                            world,
                            camera,
                            &format!("menu-separator-{index}"),
                            rect(left + 8., y + 4., 224., 1.),
                            theme.edge,
                            61,
                        );
                        y += 9.;
                    }
                    let mut control = InterfaceControl::button(group(&command), &label);
                    control.modal_scope = Some("sketch-menu".into());
                    control.role = "menuitem".into();
                    control.owned_keys = ["ArrowUp", "ArrowDown", "Home", "End"]
                        .map(KeyChord::plain)
                        .into();
                    control.disabled = matches!(
                        command,
                        EditorCommand::Interaction(InteractionCommand::Delete)
                    ) && editor.interaction.selection.is_empty();
                    let glyph = icon(&command);
                    let entity = panel.widgets.button(
                        world,
                        camera,
                        &format!("menu-{menu}-{index}"),
                        control,
                        None,
                        NativeCommand::Sketch(command),
                        rect(left + 4., y, 232., 28.),
                        Some(glyph),
                        61,
                    )?;
                    interface_shell::caption_size(world, entity, 12.);
                    interface_shell::ribbon::menu_ink(world, entity);
                    y += 28.;
                }
            }
        }
        if active {
            if let Some(menu) = editor.interaction.annotation_menu {
                let theme = crate::native_viewport::ui::theme(world);
                let width = 188.;
                let left =
                    menu.anchor[0].clamp(0., ((canvas.x + canvas.width) as f32 - width).max(0.));
                let top = menu.anchor[1].clamp(0., (window_height - 40.).max(0.));
                panel.widgets.backdrop(
                    (world, camera),
                    "annotation-menu-backdrop",
                    "sketch-menu",
                    NativeCommand::Sketch(EditorCommand::Interaction(
                        InteractionCommand::CloseAnnotationMenu,
                    )),
                    rect(0., 0., (canvas.x + canvas.width) as f32, window_height),
                    59,
                )?;
                panel.widgets.panel(
                    world,
                    camera,
                    "annotation-menu",
                    rect(left, top, width, 40.),
                    theme.header.with_alpha(1.),
                    60,
                );
                let label = match menu.target {
                    AnnotationTarget::Dimension(_) => "Delete Dimension",
                    AnnotationTarget::Constraint(_) => "Delete Constraint",
                };
                let mut control = InterfaceControl::button("sketch/annotation-menu", label);
                control.role = "menuitem".into();
                control.modal_scope = Some("sketch-menu".into());
                control.owned_keys = ["ArrowUp", "ArrowDown", "Home", "End"]
                    .map(KeyChord::plain)
                    .into();
                let entity = panel.widgets.button(
                    world,
                    camera,
                    "annotation-menu-delete",
                    control,
                    None,
                    NativeCommand::Sketch(EditorCommand::Interaction(
                        InteractionCommand::DeleteAnnotation(menu.target),
                    )),
                    rect(left + 4., top + 4., width - 8., 32.),
                    None,
                    61,
                )?;
                interface_shell::ribbon::menu_ink(world, entity);
            }
        }
        let dimension = active
            && editor.interaction.dimension.is_some()
            && editor.interaction.dimension_position.is_some();
        if dimension {
            let theme = crate::native_viewport::ui::theme(world);
            let (left, top) = {
                let stamp = editor.stamp.as_ref().ok_or("Dimension has no owner")?;
                let position = editor
                    .interaction
                    .dimension_position
                    .ok_or("Dimension has no label position")?;
                let pixel = native_viewport::interface_world_point(
                    world,
                    &stamp.owner.document_id,
                    stamp
                        .basis
                        .ok_or("Dimension has no sketch plane")?
                        .to_3d([position.x, position.y]),
                )?
                .unwrap_or([canvas.width as f32 * 0.5, canvas.height as f32 * 0.5]);
                let x = canvas.x as f32;
                let y = canvas.y as f32;
                let bottom = y + canvas.height as f32 - navigation_reserve(canvas.height as f32);
                let right = x + canvas.width as f32;
                let start = x + pixel[0];
                let anchor = y + pixel[1];
                // Keep the selected number in sight. Allow the menu to open
                // in either direction without moving the focused input.
                let left = if start + 250. < right {
                    start + 34.
                } else {
                    start - 238.
                };
                let left = left.clamp(x + 8., (right - 212.).max(x + 8.));
                let min = y + 31.;
                let max = (bottom - 36.).max(min);
                let mut top = (anchor - 14.).clamp(min, max);
                let extra = if editor.interaction.links.follow.is_some() {
                    30.
                } else {
                    0.
                };
                if editor.interaction.dimension_id.is_some()
                    && bottom - top < 138. + extra
                    && top - y < 136. + extra
                {
                    top = if anchor < (bottom + y) * 0.5 {
                        min
                    } else {
                        max
                    };
                }
                // Keep the comparison at the edge, including when an upright
                // dimension has room below it. Pick a side before typing so
                // the focused field never jumps on a solve.
                let left = if editor.interaction.dimension_id.is_some()
                    && !editor.interaction.dimension_reference
                    && !editor.interaction.dimension_tool
                    && right - x >= 460.
                {
                    if start + 250. < right {
                        right - 212.
                    } else {
                        x + 12.
                    }
                } else {
                    left
                };
                (left, top)
            };
            if editor.interaction.dimension_id.is_some() {
                let mut bounds = rect(left - 4., top - 26., 204., 58.);
                bounds.border = UiRect::all(px(1.));
                bounds.border_radius = BorderRadius::all(px(6.));
                panel.widgets.panel(
                    world,
                    camera,
                    "dimension-frame",
                    bounds,
                    theme.panel.with_alpha(1.),
                    40,
                );
                // Read the live buffer without publishing partial expressions
                // or moving focus. An earlier editor may still own the widget.
                let pending = panel
                    .field
                    .filter(|_| {
                        panel.dimension_generation == Some(editor.form_serial)
                            && !editor.interaction.dimension_reference
                    })
                    .and_then(|field| {
                        let buffer = world.get::<bevy::text::EditableText>(field)?;
                        if buffer.is_composing() {
                            return None;
                        }
                        let edited = world.get::<fields::ValueEdited>(field).is_some_and(|e| e.0);
                        if edited {
                            editor
                                .interaction
                                .links
                                .pending(&buffer.value().to_string())
                        } else if editor.interaction.dimension_edited {
                            editor
                                .interaction
                                .links
                                .pending(editor.interaction.dimension.as_deref()?)
                        } else {
                            None
                        }
                    });
                let rule = editor.interaction.trial.as_ref().and_then(|t| {
                    let SizeReading::Spans {
                        link: Some(link), ..
                    } = t.reading
                    else {
                        return None;
                    };
                    matches_trial(world, editor, panel.field?, t).then(|| link.label())
                });
                let role = rule
                    .as_deref()
                    .or(pending.as_deref())
                    .unwrap_or(&editor.interaction.links.role);
                panel.widgets.text(
                    world,
                    camera,
                    "dimension-role",
                    rect(left + 3., top - 22., 194., 19.),
                    role,
                    12.,
                    41,
                );
            }
            let label =
                crate::native_viewport::localization::translate(world, "sketch.dimensionValue");
            let mut control = InterfaceControl::button("sketch/dimension", label);
            if !editor.error.is_empty() {
                control.label = format!("{label} · {}", editor.error);
            }
            control.owned_keys = vec![KeyChord::plain("Enter"), KeyChord::plain("Escape")];
            control.field = Field::Text {
                value: editor.interaction.dimension.clone().unwrap(),
                read_only: editor.interaction.dimension_reference,
                selection: None,
            };
            let mut bounds = rect(left, top, 160., 28.);
            bounds.border = UiRect::all(px(1.));
            bounds.padding = UiRect::horizontal(px(6.));
            if panel.dimension_generation != Some(editor.form_serial) {
                if let Some(field) = panel.field.take() {
                    world.despawn(field);
                }
                panel.dimension_generation = Some(editor.form_serial);
                panel.dimension_focused = false;
            }
            let field = if let Some(field) = panel.field {
                field
            } else {
                let assets = world.resource::<ViewportUiAssets>().clone();
                let field = fields::spawn_text_field(
                    &mut world.commands(),
                    camera,
                    bounds.clone(),
                    control.clone(),
                    theme,
                    &assets,
                )?;
                world.flush();
                world
                    .entity_mut(field)
                    .insert(fields::ValueEdited::default());
                bind_command(
                    world,
                    field,
                    NativeCommand::Sketch(EditorCommand::Interaction(
                        InteractionCommand::DimensionText(String::new()),
                    )),
                )?;
                panel.field = Some(field);
                field
            };
            let mut previous = world.get::<InterfaceControl>(field).unwrap().clone();
            previous.field = control.field;
            previous.label = control.label;
            if world.get::<InterfaceControl>(field) != Some(&previous) {
                world.entity_mut(field).insert(previous);
            }
            if world.get::<Node>(field) != Some(&bounds) {
                world.entity_mut(field).insert(bounds);
            }
            world.entity_mut(field).insert(ZIndex(41));
            if !panel.dimension_focused && editor.interaction.dimension_position.is_some() {
                fields::request_focus(world, field, &editor.stamp.as_ref().unwrap().owner);
                panel.dimension_focused = true;
            }
            if editor.interaction.dimension_id.is_some() {
                panel.widgets.button(
                    world,
                    camera,
                    &format!("dim-options-{}", editor.form_serial),
                    InterfaceControl::button("sketch/dimension", "Dimension actions"),
                    Some("⋯"),
                    NativeCommand::Sketch(EditorCommand::Interaction(
                        InteractionCommand::DimensionActions,
                    )),
                    rect(left + 164., top, 28., 28.),
                    None,
                    41,
                )?;
                if !editor.interaction.dimension_actions
                    && !editor.interaction.dimension_reference
                    && !editor.interaction.dimension_tool
                {
                    let bottom = (canvas.y + canvas.height) as f32
                        - navigation_reserve(canvas.height as f32);
                    let trial = editor
                        .interaction
                        .trial
                        .as_ref()
                        .filter(|trial| matches_trial(world, editor, field, trial));
                    let h = if trial.is_some() { 81. } else { 36. };
                    let trial_y = if top + 36. + h <= bottom {
                        top + 34.
                    } else {
                        (top - 28. - h).max(canvas.y as f32 + 1.)
                    };
                    if trial_y >= top + 32. || trial_y + h <= top - 26. {
                        let mut bounds = rect(left - 4., trial_y, 204., h);
                        bounds.border_radius = BorderRadius::all(px(6.));
                        panel.widgets.panel(
                            world,
                            camera,
                            "dimension-try-frame",
                            bounds,
                            theme.panel.with_alpha(1.),
                            40,
                        );
                        let mut control = InterfaceControl::button("sketch/dimension", "Try size");
                        if let Some(checked) = trial {
                            control.label = format!(
                                "Try size · Sketch only · mm · {}",
                                checked.lines.join(" · ")
                            );
                            for (i, line) in checked.lines.iter().enumerate() {
                                panel.widgets.text(
                                    world,
                                    camera,
                                    if i == 0 { "trial-width" } else { "trial-depth" },
                                    rect(left + 6., trial_y + 35. + 20. * i as f32, 188., 20.),
                                    line,
                                    13.,
                                    41,
                                );
                            }
                        }
                        let mut action = rect(left, trial_y + 4., 78., 28.);
                        action.border = UiRect::all(px(1.));
                        action.border_radius = BorderRadius::all(px(5.));
                        panel.widgets.button(
                            world,
                            camera,
                            &format!("try-size-{}", editor.form_serial),
                            control,
                            Some("Try size"),
                            NativeCommand::Sketch(EditorCommand::Interaction(
                                InteractionCommand::TryDimension,
                            )),
                            action,
                            None,
                            41,
                        )?;
                        panel.widgets.text(
                            world,
                            camera,
                            "trial-only",
                            rect(left + 83., trial_y + 9., 82., 20.),
                            "Sketch · mm",
                            12.,
                            41,
                        );
                        panel.widgets.button(
                            world,
                            camera,
                            "trial-size-help",
                            InterfaceControl::button(
                                "sketch/dimension",
                                "Help trying a sketch size",
                            ),
                            Some("?"),
                            crate::session_bridge::native_interface::controller::files::edit_help(
                                match trial.map(|t| t.reading) {
                                    Some(SizeReading::Slot(_)) => "pin_layouts",
                                    Some(SizeReading::Circles { .. }) => "sketch_two_circles",
                                    _ => "sketch_try_size",
                                },
                            ),
                            rect(left + 165., trial_y + 4., 28., 28.),
                            None,
                            41,
                        )?;
                    }
                }
                if editor.interaction.dimension_actions {
                    let bottom = (canvas.y + canvas.height) as f32
                        - navigation_reserve(canvas.height as f32);
                    let follow = editor.interaction.links.follow.as_ref().filter(|_| {
                        !editor.interaction.dimension_edited
                            && !world.get::<fields::ValueEdited>(field).is_some_and(|v| v.0)
                            && world
                                .get::<bevy::text::EditableText>(field)
                                .is_some_and(|b| !b.is_composing())
                    });
                    let menu_h = if follow.is_some() { 128. } else { 98. };
                    let menu_top = if top + menu_h + 40. <= bottom {
                        top + 36.
                    } else {
                        (top - menu_h - 32.).max(canvas.y as f32 + 2.)
                    };
                    panel.widgets.panel(
                        world,
                        camera,
                        "dim-menu",
                        rect(left - 4., menu_top, 204., menu_h),
                        theme.header.with_alpha(1.),
                        42,
                    );
                    panel.widgets.button(
                        world,
                        camera,
                        "dimension-mode-help",
                        InterfaceControl::button(
                            "sketch/dimension",
                            "What controls this dimension?",
                        ),
                        Some("?"),
                        crate::session_bridge::native_interface::controller::files::edit_help(
                            "sketch_dimension_role",
                        ),
                        rect(left + 164., menu_top + 4., 32., 28.),
                        None,
                        43,
                    )?;
                    if let Some((target, name)) = follow {
                        panel.widgets.button(
                            world,
                            camera,
                            &format!("follow-dimension-{}-{}", editor.form_serial, target.0),
                            InterfaceControl::button("sketch/dimension", format!("Follow {name}")),
                            None,
                            NativeCommand::Sketch(EditorCommand::Interaction(
                                InteractionCommand::FollowDimension {
                                    serial: editor.form_serial,
                                    id: *target,
                                },
                            )),
                            rect(left, menu_top + 94., 196., 28.),
                            None,
                            43,
                        )?;
                    }
                    for (index, (label, command)) in [
                        (
                            if editor.interaction.dimension_reference {
                                "Make driving"
                            } else {
                                "Make reference"
                            },
                            InteractionCommand::DimensionReference,
                        ),
                        (
                            "Reposition Dimension",
                            InteractionCommand::RepositionDimension,
                        ),
                        ("Delete Dimension", InteractionCommand::DeleteDimension),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        panel.widgets.button(
                            world,
                            camera,
                            &format!("dim-action-{}-{index}", editor.form_serial),
                            InterfaceControl::button("sketch/dimension", label),
                            None,
                            NativeCommand::Sketch(EditorCommand::Interaction(command)),
                            rect(
                                left,
                                menu_top + 4. + index as f32 * 30.,
                                if index == 0 { 158. } else { 196. },
                                28.,
                            ),
                            None,
                            43,
                        )?;
                    }
                }
            }
        } else {
            if let Some(field) = panel.field.take() {
                world.despawn(field);
            }
            panel.dimension_generation = None;
            panel.dimension_focused = false;
        }
        let form = editor.interaction.form.as_ref().filter(|_| active);
        if panel.form_id != form.map(|f| f.id) {
            panel.form_id = form.map(|f| f.id);
            panel.scroll = 0.;
        }
        panel.form_area = None;
        if let Some(constraint) = editor.interaction.constraint.as_ref().filter(|_| active) {
            let left = ((area.x + area.width) as f32 - 296.).max(240.);
            let top = area.y as f32 + 94.;
            let theme = crate::native_viewport::ui::theme(world);
            panel.widgets.panel(
                world,
                camera,
                "constraint",
                rect(left, top, 288., 150.),
                theme.panel.with_alpha(1.),
                30,
            );
            panel.widgets.text(
                world,
                camera,
                "constraint-title",
                rect(left + 12., top + 8., 264., 24.),
                &constraint.constraint.kind_str().replace('_', " "),
                13.,
                31,
            );
            panel.widgets.text(
                world,
                camera,
                "constraint-entities",
                rect(left + 12., top + 38., 264., 42.),
                &format!(
                    "Geometry: {}",
                    constraint
                        .constraint
                        .referenced_entities()
                        .iter()
                        .map(|id| id.0.to_string())
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
                11.,
                31,
            );
            panel.widgets.button(
                world,
                camera,
                "constraint-delete",
                InterfaceControl::button("sketch/constrain", "Delete Constraint"),
                None,
                NativeCommand::Sketch(EditorCommand::Interaction(
                    InteractionCommand::DeleteConstraint,
                )),
                rect(left + 12., top + 80., 264., 28.),
                None,
                31,
            )?;
            panel.widgets.button(
                world,
                camera,
                "constraint-close",
                InterfaceControl::button("sketch/constrain", "Close Constraint"),
                None,
                NativeCommand::Sketch(EditorCommand::Interaction(InteractionCommand::Select)),
                rect(left + 12., top + 114., 264., 28.),
                None,
                31,
            )?;
        }
        panel.form_fields.retain(|index, (entity, id, _)| {
            if form.is_some_and(|f| f.id == *id && *index < f.values.len()) {
                true
            } else {
                world.despawn(*entity);
                false
            }
        });
        if let Some(form) = form {
            let theme = crate::native_viewport::ui::theme(world);
            let assets = world.resource::<ViewportUiAssets>().clone();
            let left = ((area.x + area.width) as f32 - 296.).max(240.);
            let top = area.y as f32 + 94.;
            let height =
                (168. + form.values.len() as f32 * 52.).min((window_height - top - 84.).max(220.));
            let body_height = height - 160.;
            panel.max_scroll = (form.values.len() as f32 * 52. - body_height).max(0.);
            panel.scroll = panel.scroll.clamp(0., panel.max_scroll);
            panel.form_area = Some(InterfaceRect {
                x: f64::from(left),
                y: f64::from(top),
                width: 288.,
                height: f64::from(height),
            });
            panel.widgets.panel(
                world,
                camera,
                "form",
                rect(left, top, 288., height),
                theme.panel.with_alpha(1.),
                30,
            );
            panel.widgets.text(
                world,
                camera,
                "form-title",
                rect(left + 12., top + 8., 264., 24.),
                form.kind.label(),
                13.,
                31,
            );
            panel.widgets.text(
                world,
                camera,
                "form-instruction",
                rect(left + 12., top + 34., 264., 42.),
                form.kind.instruction(),
                11.,
                31,
            );
            panel.widgets.panel(
                world,
                camera,
                "form-body",
                rect(left + 12., top + 78., 264., body_height),
                Color::NONE,
                31,
            );
            let body = panel.widgets.entity("form-body").unwrap();
            let mut content_bounds = rect(0., -panel.scroll, 264., form.values.len() as f32 * 52.);
            content_bounds.overflow = Overflow::visible();
            panel.widgets.panel(
                world,
                camera,
                "form-content",
                content_bounds,
                Color::NONE,
                31,
            );
            panel.widgets.parent(world, "form-content", body);
            let content = panel.widgets.entity("form-content").unwrap();
            for (index, ((label, _), value)) in
                form.kind.fields().iter().zip(&form.values).enumerate()
            {
                let y = index as f32 * 52.;
                panel.widgets.text(
                    world,
                    camera,
                    &format!("form-label-{index}"),
                    rect(0., y, 264., 18.),
                    label,
                    11.,
                    31,
                );
                panel
                    .widgets
                    .parent(world, &format!("form-label-{index}"), content);
                let mut control = InterfaceControl::button(form.kind.group(), *label);
                control.owned_keys = vec![KeyChord::plain("Enter"), KeyChord::plain("Escape")];
                control.field = Field::Text {
                    value: value.clone(),
                    read_only: false,
                    selection: None,
                };
                let mut bounds = rect(0., y + 18., 264., 30.);
                bounds.border = UiRect::all(px(1.));
                bounds.padding = UiRect::horizontal(px(6.));
                let entity = if let Some((entity, _, _)) = panel.form_fields.get(&index) {
                    *entity
                } else {
                    let entity = fields::spawn_text_field(
                        &mut world.commands(),
                        camera,
                        bounds.clone(),
                        control.clone(),
                        theme,
                        &assets,
                    )?;
                    world.flush();
                    bind_command(
                        world,
                        entity,
                        NativeCommand::Sketch(EditorCommand::Interaction(
                            InteractionCommand::FormValue {
                                id: form.id,
                                index,
                                text: String::new(),
                            },
                        )),
                    )?;
                    let binding = world.get::<InterfaceControl>(entity).unwrap().binding;
                    panel.form_fields.insert(index, (entity, form.id, binding));
                    entity
                };
                let mut old = world.get::<InterfaceControl>(entity).unwrap().clone();
                old.field = control.field;
                if world.get::<InterfaceControl>(entity) != Some(&old) {
                    world.entity_mut(entity).insert(old);
                }
                if world.get::<Node>(entity) != Some(&bounds) {
                    world.entity_mut(entity).insert(bounds);
                }
                world.entity_mut(entity).insert(ZIndex(31));
                if world.get::<ChildOf>(entity).map(ChildOf::parent) != Some(content) {
                    world.entity_mut(entity).insert(ChildOf(content));
                }
            }
            let y = top + height - 82.;
            if matches!(form.kind, FormKind::MoveCopy | FormKind::Polygon) {
                let label = if form.kind == FormKind::MoveCopy {
                    "Create copy"
                } else {
                    "Circumscribed"
                };
                let mut c = InterfaceControl::button(form.kind.group(), label);
                c.field = Field::Toggle(form.option);
                c.selected = Some(form.option);
                c.role = "checkbox".into();
                let option = panel.widgets.button(
                    world,
                    camera,
                    "form-option",
                    c,
                    None,
                    NativeCommand::Sketch(EditorCommand::Interaction(
                        InteractionCommand::FormOption { id: form.id },
                    )),
                    rect(left + 12., y, 264., 28.),
                    None,
                    31,
                )?;
                interface_shell::checkbox_button(world, option, camera, form.option);
            } else {
                panel.widgets.text(
                    world,
                    camera,
                    "form-selection",
                    rect(left + 12., y, 264., 28.),
                    &format!("{} selected", editor.interaction.selection.len()),
                    11.,
                    31,
                );
            }
            for (key, label, command, offset) in [
                (
                    "form-cancel",
                    "Cancel",
                    InteractionCommand::CancelForm { id: form.id },
                    0.,
                ),
                (
                    "form-apply",
                    "Apply",
                    InteractionCommand::ApplyForm { id: form.id },
                    136.,
                ),
            ] {
                let mut c = InterfaceControl::button(
                    form.kind.group(),
                    format!("{label} {}", form.kind.label()),
                );
                c.selected = Some(offset != 0.);
                c.disabled = offset != 0.
                    && form.kind != FormKind::Polygon
                    && editor.interaction.selection.is_empty();
                let mut bounds = rect(left + 12. + offset, y + 40., 128., 30.);
                bounds.border = UiRect::all(px(1.));
                bounds.justify_content = JustifyContent::Center;
                panel.widgets.button(
                    world,
                    camera,
                    key,
                    c,
                    Some(label),
                    NativeCommand::Sketch(EditorCommand::Interaction(command)),
                    bounds,
                    None,
                    31,
                )?;
                if offset != 0. {
                    interface_shell::primary_button(world, panel.widgets.entity(key).unwrap());
                }
            }
        }
        panel.widgets.finish(world);
        Ok(())
    })();
    world.insert_resource(panel);
    result
}

pub(crate) fn modal(world: &World) -> Option<&'static str> {
    world
        .get_resource::<Editor>()
        .and_then(|e| {
            e.interaction
                .menu
                .or(e.interaction.annotation_menu.map(|_| "annotation"))
        })
        .map(|_| "sketch-menu")
}
pub(crate) fn scroll_panel(world: &mut World, point: [f32; 2], delta: f32) -> bool {
    if super::palette::scroll(world, point, delta) {
        return true;
    }
    let Some(mut panel) = world.get_resource_mut::<Panel>() else {
        return false;
    };
    let Some(a) = panel.form_area else {
        return false;
    };
    if !delta.is_finite()
        || !point.iter().all(|v| v.is_finite())
        || f64::from(point[0]) < a.x
        || f64::from(point[0]) > a.x + a.width
        || f64::from(point[1]) < a.y
        || f64::from(point[1]) > a.y + a.height
    {
        return false;
    }
    panel.scroll = (panel.scroll - delta).clamp(0., panel.max_scroll);
    true
}
pub(crate) fn escape(world: &mut World) {
    if let Some(mut editor) = world.get_resource_mut::<Editor>() {
        editor.interaction.menu = None;
        editor.interaction.annotation_menu = None;
    }
}

#[cfg(test)]
mod scaled_tests {
    use super::*;

    #[test]
    fn center_point_arc_menu_shapes_the_full_name_inside_its_row() {
        use bevy::{
            asset::AssetPlugin,
            text::{ComputedTextBlock, TextLayoutInfo, TextPlugin},
        };
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default(), TextPlugin))
            .init_resource::<Assets<Image>>()
            .init_resource::<bevy::ui::ui_surface::UiSurface>()
            .add_systems(Startup, crate::native_viewport::ui::load_system_font);
        app.update();
        app.update();
        let camera = app.world_mut().spawn_empty().id();
        let mut editor = Editor {
            stamp: Some(Stamp {
                owner: DocumentContext {
                    window_id: "main".into(),
                    document_id: "sketch".into(),
                    epoch: 1,
                },
                revision: 1,
                sketch: Some("Sketch1".into()),
                basis: None,
            }),
            ..default()
        };
        editor.interaction.menu = Some("draw");
        for scale in [1., 1.75] {
            app.world_mut().insert_resource(bevy::ui::UiScale(scale));
            synchronize(
                app.world_mut(),
                camera,
                &mut editor,
                InterfaceRect {
                    x: 64.,
                    y: 34.,
                    width: 1000.,
                    height: 72.,
                },
                InterfaceRect {
                    x: 64.,
                    y: 120.,
                    width: 1000.,
                    height: 600.,
                },
            )
            .unwrap();
            let entity = app
                .world_mut()
                .query::<(Entity, &InterfaceControl)>()
                .iter(app.world())
                .find(|(_, control)| {
                    control.role == "menuitem" && control.label == CreateTool::ArcCenter.label()
                })
                .map(|(entity, _)| entity)
                .unwrap();
            let control = app.world().get::<InterfaceControl>(entity).unwrap();
            assert_eq!(control.label, "Center Point Arc");
            assert_eq!(
                control.label,
                crate::app_preferences::locale::translate(
                    crate::app_preferences::Locale::En,
                    "ribbon.sketch.arcCenter"
                )
            );
            let label = app
                .world()
                .get::<Children>(entity)
                .unwrap()
                .iter()
                .find(|child| app.world().get::<Text>(*child).is_some())
                .unwrap();
            assert_eq!(app.world().get::<Text>(label).unwrap().0, control.label);
            app.update();
            app.world_mut()
                .run_system_cached(bevy::ui::widget::measure_text_system)
                .unwrap();
            app.world_mut()
                .run_system_cached(bevy::ui::ui_layout_system)
                .unwrap();
            app.world_mut()
                .run_system_cached(bevy::ui::widget::text_system)
                .unwrap();
            let text = app.world().get::<ComputedTextBlock>(label).unwrap();
            assert_eq!(text.buffer().lines().count(), 1);
            let layout = app.world().get::<TextLayoutInfo>(label).unwrap();
            let size = layout.size / layout.scale_factor;
            assert!(size.x > 0. && size.x + 24. <= 232.);
            assert!(size.y > 0. && size.y <= 28.);
            assert!(layout.glyphs.len() >= "CenterPointArc".chars().count());
        }
    }

    #[test]
    fn every_sketch_menu_item_fits_at_minimum_window_and_largest_interface_size() {
        let mut world = World::new();
        world.init_resource::<ViewportUiAssets>();
        world.insert_resource(bevy::ui::UiScale(1.75));
        world.spawn((
            Window {
                resolution: bevy::window::WindowResolution::new(2400, 1520)
                    .with_scale_factor_override(2.),
                ..default()
            },
            bevy::window::PrimaryWindow,
        ));
        let camera = world.spawn_empty().id();
        let mut editor = Editor {
            stamp: Some(Stamp {
                owner: DocumentContext {
                    window_id: "main".into(),
                    document_id: "sketch".into(),
                    epoch: 1,
                },
                revision: 1,
                sketch: Some("Sketch1".into()),
                basis: None,
            }),
            ..default()
        };
        let width = 1200. / 1.75;
        let height = 760. / 1.75;
        let pixels = |value| match value {
            Val::Px(value) => value,
            _ => panic!("Expected UI pixels"),
        };
        for menu in ["draw", "edit", "repeat", "constrain"] {
            editor.interaction.menu = Some(menu);
            synchronize(
                &mut world,
                camera,
                &mut editor,
                InterfaceRect {
                    x: 64.,
                    y: 34.,
                    width: f64::from(width - 76.),
                    height: 72.,
                },
                InterfaceRect {
                    x: 64.,
                    y: 120.,
                    width: f64::from(width - 64.),
                    height: f64::from(height - 168.),
                },
            )
            .unwrap();
            let mut count = 0;
            for (control, node) in world.query::<(&InterfaceControl, &Node)>().iter(&world) {
                if control.role != "menuitem" {
                    continue;
                }
                count += 1;
                assert!(
                    pixels(node.left) >= 0. && pixels(node.top) >= 0.,
                    "{menu}: {}",
                    control.label
                );
                assert!(
                    pixels(node.left) + pixels(node.width) <= width + 0.01,
                    "{menu}: {}",
                    control.label
                );
                assert!(
                    pixels(node.top) + pixels(node.height) <= height + 0.01,
                    "{menu}: {}",
                    control.label
                );
            }
            assert!(count > 0, "{menu}");
        }
    }
}
