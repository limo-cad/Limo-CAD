use super::*;

pub(super) fn paint(
    world: &mut World,
    camera: Entity,
    state: &mut State,
    width: f32,
    height: f32,
) -> Result<(), String> {
    let comparing = state.comparison.is_some();
    let beside_annie = comparing && annie_cloud::enabled(world);
    let sidebar = comparing && (width < 1060. || beside_annie);
    let x: f32 = if sidebar {
        0.
    } else if assembly::active(world) {
        290.
    } else {
        244.
    };
    let y = if sidebar { 120. } else { 126. };
    let w = if beside_annie {
        240.
    } else if comparing {
        315.
    } else {
        ((width - x) * 0.37).clamp(256., 352.)
    };
    let w = w.min(width);
    let x = x.min(width - w);
    let h = if comparing {
        277.
    } else {
        // A narrow assembly side panel can share x with the mesh readout.
        let reserve = if x + w > width - 252. {
            crate::native_viewport::ui::SELECTION_RESERVE
        } else {
            100.
        };
        (height - y - reserve).clamp(188., 450.)
    };
    let theme = crate::native_viewport::ui::theme(world);
    workbench::card(
        (&mut state.widgets, world, camera),
        "appearance-card",
        rect(x, y, w, h),
        theme.panel.with_alpha(1.),
        4.,
        45,
    );
    let mut help = InterfaceControl::button("body/appearance", "Appearance and mass help");
    help.disabled = worker::busy(world);
    state.widgets.button(
        world,
        camera,
        "appearance-help",
        help,
        Some("Help"),
        NativeCommand::File(files::FileCommand::ScriptPreview(
            files::TutorPreviewAction::appearance_help(),
        )),
        rect(x + w - 70., y + 5., 60., 24.),
        Some(interface_shell::ribbon::Icon::Book),
        47,
    )?;
    state.widgets.text(
        world,
        camera,
        "appearance-title",
        rect(x + 12., y + 8., w - 86., 18.),
        if state.reading.is_some() && comparing {
            "Density record"
        } else if comparing {
            "Compare solid mass"
        } else {
            "Body appearance"
        },
        13.,
        47,
    );
    if let Some((text, line)) = &state.reading {
        return read_property(
            world,
            camera,
            &mut state.widgets,
            state.generation,
            [x, y, w, h],
            text,
            *line,
        );
    }
    if comparing {
        return mass::paint(world, camera, state, [x, y, w, h]);
    }
    // A validation message must not page the active editor out of view.
    let footer = if state.details { 43. } else { 70. };
    let per_page = (((h - 67. - footer) / 51.).floor() as usize).clamp(1, 6);
    let mut rows: Vec<(Option<Field>, String, Option<String>)> = [
        (None, "3MF slicer target"),
        (Some(Field::Brand), "Material brand"),
        (Some(Field::Preset), "Material preset"),
        (Some(Field::FilamentType), "Material family"),
        (Some(Field::Color), "Body color (hex)"),
        (Some(Field::ColorName), "Color name"),
        (Some(Field::MaterialName), "Material name"),
    ]
    .into_iter()
    .map(|(field, label)| (field, label.into(), None))
    .collect();
    rows.insert(
        0,
        (
            None,
            "Part print settings".into(),
            Some("Open Print Settings".into()),
        ),
    );
    if state.details {
        rows = property_rows(state.draft.as_ref().unwrap());
    }
    let color_row = rows
        .iter()
        .position(|(field, _, _)| *field == Some(Field::ColorName));
    let total = rows.len();
    state.scroll = state.scroll.min(total.saturating_sub(per_page));
    let mut compare = InterfaceControl::button("body/appearance", "Compare mass");
    compare.disabled = worker::busy(world);
    state.widgets.button(
        world,
        camera,
        "appearance-compare",
        compare,
        None,
        NativeCommand::BodyAppearance(state.generation, Command::Compare),
        rect(x + w - 112., y + 32., 102., 26.),
        None,
        47,
    )?;
    state.widgets.text(
        world,
        camera,
        "appearance-body",
        rect(x + 12., y + 37., w - 214., 18.),
        &state.name,
        11.,
        47,
    );
    let mut details = InterfaceControl::button("body/appearance", "Material properties");
    details.disabled = worker::busy(world);
    state.widgets.button(
        world,
        camera,
        "material-properties",
        details,
        Some(if state.details {
            "Hide details"
        } else {
            "Properties"
        }),
        NativeCommand::BodyAppearance(state.generation, Command::Details),
        rect(x + w - 199., y + 32., 84., 26.),
        None,
        47,
    )?;
    let draft = state.draft.as_ref().unwrap();
    for (row, (field, label, information)) in rows
        .into_iter()
        .skip(state.scroll)
        .take(per_page)
        .enumerate()
    {
        let field_y = y + 65. + row as f32 * 51.;
        // Keep short values directly selectable. Open a wrapped, pageable
        // record for notes and provenance that do not fit on one line.
        let long_label = label.chars().count() as f32 * 6.2 > w - 24.;
        let long_value = information
            .as_deref()
            .is_some_and(|v| v.chars().count() as f32 * 7.2 > w - 38.);
        if state.details && (long_label || long_value) {
            let heading = label.split(" · ").next().unwrap_or(&label);
            let index = state.scroll + row;
            let mut control = InterfaceControl::button("body/appearance", format!("Read {label}"));
            control.disabled = worker::busy(world);
            let caption = if long_value {
                "Read full record".to_owned()
            } else {
                format!(
                    "{}   ·   Details",
                    information.as_deref().unwrap_or_default()
                )
            };
            state.widgets.text(
                world,
                camera,
                &format!("record-heading-{index}"),
                rect(x + 12., field_y, w - 24., 16.),
                heading,
                10.,
                47,
            );
            state.widgets.button(
                world,
                camera,
                &format!("record-{index}"),
                control,
                Some(&caption),
                NativeCommand::BodyAppearance(state.generation, Command::Read(index)),
                rect(x + 12., field_y + 17., w - 24., 28.),
                Some(interface_shell::ribbon::Icon::Book),
                47,
            )?;
            continue;
        }
        state.widgets.text(
            world,
            camera,
            &format!("appearance-label-{field:?}-{label}"),
            rect(x + 12., field_y, w - 24., 16.),
            &label,
            10.,
            47,
        );
        let mut control = InterfaceControl::button("body/appearance", &label);
        control.disabled = worker::busy(world);
        let options = if information.is_some() {
            None
        } else {
            field.map_or_else(|| Some(slicer_choices()), |field| choices(draft, field))
        };
        let value = information.clone().unwrap_or_else(|| {
            field.map_or_else(
                || state.slicer_target.as_str().into(),
                |field| {
                    state
                        .errors
                        .get(&field)
                        .map_or_else(|| draft.text(field), |error| error.0.clone())
                },
            )
        });
        let mut caption = options
            .as_ref()
            .and_then(|options| options.iter().find(|o| o.value == value))
            .map(|o| o.label.clone());
        if let Some(options) = options {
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
        } else if label == "Part print settings" {
            caption = Some(value);
        } else {
            control.owned_keys = vec![KeyChord::plain("Enter"), KeyChord::plain("Escape")];
            control.field = ControlField::Text {
                value,
                read_only: information.is_some(),
                selection: None,
            };
        }
        state.widgets.button(
            world,
            camera,
            &if information.is_some() {
                format!("appearance-property-{label}")
            } else {
                format!("appearance-field-{field:?}")
            },
            control,
            caption.as_deref(),
            NativeCommand::BodyAppearance(
                state.generation,
                if label == "Part print settings" {
                    Command::PrintSettings
                } else if information.is_some() {
                    Command::Info
                } else {
                    field.map_or(Command::SlicerTarget, Command::Field)
                },
            ),
            rect(x + 12., field_y + 17., w - 24., 28.),
            None,
            47,
        )?;
    }
    for (label, caption, command, offset, disabled) in [
        (
            "Previous appearance fields",
            "↑",
            Command::Scroll(-(per_page as i32)),
            12.,
            state.scroll == 0,
        ),
        (
            "More appearance fields",
            "↓",
            Command::Scroll(per_page as i32),
            43.,
            state.scroll + per_page >= total,
        ),
        ("Reset appearance", "Reset", Command::Reset, 84., false),
        ("Apply appearance", "Apply", Command::Apply, 167., false),
    ] {
        let mut control = InterfaceControl::button("body/appearance", label);
        control.disabled = disabled || worker::busy(world);
        state.widgets.button(
            world,
            camera,
            &format!("appearance-{label}"),
            control,
            Some(caption),
            NativeCommand::BodyAppearance(state.generation, command),
            rect(
                x + offset,
                y + h - 36.,
                if offset < 80. { 27. } else { 76. },
                26.,
            ),
            None,
            47,
        )?;
    }
    if !state.details {
        if let Some(error) = state
            .errors
            .values()
            .next()
            .map(|error| &error.1)
            .or(state.preference_error.as_ref())
        {
            state.widgets.text(
                world,
                camera,
                "appearance-error",
                rect(x + 12., y + h - 69., w - 24., 28.),
                error,
                10.,
                47,
            );
        } else if let Some(index) = color_row {
            // The color name can be a page away from the swatch. Show the
            // actual export label here and retain an intentional stock name.
            let name = limo_cad_export::portable_material_name(&draft.value);
            let width = w - 111.;
            let mut caption = format!("3MF · {name}");
            if caption.chars().count() as f32 * 7.6 > width - 16. || name.contains(['\r', '\n']) {
                caption = "Read 3MF label".into();
            }
            let visible = (state.scroll..state.scroll + per_page).contains(&index);
            let (label, action, command) = if visible {
                (
                    "Use the hex code as the color name",
                    "Use hex",
                    Command::NameFromColor,
                )
            } else {
                (
                    "Edit color name for the 3MF label",
                    "Edit name",
                    Command::Scroll(index as i32 - state.scroll as i32),
                )
            };
            for (key, title, short, command, left, size) in [
                (
                    "appearance-label",
                    format!("Read 3MF label · {name}"),
                    caption.as_str(),
                    Command::ReadLabel,
                    x + 12.,
                    width,
                ),
                (
                    "appearance-name",
                    label.into(),
                    action,
                    command,
                    x + w - 95.,
                    83.,
                ),
            ] {
                let mut control = InterfaceControl::button("body/appearance", title);
                control.disabled = worker::busy(world);
                state.widgets.button(
                    world,
                    camera,
                    key,
                    control,
                    Some(short),
                    NativeCommand::BodyAppearance(state.generation, command),
                    rect(left, y + h - 68., size, 27.),
                    None,
                    47,
                )?;
            }
        }
    }
    Ok(())
}

