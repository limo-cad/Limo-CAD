//! Definition-level manufacturing requests over the shared, guarded document engine.
use super::*;
use crate::session_bridge::parse_engine_envelope;
use limo_cad_core::{PrintIntentDocumentDto, PrintIntentPresetDto, PrintSettingsDto};
use limo_cad_interface::{ChoiceOption, ControlInput, Field as ControlField, KeyChord};

mod heights;
mod modifiers;
mod panel;
pub(super) use heights::Band;
pub(crate) use heights::{trial_check, BandChange};
pub(super) use modifiers::zone_geometry::Reading;
#[cfg(test)]
mod tests;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Field {
    Scope,
    Body,
    Walls,
    Density,
    Pattern,
    Top,
    Bottom,
    Preset,
    PresetName,
    CopyFrom,
    Target,
    Modifier(modifiers::Field),
    Height(heights::Field),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Command {
    Field(Field),
    Apply,
    Inherit,
    Discard,
    SavePreset,
    DeletePreset,
    Copy,
    Close,
    Scroll(i32),
    Jump(usize),
    Info,
    Modifier(modifiers::Command),
    Height(heights::Command),
}
#[derive(Resource, Default)]
struct State {
    visible: bool,
    owner: Option<DocumentContext>,
    loaded_revision: Option<u64>,
    generation: u64,
    body: u64,
    project: bool,
    modifier_scope: bool,
    height_scope: bool,
    height_editor: heights::Editor,
    modifier_selection: String,
    modifier_original: Option<limo_cad_core::PrintModifierDto>,
    modifier_draft: Option<modifiers::Draft>,
    modifier_copy_target: String,
    modifier_overlays: modifiers::Overlays,
    units: limo_cad_core::UnitSystem,
    document: Option<PrintIntentDocumentDto>,
    original: PrintSettingsDto,
    draft: PrintSettingsDto,
    expected_model: String,
    effective: Value,
    target: String,
    preset: String,
    preset_name: String,
    copy_from: String,
    errors: std::collections::BTreeMap<&'static str, (String, String)>,
    error: Option<String>,
    scroll: usize,
    zone_hint: Option<String>,
    widgets: chrome::Widgets,
}
impl State {
    fn dirty(&self) -> bool {
        self.original != self.draft
            || !self.errors.is_empty()
            || (self.modifier_scope && modifiers::dirty(self))
            || heights::dirty(self)
    }
    fn current(&self, document: &PrintIntentDocumentDto) -> PrintSettingsDto {
        if self.height_scope {
            heights::current_settings(self, document)
        } else if self.modifier_scope {
            document
                .modifiers
                .iter()
                .find(|m| m.id == self.modifier_selection && m.body_id.0 == self.body)
                .map(|m| m.settings.clone())
                .unwrap_or_default()
        } else if self.project {
            document.defaults.clone()
        } else {
            document
                .parts
                .iter()
                .find(|p| p.body_id.0 == self.body)
                .map(|p| p.settings.clone())
                .unwrap_or_default()
        }
    }
    fn accept(
        &mut self,
        document: PrintIntentDocumentDto,
        model: String,
        effective: Value,
        revision: u64,
    ) {
        let canonical_height = heights::canonical(self, &document);
        let height_unchanged = heights::unchanged(self, canonical_height.as_ref());
        let canonical_modifier = modifiers::canonical(self, &document);
        let modifier_unchanged = canonical_modifier == self.modifier_original;
        let canonical = self.current(&document);
        if self.document.is_none() || !self.dirty() {
            self.original = canonical;
            self.draft = self.original.clone();
            self.errors.clear();
            self.expected_model = model;
            self.error = None;
            modifiers::accept(self, canonical_modifier);
            heights::accept(self, canonical_height);
        } else if canonical == self.original && modifier_unchanged && height_unchanged {
            self.expected_model = model;
        } else {
            self.error = Some(
                "Saved settings changed. Discard draft to reload them before applying.".into(),
            );
        }
        self.document = Some(document);
        self.effective = effective;
        self.loaded_revision = if self.height_scope && heights::context_layout_mismatch(self) {
            None
        } else {
            Some(revision)
        };
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum PreviewTarget {
    Project,
    Part(u64),
}

pub(crate) fn preview_target(world: &World) -> Option<PreviewTarget> {
    let state = world.get_resource::<State>()?;
    let rendered = world.get_resource::<NativeRenderedDocument>()?;
    if !state.visible
        || (state.height_scope && state.height_editor.profile)
        || state.owner.as_ref() != Some(&rendered.owner)
        || state.loaded_revision != Some(rendered.revision)
    {
        return None;
    }
    Some(if state.project {
        PreviewTarget::Project
    } else {
        PreviewTarget::Part(state.body)
    })
}

pub(crate) fn active(world: &World) -> bool {
    world.get_resource::<State>().is_some_and(|s| s.visible)
}

pub(crate) fn cancel(
    world: &mut World,
    engine: &AppState,
    bridge: &SessionBridgeState,
    owner: &DocumentContext,
) -> Result<Value, String> {
    bridge.with_native_document_owner(engine, owner, || Ok(()))?;
    let mut state = world
        .get_resource_mut::<State>()
        .ok_or("Open Print Settings")?;
    if state.owner.as_ref() != Some(owner) {
        return Err("The print settings belong to a different document".into());
    }
    state.draft = state.original.clone();
    if let Some(document) = state.document.take() {
        let canonical = modifiers::canonical(&mut state, &document);
        modifiers::accept(&mut state, canonical);
        let canonical = heights::canonical(&mut state, &document);
        heights::accept(&mut state, canonical);
        state.document = Some(document);
    }
    state.errors.clear();
    state.error = None;
    state.visible = false;
    modifiers::clear_overlay(world)?;
    Ok(json!({"cancelled":true}))
}

pub(crate) fn after_history(world: &mut World, owner: &DocumentContext) {
    if let Some(mut state) = world.get_resource_mut::<State>().filter(|s| {
        s.owner.as_ref().is_some_and(|previous| {
            previous.window_id == owner.window_id && previous.document_id == owner.document_id
        }) && !s.dirty()
    }) {
        state.owner = Some(owner.clone());
        state.document = None;
        state.loaded_revision = None;
        state.generation = state.generation.saturating_add(1);
    }
}
pub(crate) fn ensure_clean(world: &World) -> Result<(), String> {
    if world
        .get_resource::<State>()
        .is_some_and(|s| s.visible && s.dirty())
    {
        Err("Apply or discard the Print Settings draft before continuing".into())
    } else {
        Ok(())
    }
}
pub(crate) fn open(
    world: &mut World,
    engine: &AppState,
    owner: &DocumentContext,
    body: Option<u64>,
) -> Result<Value, String> {
    ensure_clean(world)?;
    if named_views::presentation_locked(world) || crate::native_editor::active(engine)?.is_some() {
        return Err("Finish the source feature, sketch, joint, motion or study editor before editing print settings".into());
    }
    let (document, _, presentation, _) = native_viewport::interface_view(world);
    if document != owner.document_id {
        return Err("The viewport is still changing documents".into());
    }
    let body = body.or_else(|| {
        (presentation.selected_body_ids.len() == 1).then(|| presentation.selected_body_ids[0])
    });
    let body = body.ok_or("Select one CAD body to edit its print settings")?;
    if !engine
        .solid_scene_snapshot()
        .bodies
        .iter()
        .any(|b| b.id.0 == body)
    {
        return Err("The selected source body was removed".into());
    }
    world.init_resource::<State>();
    let mut state = world.resource_mut::<State>();
    state.visible = true;
    state.owner = Some(owner.clone());
    state.body = body;
    state.project = false;
    state.modifier_scope = false;
    state.height_scope = false;
    heights::reset(&mut state);
    state.modifier_selection.clear();
    state.modifier_original = None;
    state.modifier_draft = None;
    state.units = engine.document_units();
    state.document = None;
    state.loaded_revision = None;
    state.generation = state
        .generation
        .checked_add(1)
        .ok_or("Print settings generation exhausted")?;
    state.preset.clear();
    state.preset_name.clear();
    state.copy_from.clear();
    state.target = "portable".into();
    state.scroll = 0;
    Ok(json!({"opened":true,"body_id":body,"all_occurrences":true}))
}

fn field_key(field: Field) -> &'static str {
    match field {
        Field::Walls => "wall_count",
        Field::Density => "infill_density_percent",
        Field::Pattern => "infill_pattern",
        Field::Top => "top_shell_layers",
        Field::Bottom => "bottom_shell_layers",
        Field::Modifier(field) => modifiers::field_key(field),
        Field::Height(field) => heights::field_key(field),
        _ => "",
    }
}
fn inherit(state: &mut State) {
    // Keep placement, dimensions and their separate validation errors.
    state.draft = PrintSettingsDto::default();
    for field in [
        Field::Walls,
        Field::Density,
        Field::Pattern,
        Field::Top,
        Field::Bottom,
    ] {
        state.errors.remove(field_key(field));
    }
    state.preset.clear();
}

fn baseline(state: &State) -> Option<Value> {
    use limo_cad_core::{
        resolve_print_setting_layers, resolve_print_settings, PrintSettingSourceDto,
        ProcessProfileStatusDto,
    };
    state.loaded_revision?;
    let document = state.document.as_ref()?;
    if state.modifier_scope || (state.height_scope && !state.height_editor.profile) {
        return modifiers::base(state).cloned();
    }
    if state.height_scope {
        return None;
    }
    let (settings, sources) = if state.project {
        let profile = document
            .selected_process
            .as_ref()
            .filter(|p| p.status == ProcessProfileStatusDto::Resolved);
        resolve_print_setting_layers(profile.map(|p| (&p.defaults, PrintSettingSourceDto::Profile)))
    } else {
        resolve_print_settings(document, &PrintSettingsDto::default())
    };
    Some(json!({"settings":settings, "sources":sources}))
}
// The engine resolved profile → project → part before any local overrides.
// Leave missing settings unknown. In particular, zero is a real count.
fn compare(state: &State, field: Field, part: &Value) -> Option<String> {
    let name = match field {
        Field::Walls => "Walls",
        Field::Density => "Infill (%)",
        Field::Pattern => "Pattern",
        Field::Top => "Top layers",
        Field::Bottom => "Bottom layers",
        _ => return None,
    };
    let key = field_key(field);
    if state.errors.contains_key(key) {
        return Some(format!("{name} · Invalid"));
    }
    if state.modifier_scope && !modifiers::enabled(state)? {
        return Some(format!("{name} · Zone off"));
    }
    let origin = match part["sources"][key].as_str() {
        Some("part") => "part",
        Some("project_default") => "project",
        Some("profile") => "profile",
        _ => {
            return Some(if settings_text(&state.draft, field).is_empty() {
                format!("{name} · Inherit (unknown)")
            } else {
                format!("{name} · Base unknown")
            })
        }
    };
    let before = &part["settings"][key];
    let value = before
        .as_str()
        .map(str::to_owned)
        .unwrap_or_else(|| before.to_string());
    let requested = &json!(state.draft)[key];
    let effect = if requested.is_null() {
        "follows"
    } else if requested == before {
        "matches"
    } else if field == Field::Pattern {
        "differs from"
    } else if requested.as_f64()? > before.as_f64()? {
        "above"
    } else {
        "below"
    };
    if value.len() > 12 {
        return Some(format!("{name} · {effect} {origin}"));
    }
    Some(format!("{name} · {effect} {origin} ({value})"))
}

fn settings_text(settings: &PrintSettingsDto, field: Field) -> String {
    serde_json::to_value(settings)
        .ok()
        .and_then(|v| v.get(field_key(field)).cloned())
        .filter(|v| !v.is_null())
        .map(|v| {
            v.as_str()
                .map(str::to_string)
                .unwrap_or_else(|| v.to_string())
        })
        .unwrap_or_default()
}
fn edit_settings(settings: &mut PrintSettingsDto, field: Field, text: &str) -> Result<(), String> {
    let text = text.trim();
    let value = if text.is_empty() || text.eq_ignore_ascii_case("inherit") {
        Value::Null
    } else if field == Field::Pattern {
        json!(text)
    } else if field == Field::Density {
        let value = text
            .parse::<f64>()
            .map_err(|_| "Enter an infill percentage from 0 to 100, or leave blank to inherit")?;
        if !value.is_finite() {
            return Err("Infill percentage must be finite".into());
        }
        json!(value)
    } else {
        json!(text
            .parse::<u32>()
            .map_err(|_| "Enter a whole count from 0 to 1000, or leave blank to inherit")?)
    };
    let mut candidate = serde_json::to_value(&*settings).map_err(|e| e.to_string())?;
    candidate[field_key(field)] = value;
    let candidate: PrintSettingsDto =
        serde_json::from_value(candidate).map_err(|e| e.to_string())?;
    candidate.validate()?;
    *settings = candidate;
    Ok(())
}
fn option(value: impl Into<String>, label: impl Into<String>) -> ChoiceOption {
    ChoiceOption {
        value: value.into(),
        label: label.into(),
        disabled: false,
    }
}
fn body_choices(world: &World, state: &State) -> Vec<ChoiceOption> {
    let mut options: Vec<_> = native_viewport::interface_geometry(world)
        .scene
        .bodies
        .iter()
        .map(|b| option(b.id.0.to_string(), format!("{} (body {})", b.name, b.id.0)))
        .collect();
    if let Some(document) = &state.document {
        for body in document
            .parts
            .iter()
            .map(|p| p.body_id)
            .chain(document.modifiers.iter().map(|m| m.body_id))
            .chain(document.height_ranges.iter().map(|m| m.body_id))
            .chain(document.layer_height_profiles.iter().map(|m| m.body_id))
        {
            let id = body.0.to_string();
            if !options.iter().any(|o| o.value == id) {
                options.push(option(
                    id,
                    format!("Retained/orphan source body {}", body.0),
                ));
            }
        }
    }
    options
}
fn choices(world: &World, state: &State, field: Field) -> Option<Vec<ChoiceOption>> {
    Some(match field {
        Field::Body => body_choices(world, state),
        Field::CopyFrom => {
            let mut sources = body_choices(world, state);
            sources.retain(|p| p.value != state.body.to_string());
            let hint = if sources.is_empty() {
                "No other part to copy"
            } else {
                "Choose another part"
            };
            sources.insert(0, option("", hint));
            sources
        }
        Field::Scope => vec![
            option("part", "Selected part · all occurrences"),
            option("project", "Project defaults"),
            option("modifier", "Local modifiers · all occurrences"),
            option("height_range", "Print-Z settings ranges"),
            option("layer_profile", "Variable layer profiles (explicit opt-in)"),
        ],
        Field::Pattern => std::iter::once(option("", "Inherit"))
            .chain(
                [
                    "grid",
                    "gyroid",
                    "rectilinear",
                    "concentric",
                    "cubic",
                    "honeycomb",
                    "lightning",
                ]
                .into_iter()
                .map(|s| option(s, s)),
            )
            .collect(),
        Field::Target => vec![
            option("portable", "Portable model"),
            option("bambu_studio", "Bambu Studio"),
            option("orca_slicer", "OrcaSlicer"),
            option("prusa_slicer", "PrusaSlicer"),
        ],
        Field::Preset => std::iter::once(option("", "Choose preset"))
            .chain(
                state
                    .document
                    .as_ref()?
                    .presets
                    .iter()
                    .map(|p| option(&p.name, &p.name)),
            )
            .collect(),
        Field::Modifier(field) => return modifiers::choices(world, state, field),
        Field::Height(field) => return heights::choices(state, field),
        _ => return None,
    })
}
fn text(state: &State, field: Field) -> String {
    match field {
        Field::Body => state.body.to_string(),
        Field::Scope => if state.height_scope {
            if state.height_editor.profile {
                "layer_profile"
            } else {
                "height_range"
            }
        } else if state.modifier_scope {
            "modifier"
        } else if state.project {
            "project"
        } else {
            "part"
        }
        .into(),
        Field::Target => state.target.clone(),
        Field::Preset => state.preset.clone(),
        Field::PresetName => state.preset_name.clone(),
        Field::CopyFrom => state.copy_from.clone(),
        Field::Modifier(field) => modifiers::text(state, field),
        Field::Height(field) => heights::text(state, field),
        _ => state
            .errors
            .get(field_key(field))
            .map(|e| e.0.clone())
            .unwrap_or_else(|| settings_text(&state.draft, field)),
    }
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
    let receipt = bridge.native_document_receipt(engine, &action.context)?;
    handle.validate_action(action)?;
    let state = world.get_resource::<State>().ok_or("Open Print Settings")?;
    if !state.visible
        || state.owner.as_ref() != Some(&receipt.owner)
        || state.generation != generation
    {
        return Err("The print settings controls changed".into());
    }
    if let Command::Field(field) = command {
        if matches!(&action.control.input, ControlInput::Key(k) if k == &KeyChord::plain("Enter"))
            && choices(world, state, *field).is_none()
        {
            return reduce(
                world,
                handle,
                engine,
                bridge,
                action,
                generation,
                &Command::Apply,
            );
        }
        let value = if let Some(options) = choices(world, state, *field) {
            workbench::cam::choose(&options, &text(state, *field), &action.control.input)?
        } else if let ControlInput::SetValue(value) = &action.control.input {
            value.clone()
        } else {
            return Ok(json!({"focused":true}));
        };
        let units = state.units;
        let mut state = world.resource_mut::<State>();
        match field {
            Field::Scope | Field::Body => {
                if state.dirty() {
                    return Err(
                        "Apply or discard the print settings draft before changing parts or scope"
                            .into(),
                    );
                }
                if *field == Field::Body {
                    state.body = value.parse().map_err(|_| "Choose a source body")?;
                } else {
                    state.project = value == "project";
                    state.modifier_scope = value == "modifier";
                    state.height_scope = matches!(value.as_str(), "height_range" | "layer_profile");
                    state.height_editor.profile = value == "layer_profile";
                }
                heights::reset(&mut state);
                state.modifier_selection.clear();
                state.modifier_original = None;
                state.modifier_draft = None;
                state.document = None;
                state.loaded_revision = None;
                state.scroll = 0;
                state.preset.clear();
                state.preset_name.clear();
                state.copy_from.clear();
                state.generation = state
                    .generation
                    .checked_add(1)
                    .ok_or("Print settings generation exhausted")?;
            }
            Field::Target => {
                state.target = value;
                state.loaded_revision = None;
                state.generation = state
                    .generation
                    .checked_add(1)
                    .ok_or("Print settings generation exhausted")?;
            }
            Field::Preset => {
                if let Some(preset) = state
                    .document
                    .as_ref()
                    .and_then(|d| d.presets.iter().find(|p| p.name == value))
                    .cloned()
                {
                    state.draft = preset.settings;
                    state.errors.clear();
                    state.preset_name = preset.name;
                }
                state.preset = value;
            }
            Field::PresetName => state.preset_name = value,
            Field::CopyFrom => state.copy_from = value,
            Field::Modifier(field) => return modifiers::edit(&mut state, *field, &value, units),
            Field::Height(field) => return heights::edit(&mut state, *field, &value),
            _ => {
                if let Err(error) = edit_settings(&mut state.draft, *field, &value) {
                    state
                        .errors
                        .insert(field_key(*field), (value, error.clone()));
                    return Ok(json!({"handled":true,"valid":false,"error":error}));
                }
                state.errors.remove(field_key(*field));
            }
        }
        return Ok(json!({"handled":true}));
    }
    if !super::super::is_activation(&action.control.input) {
        return Err("Activate a print settings control".into());
    }
    let mut state = world.resource_mut::<State>();
    match command {
        Command::Info => return Ok(json!({"read_only":true})),
        Command::Jump(row) => {
            state.scroll = *row;
            return Ok(json!({"handled":true}));
        }
        Command::Scroll(delta) => {
            state.scroll = state.scroll.saturating_add_signed(*delta as isize);
            return Ok(json!({"handled":true}));
        }
        Command::Close => {
            if state.dirty() {
                return Err("Apply or discard the print settings draft before closing".into());
            }
            state.visible = false;

            modifiers::clear_overlay(world)?;
            return Ok(json!({"closed":true}));
        }
        Command::Discard => {
            state.preset.clear();
            state.preset_name.clear();
            state.copy_from.clear();
            state.draft = state.current(state.document.as_ref().ok_or("Wait for print settings")?);
            state.original = state.draft.clone();
            let document = state.document.take().unwrap();
            let canonical = modifiers::canonical(&mut state, &document);
            modifiers::accept(&mut state, canonical);
            let canonical = heights::canonical(&mut state, &document);
            heights::accept(&mut state, canonical);
            state.document = Some(document);
            state.errors.clear();
            state.error = None;
            state.loaded_revision = None;
            return Ok(json!({"discarded":true}));
        }
        _ => {}
    }
    if state.loaded_revision != Some(receipt.revision) || state.document.is_none() {
        return Err("Wait for current print settings to load".into());
    }
    if matches!(command, Command::Inherit) {
        if state.height_scope {
            heights::inherit_speeds(&mut state)?;
        }
        inherit(&mut state);
        return Ok(json!({"handled":true,"draft":true}));
    }
    if let Command::Height(height_command) = command {
        match height_command {
            heights::Command::Create => return heights::create(&mut state),
            heights::Command::AddPoint
            | heights::Command::RemovePoint
            | heights::Command::ToggleReplacement => {
                return heights::edit_points(&mut state, *height_command)
            }
            heights::Command::ReviewRebind | heights::Command::ReviewGroup => {
                return heights::review(world, receipt, *height_command);
            }
            _ => {}
        }
    }
    if matches!(command, Command::Modifier(modifiers::Command::Create)) {
        if state.dirty() {
            return Err("Apply or discard the existing draft before creating a modifier".into());
        }

        return modifiers::create(world, engine);
    }
    if let Some(error) = state.errors.values().next() {
        return Err(error.1.clone());
    }
    let (operation, mut args) = match command {
        Command::Apply | Command::Inherit => {
            let settings = state.draft.clone();
            if state.height_scope {
                heights::write(&state, command)?
            } else if state.modifier_scope {
                modifiers::write(&state, command, state.units)?
            } else if state.project {
                let mut document = state.document.clone().unwrap();
                document.defaults = settings;
                ("print_intent_set_document", json!({"document":document}))
            } else if settings == PrintSettingsDto::default() {
                ("print_intent_reset_part", json!({"body_id":state.body}))
            } else {
                (
                    "print_intent_set_part",
                    json!({"body_id":state.body,"settings":settings}),
                )
            }
        }
        Command::SavePreset => {
            let name = state.preset_name.trim();
            if name.is_empty() {
                return Err("Enter a name for the print preset".into());
            }
            (
                "print_intent_upsert_preset",
                json!({"preset":PrintIntentPresetDto{name:name.into(),settings:state.draft.clone()}}),
            )
        }
        Command::DeletePreset => {
            if state.preset.is_empty() {
                return Err("Choose a print preset to delete".into());
            }
            ("print_intent_remove_preset", json!({"name":state.preset}))
        }
        Command::Copy => {
            if state.project {
                return Err("Copy requests applies to part definitions".into());
            }
            if state.dirty() {
                return Err(
                    "Apply or discard the draft before copying another part's requests".into(),
                );
            }
            let source = state
                .copy_from
                .parse::<u64>()
                .map_err(|_| "Choose a source part to copy")?;
            if state.body == source {
                return Err("Choose another part to copy".into());
            }
            // Only copy explicit requests. Local zones are geometry in
            // the source part’s frame and are transferred separately.
            state.draft = state
                .document
                .as_ref()
                .unwrap()
                .parts
                .iter()
                .find(|part| part.body_id.0 == source)
                .map(|part| part.settings.clone())
                .unwrap_or_default();
            state.preset.clear();
            state.preset_name.clear();
            state.scroll = 0;
            return Ok(json!({"handled":true, "draft":true, "source_body_id":source}));
        }
        Command::Height(_) => heights::write(&state, command)?,
        Command::Modifier(command) => {
            modifiers::write(&state, &Command::Modifier(*command), state.units)?
        }
        _ => unreachable!(),
    };
    args["expected_model_json"] = json!(state.expected_model);
    let height_change = matches!(
        operation,
        "print_intent_upsert_height_range"
            | "print_intent_upsert_layer_profile"
            | "print_intent_remove_height"
            | "print_intent_rebind_height"
    );
    let previous_height_ids: Vec<_> = state
        .document
        .as_ref()
        .unwrap()
        .height_ranges
        .iter()
        .map(|r| r.id.clone())
        .chain(
            state
                .document
                .as_ref()
                .unwrap()
                .layer_height_profiles
                .iter()
                .map(|p| p.id.clone()),
        )
        .collect();
    let modifier_change = operation.starts_with("print_modifier_");
    let modifier_target = args["target_body_id"].as_u64();
    let previous_modifier_ids: Vec<_> = state
        .document
        .as_ref()
        .unwrap()
        .modifiers
        .iter()
        .map(|m| m.id.clone())
        .collect();

    worker::enqueue_operation(
        world,
        receipt.owner,
        receipt.revision,
        operation.into(),
        args,
        move |world, services, result| {
            let result = result?;
            if height_change {
                if let Some(mut state) = world.get_resource_mut::<State>() {
                    if matches!(
                        operation,
                        "print_intent_upsert_height_range" | "print_intent_upsert_layer_profile"
                    ) {
                        heights::select_created(&mut state, &result.value, &previous_height_ids);
                    }

                    if operation == "print_intent_remove_height" {
                        heights::reset(&mut state);
                    }
                    state.document = None;
                    state.errors.clear();
                }
            }
            if modifier_change {
                if let Some(mut state) = world.get_resource_mut::<State>() {
                    if operation == "print_modifier_remove" {
                        state.modifier_selection.clear();
                    }
                    if operation == "print_modifier_copy" {
                        if let Some(modifier) =
                            result.value["modifiers"].as_array().and_then(|ms| {
                                ms.iter().find(|m| {
                                    m["id"].as_str().is_some_and(|id| {
                                        !previous_modifier_ids.iter().any(|old| old == id)
                                    })
                                })
                            })
                        {
                            state.modifier_selection = modifier["id"].as_str().unwrap().into();
                            if let Some(body) = modifier_target {
                                state.body = body;
                            }
                        }
                    }
                    state.document = None;
                    state.errors.clear();
                }
            }
            if operation == "print_intent_remove_preset" {
                if let Some(mut state) = world.get_resource_mut::<State>() {
                    state.preset.clear();
                }
            }
            if matches!(
                operation,
                "print_intent_set_part" | "print_intent_reset_part" | "print_intent_set_document"
            ) {
                if let Some(mut state) = world.get_resource_mut::<State>() {
                    state.document = None;
                    state.errors.clear();
                }
                if operation == "print_intent_reset_part" {
                    let scene = services.engine.solid_scene_snapshot();
                    let bodies = &scene.bodies;
                    if let Some(mut state) = world.get_resource_mut::<State>() {
                        if !bodies.iter().any(|b| b.id.0 == state.body) {
                            if let Some(body) = bodies.first() {
                                state.body = body.id.0;
                            } else {
                                state.visible = false;
                            }
                        }
                    }
                }
            }
            Ok(finish_mutation(
                &services.engine,
                &services.bridge,
                world,
                operation,
                result,
            ))
        },
    )
}

fn load_document(
    engine: &AppState,
    body: u64,
    target: &str,
    height_layout: Option<&limo_cad_core::PrintHeightLayoutDto>,
) -> Result<Value, String> {
    Ok(json!({
        "height_context": height_layout.map(|layout|heights::load_context(engine,body,layout)).transpose()?,
        "document":parse_engine_envelope(engine.engine_call("print_intent_get", ""))?,
        "model":engine.project_model_projection()?,
        "effective":parse_engine_envelope(engine.engine_call("print_intent_effective",
            &json!({"body_ids":[body],"target":target}).to_string()))?
    }))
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
    if state.owner.as_ref() != Some(owner) {
        state.visible = false;
        state.document = None;
        state.loaded_revision = None;
        state.errors.clear();
        state.draft = Default::default();
        state.original = Default::default();
    }
    let can_paint = state.visible
        && !named_views::presentation_locked(world)
        && native_viewport::interface_view(world).2.mode != native_viewport::ViewportMode::Sketch;
    let revision = services
        .bridge
        .native_document_receipt(&services.engine, owner)?
        .revision;
    let current = state.loaded_revision == Some(revision)
        && state.document.is_some()
        && world
            .get_resource::<NativeRenderedDocument>()
            .is_some_and(|d| d.owner == *owner && d.revision == revision);
    if state.loaded_revision != Some(revision) {
        state.loaded_revision = None;
    }
    state.zone_hint =
        (can_paint && current && state.modifier_scope && state.modifier_draft.is_some()).then(
            || {
                if let Some((_, error)) = state.errors.values().next() {
                    if error.contains("Modifier dimensions") {
                        "Use a size above 0 and up to 1,000,000 mm.".into()
                    } else if error.contains("count") {
                        "Use a whole count from 0 to 1000.".into()
                    } else if error.contains("infill") {
                        "Use 0 to 100% infill, or leave blank.".into()
                    } else {
                        "Fix the marked field or choose Discard.".into()
                    }
                } else if state.error.is_some() {
                    "Settings changed. Discard to reload.".into()
                } else {
                    modifiers::zone_geometry::read(world, &state)
                        .map(Reading::caption)
                        .unwrap_or_else(|| "Check the model and zone dimensions.".into())
                }
            },
        );
    let result = if can_paint {
        if current {
            modifiers::synchronize_overlay(world, &mut state, owner)?;
        } else {
            modifiers::restore_overlay(world, &mut state)?;
        }
        panel::paint(world, camera, &mut state, width, height)
    } else {
        modifiers::restore_overlay(world, &mut state)
    };
    state.widgets.finish(world);
    let reload = can_paint && state.loaded_revision != Some(revision) && !worker::busy(world);
    let generation = state.generation;
    let target = state.target.clone();
    let body = state.body;
    let height_layout = state.height_scope.then(|| heights::layout(&state));
    world.insert_resource(state);
    result?;
    if reload {
        let owner = owner.clone();
        worker::enqueue_document_io(
            world,
            "print-intent-load".into(),
            move |services, guard| {
                services
                    .bridge
                    .with_native_document_receipt(&services.engine, &owner, |current| {
                        if current != revision {
                            return Err("Print settings changed while loading".into());
                        }
                        guard.validate()?;
                        Ok(NativeMutationResult {
                            context: owner.clone(),
                            engine_revision: revision,
                            value: load_document(
                                &services.engine,
                                body,
                                &target,
                                height_layout.as_ref(),
                            )?,
                        })
                    })
            },
            move |world, services, result| {
                let result = match result {
                    Ok(result) => result,
                    Err(error) => {
                        if let Some(mut state) = world
                            .get_resource_mut::<State>()
                            .filter(|s| s.generation == generation && s.body == body)
                        {
                            state.error=Some(format!("Could not load settings: {error}. Close and reopen Print Settings to retry."));
                            state.loaded_revision = Some(revision);
                        }
                        return Err(error);
                    }
                };
                services.bridge.with_native_document_receipt(
                    &services.engine,
                    &result.context,
                    |current| {
                        let state = world
                            .get_resource_mut::<State>()
                            .ok_or("Print settings closed")?;
                        if current != revision
                            || state.owner.as_ref() != Some(&result.context)
                            || state.generation != generation
                            || state.body != body
                        {
                            return Err("The print settings editor changed while loading".into());
                        }
                        let mut state = state;
                        heights::set_context(&mut state, result.value["height_context"].clone());
                        state.accept(
                            serde_json::from_value(result.value["document"].clone())
                                .map_err(|e| e.to_string())?,
                            result.value["model"]
                                .as_str()
                                .ok_or("Missing print intent model precondition")?
                                .into(),
                            result.value["effective"].clone(),
                            revision,
                        );
                        Ok(json!({"loaded":true}))
                    },
                )
            },
        )?;
    }
    Ok(())
}

pub(super) fn band_question(world: &World, owner: &DocumentContext, revision: u64) -> Option<Band> {
    let state = current_print(world, owner, revision)?;
    heights::question(state)
}

pub(super) fn zone_question(
    world: &World,
    owner: &DocumentContext,
    revision: u64,
) -> Option<Reading> {
    let state = current_print(world, owner, revision)?;
    modifiers::zone_geometry::read(world, state)
}

fn current_print<'a>(
    world: &'a World,
    owner: &DocumentContext,
    revision: u64,
) -> Option<&'a State> {
    let state = world.get_resource::<State>()?;
    if !state.visible
        || state.owner.as_ref() != Some(owner)
        || state.loaded_revision != Some(revision)
        || !world
            .get_resource::<NativeRenderedDocument>()
            .is_some_and(|d| d.owner == *owner && d.revision == revision)
    {
        return None;
    }
    Some(state)
}

