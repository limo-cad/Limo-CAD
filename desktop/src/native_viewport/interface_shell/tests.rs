use super::*;
use std::sync::atomic::{AtomicUsize, Ordering};

pub(crate) fn publish_layout_once(world: &mut World, handle: NativeInterfaceHandle) {
    world.insert_resource(handle);
    world.run_system_cached(publish_layout).unwrap();
}

#[test]
fn document_tab_keeps_revision_suffix_and_full_name_after_layout() {
    use bevy::{asset::AssetPlugin, text::TextPlugin};
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), TextPlugin))
        .init_resource::<Assets<Image>>()
        .init_resource::<bevy::ui::ui_surface::UiSurface>()
        .add_systems(Startup, crate::native_viewport::ui::load_system_font);
    app.update();
    app.update();
    let assets = app.world().resource::<ViewportUiAssets>().clone();
    let theme = ViewportUiTheme::from_palette(&crate::native_viewport::ViewportPalette::default());
    let camera = app.world_mut().spawn_empty().id();
    for name in ["Pin", "Pin guide — clearance comparison — version 02"] {
        let tab = spawn_button(
            &mut app.world_mut().commands(),
            camera,
            Node {
                width: px(156.),
                height: px(26.),
                overflow: Overflow::clip(),
                ..default()
            },
            InterfaceControl::button("document/session", name),
            theme,
            &assets,
        );
        app.world_mut().flush();
        compact_label(app.world_mut(), tab, 28.);
        let label = app.world().get::<InterfaceLabel>(tab).unwrap().0;
        for _ in 0..2 {
            app.update();
            let world = app.world_mut();
            world
                .run_system_cached(bevy::ui::widget::measure_text_system)
                .unwrap();
            world.run_system_cached(bevy::ui::ui_layout_system).unwrap();
            world
                .run_system_cached(bevy::ui::widget::text_system)
                .unwrap();
            tab_style(world, tab);
            if let Some(caption) = world.get::<InterfaceCaption>(tab).map(|c| c.0.clone()) {
                world.get_mut::<Text>(label).unwrap().0 = caption;
            }
        }
        let shown = &app.world().get::<Text>(label).unwrap().0;
        if name == "Pin" {
            assert_eq!(shown, name);
        } else {
            assert!(
                shown.starts_with("Pin") && shown.contains('…') && shown.ends_with("02"),
                "{shown}"
            );
        }
        let layout = app
            .world()
            .get::<bevy::text::TextLayoutInfo>(label)
            .unwrap();
        assert!(layout.size.x <= 128. * layout.scale_factor);
        assert_eq!(
            app.world().get::<InterfaceControl>(tab).unwrap().label,
            name
        );
    }
}

#[test]
fn shared_controls_show_keyboard_focus_and_disabled_controls_ignore_hover() {
    let handle = NativeInterfaceHandle::new(|| {});
    let mut world = World::new();
    world.insert_resource(handle.clone());
    world.insert_resource(ViewportUiAssets::default());
    let theme = ViewportUiTheme::from_palette(&crate::native_viewport::ViewportPalette::default());
    let camera = world.spawn_empty().id();
    let entity = spawn_button(
        &mut world.commands(),
        camera,
        Node {
            width: px(96.),
            height: px(30.),
            ..default()
        },
        InterfaceControl::button("test", "Apply"),
        theme,
        &ViewportUiAssets::default(),
    );
    world.flush();
    let key = ControlKey(entity.to_bits());
    {
        let mut shared = handle.shared.lock().unwrap();
        shared.hovered = Some(key);
        shared.focused = Some(key);
    }
    world.run_system_cached(update_controls).unwrap();
    assert_eq!(
        world.get::<BackgroundColor>(entity),
        Some(&BackgroundColor(theme.hover))
    );
    assert_eq!(world.get::<Outline>(entity).unwrap().color, theme.accent);

    world.get_mut::<InterfaceControl>(entity).unwrap().disabled = true;
    world.run_system_cached(update_controls).unwrap();
    assert_eq!(
        world.get::<BackgroundColor>(entity),
        Some(&BackgroundColor(theme.panel))
    );
    assert_eq!(world.get::<Outline>(entity).unwrap().color, Color::NONE);
    let label = world.get::<InterfaceLabel>(entity).unwrap().0;
    assert_eq!(
        world.get::<TextColor>(label).unwrap().0,
        ribbon::css_mix(theme.mute, theme.panel, 0.4)
    );
}