fn read_property(
    world: &mut World,
    camera: Entity,
    widgets: &mut Widgets,
    generation: u64,
    [x, y, w, h]: [f32; 4],
    text: &str,
    first: usize,
) -> Result<(), String> {
    let columns = ((w - 24.) / 7.2) as usize;
    let mut lines = Vec::new();
    for mut rest in text.lines() {
        while let Some((end, _)) = rest.char_indices().nth(columns) {
            let split = rest[..end].rfind(' ').filter(|&i| i > 0).unwrap_or(end);
            lines.push(&rest[..split]);
            rest = rest[split..].trim_start();
        }
        lines.push(rest);
    }
    let count = ((h - 94.) / 15.).floor().max(1.) as usize;
    let start = first.min(lines.len().saturating_sub(1));
    let end = (start + count).min(lines.len());
    let page = lines[start..end].join("\n");
    widgets.text(
        world,
        camera,
        "record-text",
        rect(x + 12., y + 38., w - 24., h - 89.),
        &page,
        10.5,
        47,
    );
    widgets.text(
        world,
        camera,
        "record-place",
        rect(x + 12., y + h - 57., w - 24., 16.),
        &format!("Lines {}–{} of {}", start + 1, end, lines.len()),
        10.,
        47,
    );
    for (label, caption, offset, width, action, disabled) in [
        (
            "Back to properties",
            "Back",
            12.,
            62.,
            Command::Return,
            false,
        ),
        (
            "Previous property lines",
            "Previous",
            78.,
            82.,
            Command::Scroll(-(count as i32)),
            start == 0,
        ),
        (
            "More property lines",
            "More",
            164.,
            67.,
            Command::Scroll(count as i32),
            end == lines.len(),
        ),
    ] {
        let mut control = InterfaceControl::button("body/appearance", label);
        control.disabled = disabled || worker::busy(world);
        widgets.button(
            world,
            camera,
            label,
            control,
            Some(caption),
            NativeCommand::BodyAppearance(generation, action),
            rect(x + offset, y + h - 36., width, 26.),
            None,
            47,
        )?;
    }
    Ok(())
}