// A draft may move without advancing the saved document revision.
// This comparison stays local and is never included in the prompt.
pub(super) fn zone_focus(world: &World) -> Option<String> {
    let state = world.get_resource::<State>().filter(|s| s.visible)?;
    if state.height_scope && !state.height_editor.profile {
        return heights::focus(state);
    }
    let zone = modifiers::zone_geometry::value(state)?;
    serde_json::to_string(&(zone, state.dirty(), state.generation)).ok()
}

// Called alongside zone_question, after checking the document and revision.
pub(super) fn walls(world: &World) -> Option<(u32, Option<u64>)> {
    let state = world.get_resource::<State>()?;
    let requested = state.draft.wall_count?;
    let part = modifiers::base(state)?;
    Some((requested, part["settings"]["wall_count"].as_u64()))
}

pub(super) fn answer_width(width: f32, side: f32) -> f32 {
    (width * 0.26).clamp(220., 276.).min(width - side)
}

pub(super) fn zone_width(width: f32) -> f32 {
    (width * 0.36).clamp(300., 366.)
}

pub(super) fn workshop_repair(world: &World) -> Option<String> {
    let rendered = world.get_resource::<NativeRenderedDocument>()?;
    if let Some(edit) = feature::edit_question(world, &rendered.owner, rendered.revision) {
        let n = measure::gate_number;
        let line = match edit.band? {
            BandChange::Review => "Check the layout and all copies.".into(),
            BandChange::Top {
                start, end, top, ..
            }
            | BandChange::Inside { start, end, top } => {
                format!("Saved {}–{} mm · Trial top {} mm", n(start), n(end), n(top))
            }
        };
        return Some(format!("Open tab · Trial only\n{line}"));
    }
    workshop_band(world)
}