#[test]
fn interface_camera_cannot_render_world_grid_or_transient_geometry() {
    use bevy::camera::visibility::RenderLayers;
    let mut app = App::new();
    app.add_systems(Update, setup_camera);
    app.update();
    let layers = app
        .world_mut()
        .query_filtered::<&RenderLayers, With<InterfaceCamera>>()
        .single(app.world())
        .unwrap();
    assert!(!layers.intersects(&RenderLayers::default()));
    assert!(!layers.intersects(&RenderLayers::layer(1)));
}

#[test]
fn scene_only_changes_require_a_new_submission_without_rebinding_controls() {
    let (mut app, handle, _, wakes) = fixture();
    let before = handle
        .read_surface(|_, frame| frame.controls.clone())
        .unwrap();
    let revision = handle.render_receipt().unwrap().laid_out_revision;
    handle.submitted_revision(revision).unwrap();
    handle.invalidate_presentation();
    app.update();
    let next = handle.render_receipt().unwrap().laid_out_revision;
    assert!(next > revision);
    assert_eq!(
        handle
            .read_surface(|_, frame| frame.controls.clone())
            .unwrap(),
        before
    );
    assert!(!handle.wait_for_submission(next));
    let armed = wakes.load(Ordering::Relaxed);
    handle.submitted_revision(revision).unwrap();
    assert_eq!(wakes.load(Ordering::Relaxed), armed);
    handle.submitted_revision(next).unwrap();
    assert_eq!(wakes.load(Ordering::Relaxed), armed + 1);
    handle.submitted_revision(next).unwrap();
    assert_eq!(wakes.load(Ordering::Relaxed), armed + 1);
}

pub(super) fn frame(document: &str, epoch: u64) -> InterfaceFrame {
    let client = InterfaceRect {
        x: 0.0,
        y: 0.0,
        width: 1000.0,
        height: 800.0,
    };
    let surface = InterfaceRect {
        x: 100.0,
        y: 100.0,
        width: 600.0,
        height: 500.0,
    };
    InterfaceFrame {
        context: DocumentContext {
            window_id: "main".into(),
            document_id: document.into(),
            epoch,
        },
        client,
        surface,
        canvases: vec![Canvas {
            name: "viewport".into(),
            bounds: surface,
        }],
        surfaces: vec![Surface {
            name: "Viewport".into(),
            text: None,
        }],
        modal_stack: vec![],
        document_visible: true,
    }
}

/// Headless layout-adapter fixture: real Bevy entity generations, with physical
/// output from layout supplied explicitly. GPU behavior has a separate native
/// render gate; these tests exercise ownership, clipping and input state.
pub(crate) fn fixture() -> (App, NativeInterfaceHandle, Entity, Arc<AtomicUsize>) {
    let wakes = Arc::new(AtomicUsize::new(0));
    let counted = wakes.clone();
    let handle = NativeInterfaceHandle::new(move || {
        counted.fetch_add(1, Ordering::Relaxed);
    });
    let mut app = App::new();
    app.insert_resource(handle.clone())
        .add_systems(Update, publish_layout);
    let entity = app
        .world_mut()
        .spawn((
            InterfaceControl::button("Viewport", "Select"),
            ComputedNode {
                size: Vec2::new(80.0, 24.0),
                inverse_scale_factor: 1.0,
                ..default()
            },
            UiGlobalTransform::from_translation(Vec2::new(60.0, 42.0)),
            ComputedStackIndex(1),
            InheritedVisibility::VISIBLE,
        ))
        .id();
    handle.present(frame("document-a", 1)).unwrap();
    app.update();
    (app, handle, entity, wakes)
}

fn click(handle: &NativeInterfaceHandle) -> Result<(), String> {
    assert!(handle.pointer(PointerPhase::Down, [140.0, 140.0], PointerButton::Primary)?);
    assert!(handle.pointer(PointerPhase::Up, [140.0, 140.0], PointerButton::Primary)?);
    Ok(())
}

