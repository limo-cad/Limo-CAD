use super::*;
use crate::{app_preferences::Locale, session_bridge::native_interface::tests::Fixture};
use bevy::{ecs::schedule::Schedule, text::EditableText};

fn panel(fixture: &Fixture) -> (App, NativeServices, NativeInterfaceHandle) {
    let (mut app, services, handle) = super::super::tests::setup(fixture);
    app.add_schedule(Schedule::new(Update))
        .init_resource::<Assets<Image>>()
        .init_resource::<ViewportUiAssets>()
        .init_resource::<bevy::input_focus::InputFocus>();
    fields::install(&mut app);
    app.world_mut().spawn(InterfaceCamera);
    (app, services, handle)
}

fn entity(world: &World, key: &str) -> Entity {
    world.resource::<Widgets>().controls[key].0
}

#[test]
fn overflowing_tabs_keep_navigation_clear_of_mcp_and_neighboring_controls() {
    fn bounds(world: &World, id: Entity) -> (f32, f32) {
        let node = world.get::<Node>(id).unwrap();
        let (Val::Px(x), Val::Px(w)) = (node.left, node.width) else {
            panic!("Expected pixel bounds");
        };
        assert!(w > 0.);
        (x, x + w)
    }

    let _lock = crate::session_bridge::tests::TEST_LOCK.lock().unwrap();
    let fixture = Fixture::new();
    let (mut app, services, handle) = panel(&fixture);
    let world = app.world_mut();
    // Flexible tabs can fit six documents at the widest test size.
    for _ in 1..8 {
        execute(
            world,
            &handle,
            &services,
            &fixture.owner(),
            FileCommand::New,
        )
        .unwrap();
        super::super::tests::drain(world, &services).unwrap();
    }
    for last in [true, false] {
        if !last {
            let previous = world.resource::<Widgets>().controls["previous-tab"]
                .1
                .clone();
            execute(world, &handle, &services, &fixture.owner(), previous).unwrap();
            super::super::tests::drain(world, &services).unwrap();
        }
        for width in [1360., 1318., 1200., 600.] {
            synchronize(world, &services, &fixture.owner(), width, 860.).unwrap();
            let widgets = world.resource::<Widgets>();
            assert!(widgets.controls.contains_key("previous-tab"));
            assert_eq!(widgets.controls.contains_key("next-tab"), !last);
            let mut right = widgets
                .controls
                .iter()
                .filter(|(key, _)| key.starts_with("close-tab-"))
                .map(|(_, (id, _))| bounds(world, *id).1)
                .reduce(f32::max)
                .unwrap();
            for key in [
                "annie-toggle",
                "help",
                "mcp",
                "previous-tab",
                "next-tab",
                "scripts",
            ] {
                if last && key == "next-tab" {
                    continue;
                }
                let id = widgets
                    .chrome
                    .entity(key)
                    .unwrap_or_else(|| entity(world, key));
                let (left, end) = bounds(world, id);
                assert!(left >= right, "{key} overlaps at {width}");
                right = end;
            }
            assert_eq!(right, width);
        }
    }
}

#[test]
fn file_menu_targets_survive_reflow_without_rebinding_commands() {
    let _lock = crate::session_bridge::tests::TEST_LOCK.lock().unwrap();
    let fixture = Fixture::new();
    let (mut app, services, _) = panel(&fixture);
    let world = app.world_mut();
    world.resource_mut::<Files>().menu = true;
    let mut original = Vec::new();
    for (w, h, split) in [
        (1360., 860., false),
        (1360. / 1.5, 860. / 1.5, true),
        (1360. / 1.75, 860. / 1.75, true),
        (1024. / 1.75, 720. / 1.75, true),
        (1360., 860., false),
    ] {
        synchronize(world, &services, &fixture.owner(), w, h).unwrap();
        let mut boxes = Vec::new();
        let mut items = Vec::new();
        for i in 0..FileMenuLayout::COUNT {
            let id = entity(world, &format!("file-item-{i}"));
            let node = world.get::<Node>(id).unwrap();
            let (Val::Px(x), Val::Px(y), Val::Px(width), Val::Px(height)) =
                (node.left, node.top, node.width, node.height)
            else {
                panic!("Expected absolute file command")
            };
            assert!(x >= 0. && y >= 28. && x + width <= w && y + height <= h && height >= 24.);
            assert_eq!(x > 7., split && i >= FileMenuLayout::BREAK);
            for &(l, t, r, b) in &boxes {
                assert!(x >= r || x + width <= l || y >= b || y + height <= t);
            }
            boxes.push((x, y, x + width, y + height));
            items.push((
                id,
                world.get::<NativeCommandBinding>(id).unwrap().generation,
            ));
        }
        if original.is_empty() {
            original = items;
        } else {
            assert_eq!(original, items);
        }
        let footer = world
            .resource::<Widgets>()
            .chrome
            .entity("file-footer")
            .unwrap();
        let node = world.get::<Node>(footer).unwrap();
        let (Val::Px(y), Val::Px(height)) = (node.top, node.height) else {
            panic!("Expected footer bounds")
        };
        assert!(boxes.iter().all(|&(_, _, _, b)| b <= y) && y + height <= h);
    }
}

