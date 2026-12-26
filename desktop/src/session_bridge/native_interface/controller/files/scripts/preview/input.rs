use super::*;
use bevy::input::{keyboard::Key, ButtonState};

pub(super) struct Drag {
    owner: DocumentContext,
    start: Vec2,
    yaw: f32,
    pitch: f32,
    moved: bool,
}

pub(crate) fn input(
    world: &mut World,
    handle: &NativeInterfaceHandle,
    event: &NativeHostInput,
) -> Result<bool, String> {
    if !world.get_resource::<Files>().is_some_and(|files| {
        (files.scripts || files.script.preview.contextual()) && files.script.preview.open
    }) {
        return Ok(false);
    }
    if directory::scroll(world, handle, event) || feature::help_input(world, handle, event)? {
        return Ok(true);
    }
    if let WindowEvent::KeyboardInput(key) = &event.event {
        if key.state == ButtonState::Pressed
            && matches!(key.logical_key, Key::Escape | Key::PageUp | Key::PageDown)
            && !event.modifiers.ctrl
            && !event.modifiers.meta
            && !event.modifiers.alt
            && !event.modifiers.shift
            && handle.focused_key().is_some_and(|key| {
                world
                    .get::<NativeCommandBinding>(Entity::from_bits(key.0))
                    .is_some_and(|binding| {
                        matches!(
                            binding.command,
                            NativeCommand::File(
                                FileCommand::ScriptPreview(_) | FileCommand::OpenPractice(..)
                            )
                        )
                    })
            })
            && handle
                .presented_pointer_context()
                .is_some_and(|(owner, modal_empty, _)| {
                    modal_empty && event.context.as_ref() == Some(&owner)
                })
        {
            if key.logical_key != Key::Escape {
                return Ok(directory::page_key(
                    world,
                    handle,
                    key.logical_key == Key::PageDown,
                ));
            }
            crate::native_viewport::winit_host::cancel_native_pointer(world, handle);
            let preview = &world.resource::<Files>().script.preview;
            let action = if let Some(view) = preview.workbook.filter(|_| preview.index_open) {
                Action::Workshop(match view {
                    workshop::View::Sheet(_) if preview.directory.open => workshop::Choice::Guides,
                    workshop::View::Sheet(index) => workshop::Choice::Contents(index),
                    workshop::View::Detail(index, _) => workshop::Choice::Sheet(index),
                    workshop::View::Contents(_) => workshop::escape_contents(world),
                })
            } else if preview.index_open && preview.directory.open {
                Action::Directory(preview.directory.escape())
            } else if preview.index_open {
                Action::Close
            } else if !preview.steps_open
                && !preview.help
                && preview.directory.open
                && matches!(
                    preview.history.peek(),
                    Some(navigation::Location::Index { .. })
                )
            {
                Action::Back
            } else {
                escape_action(preview.steps_open, preview.help)
            };
            command(world, handle, action, &ControlInput::Click)?;
            return Ok(true);
        }
        let preview_focused = handle.focused_key().is_some_and(|key| {
            world
                .get::<NativeCommandBinding>(Entity::from_bits(key.0))
                .is_some_and(|binding| {
                    binding.command
                        == NativeCommand::File(FileCommand::ScriptPreview(Action::Model))
                })
        });
        if preview_focused
            && key.state == ButtonState::Pressed
            && !event.modifiers.ctrl
            && !event.modifiers.meta
            && !event.modifiers.alt
            && !event.modifiers.shift
            && handle
                .presented_pointer_context()
                .is_some_and(|(owner, modal_empty, _)| {
                    modal_empty && event.context.as_ref() == Some(&owner)
                })
        {
            let action = match key.logical_key {
                Key::ArrowLeft => Some(Action::Left),
                Key::ArrowRight => Some(Action::Right),
                Key::ArrowUp => Some(Action::Up),
                Key::ArrowDown => Some(Action::Down),
                Key::Home => Some(Action::Fit),
                _ => None,
            };
            if let Some(action) = action {
                command(world, handle, action, &ControlInput::Click)?;
                return Ok(true);
            }
        }
    }
    let active = world.resource_mut::<Files>().script.preview.drag.take();
    if let Some(mut drag) = active {
        let cancel = matches!(
            &event.event,
            WindowEvent::WindowFocused(bevy::window::WindowFocused { focused: false, .. })
                | WindowEvent::KeyboardFocusLost(_)
        ) || matches!(&event.event, WindowEvent::KeyboardInput(key) if key.state == ButtonState::Pressed && key.logical_key == Key::Escape);
        if cancel
            || event.context.as_ref() != Some(&drag.owner)
            || handle
                .presented_pointer_context()
                .is_none_or(|(owner, modal_empty, _)| owner != drag.owner || !modal_empty)
        {
            crate::native_viewport::winit_host::cancel_native_pointer(world, handle);
            return Ok(false);
        }
        let release = matches!(&event.event, WindowEvent::MouseButtonInput(input)
            if input.button == MouseButton::Left && input.state == ButtonState::Released);
        if !release
            && !matches!(
                event.event,
                WindowEvent::CursorMoved(_) | WindowEvent::CursorLeft(_)
            )
        {
            world.resource_mut::<Files>().script.preview.drag = Some(drag);
            return Ok(false);
        }
        if let Some(cursor) = event.cursor.filter(|cursor| cursor.is_finite()) {
            let delta = cursor - drag.start;
            if !drag.moved && delta.length() >= 3. {
                drag.moved = true;
                crate::native_viewport::winit_host::cancel_native_pointer(world, handle);
            }
            if drag.moved {
                world
                    .resource_mut::<Files>()
                    .script
                    .preview
                    .turn(drag.yaw + delta.x * 0.012, drag.pitch + delta.y * 0.012)?;
                handle.request_redraw();
            }
        }
        let moved = drag.moved;
        if !release {
            world.resource_mut::<Files>().script.preview.drag = Some(drag);
        }
        return Ok(moved);
    }
    if !matches!(&event.event, WindowEvent::MouseButtonInput(input)
        if input.button == MouseButton::Left && input.state == ButtonState::Pressed)
        || handle
            .presented_pointer_context()
            .is_none_or(|(_, modal_empty, _)| !modal_empty)
    {
        return Ok(false);
    }
    let Some(cursor) = event.cursor.filter(|cursor| cursor.is_finite()) else {
        return Ok(false);
    };
    let Some(key) = handle.hit_key(cursor.as_dvec2().to_array()) else {
        return Ok(false);
    };
    if !world
        .get::<NativeCommandBinding>(Entity::from_bits(key.0))
        .is_some_and(|binding| {
            binding.command == NativeCommand::File(FileCommand::ScriptPreview(Action::Model))
        })
    {
        return Ok(false);
    }
    let action = handle.resolve_retained(key)?;
    if event.context.as_ref() != Some(&action.context) {
        return Ok(false);
    }
    let preview = &mut world.resource_mut::<Files>().script.preview;
    preview.pause();
    preview.drag = Some(Drag {
        owner: action.context,
        start: cursor,
        yaw: preview.yaw,
        pitch: preview.pitch,
        moved: false,
    });
    handle.request_redraw();
    Ok(false)
}