#[test]
fn nonmodal_help_groups_tab_stops_and_rejects_covered_keyboard_targets() {
    let (mut app, handle, hidden, _) = fixture();
    assert!(handle.focus_next(false).unwrap());
    assert!(handle.key(KeyChord::plain("Enter")).unwrap());
    let queued = handle.take_actions().unwrap().pop().unwrap();
    let panel = app
        .world_mut()
        .spawn((
            InterfaceOccluder,
            InterfaceTabPanel,
            ComputedNode {
                size: Vec2::new(120., 120.),
                inverse_scale_factor: 1.,
                ..default()
            },
            UiGlobalTransform::from_translation(Vec2::new(60., 60.)),
            ComputedStackIndex(2),
            InheritedVisibility::VISIBLE,
        ))
        .id();
    let mut button = |label: &str, x, y, layer| {
        let entity = app
            .world_mut()
            .spawn((
                InterfaceControl::button("Viewport", label),
                ComputedNode {
                    size: Vec2::new(60., 20.),
                    inverse_scale_factor: 1.,
                    ..default()
                },
                UiGlobalTransform::from_translation(Vec2::new(x, y)),
                ComputedStackIndex(layer),
                InheritedVisibility::VISIBLE,
            ))
            .id();
        ControlKey(entity.to_bits())
    };
    let find = button("Find a tool", 60., 20., 3);
    let model = button("Origin", 240., 55., 1);
    let guide = button("Guide", 60., 90., 4);
    app.update();
    assert_eq!(handle.focused_key(), None);
    assert!(handle.validate_dispatch_action(&queued).is_err());
    for (backwards, expected) in [
        (false, find),
        (false, guide),
        (true, find),
        (true, model),
        (false, find),
    ] {
        assert!(handle.focus_next(backwards).unwrap());
        assert_eq!(handle.focused_key(), Some(expected));
    }
    assert!(handle.key(KeyChord::plain("Enter")).unwrap());
    let actions = handle.take_actions().unwrap();
    assert_eq!(actions.len(), 1);
    assert_eq!(actions[0].control.key, find);
    app.world_mut().despawn(panel);
    app.update();
    assert!(handle.focus_next(false).unwrap());
    assert_eq!(handle.focused_key(), Some(ControlKey(hidden.to_bits())));
}

#[test]
fn numeric_step_buttons_remain_clickable_without_interrupting_tab_traversal() {
    let (mut app, handle, first, _) = fixture();
    let step = app
        .world_mut()
        .spawn((
            InterfaceControl::button("Viewport", "Increase distance"),
            ComputedNode {
                size: Vec2::new(14., 12.),
                inverse_scale_factor: 1.,
                ..default()
            },
            UiGlobalTransform::from_translation(Vec2::new(160., 42.)),
            ComputedStackIndex(2),
            InheritedVisibility::VISIBLE,
        ))
        .id();
    app.update();
    let step_key = ControlKey(step.to_bits());
    handle.exclude_from_tab(step_key).unwrap();
    for backwards in [false, true, false] {
        assert!(handle.focus_next(backwards).unwrap());
        assert_eq!(handle.focused_key(), Some(ControlKey(first.to_bits())));
    }
    assert!(handle
        .pointer(PointerPhase::Down, [260., 142.], PointerButton::Primary)
        .unwrap());
    assert!(handle
        .pointer(PointerPhase::Up, [260., 142.], PointerButton::Primary)
        .unwrap());
    let actions = handle.take_actions().unwrap();
    assert_eq!(actions.len(), 1);
    assert_eq!(actions[0].control.key, step_key);
    app.world_mut().despawn(step);
    app.update();
    assert!(!handle
        .shared
        .lock()
        .unwrap()
        .tab_excluded
        .contains(&step_key));
}

#[test]
fn range_drag_uses_real_bounds_coalesces_and_rejects_rebound_controls() {
    let (mut app, handle, entity, _) = fixture();
    let mut control = app.world_mut().get_mut::<InterfaceControl>(entity).unwrap();
    control.role = "slider".into();
    control.field = Field::Range {
        value: 0.,
        min: 0.,
        max: 10.,
        step: 1.,
    };

    app.update();
    handle
        .pointer(PointerPhase::Down, [140., 140.], PointerButton::Primary)
        .unwrap();
    for x in 141..195 {
        handle
            .pointer(PointerPhase::Move, [x as f64, 140.], PointerButton::Primary)
            .unwrap();
    }
    handle
        .pointer(PointerPhase::Up, [600., 140.], PointerButton::Primary)
        .unwrap();
    let actions = handle.take_actions().unwrap();
    assert_eq!(actions.len(), 1);
    assert_eq!(
        actions[0].control.input,
        ControlInput::SetValue("10".into())
    );
    handle.validate_action(&actions[0]).unwrap();
    handle
        .pointer(PointerPhase::Down, [140., 140.], PointerButton::Primary)
        .unwrap();
    app.world_mut()
        .get_mut::<InterfaceControl>(entity)
        .unwrap()
        .disabled = true;
    app.update();
    handle
        .pointer(PointerPhase::Move, [170., 140.], PointerButton::Primary)
        .unwrap();
    handle
        .pointer(PointerPhase::Up, [600., 140.], PointerButton::Primary)
        .unwrap();
    let actions = handle.take_actions().unwrap();
    assert_eq!(actions.len(), 1);
    assert!(handle.validate_action(&actions[0]).is_err());
    app.world_mut()
        .get_mut::<InterfaceControl>(entity)
        .unwrap()
        .disabled = false;
    app.update();
    handle.validate_action(&actions[0]).unwrap();
    handle
        .pointer(PointerPhase::Down, [140., 140.], PointerButton::Primary)
        .unwrap();
    handle.take_actions().unwrap();
    app.world_mut()
        .get_mut::<InterfaceControl>(entity)
        .unwrap()
        .binding += 1;
    app.update();
    assert!(handle
        .pointer(PointerPhase::Move, [160., 140.], PointerButton::Primary)
        .is_err());
    assert!(handle.take_actions().unwrap().is_empty());
}

