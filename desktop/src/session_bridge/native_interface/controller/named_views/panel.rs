use super::*;
use limo_cad_interface::{ChoiceOption, KeyChord};

type ViewRows = Vec<(String, Option<Field>, Option<Command>, Option<String>)>;

fn option(value: impl Into<String>, label: impl Into<String>) -> ChoiceOption {
    ChoiceOption {
        value: value.into(),
        label: label.into(),
        disabled: false,
    }
}

pub(crate) fn printer_choices() -> Vec<(String, String, PrintBedDto)> {
    limo_cad_core::embedded_printer_catalog()
        .profiles
        .iter()
        .flat_map(|profile| {
            [
                (
                    format!("{}:main", profile.id),
                    profile.main.name.clone(),
                    profile.main.clone(),
                ),
                (
                    format!("{}:dual", profile.id),
                    profile.dual.name.clone(),
                    profile.dual.clone(),
                ),
            ]
        })
        .collect()
}

pub(super) fn field_text(state: &State, field: Field) -> String {
    match field {
        Field::Saved => state.selected.clone().unwrap_or_default(),
        Field::Name => state
            .draft
            .as_ref()
            .map(|v| v.name.clone())
            .unwrap_or_default(),
        Field::Target => state.target.clone(),
        Field::Translation(i) => state
            .placement
            .as_ref()
            .map(|p| p.translation[i].text().into())
            .unwrap_or_default(),
        Field::Rotation(i) => state
            .placement
            .as_ref()
            .map(|p| p.rotation[i].text().into())
            .unwrap_or_default(),
        Field::PrintLayout => state
            .draft
            .as_ref()
            .is_some_and(|v| v.print_layout)
            .to_string(),
        Field::Printer => state
            .draft
            .as_ref()
            .and_then(|v| {
                printer_choices()
                    .into_iter()
                    .find(|(_, _, bed)| *bed == v.print_bed)
                    .map(|(key, _, _)| key)
            })
            .unwrap_or_else(|| "custom".into()),
        Field::VisibleBody => state
            .target
            .strip_prefix("body:")
            .and_then(|s| s.parse::<u64>().ok())
            .is_some_and(|id| {
                state
                    .draft
                    .as_ref()
                    .is_some_and(|v| v.visible_body_ids.contains(&id))
            })
            .to_string(),
    }
}

pub(super) fn choices(
    state: &State,
    engine: &AppState,
    field: Field,
) -> Result<Option<Vec<ChoiceOption>>, String> {
    Ok(match field {
        Field::Saved => Some(
            state
                .views
                .iter()
                .map(|v| {
                    option(
                        &v.name,
                        format!(
                            "{}{}",
                            v.name,
                            if v.print_layout {
                                " · print layout"
                            } else {
                                ""
                            }
                        ),
                    )
                })
                .collect(),
        ),
        Field::Target => {
            let structure = read_assembly(engine)?.component_structure;
            let mut options = Vec::new();
            fn append(
                options: &mut Vec<ChoiceOption>,
                structure: &limo_cad_sketch::ComponentStructureDto,
                parent: Option<limo_cad_sketch::OccurrenceId>,
                depth: usize,
            ) {
                if depth > 64 {
                    return;
                }
                for occurrence in structure
                    .occurrences
                    .iter()
                    .filter(|o| o.parent_occurrence_id == parent)
                {
                    options.push(option(
                        format!("occurrence:{}", occurrence.id.0),
                        format!(
                            "{}{} · occurrence {}",
                            "  ".repeat(depth),
                            occurrence.name,
                            occurrence.id.0
                        ),
                    ));
                    append(options, structure, Some(occurrence.id), depth + 1);
                }
            }
            append(&mut options, &structure, None, 0);
            options.extend(engine.solid_scene_snapshot().bodies.iter().map(|b| {
                option(
                    format!("body:{}", b.id.0),
                    format!("{} · all occurrences of body {}", b.name, b.id.0),
                )
            }));
            Some(options)
        }
        Field::PrintLayout => Some(vec![
            option("false", "Presentation view"),
            option("true", "Print layout"),
        ]),
        Field::VisibleBody => Some(vec![
            option("true", "Included in this view"),
            option("false", "Explicitly excluded from this view"),
        ]),
        Field::Printer => {
            let mut options: Vec<_> = printer_choices()
                .into_iter()
                .map(|(key, label, _)| option(key, label))
                .collect();
            if field_text(state, Field::Printer) == "custom" {
                let mut custom = option("custom", "Saved custom bed (retained)");
                custom.disabled = true;
                options.push(custom);
            }
            Some(options)
        }
        _ => None,
    })
}

