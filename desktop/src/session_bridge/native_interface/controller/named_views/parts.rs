//! Edit membership in a named-view draft. A checked placement must come
//! from the layout solver, never from the draft's list of requested bodies.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Action {
    Open,
    Back,
    All,
    Only(u64),
    Include(u64, bool),
    Page(usize),
}

pub(super) fn choose(state: &mut State, engine: &AppState, choice: Action) -> Result<(), String> {
    let allowed = match choice {
        Action::Open => state.parts.is_none() && !state.previewing,
        Action::Page(_) => state.parts.is_some(),
        _ => state.parts.is_some() && !state.previewing,
    };
    if !allowed || state.draft.is_none() {
        return Err("Return to the current print layout".into());
    }
    match choice {
        Action::Open => state.parts = Some(0),
        Action::Page(first) => state.parts = Some(first),
        Action::Back => state.parts = None,
        Action::All | Action::Only(_) | Action::Include(..) => {
            let scene = engine.solid_scene_snapshot();
            let ids = scene.bodies.iter().map(|b| b.id.0);
            let view = state.draft.as_mut().ok_or("Create a named view first")?;
            if let Action::Only(id) | Action::Include(id, _) = choice {
                if !ids.clone().any(|v| v == id) {
                    return Err("The parts changed. Check this layout again.".into());
                }
            }
            view.visible_body_ids = ids
                .filter(|&id| match choice {
                    Action::Only(one) => id == one,
                    Action::Include(target, include) => {
                        if id == target {
                            include
                        } else {
                            view.visible_body_ids.contains(&id)
                        }
                    }
                    _ => true,
                })
                .collect();
            state.report = None;
            state.reveal_check = false;
        }
    }
    state.error = None;
    state.generation = state.generation.saturating_add(1);
    Ok(())
}