#[test]
fn painted_panel_blocks_geometry_and_underlying_controls_but_not_its_children() {
    let (mut app, handle, button, _) = fixture();
    let panel = app
        .world_mut()
        .spawn((
            InterfaceOccluder,
            ComputedNode {
                size: Vec2::new(160., 80.),
                inverse_scale_factor: 1.,
                ..default()
            },
            UiGlobalTransform::from_translation(Vec2::new(60., 42.)),
            ComputedStackIndex(2),
            InheritedVisibility::VISIBLE,
        ))
        .id();
    app.update();
    assert!(handle.owns_pointer([140., 140.]));
    assert!(hit(&handle.shared.lock().unwrap(), [140., 140.]).is_none());
    click(&handle).unwrap();
    assert!(handle.take_actions().unwrap().is_empty());
    app.world_mut()
        .entity_mut(button)
        .insert(ComputedStackIndex(3));
    app.update();
    click(&handle).unwrap();
    assert_eq!(handle.take_actions().unwrap().len(), 1);
    app.world_mut().despawn(panel);
    app.update();
    assert!(!handle.owns_pointer([230., 160.]));
}

#[test]
fn canvas_input_respects_topmost_panels_controls_and_owner_changes() {
    let (mut app, handle, button, _) = fixture();
    let cursor = [140., 140.];
    let paper = app
        .world_mut()
        .spawn((
            InterfaceOccluder,
            InterfaceCanvasOccluder("drawing"),
            ComputedNode {
                size: Vec2::new(160., 80.),
                inverse_scale_factor: 1.,
                ..default()
            },
            UiGlobalTransform::from_translation(Vec2::new(60., 42.)),
            ComputedStackIndex(2),
            InheritedVisibility::VISIBLE,
        ))
        .id();
    app.update();
    assert!(handle.owns_pointer(cursor));
    assert!(handle.canvas_owns_pointer("drawing", cursor));
    assert!(!handle.canvas_owns_pointer("viewport", cursor));
    click(&handle).unwrap();
    assert!(handle.take_actions().unwrap().is_empty());

    app.world_mut()
        .entity_mut(paper)
        .remove::<InterfaceCanvasOccluder>();
    app.update();
    assert!(handle.owns_pointer(cursor));
    assert!(!handle.canvas_owns_pointer("drawing", cursor));
    app.world_mut()
        .entity_mut(paper)
        .insert(InterfaceCanvasOccluder("drawing"));
    app.update();
    assert!(handle.canvas_owns_pointer("drawing", cursor));

    let overlay = app
        .world_mut()
        .spawn((
            InterfaceOccluder,
            ComputedNode {
                size: Vec2::new(80., 24.),
                inverse_scale_factor: 1.,
                ..default()
            },
            UiGlobalTransform::from_translation(Vec2::new(60., 42.)),
            ComputedStackIndex(3),
            InheritedVisibility::VISIBLE,
        ))
        .id();
    app.update();
    assert!(!handle.canvas_owns_pointer("drawing", cursor));
    app.world_mut().despawn(overlay);
    app.update();
    assert!(handle.canvas_owns_pointer("drawing", cursor));

    app.world_mut()
        .entity_mut(button)
        .insert(ComputedStackIndex(4));
    app.update();
    assert!(!handle.canvas_owns_pointer("drawing", cursor));
    click(&handle).unwrap();
    assert_eq!(handle.take_actions().unwrap().len(), 1);
    app.world_mut()
        .entity_mut(button)
        .insert(ComputedStackIndex(1));
    app.world_mut()
        .entity_mut(paper)
        .insert(CalculatedClip::FullyClipped);
    app.update();
    assert!(!handle.canvas_owns_pointer("drawing", cursor));
    click(&handle).unwrap();
    assert_eq!(handle.take_actions().unwrap().len(), 1);
}