fn proposed_move(shift: &limo_cad_export::LayoutTranslation) -> String {
    let [x, y, z] = shift
        .translation
        .map(|v| if v.abs() < 0.000005 { 0. } else { v });
    format!("World axes (mm)   X {x:+.5}   Y {y:+.5}   Z {z:+.5}")
}

pub(super) fn correction_advice(report: &Value) -> Option<&'static str> {
    // The packer can return translations even if only visibility changed.
    // Moving printable groups cannot bring an excluded occurrence back.
    let placement_issue = report["issues"].as_array()?.iter().any(|issue| {
        matches!(
            issue["code"].as_str(),
            Some(
                "outside_bed"
                    | "below_bed"
                    | "above_bed"
                    | "possible_overlap"
                    | "arrangement_does_not_fit"
            )
        )
    });
    if !placement_issue {
        return None;
    }
    if report["proposal_fits"] != true {
        return Some("This layout did not fit. Check the group sizes or choose a different bed.");
    }
    if report["proposed_translations"].as_array()?.is_empty() {
        return None;
    }
    Some("Move whole groups. Parts keep their angles and stay aligned. Check the draft again.")
}

// Direction alone says nothing about zoom, roll, visibility or placement.
fn direction_change(world: &World, draft: &NamedViewConfigurationDto) -> Option<f32> {
    let camera = native_viewport::interface_view(world).1;
    let now = Vec3::from_array(camera.position) - Vec3::from_array(camera.target);
    let saved = Vec3::from_array(draft.camera.position.map(|v| v as f32))
        - Vec3::from_array(draft.camera.target.map(|v| v as f32));
    Some(
        now.try_normalize()?
            .dot(saved.try_normalize()?)
            .clamp(-1., 1.)
            .acos()
            .to_degrees(),
    )
}