fn escape_action(steps_open: bool, instructions_open: bool) -> Action {
    if steps_open {
        Action::Steps
    } else if instructions_open {
        Action::Help
    } else {
        Action::Close
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guided_example_escape_collapses_instructions_before_closing() {
        assert_eq!(escape_action(false, true), Action::Help);
        assert_eq!(escape_action(true, true), Action::Steps);
        assert_eq!(escape_action(false, false), Action::Close);
    }

    #[test]
    fn native_script_preview_escape_dismisses_steps_before_closing_lesson() {
        use bevy::input::keyboard::{KeyCode, KeyboardInput};
        let (mut app, handle, entity, _) = interface_shell::tests::fixture();
        initialize(
            app.world_mut(),
            Arc::new(Mutex::new(DocumentWorkspace::default())),
        );
        app.world_mut().resource_mut::<Files>().scripts = true;
        {
            let preview = &mut app.world_mut().resource_mut::<Files>().script.preview;
            preview.open = true;
            preview.steps_open = true;
            preview.lesson = Some(lesson::Id::Fillet);
            preview.retained = Some(
                Retained::new(
                    preview.service.clone(),
                    vec![Frame {
                        caption: "fillet.body".into(),
                        scene: serde_json::from_value(json!({"bodies":[],"errors":[]})).unwrap(),
                        ..default()
                    }],
                )
                .unwrap(),
            );
        }
        bind_command(
            app.world_mut(),
            entity,
            NativeCommand::File(FileCommand::ScriptPreview(Action::Steps)),
        )
        .unwrap();
        app.update();
        assert!(handle.focus_next(false).unwrap());
        let event = NativeHostInput {
            ui_scale: 1.,
            event: WindowEvent::KeyboardInput(KeyboardInput {
                key_code: KeyCode::Escape,
                logical_key: Key::Escape,
                text: None,
                state: ButtonState::Pressed,
                repeat: false,
                window: Entity::PLACEHOLDER,
            }),
            context: handle.presented_context(),
            cursor: None,
            consumed: false,
            modifiers: default(),
            actions: vec![],
        };
        assert!(input(app.world_mut(), &handle, &event).unwrap());
        let preview = &app.world().resource::<Files>().script.preview;
        assert!(preview.open && !preview.steps_open && preview.steps_return_focus);
        assert!(preview.focus_owner.is_some());
        feature::focus_control(app.world_mut(), entity);
        assert_eq!(
            handle.focused_key(),
            Some(limo_cad_interface::ControlKey(entity.to_bits()))
        );
        assert!(app
            .world()
            .resource::<Files>()
            .script
            .preview
            .focus_owner
            .is_none());
        assert!(input(app.world_mut(), &handle, &event).unwrap());
        assert!(!app.world().resource::<Files>().script.preview.open);
    }

    #[test]
    fn native_script_preview_navigation_cancels_drag_before_later_pointer_motion() {
        use interface_shell::{PointerButton, PointerPhase};

        let (mut app, handle, entity, _) = interface_shell::tests::fixture();
        initialize(
            app.world_mut(),
            Arc::new(Mutex::new(DocumentWorkspace::default())),
        );
        {
            let files = &mut app.world_mut().resource_mut::<Files>();
            files.scripts = true;
            files.script.preview.open = true;
        }
        bind_command(
            app.world_mut(),
            entity,
            NativeCommand::File(FileCommand::ScriptPreview(Action::Model)),
        )
        .unwrap();
        app.update();
        let owner = handle.presented_context().unwrap();
        let event = |event, cursor| NativeHostInput {
            ui_scale: 1.,
            event,
            cursor: Some(cursor),
            context: Some(owner.clone()),
            consumed: false,
            modifiers: default(),
            actions: vec![],
        };
        let bounds = handle
            .read_surface(|_, surface| {
                surface
                    .controls
                    .iter()
                    .find(|control| control.key.0 == entity.to_bits())
                    .unwrap()
                    .bounds
            })
            .unwrap();
        let point = Vec2::new(
            (bounds.x + bounds.width / 2.) as f32,
            (bounds.y + bounds.height / 2.) as f32,
        );
        for action in [
            Action::Help,
            Action::Demo,
            Action::Previous,
            Action::Next,
            Action::Replay,
            Action::Stop,
            Action::Fit,
            Action::Left,
            Action::Right,
            Action::Up,
            Action::Down,
            Action::Close,
        ] {
            let pressed = event(
                WindowEvent::MouseButtonInput(bevy::input::mouse::MouseButtonInput {
                    window: Entity::PLACEHOLDER,
                    button: MouseButton::Left,
                    state: ButtonState::Pressed,
                }),
                point,
            );
            input(app.world_mut(), &handle, &pressed).unwrap();
            assert!(handle
                .pointer(
                    PointerPhase::Down,
                    point.as_dvec2().to_array(),
                    PointerButton::Primary
                )
                .unwrap());
            assert!(app
                .world()
                .resource::<Files>()
                .script
                .preview
                .drag
                .is_some());
            command(app.world_mut(), &handle, action, &ControlInput::Click).unwrap();
            assert!(app
                .world()
                .resource::<Files>()
                .script
                .preview
                .drag
                .is_none());
            let preview = &app.world().resource::<Files>().script.preview;
            let camera = (preview.yaw, preview.pitch);
            let moved = point + Vec2::new(20., 10.);
            assert!(!input(
                app.world_mut(),
                &handle,
                &event(
                    WindowEvent::CursorMoved(bevy::window::CursorMoved {
                        window: Entity::PLACEHOLDER,
                        position: moved,
                        delta: None,
                    }),
                    moved,
                ),
            )
            .unwrap());
            let preview = &app.world().resource::<Files>().script.preview;
            assert_eq!((preview.yaw, preview.pitch), camera);
            handle
                .pointer(
                    PointerPhase::Up,
                    point.as_dvec2().to_array(),
                    PointerButton::Primary,
                )
                .unwrap();
            assert!(
                handle.take_actions().unwrap().is_empty(),
                "A canceled drag must not activate its former model control on release"
            );
        }
    }

    #[test]
    fn native_script_preview_drag_obeys_presented_not_pending_modal_without_turning_after_cancel() {
        let (mut app, handle, entity, _) = interface_shell::tests::fixture();
        initialize(
            app.world_mut(),
            Arc::new(Mutex::new(DocumentWorkspace::default())),
        );
        {
            let files = &mut app.world_mut().resource_mut::<Files>();
            files.scripts = true;
            files.script.preview.open = true;
        }
        bind_command(
            app.world_mut(),
            entity,
            NativeCommand::File(FileCommand::ScriptPreview(Action::Model)),
        )
        .unwrap();
        app.update();
        let owner = handle.presented_context().unwrap();
        let bounds = handle
            .read_surface(|_, surface| {
                surface
                    .controls
                    .iter()
                    .find(|control| control.key.0 == entity.to_bits())
                    .unwrap()
                    .bounds
            })
            .unwrap();
        let point = Vec2::new(
            (bounds.x + bounds.width / 2.) as f32,
            (bounds.y + bounds.height / 2.) as f32,
        );
        let event = |event, cursor| NativeHostInput {
            ui_scale: 1.,
            event,
            cursor: Some(cursor),
            context: Some(owner.clone()),
            consumed: false,
            modifiers: default(),
            actions: vec![],
        };
        let press = event(
            WindowEvent::MouseButtonInput(bevy::input::mouse::MouseButtonInput {
                window: Entity::PLACEHOLDER,
                button: MouseButton::Left,
                state: ButtonState::Pressed,
            }),
            point,
        );
        input(app.world_mut(), &handle, &press).unwrap();
        assert!(app
            .world()
            .resource::<Files>()
            .script
            .preview
            .drag
            .is_some());
        let mut modal = handle.frame().unwrap();
        modal.surfaces.push(limo_cad_interface::Surface {
            name: "export-dialog".into(),
            text: None,
        });
        modal.modal_stack.push("export-dialog".into());
        handle.present(modal.clone()).unwrap();
        let movement = |delta| {
            event(
                WindowEvent::CursorMoved(bevy::window::CursorMoved {
                    window: Entity::PLACEHOLDER,
                    position: point + delta,
                    delta: None,
                }),
                point + delta,
            )
        };
        assert!(input(app.world_mut(), &handle, &movement(Vec2::new(20., 10.))).unwrap());
        let turned = (
            app.world().resource::<Files>().script.preview.yaw,
            app.world().resource::<Files>().script.preview.pitch,
        );
        assert!((turned.0 - HOME.0 - 0.24).abs() < 1e-5);
        app.update();
        assert!(!input(app.world_mut(), &handle, &movement(Vec2::new(40., 20.))).unwrap());
        let preview = &app.world().resource::<Files>().script.preview;
        assert!(preview.drag.is_none());
        assert_eq!((preview.yaw, preview.pitch), turned);
        input(app.world_mut(), &handle, &press).unwrap();
        assert!(app
            .world()
            .resource::<Files>()
            .script
            .preview
            .drag
            .is_none());
        modal.modal_stack.clear();
        handle.present(modal).unwrap();
        app.update();
        input(app.world_mut(), &handle, &press).unwrap();
        assert!(app
            .world()
            .resource::<Files>()
            .script
            .preview
            .drag
            .is_some());
    }

    #[test]
    fn native_script_preview_pointer_release_focus_loss_and_owner_change_end_the_drag() {
        let (mut app, handle, entity, _) = interface_shell::tests::fixture();
        initialize(
            app.world_mut(),
            Arc::new(Mutex::new(DocumentWorkspace::default())),
        );
        {
            let files = &mut app.world_mut().resource_mut::<Files>();
            files.scripts = true;
            files.script.preview.open = true;
        }
        bind_command(
            app.world_mut(),
            entity,
            NativeCommand::File(FileCommand::ScriptPreview(Action::Model)),
        )
        .unwrap();
        app.update();
        let frame = handle.frame().unwrap();
        let bounds = handle
            .read_surface(|_, surface| {
                surface
                    .controls
                    .iter()
                    .find(|control| control.key.0 == entity.to_bits())
                    .unwrap()
                    .bounds
            })
            .unwrap();
        let point = Vec2::new(
            (bounds.x + bounds.width / 2.) as f32,
            (bounds.y + bounds.height / 2.) as f32,
        );
        let event = |event, cursor| NativeHostInput {
            ui_scale: 1.,
            event,
            cursor: Some(cursor),
            context: Some(frame.context.clone()),
            consumed: false,
            modifiers: default(),
            actions: vec![],
        };
        let pressed = event(
            WindowEvent::MouseButtonInput(bevy::input::mouse::MouseButtonInput {
                window: Entity::PLACEHOLDER,
                button: MouseButton::Left,
                state: ButtonState::Pressed,
            }),
            point,
        );
        assert!(
            !input(app.world_mut(), &handle, &pressed).unwrap(),
            "The standard adapter must receive the original press for focus"
        );
        assert!(app
            .world()
            .resource::<Files>()
            .script
            .preview
            .drag
            .is_some());
        let moved = point + Vec2::new(20., 10.);
        assert!(input(
            app.world_mut(),
            &handle,
            &event(
                WindowEvent::CursorMoved(bevy::window::CursorMoved {
                    window: Entity::PLACEHOLDER,
                    position: moved,
                    delta: None
                }),
                moved
            )
        )
        .unwrap());
        assert!((app.world().resource::<Files>().script.preview.yaw - HOME.0 - 0.24).abs() < 1e-5);
        assert!(input(
            app.world_mut(),
            &handle,
            &event(
                WindowEvent::MouseButtonInput(bevy::input::mouse::MouseButtonInput {
                    window: Entity::PLACEHOLDER,
                    button: MouseButton::Left,
                    state: ButtonState::Released
                }),
                moved
            )
        )
        .unwrap());
        assert!(app
            .world()
            .resource::<Files>()
            .script
            .preview
            .drag
            .is_none());
        input(app.world_mut(), &handle, &pressed).unwrap();
        input(
            app.world_mut(),
            &handle,
            &event(
                WindowEvent::WindowFocused(bevy::window::WindowFocused {
                    window: Entity::PLACEHOLDER,
                    focused: false,
                }),
                point,
            ),
        )
        .unwrap();
        assert!(app
            .world()
            .resource::<Files>()
            .script
            .preview
            .drag
            .is_none());
        input(app.world_mut(), &handle, &pressed).unwrap();
        let mut stale = event(
            WindowEvent::CursorMoved(bevy::window::CursorMoved {
                window: Entity::PLACEHOLDER,
                position: moved,
                delta: None,
            }),
            moved,
        );
        stale.context.as_mut().unwrap().document_id = "replacement".into();
        input(app.world_mut(), &handle, &stale).unwrap();
        assert!(app
            .world()
            .resource::<Files>()
            .script
            .preview
            .drag
            .is_none());
    }
}