fn request(handle: &NativeInterfaceHandle) -> ControlRequest {
    let inspected = handle.inspect().unwrap();
    ControlRequest::Click {
        target: inspected["surfaces"][0]["controls"][0]["id"]
            .as_str()
            .unwrap()
            .into(),
    }
}

#[test]
fn menu_keys_skip_disabled_entries_and_backdrops_for_human_and_mcp() {
    let (mut app, handle, _, _) = fixture();
    let mut menu_frame = frame("document-a", 1);
    menu_frame.surfaces.push(Surface {
        name: "menu".into(),
        text: None,
    });
    menu_frame.modal_stack.push("menu".into());
    let mut items = Vec::new();
    for index in 0..4 {
        let mut control = InterfaceControl::button("menu", format!("Item {index}"));
        control.modal_scope = Some("menu".into());
        control.role = if index == 3 { "button" } else { "menuitem" }.into();
        control.disabled = index == 1;
        control.owned_keys = ["ArrowUp", "ArrowDown", "Home", "End"]
            .into_iter()
            .map(KeyChord::plain)
            .collect();
        items.push(
            app.world_mut()
                .spawn((
                    control,
                    ComputedNode {
                        size: Vec2::new(80., 24.),
                        inverse_scale_factor: 1.,
                        ..default()
                    },
                    UiGlobalTransform::from_translation(Vec2::new(60., 82. + index as f32 * 30.)),
                    ComputedStackIndex(10 + index),
                    InheritedVisibility::VISIBLE,
                ))
                .id(),
        );
    }
    handle.present(menu_frame.clone()).unwrap();
    app.update();
    for (key, index) in [
        ("ArrowDown", 0),
        ("ArrowDown", 2),
        ("ArrowDown", 0),
        ("ArrowUp", 2),
        ("Home", 0),
        ("End", 2),
    ] {
        assert!(handle.key(KeyChord::plain(key)).unwrap());
        assert_eq!(
            handle.shared.lock().unwrap().focused,
            Some(ControlKey(items[index].to_bits()))
        );
        assert!(
            handle.take_actions().unwrap().is_empty(),
            "Navigation must not activate a command"
        );
    }
    app.update();
    let inspected = handle.inspect().unwrap();
    let item = inspected["surfaces"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|surface| surface["controls"].as_array().unwrap())
        .find(|c| c["label"] == "Item 0")
        .unwrap();
    let action = handle
        .resolve(
            &ControlRequest::Key {
                target: item["id"].as_str().unwrap().into(),
                key: limo_cad_interface::Key::ArrowDown,
            },
            &menu_frame.context,
        )
        .unwrap();
    handle.prepare_activation(&action).unwrap();
    let ControlInput::Key(key) = &action.control.input else {
        panic!("Expected key");
    };
    assert!(handle.navigate_menu(key).unwrap());
    assert_eq!(
        handle.shared.lock().unwrap().focused,
        Some(ControlKey(items[2].to_bits()))
    );
    for item in items {
        app.world_mut().despawn(item);
    }
    handle.present(frame("document-a", 1)).unwrap();
    app.update();
    assert!(!handle.navigate_menu(&KeyChord::plain("ArrowDown")).unwrap());
}

#[test]
fn native_pointer_and_mcp_resolve_the_same_retained_control() {
    let (mut app, handle, entity, _) = fixture();
    let from_mcp = handle
        .resolve(&request(&handle), &frame("document-a", 1).context)
        .unwrap();
    handle.prepare_activation(&from_mcp).unwrap();
    assert_eq!(
        handle.shared.lock().unwrap().focused,
        Some(ControlKey(entity.to_bits()))
    );
    assert!(handle.take_actions().unwrap().is_empty());
    click(&handle).unwrap();
    let from_pointer = handle.take_actions().unwrap().pop().unwrap();
    assert_eq!(from_pointer, from_mcp);
    assert_eq!(from_pointer.control.key, ControlKey(entity.to_bits()));
    handle.validate_action(&from_pointer).unwrap();
    let laid_out = handle.render_receipt().unwrap().laid_out_revision;
    app.update();
    app.update();
    assert_eq!(handle.render_receipt().unwrap().laid_out_revision, laid_out);
}