pub(super) fn property_rows(draft: &Draft) -> Vec<(Option<Field>, String, Option<String>)> {
    let row = |label: String, value: String| (None, label, Some(value));
    let Some(material) = &draft.value.material else {
        let mut rows = vec![
            row(
                "Material properties".into(),
                "No saved property record".into(),
            ),
            row(
                "Assigned filament diameter".into(),
                format!("{} mm", draft.value.diameter_mm),
            ),
        ];
        if let Some(density) = draft.value.density_g_cm3 {
            rows.push(row(
                "Assigned density · unsourced metadata".into(),
                format!("{density} g/cm^3"),
            ));
        }
        return rows;
    };
    let mut rows = vec![
        row("Material category".into(), material.kind.clone()),
        row(
            "Material catalog identity".into(),
            material.catalog_id.clone(),
        ),
    ];
    for (i, warning) in material.warnings.iter().enumerate() {
        rows.push(row(
            format!("Material data note {}", i + 1),
            warning.clone(),
        ));
    }
    rows.push(row(
        "Available print profiles".into(),
        if material.print_profiles.is_empty() {
            "No sourced print profile".into()
        } else {
            material
                .print_profiles
                .iter()
                .map(|p| p.name.clone())
                .collect::<Vec<_>>()
                .join("; ")
        },
    ));
    if material.kind == "plastic" {
        rows.push(row(
            "Assigned filament diameter".into(),
            format!("{} mm", draft.value.diameter_mm),
        ));
        if !material.properties.iter().any(|p| p.name == "Density") {
            if let Some(density) = draft.value.density_g_cm3 {
                rows.push(row(
                    "Assigned density · unsourced metadata".into(),
                    format!("{density} g/cm^3"),
                ));
            }
        }
    }
    let mut properties: Vec<_> = material.properties.iter().collect();
    let priority = |name: &str| {
        [
            "Density",
            "YoungsModulus",
            "YieldStrength",
            "UltimateTensileStrength",
            "PoissonRatio",
        ]
        .iter()
        .position(|p| *p == name)
        .unwrap_or(5)
    };
    properties.sort_by_key(|p| priority(&p.name));
    for property in properties {
        let source = material
            .sources
            .iter()
            .position(|s| s.id == property.source_id)
            .map(|i| i + 1)
            .unwrap_or(0);
        rows.push(row(
            format!(
                "{} · {} [source {}]",
                property.name, property.context, source
            ),
            format!("{} {}", property.value, property.unit),
        ));
    }
    for (index, source) in material.sources.iter().enumerate() {
        rows.push(row(
            format!("Material source: {} · {}", index + 1, source.path),
            format!(
                "{} @ {} | SHA256 {} | {} | {} | {}",
                source.repository,
                source.revision,
                source.sha256,
                source.license,
                source.author,
                source.reference
            ),
        ));
    }
    rows
}