pub(super) fn paint(
    world: &mut World,
    camera: Entity,
    state: &mut State,
    engine: &AppState,
    [x, y, w, h]: [f32; 4],
) -> Result<(), String> {
    let theme = native_viewport::ui::theme(world);
    let busy = worker::busy(world);
    let preview = state.previewing;
    let locked = presentation_locked(world);
    let scene = engine.solid_scene_snapshot();
    let bodies = &scene.bodies;
    let draft = state.draft.as_ref().ok_or("Create a named view")?;
    let capacity = (((h - 142.) / 54.).floor() as usize).max(1);
    let index = state
        .parts
        .unwrap_or_default()
        .min(bodies.len().saturating_sub(1));
    let first = (index / capacity) * capacity;
    state.parts = Some(first);
    let report = state.report.as_ref();
    let mut counts = std::collections::BTreeMap::<u64, (usize, usize)>::new();
    if let Some(items) = report.and_then(|r| r["instances"].as_array()) {
        for item in items {
            if let Some(body) = item["body_id"].as_u64() {
                let (yes, total) = counts.entry(body).or_default();
                *total += 1;
                *yes += usize::from(item["included"] == true);
            }
        }
    }
    let status = if let Some(error) = &state.error {
        error.clone()
    } else if let Some(r) = report {
        format!(
            "Checked   ·   {} included   ·   {} excluded",
            r["printable_instances"], r["excluded_instances"]
        )
    } else {
        "Draft   ·   Choose bodies, then check copies".to_string()
    };
    let generation = state.generation;
    let widgets = &mut state.widgets;
    let z = 50;
    let mut press = |world: &mut World,
                     key: &str,
                     label: &str,
                     caption: &str,
                     command: NativeCommand,
                     [dx, dy, bw]: [f32; 3],
                     disabled: bool|
     -> Result<(), String> {
        let mut control = InterfaceControl::button("document/views", label);
        control.disabled = busy || disabled;
        let button = widgets.button(
            world,
            camera,
            key,
            control,
            Some(caption),
            command,
            Node {
                border: UiRect::all(px(1.)),
                border_radius: BorderRadius::all(px(5.)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..chrome::rect(x + dx, y + dy, bw, 28.)
            },
            None,
            z,
        )?;
        interface_shell::caption_size(world, button, 12.);
        Ok(())
    };
    let parts = |choice| NativeCommand::NamedView(generation, Command::Parts(choice));
    press(
        world,
        "parts-back",
        "Back to print layout",
        "← Layout",
        parts(Action::Back),
        [10., 7., 86.],
        preview,
    )?;
    press(
        world,
        "parts-help",
        "Print layout parts help",
        "Help",
        NativeCommand::File(files::FileCommand::ScriptPreview(
            files::TutorPreviewAction::panel_help("print_parts"),
        )),
        [w - 65., 7., 55.],
        false,
    )?;
    let bw = (w - 32.) / 3.;
    press(
        world,
        "parts-all",
        "Include all bodies",
        "Include all",
        parts(Action::All),
        [10., 66., bw],
        bodies.is_empty() || preview,
    )?;
    press(
        world,
        "parts-check",
        "Check print layout",
        "Check layout",
        NativeCommand::NamedView(generation, Command::Check),
        [16. + bw, 66., bw],
        preview,
    )?;
    press(
        world,
        "parts-preview",
        if preview {
            "Restore view from parts preview"
        } else {
            "Preview layout parts"
        },
        if preview { "Back to view" } else { "Preview" },
        NativeCommand::NamedView(
            generation,
            if preview {
                Command::Back
            } else {
                Command::Preview
            },
        ),
        [22. + 2. * bw, 66., bw],
        locked,
    )?;
    let stop = (first + capacity).min(bodies.len());
    let footer = h - 36.;
    if bodies.len() > capacity {
        press(
            world,
            "parts-prev",
            "Previous layout parts",
            "Previous",
            parts(Action::Page(first.saturating_sub(capacity))),
            [10., footer, 78.],
            first == 0,
        )?;
        press(
            world,
            "parts-next",
            "Next layout parts",
            "Next",
            parts(Action::Page(stop)),
            [w - 88., footer, 78.],
            stop == bodies.len(),
        )?;
    }
    let mut labels = Vec::new();
    for (i, body) in bodies[first..stop].iter().enumerate() {
        let top = 100. + 54. * i as f32;
        let id = body.id.0;
        let included = draft.visible_body_ids.contains(&id);
        let change = if included { "Exclude" } else { "Include" };
        let name = format!("B{id} · {}", body.name);
        let caption = if name.chars().count() > 22 {
            format!("{}…", name.chars().take(21).collect::<String>())
        } else {
            name.clone()
        };
        let detail = if let Some((yes, total)) = counts.get(&id) {
            format!("{yes} of {total} included")
        } else if report.is_some() {
            "No checked copies".to_string()
        } else if included {
            "Chosen · all copies".to_string()
        } else {
            "Left out".to_string()
        };
        press(
            world,
            &format!("parts-switch-{id}"),
            &format!("{change} all copies of {name} · {detail}"),
            change,
            parts(Action::Include(id, !included)),
            [w - 145., top + 8., 73.],
            preview,
        )?;
        press(
            world,
            &format!("parts-only-{id}"),
            &format!("Only {name} in print layout"),
            "Only",
            parts(Action::Only(id)),
            [w - 66., top + 8., 56.],
            preview,
        )?;
        labels.push((top, id, caption, detail));
    }
    widgets.text(
        world,
        camera,
        "parts-title",
        chrome::rect(x + 103., y + 11., w - 176., 22.),
        if preview {
            "Draft preview"
        } else {
            "Layout parts"
        },
        14.,
        z,
    );
    widgets.text(
        world,
        camera,
        "parts-status",
        chrome::rect(x + 11., y + 38., w - 22., 27.),
        &status,
        12.,
        z,
    );
    for (top, id, caption, detail) in labels {
        widgets.panel(
            world,
            camera,
            &format!("parts-div-{id}"),
            chrome::rect(x + 10., y + top, w - 20., 1.),
            theme.edge,
            z,
        );
        widgets.text(
            world,
            camera,
            &format!("parts-label-{id}"),
            chrome::rect(x + 12., y + top + 4., w - 163., 23.),
            &caption,
            13.,
            z,
        );
        widgets.text(
            world,
            camera,
            &format!("parts-count-{id}"),
            chrome::rect(x + 12., y + top + 26., w - 163., 21.),
            &detail,
            12.,
            z,
        );
    }
    let (pad, message) = if bodies.len() > capacity {
        (95., format!("{}–{} of {}", first + 1, stop, bodies.len()))
    } else if preview {
        (12., "Back to view restores the assembly.".into())
    } else if report.is_some() {
        (12., "Preview the parts. Layout shows warnings.".into())
    } else {
        (12., "Only keeps all copies of one body.".into())
    };
    widgets.text(
        world,
        camera,
        "parts-foot",
        chrome::rect(x + pad, y + footer + 3., w - 2. * pad, 29.),
        &message,
        11.,
        z,
    );
    Ok(())
}