#[test]
fn focus_identity_tracks_retained_rebinding_and_loss_without_freezing_inspection_ids() {
    let (mut app, handle, entity, _) = fixture();
    click(&handle).unwrap();
    handle.take_actions().unwrap();
    let first = handle.inspect().unwrap();
    let second = handle.inspect().unwrap();
    assert_ne!(first["focused_control"], second["focused_control"]);
    assert_eq!(first["focused_binding"], second["focused_binding"]);
    assert_eq!(first["focused_binding"]["control_key"], entity.to_bits());
    assert_eq!(first["focused_binding"]["binding"], 1);

    app.world_mut()
        .get_mut::<InterfaceControl>(entity)
        .unwrap()
        .binding += 1;
    app.update();
    let rebound = handle.inspect().unwrap();
    assert_eq!(rebound["focused_binding"]["binding"], 2);
    assert_ne!(first["focused_binding"], rebound["focused_binding"]);
    assert!(handle.take_actions().unwrap().is_empty());

    // A desired document transition cannot expose the previous laid-out field.
    handle.present(frame("document-b", 2)).unwrap();
    assert!(handle.inspect().is_err());
    app.update();
    let replaced = handle.inspect().unwrap();
    assert!(replaced["focused_control"].is_null());
    assert!(replaced["focused_binding"].is_null());

    click(&handle).unwrap();
    handle.take_actions().unwrap();
    app.world_mut().despawn(entity);
    app.update();
    assert!(handle.inspect().unwrap()["focused_binding"].is_null());
}

#[test]
fn closing_a_modal_restores_previous_focus_only_if_the_control_survives() {
    let (mut app, handle, entity, _) = fixture();
    click(&handle).unwrap();
    handle.take_actions().unwrap();
    let mut modal = frame("document-a", 1);
    modal.modal_stack.push("settings".into());
    handle.present(modal.clone()).unwrap();
    app.update();
    assert_eq!(handle.shared.lock().unwrap().focused, None);
    handle.present(frame("document-a", 1)).unwrap();
    app.update();
    assert_eq!(
        handle.shared.lock().unwrap().focused,
        Some(ControlKey(entity.to_bits()))
    );
    handle.present(modal).unwrap();
    app.update();
    app.world_mut().despawn(entity);
    handle.present(frame("document-a", 1)).unwrap();
    app.update();
    assert_eq!(handle.shared.lock().unwrap().focused, None);
    assert!(handle.inspect().is_ok());
}

#[test]
fn submitted_receipt_cannot_claim_a_newer_unrendered_layout() {
    let (mut app, handle, entity, _) = fixture();
    let extracted = handle.render_receipt().unwrap().laid_out_revision;
    app.world_mut()
        .get_mut::<InterfaceControl>(entity)
        .unwrap()
        .label = "Changed".into();
    app.update();
    let current = handle.render_receipt().unwrap().laid_out_revision;
    assert!(current > extracted);
    handle.submitted_revision(extracted).unwrap();
    assert_eq!(
        handle.render_receipt().unwrap().submitted_revision,
        extracted
    );
    assert!(handle.submitted_revision(current + 1).is_err());
    handle.submitted_revision(current).unwrap();
    handle.submitted_revision(extracted).unwrap();
    assert_eq!(handle.render_receipt().unwrap().submitted_revision, current);
}

#[test]
fn drag_release_outside_and_capture_cancel_do_not_activate() {
    let (_, handle, _, _) = fixture();
    handle
        .pointer(PointerPhase::Down, [140.0, 140.0], PointerButton::Primary)
        .unwrap();
    assert!(handle
        .pointer(PointerPhase::Up, [900.0, 700.0], PointerButton::Primary)
        .unwrap());
    assert!(handle.take_actions().unwrap().is_empty());
    handle
        .pointer(PointerPhase::Down, [140.0, 140.0], PointerButton::Primary)
        .unwrap();
    handle
        .pointer(PointerPhase::Cancel, [140.0, 140.0], PointerButton::Primary)
        .unwrap();
    handle
        .pointer(PointerPhase::Up, [140.0, 140.0], PointerButton::Primary)
        .unwrap();
    assert!(handle.take_actions().unwrap().is_empty());
}

#[test]
fn rebinding_between_press_and_release_cannot_activate_the_replacement() {
    let (mut app, handle, entity, _) = fixture();
    handle
        .pointer(PointerPhase::Down, [140.0, 140.0], PointerButton::Primary)
        .unwrap();
    app.world_mut()
        .get_mut::<InterfaceControl>(entity)
        .unwrap()
        .binding += 1;
    app.update();
    assert!(handle
        .pointer(PointerPhase::Up, [140.0, 140.0], PointerButton::Primary)
        .is_err());
    assert!(handle.take_actions().unwrap().is_empty());
    click(&handle).unwrap();
    let queued = handle.take_actions().unwrap().pop().unwrap();
    app.world_mut()
        .get_mut::<InterfaceControl>(entity)
        .unwrap()
        .disabled = true;
    app.update();
    assert!(handle.validate_action(&queued).is_err());
}

