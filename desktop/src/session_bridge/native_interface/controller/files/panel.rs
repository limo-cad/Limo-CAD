//! Retained File menu, project tabs and owned confirmation/name dialogs.
use super::*;
mod documents;
use crate::native_viewport::interface_shell::{fields, InterfaceCaption, InterfaceOccluder};
use crate::{app_preferences::locale as dictionary, native_viewport::localization};
use bevy::text::{LetterSpacing, LineHeight};
use limo_cad_interface::Field;
use std::collections::HashSet;

/// Use logical client bounds for both the backdrop and the command targets.
/// Keep each pair of export commands together across the column break.
struct FileMenuLayout {
    split: bool,
    column_width: f32,
    row_height: f32,
    width: f32,
    footer_y: f32,
}

impl FileMenuLayout {
    const BREAK: usize = 10;
    const COUNT: usize = 21;
    const GUTTER: f32 = 12.;

    fn new(width: f32, height: f32) -> Self {
        let split = height < 126. + Self::COUNT as f32 * 24. && width >= 492.;
        let (rows, gaps, columns, gutter) = if split {
            (
                Self::BREAK.max(Self::COUNT - Self::BREAK),
                2.,
                2.,
                Self::GUTTER,
            )
        } else {
            (Self::COUNT, 4., 1., 0.)
        };
        let column_width = ((width - 14. - gutter) / columns).clamp(1., 304.);
        let top_and_gaps = 33. + gaps * 9.;
        let row_height = ((height - top_and_gaps - 57.) / rows as f32)
            .floor()
            .clamp(16., 32.);
        Self {
            split,
            column_width,
            row_height,
            width: columns * column_width + gutter,
            footer_y: top_and_gaps + row_height * rows as f32,
        }
    }
}

#[derive(Resource, Default)]
struct Widgets {
    controls: HashMap<String, (Entity, FileCommand)>,
    decoration: Vec<Entity>,
    layout: Option<LayoutKey>,
    chrome: super::super::chrome::Widgets,
}

#[derive(PartialEq)]
struct LayoutKey {
    size: [f32; 2],
    menu: bool,
    appearance: u64,
    locale: crate::app_preferences::Locale,
    dialog: Option<DialogDecoration>,
}

#[derive(PartialEq)]
struct DialogDecoration {
    token: u64,
    shape: DialogShape,
    error: Option<String>,
}

#[derive(PartialEq)]
enum DialogShape {
    Rename,
    Confirm(std::mem::Discriminant<Intent>, String),
    Export { three_mf: bool, bambu: bool },
    Profile,
}

fn dialog_height(dialog: &Dialog, height: f32) -> f32 {
    match &dialog.kind {
        DialogKind::Export(intent) if intent.bambu.enabled => 650_f32.min(height - 24.).max(220.),
        DialogKind::Export(intent) if intent.format == io::Format::ThreeMf => 484.,
        DialogKind::Export(_) if dialog.error.is_some() => 390.,
        DialogKind::Export(intent) if intent.step.is_some() => 300.,
        DialogKind::Export(_) => 280.,
        _ => 220.,
    }
}

fn dialog_decoration(dialog: &Dialog, document_name: &str) -> DialogDecoration {
    DialogDecoration {
        token: dialog.token,
        shape: match &dialog.kind {
            DialogKind::Rename(_) => DialogShape::Rename,
            DialogKind::Confirm(intent) => {
                DialogShape::Confirm(std::mem::discriminant(intent), document_name.into())
            }
            DialogKind::Export(intent) => DialogShape::Export {
                three_mf: intent.format == io::Format::ThreeMf,
                bambu: intent.bambu.enabled,
            },
            DialogKind::Profile(_) => DialogShape::Profile,
        },
        error: dialog.error.clone(),
    }
}

impl DialogDecoration {
    fn matches(&self, dialog: &Dialog, document_name: &str) -> bool {
        self.token == dialog.token
            && self.error.as_deref() == dialog.error.as_deref()
            && match (&self.shape, &dialog.kind) {
                (DialogShape::Rename, DialogKind::Rename(_))
                | (DialogShape::Profile, DialogKind::Profile(_)) => true,
                (DialogShape::Confirm(kind, name), DialogKind::Confirm(intent)) => {
                    *kind == std::mem::discriminant(intent) && name == document_name
                }
                (DialogShape::Export { three_mf, bambu }, DialogKind::Export(intent)) => {
                    *three_mf == (intent.format == io::Format::ThreeMf)
                        && *bambu == intent.bambu.enabled
                }
                _ => false,
            }
    }
}