pub(super) fn workshop_band(world: &World) -> Option<String> {
    let rendered = world.get_resource::<NativeRenderedDocument>()?;
    let state = world.get_resource::<State>()?;
    if !state.visible
        || !state.height_scope
        || state.height_editor.profile
        || state.owner.as_ref() != Some(&rendered.owner)
        || state.loaded_revision != Some(rendered.revision)
    {
        return None;
    }
    Some(format!(
        "Open tab · Body {}\n{}",
        state.body,
        heights::guide(state)
    ))
}

pub(super) fn workshop_walls(world: &World) -> Option<String> {
    let d = world.get_resource::<NativeRenderedDocument>()?;
    let reading = zone_question(world, &d.owner, d.revision)?;
    let state = world.get_resource::<State>()?;
    let comparison = compare(state, Field::Walls, modifiers::base(state)?)?;
    let count = state
        .draft
        .wall_count
        .map_or_else(|| "blank".to_string(), |n| n.to_string());
    Some(format!(
        "Open tab · Zone field {count}\n{comparison}\n{}",
        reading.caption()
    ))
}

pub(super) fn workshop_zone(world: &World) -> Option<String> {
    use limo_cad_core::PrintModifierPrimitiveDto as Shape;
    let d = world.get_resource::<NativeRenderedDocument>()?;
    let reading = zone_question(world, &d.owner, d.revision)?;
    let zone = modifiers::zone_geometry::value(world.get_resource::<State>()?)?;
    let n = measure::gate_number;
    let shape = match zone.primitive {
        Shape::Box { size_mm: [a, b, c] } if a == b && b == c => format!("Cube · {} mm", n(a)),
        Shape::Box { .. } => "Box".into(),
        Shape::Cylinder { radius_mm, .. } => format!("Cylinder · R {} mm", n(radius_mm)),
    };
    Some(format!("Open tab · {shape}\n{}", reading.caption()))
}