#[test]
fn pending_same_document_modal_fences_old_input_without_waiting_for_gpu() {
    let (mut app, handle, _, _) = fixture();
    let old = request(&handle);
    let mut modal = frame("document-a", 1);
    modal.surfaces.push(Surface {
        name: "dialog".into(),
        text: None,
    });
    modal.modal_stack.push("dialog".into());
    modal.document_visible = false;
    handle.present(modal.clone()).unwrap();
    assert!(handle.resolve(&old, &modal.context).is_err());
    assert!(handle
        .pointer(PointerPhase::Down, [900.0, 700.0], PointerButton::Primary)
        .unwrap());
    app.update();
    assert_eq!(handle.inspect().unwrap()["document_visible"], false);
    assert_eq!(handle.render_receipt().unwrap().submitted_revision, 0);
    assert!(handle.key(KeyChord::plain("Escape")).unwrap());
    let escape = handle.take_modal_keys().unwrap().pop().unwrap();
    handle.validate_modal_key(&escape).unwrap();
    handle.present(frame("document-a", 1)).unwrap();
    handle.present(modal).unwrap();
    app.update();
    assert!(handle.validate_modal_key(&escape).is_err());
}

#[test]
fn replaced_document_revokes_queued_actions_and_native_hit_fallback() {
    let (mut app, handle, _, _) = fixture();
    let old = request(&handle);
    click(&handle).unwrap();
    handle.present(frame("document-b", 2)).unwrap();
    assert_eq!(
        handle.presented_context(),
        Some(frame("document-a", 1).context)
    );
    assert!(handle.take_actions().unwrap().is_empty());
    assert!(handle
        .pointer(PointerPhase::Down, [140.0, 140.0], PointerButton::Primary)
        .unwrap());
    assert!(handle
        .resolve(&old, &frame("document-a", 1).context)
        .is_err());
    app.update();
    assert_eq!(
        handle.presented_context(),
        Some(frame("document-b", 2).context)
    );
    assert!(handle.inspect().is_ok());
    click(&handle).unwrap();
    assert_eq!(
        handle.take_actions().unwrap()[0].context.document_id,
        "document-b"
    );
}

#[test]
fn pointer_projection_uses_one_presented_owner_modal_and_canvas_without_retaining_surface_text() {
    let (mut app, handle, _, _) = fixture();
    let mut first = frame("document-a", 1);
    first.surfaces[0].text = Some("retained drawing report ".repeat(4096));
    handle.present(first.clone()).unwrap();
    app.update();
    let text_identity = || {
        let shared = handle.shared.lock().unwrap();
        let frame = shared.presented_frame.as_ref().unwrap();
        frame.surfaces[0].text.as_ref().unwrap().as_ptr() as usize
    };
    let text = text_identity();
    let held = handle.presented_pointer_context().unwrap();
    assert_eq!(held, (first.context.clone(), true, Some(first.surface)));
    for _ in 0..32 {
        assert_eq!(handle.presented_pointer_context(), Some(held.clone()));
    }
    assert_eq!(
        text_identity(),
        text,
        "Pointer reads preserve retained presentation buffers"
    );

    let mut next = frame("document-b", 2);
    next.surfaces.push(Surface {
        name: "export-dialog".into(),
        text: None,
    });
    next.modal_stack.push("export-dialog".into());
    next.canvases[0].bounds.width = 320.;
    handle.present(next.clone()).unwrap();
    assert_eq!(handle.presented_pointer_context(), Some(held.clone()));
    app.update();
    assert_eq!(
        handle.presented_pointer_context(),
        Some((next.context.clone(), false, Some(next.canvases[0].bounds)))
    );
    assert_eq!(held, (first.context, true, Some(first.surface)));

    next.modal_stack.clear();
    next.canvases.clear();
    handle.present(next.clone()).unwrap();
    app.update();
    assert_eq!(
        handle.presented_pointer_context(),
        Some((next.context, true, None))
    );
    handle.shared.lock().unwrap().presented_frame = None;
    assert!(handle.presented_pointer_context().is_none());
}