impl LayoutKey {
    fn matches(
        &self,
        size: [f32; 2],
        menu: bool,
        appearance: u64,
        locale: crate::app_preferences::Locale,
        dialog: Option<&Dialog>,
        document_name: &str,
    ) -> bool {
        self.size == size
            && self.menu == menu
            && self.appearance == appearance
            && self.locale == locale
            && match (&self.dialog, dialog) {
                (None, None) => true,
                (Some(decoration), Some(dialog)) => decoration.matches(dialog, document_name),
                _ => false,
            }
    }
}
fn node(x: f32, y: f32, width: f32, height: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: px(x),
        top: px(y),
        width: px(width),
        height: px(height),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        border_radius: BorderRadius::all(px(3.)),
        ..default()
    }
}
#[allow(clippy::too_many_arguments)]
fn button(
    world: &mut World,
    state: &mut Widgets,
    live: &mut HashSet<String>,
    camera: Entity,
    theme: ViewportUiTheme,
    assets: &ViewportUiAssets,
    key: String,
    label: String,
    caption: Option<&str>,
    command: FileCommand,
    mut bounds: Node,
    scope: Option<&str>,
    z: i32,
    selected: Option<bool>,
    disabled: bool,
) -> Result<(), String> {
    live.insert(key.clone());
    if key.starts_with("tab-") || key.starts_with("file-item-") {
        bounds.justify_content = JustifyContent::Start;
    }
    let shorten = key.starts_with("tab-") || key.starts_with("file-item-doc-");
    if shorten {
        bounds.overflow = Overflow::clip();
    }
    let surface = scope.unwrap_or("document/session");
    let entity = if let Some((entity, _)) = state.controls.get(&key) {
        *entity
    } else {
        let entity = spawn_button(
            &mut world.commands(),
            camera,
            bounds.clone(),
            InterfaceControl::button(surface, &label),
            theme,
            assets,
        );
        world.flush();
        bind_command(world, entity, NativeCommand::File(command.clone()))?;
        state
            .controls
            .insert(key.clone(), (entity, command.clone()));
        entity
    };
    if state.controls[&key].1 != command {
        bind_command(world, entity, NativeCommand::File(command.clone()))?;
        state.controls.get_mut(&key).unwrap().1 = command;
    }
    if world.get::<Node>(entity) != Some(&bounds) {
        if shorten
            && world
                .get::<Node>(entity)
                .is_some_and(|n| n.width != bounds.width)
        {
            world.entity_mut(entity).remove::<InterfaceCaption>();
        }
        world.entity_mut(entity).insert(bounds);
    }
    if world.get::<ZIndex>(entity) != Some(&ZIndex(z)) {
        world.entity_mut(entity).insert(ZIndex(z));
    }
    let mut control = world.get::<InterfaceControl>(entity).unwrap().clone();
    if shorten && control.label != label {
        world.entity_mut(entity).remove::<InterfaceCaption>();
    }
    control.label = label;
    control.surface = surface.into();
    control.modal_scope = scope.map(str::to_owned);
    control.selected = selected;
    control.disabled = disabled;
    control.expanded = match key.as_str() {
        "file" | "open-documents" => {
            let f = world.resource::<Files>();
            Some(f.menu && (key == "open-documents") == f.document_page.is_some())
        }
        _ => None,
    };
    control.role = if key.starts_with("tab-") {
        "tab"
    } else if key.starts_with("file-item-") {
        "menuitem"
    } else {
        "button"
    }
    .into();
    control.owned_keys = if control.role == "tab" {
        ["ArrowLeft", "ArrowRight"]
            .map(limo_cad_interface::KeyChord::plain)
            .into()
    } else if control.role == "menuitem" {
        ["ArrowUp", "ArrowDown", "Home", "End"]
            .into_iter()
            .map(limo_cad_interface::KeyChord::plain)
            .collect()
    } else {
        vec![]
    };
    if world.get::<InterfaceControl>(entity) != Some(&control) {
        world.entity_mut(entity).insert(control);
    }
    if let Some(caption) = caption {
        let caption = InterfaceCaption(caption.into());
        if world.get::<InterfaceCaption>(entity) != Some(&caption) {
            world.entity_mut(entity).insert(caption);
        }
    }
    if key.starts_with("tab-") {
        let small =
            matches!(world.get::<Node>(entity).map(|n| n.width), Some(Val::Px(w)) if w < 108.);
        interface_shell::compact_label(world, entity, if small { 8. } else { 28. });
        interface_shell::control_colors(
            world,
            entity,
            if selected == Some(true) {
                theme.ink
            } else {
                theme.mute
            },
            if selected == Some(true) {
                theme.panel
            } else {
                theme.header
            },
        );
    } else if shorten {
        interface_shell::compact_label(world, entity, 14.);
        interface_shell::tab_style(world, entity);
    } else if key.starts_with("file-item-") {
        interface_shell::compact_label(world, entity, 34.);
        interface_shell::caption_size(world, entity, 11.);
    } else {
        if scope != Some("file-dialog") {
            world
                .entity_mut(entity)
                .insert(interface_shell::InterfaceFlat);
        }
        interface_shell::center_caption(world, entity);
        interface_shell::caption_size(world, entity, if key == "new" { 14. } else { 11. });
        if matches!(key.as_str(), "rename-apply" | "save-continue") {
            interface_shell::primary_button(world, entity);
        }
    }
    Ok(())
}
fn rectangle(
    world: &mut World,
    state: &mut Widgets,
    camera: Entity,
    bounds: Node,
    color: Color,
    z: i32,
) {
    state.decoration.push(
        world
            .spawn((
                bounds,
                BackgroundColor(color),
                UiTargetCamera(camera),
                InterfaceOccluder,
                ZIndex(z),
            ))
            .id(),
    );
}
fn text(
    (world, state, camera): (&mut World, &mut Widgets, Entity),
    bounds: Node,
    value: &str,
    theme: ViewportUiTheme,
    assets: &ViewportUiAssets,
    z: i32,
    error: bool,
) {
    state.decoration.push(
        world
            .spawn((
                bounds,
                Text::new(value),
                theme.text(assets, 12., FontWeight::NORMAL),
                TextColor(if error {
                    Color::srgb_u8(224, 85, 85)
                } else {
                    theme.ink
                }),
                UiTargetCamera(camera),
                ZIndex(z),
            ))
            .id(),
    );
}
pub(crate) fn synchronize(
    world: &mut World,
    services: &NativeServices,
    owner: &DocumentContext,
    width: f32,
    height: f32,
) -> Result<(), String> {
    world
        .resource::<Files>()
        .portable_operation
        .revoke_other_owner(owner);
    let tabs = super::tabs(world, services, owner)?;
    let mut cameras = world.query_filtered::<Entity, With<InterfaceCamera>>();
    let camera = cameras
        .single(world)
        .map_err(|_| "Native interface camera is unavailable")?;
    let assets = world.resource::<ViewportUiAssets>().clone();
    let theme = crate::native_viewport::ui::theme(world);
    let locale = localization::locale(world);
    let t = |key| dictionary::translate(locale, key);
    let files = world.resource::<Files>();
    let documents = files.document_page.filter(|_| files.menu);
    let menu = files.menu && documents.is_none();
    let layout = FileMenuLayout::new(width, height);
    if world
        .resource::<Files>()
        .dialog
        .as_ref()
        .is_some_and(|d| &d.receipt.owner != owner)
    {
        world.resource_mut::<Files>().replace_dialog(None);
    }
    let dialog = world.resource::<Files>().dialog.clone();
    bambu::verification::observe(world, services, owner);
    let picker = world.resource::<Files>().picker.is_some();
    let mut state = world.remove_resource::<Widgets>().unwrap_or_default();
    let result = (|| {
        let mut live = HashSet::new();
        state.chrome.begin();
        state.chrome.glyph(
            (world, camera),
            "file-chevron",
            node(27.5, 10.5, 7., 7.),
            interface_shell::ribbon::Icon::ChevronDown,
            theme.mute,
            66,
        );
        let mut badge = node(5.5, 6., 20., 16.);
        badge.border = UiRect::all(px(1.));
        state.chrome.panel(
            world,
            camera,
            "product-mark",
            badge,
            theme.accent.with_alpha(0.1),
            66,
        );
        world
            .entity_mut(state.chrome.entity("product-mark").unwrap())
            .remove::<InterfaceOccluder>()
            .insert(BorderColor::all(theme.accent.with_alpha(0.4)));
        state.chrome.text(
            world,
            camera,
            "product-mark-text",
            node(5.5, 10., 20., 8.),
            "LC",
            7.,
            67,
        );
        world
            .entity_mut(state.chrome.entity("product-mark-text").unwrap())
            .insert((
                theme.text(&assets, 7., FontWeight::BLACK),
                TextColor(theme.accent),
                TextLayout::justify(Justify::Center),
                LineHeight::Px(8.),
                LetterSpacing::Px(-0.56),
            ));
        let document_name = tabs
            .iter()
            .find(|tab| tab.active)
            .map(|tab| tab.display_name())
            .unwrap_or_else(|| t("app.untitledDocument"));
        let appearance = crate::native_viewport::ui::appearance_revision(world);
        if !state.layout.as_ref().is_some_and(|layout| {
            layout.matches(
                [width, height],
                menu,
                appearance,
                locale,
                dialog.as_ref(),
                document_name,
            )
        }) {
            let layout_key = LayoutKey {
                size: [width, height],
                menu,
                appearance,
                locale,
                dialog: dialog
                    .as_ref()
                    .map(|dialog| dialog_decoration(dialog, document_name)),
            };
            for entity in state.decoration.drain(..) {
                world.despawn(entity);
            }
            rectangle(
                world,
                &mut state,
                camera,
                node(0., 0., width, 28.),
                theme.panel.with_alpha(1.),
                40,
            );
            if menu {
                let mut menu_bounds = node(6., 28., layout.width + 2., layout.footer_y + 51. - 28.);
                menu_bounds.border = UiRect::all(px(1.));
                rectangle(
                    world,
                    &mut state,
                    camera,
                    menu_bounds,
                    theme.panel.with_alpha(1.),
                    61,
                );
                world.entity_mut(*state.decoration.last().unwrap()).insert((
                    BorderColor::all(theme.edge),
                    bevy::ui::BoxShadow::new(
                        Color::BLACK.with_alpha(0.5),
                        px(0.),
                        px(10.),
                        px(-5.),
                        px(25.),
                    ),
                ));
            }
            if let Some(dialog) = &dialog {
                let is_bambu = matches!(&dialog.kind, DialogKind::Export(i) if i.bambu.enabled);
                let w = if is_bambu { 720_f32 } else { 460_f32 }
                    .min(width - 24.)
                    .max(120.);
                let x = (width - w) / 2.;
                let dialog_height = dialog_height(dialog, height);
                let y = (height - dialog_height).max(0.) / 2.;
                rectangle(
                    world,
                    &mut state,
                    camera,
                    node(0., 0., width, height),
                    Color::srgba(0., 0., 0., 0.45),
                    70,
                );
                let mut dialog_bounds = node(x, y, w, dialog_height);
                dialog_bounds.border = UiRect::all(px(2.));
                dialog_bounds.border_radius = BorderRadius::all(px(14.));
                rectangle(
                    world,
                    &mut state,
                    camera,
                    dialog_bounds,
                    theme.header.with_alpha(1.),
                    71,
                );
                world.entity_mut(*state.decoration.last().unwrap()).insert((
                    BorderColor::all(theme.accent.with_alpha(0.78)),
                    bevy::ui::BoxShadow::new(theme.dialog_shadow, px(0.), px(18.), px(0.), px(48.)),
                ));
                let title = match dialog.kind {
                    DialogKind::Rename(_) => t("file.rename"),
                    DialogKind::Confirm(_) => t("file.unsaved"),
                    DialogKind::Export(ref intent) if intent.bambu.enabled => {
                        "Bambu project export"
                    }
                    DialogKind::Export(ref intent) if intent.step.is_some() => {
                        "Check STEP copies  ·  AP242"
                    }
                    DialogKind::Export(_) => t("meshExport.title"),
                    DialogKind::Profile(_) => t("drawing.workspace.exportManufacturingProfile"),
                };
                text(
                    (world, &mut state, camera),
                    node(x + 16., y + 12., w - 32., 26.),
                    title,
                    theme,
                    &assets,
                    72,
                    false,
                );
                if let DialogKind::Confirm(intent) = &dialog.kind {
                    let name = tabs
                        .iter()
                        .find(|t| t.active)
                        .map(|t| t.display_name())
                        .unwrap_or_else(|| t("app.untitledDocument"));
                    let prompt = t(match intent {
                        Intent::Close => "file.closeSaveConfirm",
                        Intent::Open(_) => "file.replaceSaveConfirm",
                        Intent::Exit => "file.quitSaveConfirm",
                    });
                    text(
                        (world, &mut state, camera),
                        node(x + 16., y + 46., w - 32., 62.),
                        &format!("{name}\n{prompt}"),
                        theme,
                        &assets,
                        72,
                        false,
                    );
                } else if matches!(dialog.kind, DialogKind::Rename(_)) {
                    text(
                        (world, &mut state, camera),
                        node(x + 16., y + 43., w - 32., 20.),
                        t("file.renamePrompt"),
                        theme,
                        &assets,
                        72,
                        false,
                    );
                }
            }
            state.layout = Some(layout_key);
        }
        let menu_scope = match super::modal(world) {
            Some("file-menu") => Some("file-menu"),
            None => {
                super::super::workbench::modal(world).filter(|scope| *scope == "workbench-menu")
            }
            _ => None,
        };
        button(
            world,
            &mut state,
            &mut live,
            camera,
            theme,
            &assets,
            "file".into(),
            t("file.menu").into(),
            Some(""),
            FileCommand::Menu,
            node(0., 0., 40., 28.),
            menu_scope,
            65,
            None,
            picker,
        )?;
        button(
            world,
            &mut state,
            &mut live,
            camera,
            theme,
            &assets,
            "new".into(),
            t("topbar.newDesign").into(),
            Some("+"),
            FileCommand::New,
            node(40., 0., 28., 28.),
            None,
            42,
            None,
            picker,
        )?;
        // Keep the MCP status and both navigation slots clear of Annie.
        // The document list can use the arrow slots in the narrowest strip.
        let switcher = tabs.len() > 1;
        let scripts_width = 86.;
        let scripts_x = width - scripts_width;
        let arrow_slot = 28.;
        let arrows_x = scripts_x - if switcher { 2. * arrow_slot } else { 0. };
        let mcp_width = 102.;
        let mcp_x = arrows_x - mcp_width;
        let help_width = 72.;
        let help_x = mcp_x - help_width;
        let annie_x = help_x - 72.;
        let ask_x = annie_x - 91.;
        let creative_x = ask_x - 86.;
        let learn_x = creative_x - 72.;

        // Reserve room for one full tab even when Creative is compact.
        let tabs_x = 68.;
        let tab_end = tabs_x + 192.;
        let enabled = super::super::annie_cloud::enabled(world);
        let cloud_x = if enabled { learn_x } else { annie_x } - 128.;
        let cloud = if cloud_x >= tab_end {
            super::super::annie_cloud::status(world)
        } else {
            None
        };
        let learn = enabled && learn_x >= tab_end;
        let actions = enabled && ask_x >= tab_end;
        let status = if actions {
            super::super::annie_creative::status(world, owner)
        } else {
            None
        };
        let compact = creative_x < tab_end;
        let ask = actions && status.is_none() && super::super::annie::can_ask_here(world, owner);
        let idea_width = (annie_x - tab_end - 44.).clamp(47., 87.);
        let idea_x = annie_x - 4. - idea_width;
        let exit_x = idea_x - 40.;
        let actions_x = if cloud.is_some() {
            cloud_x
        } else if learn {
            learn_x
        } else if actions && !compact {
            creative_x
        } else if status.is_some() {
            exit_x
        } else if ask {
            ask_x
        } else {
            annie_x
        };
        // Preserve a neighbour when comparing a workshop copy to the
        // original. Longer lists still need recognizable names.
        let room = (actions_x - tabs_x - 4.).floor().max(108.);
        let switcher_width = if room < 244. && tabs.len() < 10 {
            32.
        } else {
            42.
        };
        let beside = switcher && room >= switcher_width + 2. + 104.;
        let inset = if beside { switcher_width + 2. } else { 0. };
        let room = room - inset;
        // Keep both working and trial tabs when the switcher is the
        // only reason their full captions no longer fit side by side.
        let min_width = if (164.0..208.0).contains(&room) {
            82.
        } else if room < 272. {
            104.
        } else {
            136.
        };
        let available = ((room / min_width).floor() as usize).min(tabs.len()).max(1);
        let tab_width = (room / available as f32).floor().min(192.);
        let active = tabs.iter().position(|t| t.active).unwrap_or(0);
        let start = active.saturating_sub(available - 1);
        for (offset, tab) in tabs.iter().skip(start).take(available).enumerate() {
            let x = tabs_x + inset + offset as f32 * tab_width;
            let mut label = tab.display_name().to_owned();
            if let Some(hint) =
                documents::file_hint(&tabs, tab).filter(|h| h.components().count() > 1)
            {
                label = format!("{} · {label}", hint.display());
            }
            state.chrome.panel(
                world,
                camera,
                &format!("tab-bg-{}", tab.owner.document_id),
                node(x, 0., tab_width, 28.),
                if tab.active {
                    theme.panel.with_alpha(1.)
                } else {
                    theme.header.with_alpha(1.)
                },
                41,
            );
            state.chrome.panel(
                world,
                camera,
                &format!("tab-left-edge-{}", tab.owner.document_id),
                node(x, 0., 1., 28.),
                theme.edge,
                42,
            );
            state.chrome.panel(
                world,
                camera,
                &format!("tab-edge-{}", tab.owner.document_id),
                node(x + tab_width - 1., 0., 1., 28.),
                theme.edge,
                42,
            );
            if tab.active {
                state.chrome.panel(
                    world,
                    camera,
                    "active-tab-line",
                    node(x, 0., tab_width, 2.),
                    theme.accent,
                    44,
                );
            }
            // Keep the dirty marker, the name and the close target. The
            // repeated cube is optional on the narrowest tabs.
            let small = tab_width < 144.;
            if !small {
                state.chrome.glyph(
                    (world, camera),
                    &format!("tab-stage-{}", tab.owner.document_id),
                    node(x + 12., 10., 10., 10.),
                    interface_shell::ribbon::Icon::Box,
                    if tab.active { theme.accent } else { theme.mute },
                    44,
                );
            }
            let mut dot = node(x + if small { 8. } else { 28. }, 12., 6., 6.);
            dot.border_radius = BorderRadius::MAX;
            state.chrome.panel(
                world,
                camera,
                &format!("tab-dirty-{}", tab.owner.document_id),
                dot,
                if tab.dirty {
                    Color::srgb_u8(232, 150, 60)
                } else {
                    theme.edge
                },
                44,
            );
            button(
                world,
                &mut state,
                &mut live,
                camera,
                theme,
                &assets,
                format!("tab-{}", tab.owner.document_id),
                label,
                None,
                FileCommand::Activate(tab.owner.clone()),
                node(x + 10., 2., tab_width - 36., 26.),
                None,
                42,
                Some(tab.active),
                picker,
            )?;
            if let Some((entity, _)) = state
                .controls
                .get(&format!("tab-{}", tab.owner.document_id))
            {
                interface_shell::tab_style(world, *entity);
            }
            {
                button(
                    world,
                    &mut state,
                    &mut live,
                    camera,
                    theme,
                    &assets,
                    format!("close-tab-{}", tab.owner.document_id),
                    format!("{}: {}", t("topbar.closeDocument"), tab.display_name()),
                    Some("×"),
                    FileCommand::CloseTab(tab.owner.clone()),
                    node(x + tab_width - 26., 5., 20., 20.),
                    None,
                    42,
                    None,
                    picker,
                )?;
            }
        }
        if switcher {
            let x = if beside { tabs_x } else { arrows_x + 1. };
            button(
                world,
                &mut state,
                &mut live,
                camera,
                theme,
                &assets,
                "open-documents".into(),
                t("file.openDocuments").into(),
                Some(&format!("{} ▾", tabs.len())),
                FileCommand::Documents(None),
                node(x, 0., switcher_width, 28.),
                menu_scope,
                65,
                None,
                picker,
            )?;
        }
        if tabs.len() > available && beside {
            if active > 0 {
                button(
                    world,
                    &mut state,
                    &mut live,
                    camera,
                    theme,
                    &assets,
                    "previous-tab".into(),
                    t("file.previousDocument").into(),
                    Some("‹"),
                    FileCommand::Activate(tabs[active - 1].owner.clone()),
                    node(arrows_x, 0., 26., 28.),
                    None,
                    42,
                    None,
                    picker,
                )?;
            }
            if active + 1 < tabs.len() {
                button(
                    world,
                    &mut state,
                    &mut live,
                    camera,
                    theme,
                    &assets,
                    "next-tab".into(),
                    t("file.nextDocument").into(),
                    Some("›"),
                    FileCommand::Activate(tabs[active + 1].owner.clone()),
                    node(arrows_x + arrow_slot, 0., 26., 28.),
                    None,
                    42,
                    None,
                    picker,
                )?;
            }
        }
        if menu {
            use interface_shell::ribbon::Icon;
            let geometry = native_viewport::interface_geometry(world);
            let export_disabled =
                geometry.scene.bodies.is_empty() || !geometry.scene.errors.is_empty();
            let selected_disabled = export_disabled
                || native_viewport::interface_view(world)
                    .2
                    .selected_body_ids
                    .is_empty();
            let drawing_disabled = !services.engine.with_drawing(|drawing| {
                drawing
                    .sheets
                    .iter()
                    .any(|sheet| Some(sheet.id) == drawing.active_sheet_id)
            }) || !geometry.scene.errors.is_empty();
            let row_height = layout.row_height;
            let column = layout.column_width;
            let mut x = 7.;
            if layout.split {
                state.chrome.panel(
                    world,
                    camera,
                    "file-column-divider",
                    node(x + column + 5., 33., 1., layout.footer_y - 33.),
                    theme.edge,
                    62,
                );
            }
            let primary = if cfg!(target_os = "macos") {
                "⌘"
            } else {
                "Ctrl+"
            };
            let mut y = 33.;
            let entries: [_; FileMenuLayout::COUNT] = [
                (
                    "file.open",
                    FileCommand::Open,
                    Icon::FolderOpen,
                    format!("{primary}O"),
                    false,
                ),
                (
                    "topbar.openScript",
                    FileCommand::DismissMenu,
                    Icon::Book,
                    String::new(),
                    true,
                ),
                (
                    "file.save",
                    FileCommand::Save,
                    Icon::Save,
                    format!("{primary}S"),
                    false,
                ),
                (
                    "file.saveAs",
                    FileCommand::SaveAs,
                    Icon::Export,
                    format!(
                        "{}{primary}S",
                        if cfg!(target_os = "macos") {
                            "⇧"
                        } else {
                            "Shift+"
                        }
                    ),
                    false,
                ),
                (
                    "file.rename",
                    FileCommand::Rename,
                    Icon::Pencil,
                    String::new(),
                    false,
                ),
                (
                    "file.duplicateCurrent",
                    FileCommand::DuplicateCurrent,
                    Icon::Box,
                    String::new(),
                    false,
                ),
                (
                    "file.savedCopy",
                    FileCommand::OpenSavedCopy,
                    Icon::FolderOpen,
                    String::new(),
                    !tabs.iter().any(|tab| tab.active && tab.path.is_some()),
                ),
                (
                    "file.importStep",
                    FileCommand::ImportStep,
                    Icon::Import,
                    String::new(),
                    false,
                ),
                (
                    "file.exportStepAll",
                    FileCommand::Export(io::Format::Step, false),
                    Icon::Box,
                    String::new(),
                    export_disabled,
                ),
                (
                    "file.exportStepSelected",
                    FileCommand::Export(io::Format::Step, true),
                    Icon::Box,
                    String::new(),
                    selected_disabled,
                ),
                (
                    "file.export3mfAll",
                    FileCommand::Export(io::Format::ThreeMf, false),
                    Icon::Export,
                    String::new(),
                    export_disabled,
                ),
                (
                    "file.export3mfSelected",
                    FileCommand::Export(io::Format::ThreeMf, true),
                    Icon::Export,
                    String::new(),
                    selected_disabled,
                ),
                (
                    "file.exportStlAll",
                    FileCommand::Export(io::Format::Stl, false),
                    Icon::Export,
                    String::new(),
                    export_disabled,
                ),
                (
                    "file.exportStlSelected",
                    FileCommand::Export(io::Format::Stl, true),
                    Icon::Export,
                    String::new(),
                    selected_disabled,
                ),
                (
                    "file.exportManufacturingProfileDxf",
                    FileCommand::ExportProfile,
                    Icon::Export,
                    String::new(),
                    false,
                ),
                (
                    "file.exportDrawingDxf",
                    FileCommand::ExportDrawing(drawing_output::Format::Dxf),
                    Icon::Export,
                    String::new(),
                    drawing_disabled,
                ),
                (
                    "file.exportDrawingSvg",
                    FileCommand::ExportDrawing(drawing_output::Format::Svg),
                    Icon::Export,
                    String::new(),
                    drawing_disabled,
                ),
                (
                    "file.exportDrawingPdf",
                    FileCommand::ExportDrawing(drawing_output::Format::Pdf),
                    Icon::Export,
                    String::new(),
                    drawing_disabled,
                ),
                (
                    "drawing.workspace.printSaveAsPdf",
                    FileCommand::PrintDrawing,
                    Icon::Export,
                    format!("{primary}P"),
                    drawing_disabled,
                ),
                (
                    "topbar.settings",
                    FileCommand::ShowSettings,
                    Icon::Settings,
                    String::new(),
                    false,
                ),
                (
                    "file.exit",
                    FileCommand::Exit,
                    Icon::Cancel,
                    String::new(),
                    false,
                ),
            ];
            for (i, (label_key, command, icon, shortcut, disabled)) in
                entries.into_iter().enumerate()
            {
                if layout.split && i == FileMenuLayout::BREAK {
                    x += column + FileMenuLayout::GUTTER;
                    y = 33.;
                }
                if matches!(i, 7 | 8 | 14 | 18) {
                    state.chrome.panel(
                        world,
                        camera,
                        &format!("file-separator-{i}"),
                        node(x, y + 4., column, 1.),
                        theme.edge,
                        62,
                    );
                    y += 9.;
                }
                button(
                    world,
                    &mut state,
                    &mut live,
                    camera,
                    theme,
                    &assets,
                    format!("file-item-{i}"),
                    t(label_key).into(),
                    Some(t(label_key)),
                    command,
                    node(x, y, column, row_height),
                    Some("file-menu"),
                    62,
                    None,
                    disabled,
                )?;
                state.chrome.glyph(
                    (world, camera),
                    &format!("file-icon-{i}"),
                    node(x + 12., y + (row_height - 14.) / 2., 14., 14.),
                    icon,
                    if disabled { theme.edge } else { theme.mute },
                    63,
                );
                if !shortcut.is_empty() {
                    state.chrome.text(
                        world,
                        camera,
                        &format!("file-shortcut-{i}"),
                        node(x + column - 70., y + (row_height - 14.) / 2., 58., 14.),
                        &shortcut,
                        10.,
                        63,
                    );
                    world
                        .entity_mut(state.chrome.entity(&format!("file-shortcut-{i}")).unwrap())
                        .insert((TextLayout::justify(Justify::Right), TextColor(theme.mute)));
                }
                y += row_height;
            }
            state.chrome.panel(
                world,
                camera,
                "file-footer-edge",
                node(7., layout.footer_y + 4., layout.width, 1.),
                theme.edge,
                62,
            );
            state.chrome.text(
                world,
                camera,
                "file-footer",
                node(19., layout.footer_y + 13., layout.width - 24., 32.),
                t("file.copyHint"),
                9.,
                63,
            );
            world
                .entity_mut(state.chrome.entity("file-footer").unwrap())
                .insert(TextColor(theme.mute));
        }
        if let Some(page) = documents {
            documents::show(
                world,
                &mut state,
                &mut live,
                camera,
                &tabs,
                [width, height],
                page,
            )?;
        }
        if menu || documents.is_some() {
            let key = "file-backdrop".to_owned();
            live.insert(key.clone());
            let entity = if let Some((entity, _)) = state.controls.get(&key) {
                *entity
            } else {
                let mut control = InterfaceControl::button("file-menu", t("file.closeMenu"));
                control.modal_scope = Some("file-menu".into());
                let entity = world
                    .spawn((
                        control,
                        node(0., 28., width, height - 28.),
                        UiTargetCamera(camera),
                        ZIndex(59),
                    ))
                    .id();
                bind_command(world, entity, NativeCommand::File(FileCommand::DismissMenu))?;
                state
                    .controls
                    .insert(key, (entity, FileCommand::DismissMenu));
                entity
            };
            world
                .entity_mut(entity)
                .insert(node(0., 28., width, height - 28.));
            if let Some(mut control) = world.get_mut::<InterfaceControl>(entity) {
                let label = t("file.closeMenu");
                if control.label != label {
                    control.label = label.into();
                }
            }
        }
        if let Some(dialog) = &dialog {
            let is_bambu = matches!(&dialog.kind, DialogKind::Export(i) if i.bambu.enabled);
            let w = if is_bambu { 720_f32 } else { 460_f32 }
                .min(width - 24.)
                .max(120.);
            let x = (width - w) / 2.;
            let dialog_height = dialog_height(dialog, height);
            let y = (height - dialog_height).max(0.) / 2.;
            let token = dialog.token;
            if let Some(error) = &dialog.error {
                let (top, error_height) = match &dialog.kind {
                    DialogKind::Export(intent)
                        if intent.format == io::Format::ThreeMf && !intent.bambu.enabled =>
                    {
                        (272., dialog_height - 336.)
                    }
                    DialogKind::Export(intent) if !intent.bambu.enabled => {
                        (158., dialog_height - 222.)
                    }
                    _ => (dialog_height - 92., 40.),
                };
                let mut control = InterfaceControl::button(
                    "file-dialog",
                    "Error details (read-only; click, then scroll or copy)",
                );
                control.modal_scope = Some("file-dialog".into());
                control.field = Field::Text {
                    value: error.clone(),
                    selection: None,
                    read_only: true,
                };
                let mut bounds = node(x + 16., y + top, w - 32., error_height);
                bounds.overflow = Overflow::clip();
                bounds.border = UiRect::all(px(1.));
                let entity = state.chrome.button(
                    world,
                    camera,
                    "file-error-details",
                    control,
                    None,
                    NativeCommand::File(FileCommand::ErrorDetails(token)),
                    bounds,
                    None,
                    73,
                )?;
                fields::multiline::enable(world, entity)?;
                world.entity_mut(entity).insert((
                    TextLayout::linebreak(bevy::text::LineBreak::WordOrCharacter),
                    theme.text(&assets, 11., FontWeight::NORMAL),
                    TextColor(Color::srgb_u8(224, 85, 85)),
                ));
            }
            if let DialogKind::Rename(name) = &dialog.kind {
                let key = "rename-value".to_owned();
                live.insert(key.clone());
                let command = FileCommand::Name(token);
                let bounds = node(x + 16., y + 68., w - 32., 32.);
                let mut control = InterfaceControl::button("file-dialog", t("file.renamePrompt"));
                control.modal_scope = Some("file-dialog".into());
                control.field = Field::Text {
                    value: name.clone(),
                    selection: None,
                    read_only: false,
                };
                let entity = if let Some((entity, _)) = state.controls.get(&key) {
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
                    bind_command(world, entity, NativeCommand::File(command.clone()))?;
                    state
                        .controls
                        .insert(key.clone(), (entity, command.clone()));
                    entity
                };
                if state.controls[&key].1 != command {
                    bind_command(world, entity, NativeCommand::File(command.clone()))?;
                    state.controls.get_mut(&key).unwrap().1 = command;
                }
                world.entity_mut(entity).insert((bounds, ZIndex(73)));
                {
                    let mut existing = world.get_mut::<InterfaceControl>(entity).unwrap();
                    existing.field = control.field;
                    existing.label = control.label;
                }
                button(
                    world,
                    &mut state,
                    &mut live,
                    camera,
                    theme,
                    &assets,
                    "rename-apply".into(),
                    t("file.rename").into(),
                    Some(t("file.rename")),
                    FileCommand::ApplyName(token),
                    node(x + w - 128., y + 173., 112., 30.),
                    Some("file-dialog"),
                    73,
                    None,
                    picker,
                )?;
            } else if let DialogKind::Profile(selection) = &dialog.kind {
                let selected = &selection.choices[selection.selected];
                let mut control =
                    InterfaceControl::button("file-dialog", t("file.manufacturingProfile"));
                control.role = "combobox".into();
                control.modal_scope = Some("file-dialog".into());
                control.disabled = picker;
                control.owned_keys = [
                    "ArrowUp",
                    "ArrowDown",
                    "ArrowLeft",
                    "ArrowRight",
                    "Home",
                    "End",
                ]
                .map(limo_cad_interface::KeyChord::plain)
                .into();
                control.field = Field::Choice {
                    value: selected.key(),
                    options: selection
                        .choices
                        .iter()
                        .map(|item| limo_cad_interface::ChoiceOption {
                            value: item.key(),
                            label: item.label(),
                            disabled: false,
                        })
                        .collect(),
                };
                state.chrome.button(
                    world,
                    camera,
                    "profile-choice",
                    control,
                    Some(&selected.label()),
                    NativeCommand::File(FileCommand::ProfileSelect(token)),
                    node(x + 16., y + 46., w - 32., 30.),
                    None,
                    73,
                )?;
                if dialog.error.is_none() {
                    state.chrome.text(
                        world,
                        camera,
                        "profile-units",
                        node(x + 16., y + 87., w - 32., 72.),
                        t("drawing.workspace.exportManufacturingProfileHint"),
                        11.,
                        73,
                    );
                }
                button(
                    world,
                    &mut state,
                    &mut live,
                    camera,
                    theme,
                    &assets,
                    "profile-continue".into(),
                    t("meshExport.continue").into(),
                    Some(t("meshExport.continue")),
                    FileCommand::ApplyProfile(token),
                    node(x + w - 128., y + dialog_height - 47., 112., 30.),
                    Some("file-dialog"),
                    73,
                    None,
                    picker,
                )?;
            } else if let DialogKind::Export(intent) = &dialog.kind {
                if intent.format == io::Format::ThreeMf {
                    bambu::mode(
                        world,
                        camera,
                        &mut state.chrome,
                        &services.engine,
                        intent,
                        token,
                        (x + 16., y + 46., w - 32.),
                    )?;
                }
                if let Some(review) = &intent.step {
                    state.chrome.text(
                        world,
                        camera,
                        "step-summary",
                        node(x + 16., y + 46., w - 32., 24.),
                        &review.summary(intent),
                        15.,
                        73,
                    );
                    if let Some((copy, check, i)) = review.current() {
                        let full = format!(
                            "{i} / {}   ·   B{}   O{}   ·   {}",
                            review.len(),
                            copy.body_id.0,
                            copy.occurrence_id,
                            copy.name
                        );
                        let mut short = copy.name.split_whitespace().collect::<Vec<_>>().join(" ");
                        if short.chars().count() > 18 {
                            short = short.chars().take(17).collect::<String>() + "…";
                        }
                        let row = format!(
                            "{i} / {}   ·   B{}   O{}   ·   {short}",
                            review.len(),
                            copy.body_id.0,
                            copy.occurrence_id
                        );
                        state.chrome.text(
                            world,
                            camera,
                            "step-name",
                            node(x + 16., y + 80., w - 154., 42.),
                            &row,
                            13.,
                            73,
                        );
                        button(
                            world,
                            &mut state,
                            &mut live,
                            camera,
                            theme,
                            &assets,
                            "step-next".into(),
                            format!("Next copy · {full} · {check}"),
                            Some("Next copy"),
                            FileCommand::StepNext(token),
                            node(x + w - 128., y + 73., 112., 30.),
                            Some("file-dialog"),
                            73,
                            None,
                            picker || review.len() < 2,
                        )?;
                        if dialog.error.is_none() {
                            state.chrome.text(
                                world,
                                camera,
                                "step-coordinates",
                                node(x + 16., y + 119., w - 32., 22.),
                                "Assembled XYZ   ·   mm   ·   rounded to 0.001",
                                12.,
                                73,
                            );
                            state.chrome.text(
                                world,
                                camera,
                                "step-check",
                                node(x + 16., y + 145., w - 32., 73.),
                                check,
                                14.,
                                73,
                            );
                            state.chrome.text(
                                world,
                                camera,
                                "step-reopen",
                                node(x + 16., y + 220., w - 32., 30.),
                                "Import in a new tab. Measure the same points and check the count.",
                                12.,
                                73,
                            );
                        }
                    } else if dialog.error.is_none() {
                        state.chrome.text(
                            world,
                            camera,
                            "step-empty",
                            node(x + 16., y + 95., w - 32., 116.),
                            io::EMPTY_STEP,
                            15.,
                            73,
                        );
                    }
                } else if intent.bambu.enabled {
                    bambu::paint(
                        (world, camera, &mut state.chrome),
                        &services.engine,
                        intent,
                        token,
                        (x, y, w, dialog_height),
                        dialog.error.as_deref(),
                    )?;
                } else {
                    let shift = if intent.format == io::Format::ThreeMf {
                        40.
                    } else {
                        0.
                    };
                    for (index, (scope, label_key)) in [
                        (
                            limo_cad_export::MeshExportScope::Assembly,
                            "meshExport.assembly",
                        ),
                        (
                            limo_cad_export::MeshExportScope::Definition,
                            "meshExport.definition",
                        ),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        button(
                            world,
                            &mut state,
                            &mut live,
                            camera,
                            theme,
                            &assets,
                            format!("export-scope-{index}"),
                            t(label_key).into(),
                            Some(t(label_key)),
                            FileCommand::ExportScope(token, scope),
                            node(x + 16., y + shift + 46. + index as f32 * 34., w - 32., 30.),
                            Some("file-dialog"),
                            73,
                            Some(intent.scope == scope),
                            picker,
                        )?;
                    }
                    let three_mf = intent.format == io::Format::ThreeMf;
                    for (key, label, value, options, command, offset) in [
                        (
                            "export-view",
                            if three_mf { "3MF view" } else { "STL view" },
                            io::view_key(intent),
                            io::view_choices(&services.engine)?,
                            FileCommand::ExportView(token),
                            120.,
                        ),
                        (
                            "export-bed",
                            "Printer bed for layout checks",
                            io::bed_key(intent),
                            io::bed_choices(),
                            FileCommand::ExportPrinter(token),
                            160.,
                        ),
                    ] {
                        if !three_mf && key == "export-bed" {
                            continue;
                        }
                        let caption = options
                            .iter()
                            .find(|o| o.value == value)
                            .map(|o| o.label.clone());
                        let mut control = InterfaceControl::button("file-dialog", label);
                        control.role = "combobox".into();
                        control.modal_scope = Some("file-dialog".into());
                        control.disabled =
                            picker || intent.scope == limo_cad_export::MeshExportScope::Definition;
                        control.owned_keys = ["ArrowUp", "ArrowDown", "Home", "End"]
                            .map(limo_cad_interface::KeyChord::plain)
                            .into();
                        control.field = Field::Choice { value, options };
                        state.chrome.button(
                            world,
                            camera,
                            key,
                            control,
                            caption.as_deref(),
                            NativeCommand::File(command),
                            node(x + 16., y + shift + offset, w - 32., 30.),
                            None,
                            73,
                        )?;
                    }
                    if three_mf {
                        let summary = if dialog.error.is_some() && !worker::busy(world) {
                            if io::needs_layout_check(intent) && intent.layout_report.is_none() {
                                "Print layout check failed. Review the details below; change export options or cancel.".into()
                            } else {
                                "Export failed. Review the details below; change export options or cancel.".into()
                            }
                        } else if let Some(report) = &intent.layout_report {
                            let issues = report["issues"].as_array().map_or(0, Vec::len);
                            let mut summary = format!(
                                "Copies {} · Groups {} · Layout issues {issues}. {}",
                                report["printable_instances"],
                                report["printable_groups"],
                                if issues == 0 {
                                    ""
                                } else {
                                    "Inspect or correct them in Named Views; deliberate export is available below."
                                }
                            );
                            if let Some(issues) = report["issues"].as_array() {
                                for issue in issues.iter().take(3) {
                                    summary.push_str(&format!(
                                        "\n{}: {}",
                                        issue["code"].as_str().unwrap_or("Layout"),
                                        named_views::issue_message(&services.engine, issue)?
                                    ));
                                }
                                if issues.len() > 3 {
                                    summary.push_str("\nMore issues are listed by Check print layout in Named Views.");
                                }
                            }
                            summary
                        } else if io::needs_layout_check(intent) {
                            "Checking print layout… Export is available when the check finishes."
                                .into()
                        } else {
                            "Definition scope exports each source body once; saved layout placement is unused.".into()
                        };
                        let summary = if let Some(note) =
                            intent.zone_note().filter(|_| dialog.error.is_none())
                        {
                            format!("{note}\n\n{summary}")
                        } else {
                            summary
                        };
                        state.chrome.text(
                            world,
                            camera,
                            "export-layout-summary",
                            node(
                                x + 16.,
                                y + shift + 200.,
                                w - 32.,
                                if dialog.error.is_some() { 28. } else { 148. },
                            ),
                            &summary,
                            11.,
                            73,
                        );
                        if io::layout_has_issues(intent) && dialog.error.is_none() {
                            button(
                                world,
                                &mut state,
                                &mut live,
                                camera,
                                theme,
                                &assets,
                                "export-allow-issues".into(),
                                "Export despite layout issues".into(),
                                Some("Export despite layout issues"),
                                FileCommand::ExportAllowIssues(token),
                                node(x + 16., y + shift + 354., w - 32., 30.),
                                Some("file-dialog"),
                                73,
                                Some(intent.allow_layout_issues),
                                picker,
                            )?;
                        }
                    } else if dialog.error.is_none() {
                        state.chrome.text(
                            world,
                            camera,
                            "export-stl-order",
                            node(x + 16., y + 161., w - 32., 42.),
                            if io::empty_stl(intent) {
                                io::EMPTY_STL
                            } else {
                                &intent.stl_contents
                            },
                            13.,
                            73,
                        );
                        state.chrome.text(
                            world,
                            camera,
                            "export-units",
                            node(x + 16., y + 205., w - 32., 24.),
                            intent.zone_note().as_deref().unwrap_or(
                                "STL · Millimetres · Geometry only · No bed or colour data",
                            ),
                            11.,
                            73,
                        );
                    }
                }
                button(
                    world,
                    &mut state,
                    &mut live,
                    camera,
                    theme,
                    &assets,
                    "export-continue".into(),
                    t("meshExport.continue").into(),
                    Some(t("meshExport.continue")),
                    FileCommand::ApplyExport(token),
                    node(x + w - 128., y + dialog_height - 47., 112., 30.),
                    Some("file-dialog"),
                    73,
                    None,
                    picker
                        || worker::busy(world)
                        || intent.step.as_ref().is_some_and(|review| review.len() == 0)
                        || io::empty_stl(intent)
                        || (io::needs_layout_check(intent) && intent.layout_report.is_none())
                        || (intent.bambu.enabled && bambu::check_review(intent).is_err()),
                )?;
            } else {
                button(
                    world,
                    &mut state,
                    &mut live,
                    camera,
                    theme,
                    &assets,
                    "discard".into(),
                    t("file.discard").into(),
                    Some(t("file.discard")),
                    FileCommand::Discard(token),
                    node(x + w - 254., y + 173., 112., 30.),
                    Some("file-dialog"),
                    73,
                    None,
                    picker,
                )?;
                button(
                    world,
                    &mut state,
                    &mut live,
                    camera,
                    theme,
                    &assets,
                    "save-continue".into(),
                    t("file.save").into(),
                    Some(t("file.save")),
                    FileCommand::SaveContinue(token),
                    node(x + w - 128., y + 173., 112., 30.),
                    Some("file-dialog"),
                    73,
                    None,
                    picker,
                )?;
            }
            button(
                world,
                &mut state,
                &mut live,
                camera,
                theme,
                &assets,
                "cancel-file".into(),
                t("file.cancel").into(),
                Some(t("file.cancel")),
                FileCommand::Cancel(token),
                node(
                    x + if is_bambu { w - 248. } else { 16. },
                    y + dialog_height - 47.,
                    112.,
                    30.,
                ),
                Some("file-dialog"),
                73,
                None,
                picker,
            )?;
        }
        let label = if super::super::app_settings::annie_enabled(world) {
            "Turn Annie off"
        } else if super::super::annie_cloud::setup_pending(world) {
            "Cancel Annie setup"
        } else {
            "Turn Annie on"
        };
        let mut annie = InterfaceControl::button("annie", label);
        annie.selected = Some(enabled);
        state.chrome.button(
            world,
            camera,
            "annie-toggle",
            annie,
            Some("Annie"),
            NativeCommand::Annie(super::super::annie::Command::Toggle),
            node(annie_x, 0., 72., 28.),
            None,
            42,
        )?;
        if actions {
            if !compact || status.is_some() {
                let label = if status.is_some() {
                    "Turn Annie creative mode off"
                } else {
                    "Turn Annie creative mode on"
                };
                let mut control = InterfaceControl::button("annie/creative", label);
                control.selected = Some(status.is_some());
                state.chrome.button(
                    world,
                    camera,
                    "annie-creative",
                    control,
                    Some(if compact { "Exit" } else { "Creative" }),
                    NativeCommand::Annie(super::super::annie::Command::ToggleCreative),
                    if compact {
                        node(exit_x, 0., 36., 28.)
                    } else {
                        node(creative_x, 0., 82., 28.)
                    },
                    None,
                    42,
                )?;
            }
            if let Some(status) = status {
                let resume = matches!(&status, Err("Creative mode is paused here"))
                    && super::super::annie_creative::resume_motion(world, owner);
                let explain = matches!(status,Err(reason) if super::super::annie_creative::setback(world,owner).is_some_and(|(_,why)| why==reason))
                    && super::super::annie::can_ask_here(world, owner);
                // A draft's old measurements expire on edit. Its source tab is
                // still safe to visit while that exact document remains open.
                let source = super::super::annie_creative::draft_source(world, services, owner);
                let (label, caption, disabled) = match status {
                    _ if source.is_some() => {
                        ("Return to source design".into(), "Source".into(), false)
                    }
                    Ok((label, caption)) => (label, caption, false),
                    Err(_) if resume => (
                        "Back to the model to resume Annie ideas".into(),
                        "Back to ideas".into(),
                        false,
                    ),
                    Err(reason) if explain => (
                        format!("Why no ideas? Exit Creative and review. {reason}"),
                        "Why?".into(),
                        false,
                    ),
                    Err(label) => {
                        let caption = match label {
                            "Exploring ideas" => "Exploring",
                            "Finish the lesson to see ideas" => "Finish lesson",
                            "Creative mode is paused here" => "Paused",
                            "Draft open" => "Draft open",
                            "Ideas opened" => "All opened",
                            _ => "No ideas",
                        };
                        (label.into(), caption.into(), true)
                    }
                };
                let mut control = InterfaceControl::button("annie/creative", label);
                control.disabled = disabled;
                state.chrome.button(
                    world,
                    camera,
                    "annie-open-idea",
                    control,
                    Some(if idea_width >= 82. || explain {
                        &caption
                    } else if resume || source.is_some() {
                        "Back"
                    } else if disabled {
                        "Ideas…"
                    } else {
                        "Ideas"
                    }),
                    if let Some(tab) = source {
                        NativeCommand::File(FileCommand::Activate(tab))
                    } else if explain {
                        NativeCommand::Annie(super::super::annie::Command::Here(
                            super::super::annie::Local::ExplainIdeas,
                        ))
                    } else if resume {
                        NativeCommand::Assembly(super::super::assembly::Command::Show(false))
                    } else {
                        NativeCommand::Annie(super::super::annie::Command::OpenIdea)
                    },
                    node(idea_x, 0., idea_width, 28.),
                    None,
                    42,
                )?;
            } else if ask {
                state.chrome.button(
                    world,
                    camera,
                    "annie-here",
                    InterfaceControl::button("annie", "Ask Annie about this design locally"),
                    Some("Ask here"),
                    NativeCommand::Annie(super::super::annie::Command::Here(
                        super::super::annie::Local::Open,
                    )),
                    node(ask_x, 0., 87., 28.),
                    None,
                    42,
                )?;
            }
        }
        if let Some((label, caption, action)) = cloud {
            let mut control = InterfaceControl::button("annie", label);
            control.disabled = action.is_none();
            let command = match action {
                Some(super::super::annie_cloud::Action::Approve) => {
                    super::super::annie::Command::CloudApprove
                }
                Some(super::super::annie_cloud::Action::Reconnect) => {
                    super::super::annie::Command::CloudReconnect
                }
                _ => super::super::annie::Command::CloudExplain,
            };
            state.chrome.button(
                world,
                camera,
                "annie-cloud",
                control,
                Some(caption),
                NativeCommand::Annie(command),
                node(cloud_x, 0., 124., 28.),
                None,
                42,
            )?;
        }
        if learn {
            state.chrome.button(
                world,
                camera,
                "annie-learn",
                InterfaceControl::button("annie", "Learn with Annie"),
                Some("Learn"),
                NativeCommand::File(FileCommand::OpenExample(
                    super::super::annie_tutor::recipes()
                        .next()
                        .expect("course is nonempty")
                        .into(),
                )),
                node(learn_x, 0., 68., 28.),
                None,
                42,
            )?;
        }
        let presence = limo_cad_mcp::desktop_mcp_presence();
        let help =
            limo_cad_mcp::lessons::text(dictionary::code(localization::locale(world)), "ui.help");
        state.chrome.button(
            world,
            camera,
            "help",
            InterfaceControl::button("document/session", help),
            Some(help),
            NativeCommand::File(FileCommand::ScriptPreview(scripts::PreviewAction::Index)),
            node(help_x, 0., help_width, 28.),
            Some(interface_shell::ribbon::Icon::Book),
            42,
        )?;
        use limo_cad_mcp::DesktopMcpPresence;
        let attachment = world.resource::<Files>().displayed_mcp_attachment;
        let (mcp_label, color) = match (attachment, presence) {
            (Some(true), _) => ("MCP linked", theme.accent),
            (None, _) => ("MCP unknown", theme.mute),
            (Some(false), DesktopMcpPresence::Attached) => ("MCP ready", theme.mute),
            (Some(false), DesktopMcpPresence::Waiting) => ("MCP waiting", theme.mute),
            (Some(false), DesktopMcpPresence::Off) => ("MCP idle", theme.edge),
        };
        let mut mcp = InterfaceControl::button("document/session", mcp_label);
        mcp.role = "status".into();
        mcp.selected = attachment.filter(|linked| *linked);
        state.chrome.button(
            world,
            camera,
            "mcp",
            mcp,
            Some(mcp_label),
            NativeCommand::File(FileCommand::ReportMcp),
            node(mcp_x, 0., mcp_width, 28.),
            None,
            42,
        )?;
        let mut dot = node(mcp_x + 6., 11., 6., 6.);
        dot.border_radius = BorderRadius::all(px(3.));
        state.chrome.panel(world, camera, "mcp-dot", dot, color, 43);
        let mut scripts = InterfaceControl::button("document/session", t("topbar.scripts"));
        scripts.selected = Some(world.resource::<Files>().scripts);
        state.chrome.button(
            world,
            camera,
            "scripts",
            scripts,
            Some(t("topbar.scripts")),
            NativeCommand::File(FileCommand::ShowScripts),
            node(scripts_x, 0., scripts_width, 28.),
            Some(interface_shell::ribbon::Icon::Book),
            42,
        )?;
        if world.resource::<Files>().script.preview.open {
            world.resource_mut::<Files>().save_status = SaveStatus::read(&tabs);
        }
        let preview = &world.resource::<Files>().script.preview;
        if preview.open && preview.contextual() {
            scripts::paint_preview(world, camera, &mut state.chrome, width, height, theme)?;
        } else if world.resource::<Files>().scripts {
            paint_scripts((world, camera), &mut state, width, height, theme)?;
        }
        state.chrome.finish(world);
        state.controls.retain(|key, (entity, _)| {
            if live.contains(key) {
                true
            } else {
                world.despawn(*entity);
                false
            }
        });
        Ok(())
    })();
    if world.resource::<Files>().save_status.is_some() {
        world.resource_mut::<Files>().save_status = None;
    }
    world.insert_resource(state);
    result
}

