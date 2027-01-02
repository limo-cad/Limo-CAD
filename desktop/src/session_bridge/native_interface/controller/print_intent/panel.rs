use super::*;

type PrintRows = Vec<(String, Option<Field>, Option<Command>, Option<String>)>;

pub(super) fn paint(
    world: &mut World,
    camera: Entity,
    state: &mut State,
    width: f32,
    height: f32,
) -> Result<(), String> {
    let local = state.modifier_scope;
    let band = state.height_scope && !state.height_editor.profile;
    let docked = !state.height_scope || band;
    let parent = baseline(state);
    if !(local && annie::answering_pick(world)) {
        modifiers::paint_labels(world, camera, state);
    }
    // Dock beside the model. A 470-unit card over the center can hide
    // the entire zone and leave just two fields at high display scales.
    let w = if docked { zone_width(width) } else { 470. }.min(width);
    let x = if docked {
        8.
    } else {
        (width - 156. - w).max(284.)
    }
    .min(width - w);
    let y = if docked {
        (height - 400.).clamp(44., 124.)
    } else {
        (height - 365.).clamp(44., 132.)
    };
    let h = (height - y - 62.).clamp(200., 550.);
    let first = if docked { 94. } else { 53. };
    let per_page = (((h - first - 42.) / 49.).floor() as usize).clamp(1, 8);
    {
        let fill = native_viewport::ui::theme(world).panel.with_alpha(1.);
        workbench::card(
            (&mut state.widgets, world, camera),
            "print-intent-card",
            chrome::rect(x, y, w, h),
            fill,
            4.,
            49,
        )
    };
    if docked {
        let mut help = InterfaceControl::button(
            "body/print-intent",
            if band {
                "Print height help"
            } else if local {
                "Local modifier help"
            } else {
                "Print settings help"
            },
        );
        help.disabled = worker::busy(world);
        state.widgets.button(
            world,
            camera,
            "print-modifier-help",
            help,
            Some("Help"),
            NativeCommand::File(files::FileCommand::ScriptPreview(
                files::TutorPreviewAction::panel_help(if band && heights::needs_review(state) {
                    "print_rebind"
                } else if band {
                    "print_height"
                } else if local {
                    "print_modifier"
                } else {
                    "print_presets"
                }),
            )),
            chrome::rect(x + w - 69., y + 5., 60., 25.),
            Some(interface_shell::ribbon::Icon::Book),
            51,
        )?;
        let visible = native_viewport::interface_visible_occurrences(world, state.body).len();
        let mut title = if band {
            format!("Body {} · Print Z", state.body)
        } else if state.project {
            "Project defaults".to_owned()
        } else {
            format!("Body {} · All copies", state.body)
        };
        if local || (!state.project && !band && visible != 1) {
            title.push_str(&format!(" · {visible} visible"));
        }
        if state.dirty() {
            title.push_str(" · Draft");
        }
        state.widgets.text(
            world,
            camera,
            "print-intent-title",
            chrome::rect(x + 10., y + 7., w - 82., 20.),
            &title,
            12.,
            51,
        );
        let height_hint;
        let hint = if state.document.is_none() || state.loaded_revision.is_none() {
            "Loading print settings…"
        } else if band {
            height_hint = heights::guide(state);
            &height_hint
        } else if local {
            state
                .zone_hint
                .as_deref()
                .unwrap_or("Choose a zone or create one below.")
        } else if let Some((_, message)) = state.errors.values().next() {
            if message.contains("infill") || message.contains("Infill") {
                "Use 0 to 100% infill, or leave blank."
            } else {
                "Use a whole count from 0 to 1000."
            }
        } else if state.error.is_some() {
            "Settings changed. Discard to reload."
        } else if !state.preset.is_empty() && state.dirty() {
            "Preset copied. Apply to keep changes."
        } else {
            "Blank inherits. Zero sets a value."
        };
        state.widgets.text(
            world,
            camera,
            "print-zone-check",
            chrome::rect(x + 10., y + 33., w - 20., 20.),
            hint,
            11.,
            51,
        );
    } else {
        state.widgets.text(
            world,
            camera,
            "print-intent-title",
            chrome::rect(x + 12., y + 8., w - 24., 18.),
            "Print Settings · requested",
            13.,
            51,
        );
        state.widgets.text(
            world,
            camera,
            "print-intent-inherit",
            chrome::rect(x + 12., y + 29., w - 24., 18.),
            if state.height_scope && state.height_editor.profile {
                "Layer samples start at the object bottom. All repeats are bound."
            } else {
                "Blank inherits. Zero is explicit. Part settings apply to every copy."
            },
            10.,
            51,
        );
    }
    let mut rows: PrintRows = vec![
        ("Settings scope".into(), Some(Field::Scope), None, None),
        ("Print settings part".into(), Some(Field::Body), None, None),
        ("Requested walls".into(), Some(Field::Walls), None, None),
        (
            "Requested infill (%)".into(),
            Some(Field::Density),
            None,
            None,
        ),
        (
            "Requested infill pattern".into(),
            Some(Field::Pattern),
            None,
            None,
        ),
        (
            "Requested top shell layers".into(),
            Some(Field::Top),
            None,
            None,
        ),
        (
            "Requested bottom shell layers".into(),
            Some(Field::Bottom),
            None,
            None,
        ),
        ("Print preset".into(), Some(Field::Preset), None, None),
        (
            "Print preset behavior".into(),
            None,
            None,
            Some("Copies values. No live link.".into()),
        ),
        (
            "Print preset name".into(),
            Some(Field::PresetName),
            None,
            None,
        ),
        (
            "Save print preset".into(),
            None,
            Some(Command::SavePreset),
            None,
        ),
        (
            "Delete print preset".into(),
            None,
            Some(Command::DeletePreset),
            None,
        ),
        (
            "Copy requests from part".into(),
            Some(Field::CopyFrom),
            None,
            None,
        ),
        ("Copy part requests".into(), None, Some(Command::Copy), None),
        (
            "Print capability target".into(),
            Some(Field::Target),
            None,
            None,
        ),
    ];
    if state.modifier_scope {
        rows.splice(2..2, modifiers::rows(state));
        rows.extend([
            (
                "Local requests in this format".into(),
                None,
                None,
                Some(modifiers::handoff(state).into()),
            ),
            (
                "Before export".into(),
                None,
                None,
                Some(
                    if state.dirty() {
                        "Apply to keep this draft."
                    } else {
                        "Keep the editable .limo file."
                    }
                    .into(),
                ),
            ),
            (
                "Compare in the slicer".into(),
                None,
                None,
                Some("Same layer, zone on and off.".into()),
            ),
        ]);
        rows.retain(|(_, field, command, _)| {
            !matches!(field, Some(Field::CopyFrom)) && !matches!(command, Some(Command::Copy))
        });
    }
    if state.project {
        rows.retain(|(_, f, cmd, _)| {
            !matches!(f, Some(Field::CopyFrom | Field::Body)) && !matches!(cmd, Some(Command::Copy))
        });
    }
    if docked && !local && !band {
        if !state.project {
            if let Some(index) = rows
                .iter()
                .position(|(_, _, cmd, _)| *cmd == Some(Command::Copy))
            {
                rows.insert(
                    index + 1,
                    (
                        "Copy into this draft".into(),
                        None,
                        None,
                        Some("Fields only. Review before Apply.".into()),
                    ),
                );
            }
        }
        rows.extend([
            (
                "File support".into(),
                None,
                None,
                Some(
                    match state.target.as_str() {
                        "portable" => "Portable 3MF skips requests.",
                        "bambu_studio" => "Check a saved project template.",
                        _ => "Transfer unverified. Check slicer.",
                    }
                    .into(),
                ),
            ),
            (
                "To change just one field".into(),
                None,
                None,
                Some("Clear its value, then Apply.".into()),
            ),
            (
                "To clear all requests here".into(),
                None,
                None,
                Some("Inherit, then Apply or Discard.".into()),
            ),
        ]);
    }
    if state.height_scope {
        rows.splice(2..2, heights::rows(state));
        rows.retain(|(_, field, command, _)| {
            !matches!(field, Some(Field::CopyFrom)) && !matches!(command, Some(Command::Copy))
        });
        if state.height_editor.profile {
            rows.retain(|(_, field, command, _)| {
                !matches!(
                    field,
                    Some(
                        Field::Walls
                            | Field::Density
                            | Field::Pattern
                            | Field::Top
                            | Field::Bottom
                            | Field::Preset
                            | Field::PresetName
                    )
                ) && !matches!(command, Some(Command::SavePreset | Command::DeletePreset))
            });
        }
    }
    if let Some(document) = &state.document {
        rows.push((
            "Selected process profile".into(),
            None,
            None,
            Some(
                document
                    .selected_process
                    .as_ref()
                    .map(|p| format!("{} · {:?}", p.name, p.status))
                    .unwrap_or_else(|| "Unspecified; inherited values remain unresolved".into()),
            ),
        ));
    }
    let project_effective = state
        .document
        .as_ref()
        .filter(|_| state.project)
        .map(|document| {
            let (settings, sources) =
                limo_cad_core::resolve_print_settings(document, &PrintSettingsDto::default());
            let target = serde_json::from_value(json!(state.target))
                .unwrap_or(limo_cad_core::PrintIntentTargetDto::Portable);
            let configured = limo_cad_core::configured_print_fields(&settings);
            let unsupported: Vec<_> = limo_cad_core::print_setting_capabilities(
                target,
                limo_cad_core::PrintIntentScopeDto::Project,
            )
            .into_iter()
            .filter(|c| !c.supported && configured.contains(&c.field))
            .map(|c| c.field)
            .collect();
            json!({"settings":settings,"sources":sources,"unsupported":unsupported})
        });
    if let Some(part) = project_effective.as_ref().or_else(|| {
        if state.height_scope {
            if state.height_editor.profile {
                None
            } else {
                state.effective["height_ranges"]
                    .as_array()
                    .and_then(|rs| rs.iter().find(|r| heights::selected(state, &r["range"])))
            }
        } else if state.modifier_scope {
            state.effective["modifiers"].as_array().and_then(|ms| {
                ms.iter()
                    .find(|m| m["modifier"]["id"] == state.modifier_selection)
            })
        } else {
            state.effective["parts"].as_array().and_then(|p| p.first())
        }
    }) {
        if !state.project {
            rows.push((
                "Print source binding".into(),
                None,
                None,
                Some(part["binding"].as_str().unwrap_or("unresolved").into()),
            ));
        }
        for (label, field) in [
            ("Walls", Field::Walls),
            ("Infill (%)", Field::Density),
            ("Pattern", Field::Pattern),
            ("Top shell layers", Field::Top),
            ("Bottom shell layers", Field::Bottom),
        ] {
            let key = field_key(field);
            let value = &part["settings"][key];
            let value = if value.is_null() {
                "Unresolved".into()
            } else {
                value
                    .as_str()
                    .map(str::to_string)
                    .unwrap_or_else(|| value.to_string())
            };
            let source = part["sources"][key].as_str().unwrap_or("unspecified");
            let unsupported = part["unsupported"]
                .as_array()
                .is_some_and(|fields| fields.iter().any(|f| f.as_str() == Some(key)));
            rows.push((
                format!(
                    "Saved effective {label}{}",
                    if state.project {
                        " · project defaults"
                    } else if state.height_scope {
                        " · print-Z range"
                    } else if state.modifier_scope {
                        " · local modifier"
                    } else {
                        ""
                    }
                ),
                None,
                None,
                Some(format!(
                    "{value} · {source}{}",
                    if unsupported {
                        " · unsupported by target"
                    } else {
                        ""
                    }
                )),
            ));
        }
    }
    if state.modifier_scope {
        modifiers::report_rows(state, &mut rows);
    }
    if let Some(warnings) = state.effective["warnings"].as_array() {
        for (i, warning) in warnings.iter().enumerate() {
            rows.push((
                format!("Print intent warning {}", i + 1),
                None,
                None,
                Some(warning.as_str().unwrap_or("").into()),
            ));
        }
    }
    if state.dirty() {
        rows.push((
            "Draft state".into(),
            None,
            None,
            Some("Unapplied requests; effective values describe the saved document".into()),
        ));
    }
    for (key, (_, error)) in &state.errors {
        rows.push((format!("Invalid {key}"), None, None, Some(error.clone())));
    }
    if let Some(error) = &state.error {
        rows.push((
            "Print settings conflict".into(),
            None,
            None,
            Some(error.clone()),
        ));
    }
    if state.document.is_none() {
        rows.push((
            "Loading print settings".into(),
            None,
            None,
            Some("Loading owned document settings on the modeling worker".into()),
        ));
    }
    state.scroll = state.scroll.min(rows.len().saturating_sub(per_page));
    if docked {
        use modifiers::Field as Zone;
        let zones = [
            ("Choose print settings scope", "Scope", Field::Scope),
            (
                "Choose or create a local modifier",
                "Zones",
                Field::Modifier(Zone::Saved),
            ),
            (
                "Edit modifier shape and size",
                "Size",
                Field::Modifier(Zone::Shape),
            ),
            (
                "Move the modifier center in part coordinates",
                "Move",
                Field::Modifier(Zone::Translation(0)),
            ),
            ("Edit local walls and infill", "Walls", Field::Walls),
            (
                "Check local print requests by file type",
                "File",
                Field::Target,
            ),
        ];
        let general = [
            ("Choose print settings scope", "Scope", Field::Scope),
            ("Edit walls, infill and shells", "Walls", Field::Walls),
            ("Choose or save a print preset", "Presets", Field::Preset),
            ("Check print file support", "File", Field::Target),
            (
                "Copy print requests from another part",
                "Copy",
                Field::CopyFrom,
            ),
        ];
        let bands = [
            ("Choose print settings scope", "Scope", Field::Scope),
            (
                "Choose or create a print height range",
                "Setup",
                Field::Height(heights::Field::Saved),
            ),
            (
                "Set band limits and depth from top",
                "Band",
                Field::Height(heights::Field::Coordinate),
            ),
            ("Edit walls and infill in this band", "Walls", Field::Walls),
            (
                "Edit print speeds in this band",
                "Speed",
                Field::Height(heights::Field::Speed(0)),
            ),
            (
                "Compare the print layout and copies",
                "Review",
                Field::Height(heights::Field::Replacement),
            ),
        ];
        let groups = if band {
            &bands[..]
        } else if local {
            &zones[..]
        } else if state.project {
            &general[..4]
        } else {
            &general[..]
        };
        let pitch = (w - 16.) / groups.len() as f32;
        for (i, &(label, caption, field)) in groups.iter().enumerate() {
            let index = if band && field == Field::Height(heights::Field::Replacement) {
                rows.iter().position(|(_, _, cmd, _)| {
                    *cmd == Some(Command::Height(heights::Command::ReviewRebind))
                })
            } else {
                rows.iter().position(|(_, f, _, _)| *f == Some(field))
            };
            let mut control = InterfaceControl::button("body/print-intent", label);
            control.disabled = worker::busy(world)
                || state.document.is_none()
                || index.is_none()
                || (local && i >= 2 && state.modifier_draft.is_none())
                || (band && i >= 2 && !heights::has_draft(state));
            control.selected = Some(index == Some(state.scroll));
            state.widgets.button(
                world,
                camera,
                &format!("print-zone-{i}"),
                control,
                Some(caption),
                NativeCommand::PrintIntent(
                    state.generation,
                    Command::Jump(index.unwrap_or_default()),
                ),
                chrome::rect(x + 8. + i as f32 * pitch, y + 56., pitch - 2., 27.),
                None,
                51,
            )?;
        }
    }
    let total = rows.len();
    for (i, (label, field, command, information)) in rows
        .into_iter()
        .skip(state.scroll)
        .take(per_page)
        .enumerate()
    {
        let ry = y + first + i as f32 * 49.;
        let displayed_label = field
            .and_then(|field| state.errors.get(field_key(field)))
            .map(|(_, error)| {
                if docked {
                    format!("{label} · Invalid")
                } else {
                    format!("{label} · {error}")
                }
            })
            .unwrap_or_else(|| {
                if docked && field == Some(Field::Target) {
                    return "Check format · preview only".into();
                }
                if let Some(comparison) = field.and_then(|f| compare(state, f, parent.as_ref()?)) {
                    return comparison;
                }
                if let Some(Field::Modifier(modifiers::Field::Translation(i))) = field {
                    format!("Center {} · part coordinates", ["X", "Y", "Z"][i])
                } else {
                    label.clone()
                }
            });
        state.widgets.text(
            world,
            camera,
            &format!("print-intent-label-{label}"),
            chrome::rect(x + 12., ry, w - 24., 16.),
            &displayed_label,
            10.,
            51,
        );
        let mut control = InterfaceControl::button("body/print-intent", &label);
        control.disabled = worker::busy(world) || state.document.is_none();
        control.disabled |= modifiers::disabled(state, field, command);
        if command == Some(Command::Copy) {
            control.disabled |= state.copy_from.is_empty() || state.dirty();
        }
        if command == Some(Command::DeletePreset) {
            control.disabled |= state.preset.is_empty();
        }
        if command == Some(Command::SavePreset) {
            control.disabled |= state.preset_name.trim().is_empty() || !state.errors.is_empty();
        }
        control.disabled |= heights::disabled(state, field, command);
        if state.height_scope
            && !heights::has_draft(state)
            && matches!(
                field,
                Some(Field::Walls | Field::Density | Field::Pattern | Field::Top | Field::Bottom)
            )
        {
            control.disabled = true;
        }
        if state.modifier_scope
            && state.modifier_draft.is_none()
            && matches!(
                field,
                Some(Field::Walls | Field::Density | Field::Pattern | Field::Top | Field::Bottom)
            )
        {
            control.disabled = true;
        }
        let mut caption = None;
        if let Some(field) = field {
            let value = text(state, field);
            if let Some(options) = choices(world, state, field) {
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
            } else {
                control.owned_keys = vec![KeyChord::plain("Enter"), KeyChord::plain("Escape")];
                control.field = ControlField::Text {
                    value,
                    read_only: false,
                    selection: None,
                };
            }
        } else if let Some(value) = information {
            control.field = ControlField::Text {
                value,
                read_only: true,
                selection: None,
            };
        }
        state.widgets.button(
            world,
            camera,
            &format!("print-intent-row-{label}"),
            control,
            caption.as_deref(),
            NativeCommand::PrintIntent(
                state.generation,
                command.unwrap_or_else(|| field.map(Command::Field).unwrap_or(Command::Info)),
            ),
            chrome::rect(x + 12., ry + 17., w - 24., 28.),
            None,
            51,
        )?;
    }
    let step = (w - 76.) / 4.;
    for (label, caption, command, offset, width, disabled) in [
        (
            "Previous print settings fields",
            "↑",
            Command::Scroll(-1),
            7.,
            28.,
            state.scroll == 0,
        ),
        (
            "More print settings fields",
            "↓",
            Command::Scroll(1),
            38.,
            28.,
            state.scroll + per_page >= total,
        ),
        (
            "Reset print settings to inheritance",
            "Inherit",
            Command::Inherit,
            69.,
            step - 2.,
            false,
        ),
        (
            "Discard print settings draft",
            "Discard",
            Command::Discard,
            69. + step,
            step - 2.,
            false,
        ),
        (
            "Apply print settings",
            "Apply",
            Command::Apply,
            69. + 2. * step,
            step - 2.,
            false,
        ),
        (
            "Close print settings",
            "Close",
            Command::Close,
            69. + 3. * step,
            step - 2.,
            false,
        ),
    ] {
        let mut control = InterfaceControl::button("body/print-intent", label);
        control.disabled = disabled
            || heights::disabled(state, None, Some(command))
            || (state.modifier_scope
                && state.modifier_draft.is_none()
                && matches!(command, Command::Apply | Command::Inherit))
            || worker::busy(world)
            || (matches!(command, Command::Apply) && !state.errors.is_empty())
            || (state.document.is_none()
                && !matches!(command, Command::Close | Command::Scroll(_)));
        state.widgets.button(
            world,
            camera,
            &format!("print-intent-{label}"),
            control,
            Some(caption),
            NativeCommand::PrintIntent(state.generation, command),
            chrome::rect(x + offset, y + h - 38., width, 28.),
            None,
            51,
        )?;
    }
    Ok(())
}