#[test]
fn window_fallback_size_uses_paired_presented_metrics_without_retaining_surface_text() {
    let (mut app, handle, _, _) = fixture();
    app.world_mut().insert_resource(bevy::ui::UiScale(2.));
    let mut first = frame("document-a", 1);
    first.surfaces[0].text = Some("retained window report ".repeat(4096));
    handle.present(first.clone()).unwrap();
    app.update();
    let text_identity = || {
        let shared = handle.shared.lock().unwrap();
        shared.presented_frame.as_ref().unwrap().surfaces[0]
            .text
            .as_ref()
            .unwrap()
            .as_ptr() as usize
    };
    let text = text_identity();
    let held = handle.presented_window_metrics().unwrap();
    assert_eq!(held, (first.client, 2.));
    for _ in 0..16 {
        assert_eq!(
            window_ui_size(app.world_mut()),
            Some(Vec2::new(1000., 800.))
        );
    }
    assert_eq!(text_identity(), text);

    let mut next = frame("document-b", 2);
    next.client.width = 1200.;
    next.client.height = 900.;
    handle.present(next.clone()).unwrap();
    app.world_mut().resource_mut::<bevy::ui::UiScale>().0 = 4.;
    // Pending client and scale changes cannot be mixed with the last layout.
    assert_eq!(handle.presented_window_metrics(), Some(held));
    assert_eq!(window_ui_size(app.world_mut()), Some(Vec2::new(500., 400.)));
    app.update();
    assert_eq!(handle.presented_window_metrics(), Some((next.client, 4.)));
    assert_eq!(
        window_ui_size(app.world_mut()),
        Some(Vec2::new(1200., 900.))
    );
    assert_eq!(held, (first.client, 2.));

    let window = app
        .world_mut()
        .spawn((
            Window {
                resolution: bevy::window::WindowResolution::new(900, 700),
                ..Default::default()
            },
            bevy::window::PrimaryWindow,
        ))
        .id();
    handle.shared.lock().unwrap().presented_frame = None;
    assert_eq!(window_ui_size(app.world_mut()), Some(Vec2::new(225., 175.)));
    app.world_mut().despawn(window);
    assert!(window_ui_size(app.world_mut()).is_none());
    assert!(handle.presented_window_metrics().is_none());
}

#[test]
fn removal_of_focused_controls_keeps_publication_live() {
    let (mut app, handle, entity, _) = fixture();
    click(&handle).unwrap();
    handle.take_actions().unwrap();
    app.world_mut().despawn(entity);
    app.update();
    let inspected = handle.inspect().unwrap();
    assert!(inspected["focused_control"].is_null());
    assert!(handle
        .shared
        .lock()
        .unwrap()
        .registry
        .frame()
        .controls
        .is_empty());
    assert!(!handle.key(KeyChord::plain("Enter")).unwrap());
}

#[test]
fn physical_coordinates_clipping_and_inherited_visibility_match_hit_bounds() {
    let (mut app, handle, entity, _) = fixture();
    let frame = handle.frame().unwrap();
    assert_eq!(
        frame.physical_to_window([80.0, 80.0], [1200.0, 1000.0]),
        Some([140.0, 140.0])
    );
    assert!(frame
        .physical_to_window([0.0, 0.0], [0.0, 1000.0])
        .is_none());
    app.world_mut()
        .entity_mut(entity)
        .insert(CalculatedClip::default().with_rect(
            Rect::from_corners(Vec2::new(50.0, 0.0), Vec2::new(100.0, 100.0)),
            &UiGlobalTransform::default(),
        ));
    app.update();
    assert!(!handle
        .pointer(PointerPhase::Down, [140.0, 140.0], PointerButton::Primary)
        .unwrap());
    assert!(handle
        .pointer(PointerPhase::Down, [160.0, 140.0], PointerButton::Primary)
        .unwrap());
    handle.blur();
    app.world_mut()
        .entity_mut(entity)
        .insert(InheritedVisibility::HIDDEN);
    app.update();
    assert!(!handle
        .pointer(PointerPhase::Down, [160.0, 140.0], PointerButton::Primary)
        .unwrap());
}

#[test]
fn leaving_the_last_control_redraws_hover_without_consuming_model_input() {
    let (_, handle, _, wakes) = fixture();
    handle
        .pointer(PointerPhase::Move, [140.0, 140.0], PointerButton::Primary)
        .unwrap();
    let before = wakes.load(Ordering::Relaxed);
    assert!(!handle
        .pointer(PointerPhase::Move, [900.0, 700.0], PointerButton::Primary)
        .unwrap());
    assert_eq!(wakes.load(Ordering::Relaxed), before + 1);
}