fn paint_scripts(
    (world, camera): (&mut World, Entity),
    state: &mut Widgets,
    width: f32,
    viewport_height: f32,
    theme: ViewportUiTheme,
) -> Result<(), String> {
    let files = world.resource::<Files>();
    let script_blocked = files.lesson.is_some()
        || files.script.loading()
        || files.script.preview.building()
        || worker::busy(world)
        || awaiting(world)
        || feature::panel(world).is_some()
        || native_viewport::interface_view(world).2.mode == native_viewport::ViewportMode::Sketch;
    if files.script.preview.open {
        return scripts::paint_preview(
            world,
            camera,
            &mut state.chrome,
            width,
            viewport_height,
            theme,
        );
    }
    if files.script.chapters.open {
        return scripts::paint_chapters(
            world,
            camera,
            &mut state.chrome,
            width,
            viewport_height,
            theme,
            script_blocked,
        );
    }
    if files.script.library.open {
        return scripts::paint_library(
            world,
            camera,
            &mut state.chrome,
            width,
            viewport_height,
            theme,
            script_blocked,
        );
    }
    if files.script.editor_open {
        return scripts::paint_source(
            world,
            camera,
            &mut state.chrome,
            width,
            viewport_height,
            theme,
            script_blocked,
        );
    }
    let loaded = files.script.loaded.clone();
    let script_path = files.script.path.clone();
    let script_generation = files.script.generation;
    let validated = files.script.selected(script_generation).is_ok();
    let source_label = files.script.source_label();
    let has_file_path = files.script.source_path.is_some();
    let script_status = files.script.status.clone().unwrap_or_else(|| {
        "Opening a script does not run it. Run creates a separate design tab.".into()
    });
    let x = (width - 300.).max(4.);
    let content_x = x + 12.;
    let height = if loaded.is_some() { 416. } else { 296. };
    state.chrome.panel(
        world,
        camera,
        "scripts-card",
        node(x, 32., 280., height),
        theme.panel.with_alpha(1.),
        60,
    );
    state.chrome.text(
        world,
        camera,
        "scripts-heading",
        node(content_x, 40., 256., 24.),
        "Scripts",
        15.,
        61,
    );
    state.chrome.text(
        world,
        camera,
        "scripts-purpose",
        node(content_x, 72., 256., 44.),
        "Choose an example or open a source file, then edit and run it in a new design.",
        11.,
        61,
    );
    for (key, label, command, y, disabled) in [
        (
            "scripts-browse",
            "Browse examples",
            FileCommand::BrowseExamples,
            124.,
            script_blocked,
        ),
        (
            "scripts-open",
            "Open script...",
            FileCommand::OpenScript,
            156.,
            script_blocked,
        ),
        (
            "scripts-load",
            "Load script",
            FileCommand::LoadScript,
            220.,
            script_blocked || script_path.trim().is_empty(),
        ),
    ] {
        let mut control = InterfaceControl::button("document/scripts", label);
        control.disabled = disabled;
        state.chrome.button(
            world,
            camera,
            key,
            control,
            Some(label),
            NativeCommand::File(command),
            node(content_x, y, 256., 24.),
            None,
            61,
        )?;
    }
    let mut path = InterfaceControl::button("document/scripts", "Script path");
    path.disabled = script_blocked;
    path.field = Field::Text {
        value: script_path,
        selection: None,
        read_only: script_blocked,
    };
    state.chrome.text(
        world,
        camera,
        "scripts-path-label",
        node(content_x, 188., 40., 24.),
        "Path",
        11.,
        61,
    );
    state.chrome.button(
        world,
        camera,
        "scripts-path",
        path,
        None,
        NativeCommand::File(FileCommand::ScriptPath),
        node(content_x + 42., 188., 214., 24.),
        None,
        61,
    )?;
    state.chrome.text(
        world,
        camera,
        "scripts-file-status",
        Node {
            overflow: Overflow::clip(),
            ..node(content_x, 252., 256., 60.)
        },
        &script_status,
        11.,
        61,
    );
    if let Some(loaded) = loaded {
        let summary = match loaded.counts {
            Some((steps, checks)) => format!(
                "{}{}\n{} steps, {} checks",
                if validated { "" } else { "Last validated: " },
                loaded.name,
                steps,
                checks,
            ),
            None => format!(
                "{}\n{}",
                loaded.name,
                crate::native_viewport::localization::translate(world, "projectReplay.needsRepair")
            ),
        };
        state.chrome.text(
            world,
            camera,
            "scripts-file-summary",
            Node {
                overflow: Overflow::clip(),
                ..node(content_x, 320., 256., 44.)
            },
            &summary,
            11.,
            61,
        );
        let mut provenance = InterfaceControl::button(
            "document/scripts",
            if has_file_path {
                "Loaded script path"
            } else {
                "Loaded bundled source"
            },
        );
        provenance.field = Field::Text {
            value: source_label,
            selection: None,
            read_only: true,
        };
        state.chrome.text(
            world,
            camera,
            "scripts-loaded-label",
            node(content_x, 368., 48., 24.),
            "Loaded",
            11.,
            61,
        );
        state.chrome.button(
            world,
            camera,
            "scripts-loaded-path",
            provenance,
            None,
            NativeCommand::File(FileCommand::ScriptPath),
            node(content_x + 50., 368., 206., 24.),
            None,
            61,
        )?;
        let mut source = InterfaceControl::button("document/scripts", "Inspect and edit source");
        source.disabled = script_blocked;
        state.chrome.button(
            world,
            camera,
            "scripts-edit",
            source,
            Some("Inspect / edit source"),
            NativeCommand::File(FileCommand::ShowScriptSource),
            node(content_x, 404., 256., 28.),
            None,
            61,
        )?;
    }
    Ok(())
}