#[test]
fn file_chrome_translates_by_key_without_rebinding_actions_or_translating_document_names() {
    let _lock = crate::session_bridge::tests::TEST_LOCK.lock().unwrap();
    let fixture = Fixture::new();
    let name = "Save — Café 原始项目";
    fixture.rename(&fixture.owner(), name).unwrap();
    let model = fixture.engine.engine_call("project_export_model", "");
    let (mut app, services, _) = panel(&fixture);
    let world = app.world_mut();
    world.resource_mut::<Files>().menu = true;
    synchronize(world, &services, &fixture.owner(), 1360., 860.).unwrap();
    let originals: Vec<_> = [
        "file",
        "new",
        "file-item-0",
        "file-item-4",
        "file-item-15",
        "file-item-16",
        "file-item-17",
        "file-item-19",
    ]
    .into_iter()
    .map(|key| {
        let entity = entity(world, key);
        (
            key,
            entity,
            world.get::<NativeCommandBinding>(entity).unwrap().clone(),
        )
    })
    .collect();
    let scripts = world
        .resource::<Widgets>()
        .chrome
        .entity("scripts")
        .unwrap();
    let tab = entity(world, &format!("tab-{}", fixture.owner().document_id));
    for locale in [Locale::ZhCn, Locale::Es, Locale::De, Locale::En] {
        localization::set_locale(world, locale);
        synchronize(world, &services, &fixture.owner(), 1360., 860.).unwrap();
        for (key, original_entity, original_binding) in &originals {
            let current = entity(world, key);
            assert_eq!(current, *original_entity);
            let binding = world.get::<NativeCommandBinding>(current).unwrap();
            assert_eq!(binding.generation, original_binding.generation);
            assert_eq!(binding.command, original_binding.command);
        }
        for (key, translation) in [
            ("file", "file.menu"),
            ("new", "topbar.newDesign"),
            ("file-item-0", "file.open"),
            ("file-item-4", "file.rename"),
            ("file-item-15", "file.exportDrawingDxf"),
            ("file-item-16", "file.exportDrawingSvg"),
            ("file-item-17", "file.exportDrawingPdf"),
            ("file-item-19", "topbar.settings"),
            ("file-backdrop", "file.closeMenu"),
        ] {
            assert_eq!(
                world
                    .get::<InterfaceControl>(entity(world, key))
                    .unwrap()
                    .label,
                dictionary::translate(locale, translation)
            );
        }
        assert_eq!(
            world.resource::<Widgets>().chrome.entity("scripts"),
            Some(scripts)
        );
        assert_eq!(
            world.get::<InterfaceControl>(scripts).unwrap().label,
            dictionary::translate(locale, "topbar.scripts")
        );
        assert_eq!(world.get::<InterfaceControl>(tab).unwrap().label, name);
        let footer = world
            .resource::<Widgets>()
            .chrome
            .entity("file-footer")
            .unwrap();
        assert_eq!(
            world.get::<Text>(footer).unwrap().0,
            dictionary::translate(locale, "file.copyHint")
        );
    }
    assert_eq!(
        fixture.engine.engine_call("project_export_model", ""),
        model
    );
}

#[test]
fn language_repaint_updates_dialog_text_and_preserves_uncommitted_native_rename_buffer() {
    let _lock = crate::session_bridge::tests::TEST_LOCK.lock().unwrap();
    let fixture = Fixture::new();
    let saved_name = "Settings — material 零件";
    fixture.rename(&fixture.owner(), saved_name).unwrap();
    let model = fixture.engine.engine_call("project_export_model", "");
    let (mut app, services, handle) = panel(&fixture);
    execute(
        app.world_mut(),
        &handle,
        &services,
        &fixture.owner(),
        FileCommand::Rename,
    )
    .unwrap();
    synchronize(app.world_mut(), &services, &fixture.owner(), 1360., 860.).unwrap();
    app.world_mut().run_schedule(Update);
    let field = entity(app.world(), "rename-value");
    let binding = app
        .world()
        .get::<NativeCommandBinding>(field)
        .unwrap()
        .clone();
    let draft = "Uncommitted — Café 新名字";
    app.world_mut()
        .get_mut::<EditableText>(field)
        .unwrap()
        .editor
        .set_text(draft);
    for locale in [Locale::ZhCn, Locale::De, Locale::En] {
        localization::set_locale(app.world_mut(), locale);
        synchronize(app.world_mut(), &services, &fixture.owner(), 1360., 860.).unwrap();
        app.world_mut().run_schedule(Update);
        let world = app.world();
        assert_eq!(entity(world, "rename-value"), field);
        assert_eq!(world.get::<EditableText>(field).unwrap().value(), draft);
        let current = world.get::<NativeCommandBinding>(field).unwrap();
        assert_eq!(current.generation, binding.generation);
        assert_eq!(current.command, binding.command);
        let control = world.get::<InterfaceControl>(field).unwrap();
        assert_eq!(
            control.label,
            dictionary::translate(locale, "file.renamePrompt")
        );
        assert!(matches!(&control.field, Field::Text { value, .. } if value == saved_name));
        let title = dictionary::translate(locale, "file.rename");
        assert!(world
            .resource::<Widgets>()
            .decoration
            .iter()
            .any(|entity| world
                .get::<Text>(*entity)
                .is_some_and(|text| text.0 == title)));
        assert_eq!(
            world
                .get::<InterfaceControl>(entity(world, "cancel-file"))
                .unwrap()
                .label,
            dictionary::translate(locale, "file.cancel")
        );
    }
    assert_eq!(
        fixture.engine.engine_call("project_export_model", ""),
        model
    );
}