pub(super) fn paint(
    world: &mut World,
    camera: Entity,
    state: &mut State,
    engine: &AppState,
    width: f32,
    height: f32,
) -> Result<(), String> {
    // At high scale use the Browser side so the inspection angle stays visible.
    let sidebar = uses_sidebar(world, width, height);
    let (x, y, w, h) = if sidebar {
        (
            0.,
            120.,
            (width * 0.415).clamp(305., 398.).min(width),
            (height - 168.).clamp(218., 540.),
        )
    } else {
        // Leave the Browser clickable on wider canvases. Keep the middle of
        // the viewport and the orientation dial free in both arrangements.
        let left = if assembly::active(world) { 290. } else { 244. };
        let w = ((width - left) * 0.30).clamp(310., 430.).min(width);
        (
            left.min(width - w),
            132.,
            w,
            (height - 240.).clamp(240., 540.),
        )
    };
    let theme = crate::native_viewport::ui::theme(world);
    workbench::card(
        (&mut state.widgets, world, camera),
        "named-views-card",
        chrome::rect(x, y, w, h),
        theme.panel.with_alpha(1.),
        4.,
        48,
    );
    if state.parts.is_some() {
        state.parts_room = (width - x - w).max(0.);
        return parts::paint(world, camera, state, engine, [x, y, w, h]);
    }
    state.widgets.text(
        world,
        camera,
        "named-views-title",
        chrome::rect(x + 12., y + 8., (w - 225.).max(88.), 20.),
        "Named views",
        13.,
        50,
    );
    state.widgets.button(
        world,
        camera,
        "named-views-close",
        InterfaceControl::button("document/views", "Close named views"),
        Some("Close"),
        NativeCommand::NamedView(state.generation, Command::Close),
        chrome::rect(x + w - 64., y + 6., 52., 24.),
        None,
        50,
    )?;
    let dirty = has_unsaved_changes(state);
    let blocked = worker::busy(world) || presentation_locked(world);
    let half = (w - 30.) / 2.;
    let print = state.report.is_some() || state.draft.as_ref().is_some_and(|v| v.print_layout);
    let help_label = if print {
        "Print layout help"
    } else {
        "Named views help"
    };
    let mut help = InterfaceControl::button("document/views", help_label);
    help.disabled = worker::busy(world);
    state.widgets.button(
        world,
        camera,
        "named-views-help",
        help,
        Some("Help"),
        NativeCommand::File(files::FileCommand::ScriptPreview(
            files::TutorPreviewAction::view_help(print),
        )),
        chrome::rect(x + w - 205., y + 6., 62., 24.),
        Some(interface_shell::ribbon::Icon::Book),
        50,
    )?;
    let mut create = InterfaceControl::button("document/views", "Create named view");
    create.disabled = blocked || dirty;
    state.widgets.button(
        world,
        camera,
        "named-view-create",
        create,
        Some("New view"),
        NativeCommand::NamedView(state.generation, Command::Create),
        chrome::rect(x + w - 141., y + 6., 76., 24.),
        None,
        50,
    )?;
    let mut save = InterfaceControl::button("document/views", "Save view");
    save.disabled = blocked || state.draft.is_none();
    let save = state.widgets.button(
        world,
        camera,
        "named-view-save",
        save,
        None,
        NativeCommand::NamedView(state.generation, Command::Save),
        chrome::rect(x + 12., y + 36., half, 28.),
        None,
        50,
    )?;
    let caption = native_viewport::localization::translate(world, "namedViews.activate");
    let mut activate = InterfaceControl::button("document/views", caption);
    activate.disabled = blocked || dirty || saved_action_error(state, &Command::Recall).is_some();
    let activate = state.widgets.button(
        world,
        camera,
        "named-view-activate",
        activate,
        Some(caption),
        NativeCommand::NamedView(state.generation, Command::Recall),
        chrome::rect(x + 18. + half, y + 36., half, 28.),
        None,
        50,
    )?;
    if !blocked && state.draft.is_some() {
        let primary = if dirty || state.selected.is_none() {
            save
        } else {
            activate
        };
        interface_shell::control_colors(world, primary, theme.accent, theme.panel);
    }
    let show_parts = print && !state.previewing && state.draft.is_some();
    let slots = 1 + usize::from(dirty) + usize::from(state.previewing) + usize::from(show_parts);
    let step = (w - 18.) / slots as f32;
    let mut preview = InterfaceControl::button("document/views", "Preview draft");
    preview.disabled = blocked || state.draft.is_none();
    state.widgets.button(
        world,
        camera,
        "named-view-preview",
        preview,
        Some(if state.previewing {
            "Preview"
        } else {
            "Preview draft"
        }),
        NativeCommand::NamedView(state.generation, Command::Preview),
        chrome::rect(x + 12., y + 68., step - 6., 28.),
        None,
        50,
    )?;
    if show_parts {
        let mut list = InterfaceControl::button("document/views", "Review print layout parts");
        list.disabled = blocked;
        state.widgets.button(
            world,
            camera,
            "layout-parts",
            list,
            Some("Parts"),
            NativeCommand::NamedView(state.generation, Command::Parts(parts::Action::Open)),
            chrome::rect(x + 12. + step, y + 68., step - 6., 28.),
            None,
            50,
        )?;
    }
    if state.previewing {
        let mut back = InterfaceControl::button("document/views", "Back to view");
        back.disabled = blocked;
        state.widgets.button(
            world,
            camera,
            "named-view-back",
            back,
            None,
            NativeCommand::NamedView(state.generation, Command::Back),
            chrome::rect(x + 12. + step, y + 68., step - 6., 28.),
            None,
            50,
        )?;
    }
    if dirty {
        let caption = native_viewport::localization::translate(world, "namedViews.discard");
        let mut discard = InterfaceControl::button("document/views", caption);
        discard.disabled = blocked;
        state.widgets.button(
            world,
            camera,
            "named-view-discard",
            discard,
            Some(caption),
            NativeCommand::NamedView(state.generation, Command::Discard),
            chrome::rect(x + w - 6. - step, y + 68., step - 6., 28.),
            None,
            50,
        )?;
    }
    let fields_top = 104.;
    let mut rows: ViewRows = vec![
        ("Saved named view".into(), Some(Field::Saved), None, None),
        ("View name".into(), Some(Field::Name), None, None),
        (
            "Capture current camera and visibility".into(),
            None,
            Some(Command::Capture),
            None,
        ),
        ("View purpose".into(), Some(Field::PrintLayout), None, None),
        ("Printer bed".into(), Some(Field::Printer), None, None),
        (
            "Part print settings".into(),
            None,
            Some(Command::PrintSettings),
            None,
        ),
        (
            "CAD occurrence or body".into(),
            Some(Field::Target),
            None,
            None,
        ),
    ];
    if !state.target.is_empty() {
        for (axis, letter) in ["X", "Y", "Z"].into_iter().enumerate() {
            rows.push((
                format!(
                    "View offset {letter} ({})",
                    match engine.document_units() {
                        UnitSystem::Mm => "mm",
                        UnitSystem::Cm => "cm",
                        UnitSystem::In => "in",
                    }
                ),
                Some(Field::Translation(axis)),
                None,
                None,
            ));
        }
        if state.target.starts_with("occurrence:") {
            for (axis, letter) in ["X", "Y", "Z"].into_iter().enumerate() {
                rows.push((
                    format!("View rotation {letter} (degrees)"),
                    Some(Field::Rotation(axis)),
                    None,
                    None,
                ));
            }
        } else {
            rows.push((
                "Body inclusion (all its occurrences)".into(),
                Some(Field::VisibleBody),
                None,
                None,
            ));
        }
    }
    rows.push((
        "Check print layout".into(),
        None,
        Some(Command::Check),
        None,
    ));
    // Reveal a completed check once. Subsequent scrolling belongs to the user.
    if std::mem::take(&mut state.reveal_check) {
        state.scroll = if state.report.is_some() {
            rows.len()
        } else {
            rows.len() - 1
        };
    }
    if let Some(report) = &state.report {
        rows.push((
            "Layout diagnostic summary".into(),
            None,
            None,
            Some(format!(
                "Instances {} · Print groups {} · Excluded {}",
                report["printable_instances"],
                report["printable_groups"],
                report["excluded_instances"]
            )),
        ));
        if let Some(issues) = report["issues"].as_array() {
            if issues.is_empty() {
                rows.push((
                    "Layout check".into(),
                    None,
                    None,
                    Some("No layout issues found".into()),
                ));
            }
            for (i, issue) in issues.iter().enumerate() {
                rows.push((
                    format!(
                        "Layout issue {} · {}",
                        i + 1,
                        issue["code"].as_str().unwrap_or("")
                    ),
                    None,
                    None,
                    Some(match issue["code"].as_str() {
                        Some("excluded_instances")=>"Check the list in Parts. Include any missing body and check again.".into(),
                        Some("empty_layout")=>"No parts are included. Open Parts and choose Only beside the body you need.".into(),
                        Some("possible_overlap")=>format!("Bounds overlap for {}. Check the solids for contact.",issue["occurrence_ids"].as_array().into_iter().flatten().map(|id|format!("O{id}")).collect::<Vec<_>>().join(" and ")),
                        _=>issue_message(engine, issue)?
                    }),
                ));
            }
        }
        if let Some(advice) = correction_advice(report) {
            rows.push((
                "Proposed correction".into(),
                None,
                None,
                Some(advice.into()),
            ));
            if report["proposal_fits"] == true {
                // A group move is a delta, not a replacement for an existing
                // offset. Show the same units and axes as the layout solver.
                let shifts: Vec<limo_cad_export::LayoutTranslation> =
                    serde_json::from_value(report["proposed_translations"].clone())
                        .map_err(|e| e.to_string())?;
                for shift in shifts {
                    rows.push((
                        format!("Move group by · occurrence {}", shift.occurrence_id),
                        None,
                        None,
                        Some(proposed_move(&shift)),
                    ));
                }
            }
        }
    }
    rows.extend([
        (
            "Apply proposed group corrections to draft".into(),
            None,
            Some(Command::ApplyCorrections),
            None,
        ),
        (
            "Rename saved view".into(),
            None,
            Some(Command::Rename),
            None,
        ),
        (
            "Delete saved view".into(),
            None,
            Some(Command::Delete),
            None,
        ),
        (
            "Reset to assembled placement".into(),
            None,
            Some(Command::Reset),
            None,
        ),
    ]);
    let pitch = if w < 410. && state.report.is_some() {
        72.
    } else {
        51.
    };
    let per_page = (((h - fields_top - 44.) / pitch).floor() as usize).clamp(1, 8);
    state.scroll = state.scroll.min(rows.len().saturating_sub(per_page));
    let total = rows.len();
    for (index, (label, field, command, information)) in rows
        .into_iter()
        .skip(state.scroll)
        .take(per_page)
        .enumerate()
    {
        let ry = y + fields_top + index as f32 * pitch;
        // Actions already carry their own caption. Only fields and results
        // need a separate label above the value.
        let action = command.is_some();
        if !action {
            state.widgets.text(
                world,
                camera,
                &format!("view-label-{label}"),
                chrome::rect(x + 12., ry, w - 24., 16.),
                &label,
                10.,
                50,
            );
        }
        let mut control = InterfaceControl::button("document/views", &label);
        control.disabled = worker::busy(world)
            || command
                .as_ref()
                .is_some_and(|command| saved_action_error(state, command).is_some());
        let options = if let Some(field) = field {
            choices(state, engine, field)?
        } else {
            None
        };
        let diagnostic = information.is_some();
        let mut caption = None;
        if let Some(options) = options {
            let value = field_text(state, field.unwrap());
            caption = options
                .iter()
                .find(|o| o.value == value)
                .map(|o| o.label.clone());
            control.role = "combobox".into();
            control.owned_keys = [
                "ArrowUp",
                "ArrowDown",
                "ArrowLeft",
                "ArrowRight",
                "Home",
                "End",
            ]
            .map(KeyChord::plain)
            .into();
            control.field = ControlField::Choice { value, options };
        } else if let Some(field) = field {
            control.owned_keys = vec![KeyChord::plain("Enter"), KeyChord::plain("Escape")];
            control.field = ControlField::Text {
                value: field_text(state, field),
                read_only: false,
                selection: None,
            };
        } else if let Some(information) = information {
            control.field = ControlField::Text {
                value: information,
                read_only: true,
                selection: None,
            };
        }
        if field == Some(Field::Saved) && state.views.is_empty() {
            control.disabled = true;
            caption = Some("No saved views yet".into());
        } else if command == Some(Command::Capture) {
            caption = Some("Capture camera and visibility".into());
        } else if command == Some(Command::ApplyCorrections) {
            caption = Some("Apply proposed group moves".into());
            control.disabled |= state
                .report
                .as_ref()
                .is_none_or(|r| r["proposal_fits"] != true || correction_advice(r).is_none());
        }
        let row = state.widgets.button(
            world,
            camera,
            &format!("named-view-{label}"),
            control,
            caption.as_deref(),
            NativeCommand::NamedView(
                state.generation,
                field
                    .map(Command::Field)
                    .or(command)
                    .unwrap_or(Command::Info),
            ),
            chrome::rect(
                x + 12.,
                ry + if action { 7. } else { 17. },
                w - 24.,
                if action {
                    36.
                } else if diagnostic {
                    pitch - 20.
                } else {
                    28.
                },
            ),
            None,
            50,
        )?;
        // Read-only results share the accessible text widget. Let Bevy wrap
        // their value over the available lines, leaving editors single-line.
        if diagnostic {
            let layout = TextLayout::linebreak(bevy::text::LineBreak::WordOrCharacter);
            if world
                .get::<TextLayout>(row)
                .is_none_or(|old| old.linebreak != layout.linebreak)
            {
                world
                    .entity_mut(row)
                    .insert((layout, bevy::text::LineHeight::Px(14.)));
                if let Some(mut font) = world.get_mut::<TextFont>(row) {
                    font.font_size = bevy::text::FontSize::Px(12.);
                }
            }
        }
    }
    for (label, caption, command, offset, disabled) in [
        (
            "Previous named-view fields",
            "↑",
            Command::Scroll(-(per_page as i32)),
            12.,
            state.scroll == 0,
        ),
        (
            "More named-view fields",
            "↓",
            Command::Scroll(per_page as i32),
            43.,
            state.scroll + per_page >= total,
        ),
    ] {
        let mut control = InterfaceControl::button("document/views", label);
        control.disabled = disabled || worker::busy(world);
        state.widgets.button(
            world,
            camera,
            label,
            control,
            Some(caption),
            NativeCommand::NamedView(state.generation, command),
            chrome::rect(x + offset, y + h - 32., 27., 24.),
            None,
            50,
        )?;
    }
    let status;
    let message = if let Some(error) = &state.error {
        error.as_str()
    } else if state.previewing {
        "Back to view keeps your draft. Discard edits resets it."
    } else if state
        .report
        .as_ref()
        .is_some_and(|r| r["excluded_instances"].as_u64().is_some_and(|n| n > 0))
    {
        "Parts shows what the check included."
    } else if state.report.is_some() {
        "Check again after moving any group."
    } else if state
        .selected
        .as_ref()
        .zip(state.draft.as_ref())
        .is_some_and(|(old, v)| old != &v.name)
    {
        "For a name change use Rename saved view below."
    } else if let Some(deg) = state
        .draft
        .as_ref()
        .and_then(|v| direction_change(world, v))
        .filter(|d| *d >= 0.5)
    {
        status = format!("Camera is {deg:.0}° from the draft. Preview to compare.");
        &status
    } else if dirty {
        "Unsaved edits. Save view or discard to switch."
    } else if state.selected.is_none() {
        "New draft. Save view adds it to this document."
    } else {
        "Saved view. Use New view for a second angle."
    };
    state.widgets.text(
        world,
        camera,
        "named-view-status",
        chrome::rect(x + 84., y + h - 34., w - 96., 28.),
        message,
        10.,
        50,
    );
    Ok(())
}