#[cfg(test)]
#[path = "panel/localization_tests.rs"]
mod localization_tests;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn export_decoration_ignores_large_reports_and_settings_that_do_not_change_layout() {
        let mut bambu = bambu::Settings::default();
        bambu.enabled = true;
        let mut dialog = Dialog {
            token: 1,
            receipt: DocumentReceipt {
                owner: DocumentContext {
                    window_id: "window".into(),
                    document_id: "document".into(),
                    epoch: 1,
                },
                revision: 1,
            },
            kind: DialogKind::Export(Arc::new(io::ExportIntent {
                format: io::Format::ThreeMf,
                scope: limo_cad_export::MeshExportScope::Assembly,
                slicer_target: default(),
                named_view: None,
                print_bed: None,
                layout_report: None,
                stl_contents: String::new(),
                step: None,
                local_zones: 0,
                allow_layout_issues: false,
                bambu,
                body_ids: vec![],
                occurrence_id: None,
                selected: false,
            })),
            error: None,
        };
        let shape = dialog_decoration(&dialog, "Part");
        let snapshot = dialog.clone();
        let DialogKind::Export(snapshot_intent) = &snapshot.kind else {
            unreachable!()
        };
        let DialogKind::Export(intent) = &mut dialog.kind else {
            unreachable!()
        };
        assert!(Arc::ptr_eq(intent, snapshot_intent));
        let intent = Arc::make_mut(intent);
        intent.bambu.scroll += 1;
        intent.layout_report = Some(json!({"issues":[], "data":"x".repeat(1024 * 1024)}));
        assert!(snapshot_intent.layout_report.is_none());
        assert!(shape.matches(&dialog, "Part"));
        let DialogKind::Export(intent) = &mut dialog.kind else {
            unreachable!()
        };
        Arc::make_mut(intent).bambu.enabled = false;
        assert!(!shape.matches(&dialog, "Part"));
        dialog.error = Some("Review layout".into());
        assert!(dialog_decoration(&dialog, "Part").error.is_some());
    }
}