pub(crate) fn docked(world: &World) -> bool {
    world
        .get_resource::<State>()
        .is_some_and(|s| s.visible && !(s.height_scope && s.height_editor.profile))
}

pub(crate) fn local_zone_active(world: &World) -> bool {
    world.get_resource::<State>().is_some_and(|s| {
        s.visible && (s.modifier_scope || (s.height_scope && !s.height_editor.profile))
    })
}

pub(crate) fn caption(world: &World) -> Option<String> {
    let state = world.get_resource::<State>().filter(|s| s.visible)?;
    let scope = if state.project {
        "Project defaults for inherited values.".to_owned()
    } else if state.modifier_scope {
        let count = native_viewport::interface_visible_occurrences(world, state.body).len();
        format!(
            "Local zone on every copy of body {}. {count} visible. {} {}",
            state.body,
            state.zone_hint.as_deref().unwrap_or("Choose a zone."),
            modifiers::handoff(state),
        )
    } else if state.height_scope {
        if state.loaded_revision.is_none() {
            "Loading print layout.".into()
        } else {
            format!("Body {}. {}", state.body, heights::guide(state))
        }
    } else {
        format!("Part settings apply to every copy of body {}.", state.body)
    };
    let parent = baseline(state);
    let comparison = [
        Field::Walls,
        Field::Density,
        Field::Pattern,
        Field::Top,
        Field::Bottom,
    ]
    .into_iter()
    .filter_map(|f| compare(state, f, parent.as_ref()?))
    .collect::<Vec<_>>()
    .join(". ");
    Some(format!(
        "{scope} {comparison} Blank inherits. Zero is explicit. {}",
        state.error.as_deref().unwrap_or("")
    ))
}
