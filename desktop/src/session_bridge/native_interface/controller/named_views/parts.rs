//! Edit membership in a named-view draft. A checked placement must come
//! from the layout solver, never from the draft's list of requested bodies.
use super::*;

#[derive(Clone, Copy, Default)]
pub(super) struct Page {
    first: usize,
    copies: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Target {
    body: u64,
    occurrence: Option<u64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Action {
    Open,
    Back,
    All,
    Only(Target),
    Include(Target, bool),
    Copies(bool),
    Page(usize),
}

// A body row requests all copies. An individual row locks in the exact
// placements chosen, even if the model later gains another occurrence.
fn set_membership(
    view: &mut NamedViewConfigurationDto,
    target: Target,
    include: bool,
    only: bool,
    poses: &[limo_cad_sketch::InstanceBodyPoseDto],
) -> Result<(), String> {
    let id = target.body;
    let matching = poses
        .iter()
        .filter(|pose| pose.body_id.0 == id)
        .map(|pose| pose.occurrence_id.0);
    let selected = if let Some(copy) = target.occurrence {
        if !matching.clone().any(|v| v == copy) {
            return Err("That copy changed. Reopen Parts.".into());
        }
        let mut selected: Vec<_> = matching
            .filter(|&candidate| {
                if candidate == copy {
                    include
                } else {
                    !only
                        && view.visible_body_ids.contains(&id)
                        && view.includes_copy(id, candidate)
                }
            })
            .collect();
        selected.sort_unstable();
        Some(selected)
    } else {
        None
    };
    if only {
        view.visible_body_ids.clear();
        view.copy_selections.clear();
    }
    view.visible_body_ids.retain(|&body| body != id);
    view.copy_selections.retain(|order| order.body_id != id);
    if let Some(occurrence_ids) = selected {
        if !occurrence_ids.is_empty() {
            view.visible_body_ids.push(id);
            view.copy_selections
                .push(limo_cad_sketch::ViewCopySelectionDto {
                    body_id: id,
                    occurrence_ids,
                });
            view.copy_selections.sort_by_key(|order| order.body_id);
        }
    } else if include {
        view.visible_body_ids.push(id);
    }
    view.visible_body_ids.sort_unstable();
    Ok(())
}

pub(super) fn choose(state: &mut State, engine: &AppState, choice: Action) -> Result<(), String> {
    let allowed = match choice {
        Action::Open => state.parts.is_none() && !state.previewing,
        Action::Page(_) | Action::Copies(_) => state.parts.is_some(),
        _ => state.parts.is_some() && !state.previewing,
    };
    if !allowed || state.draft.is_none() {
        return Err("Return to the current print layout".into());
    }
    match choice {
        Action::Open => state.parts = Some(Page::default()),
        Action::Page(first) => {
            state.parts = Some(Page {
                first,
                ..state.parts.unwrap_or_default()
            })
        }
        Action::Copies(copies) => state.parts = Some(Page { first: 0, copies }),
        Action::Back => state.parts = None,
        Action::All | Action::Only(_) | Action::Include(..) => {
            let frame = engine.viewport_frame();
            let mut ids = frame.document.scene.bodies.iter().map(|b| b.id.0);
            let view = state.draft.as_mut().ok_or("Create a named view first")?;
            if let Action::Only(target) | Action::Include(target, _) = choice {
                if !ids.any(|id| id == target.body)
                    || target.occurrence.is_some() != state.parts.is_some_and(|p| p.copies)
                {
                    return Err("The parts changed. Check this layout again.".into());
                }
                set_membership(
                    view,
                    target,
                    !matches!(choice, Action::Include(_, false)),
                    matches!(choice, Action::Only(_)),
                    &frame.instance_body_poses,
                )?;
            } else {
                view.visible_body_ids = ids.collect();
                view.copy_selections.clear();
            }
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
    let frame = engine.viewport_frame();
    let bodies = &frame.document.scene.bodies;
    let draft = state.draft.as_ref().ok_or("Create a named view")?;
    let page = state.parts.unwrap_or_default();
    let copies = page.copies;
    let mut placements = std::collections::BTreeMap::<u64, Vec<u64>>::new();
    for pose in frame.instance_body_poses.iter() {
        placements
            .entry(pose.body_id.0)
            .or_default()
            .push(pose.occurrence_id.0);
    }
    let can_switch =
        copies || !draft.copy_selections.is_empty() || placements.values().any(|ids| ids.len() > 1);
    let mut rows = Vec::new();
    for body in bodies {
        if copies {
            if let Some(ids) = placements.get_mut(&body.id.0) {
                ids.sort_unstable();
                rows.extend(ids.iter().map(|&id| (body, Some(id))));
            }
        } else {
            rows.push((body, None));
        }
    }
    let capacity = (((h - 142.) / 54.).floor() as usize).max(1);
    let first = (page.first.min(rows.len().saturating_sub(1)) / capacity) * capacity;
    state.parts = Some(Page { first, copies });
    let report = state.report.as_ref();
    let mut counts = std::collections::BTreeMap::<u64, (usize, usize)>::new();
    let mut checked = std::collections::BTreeMap::new();
    let mut spans = std::collections::BTreeMap::new();
    if let Some(items) = report.and_then(|r| r["instances"].as_array()) {
        for item in items {
            if let (Some(body), Some(copy)) =
                (item["body_id"].as_u64(), item["occurrence_id"].as_u64())
            {
                let (yes, total) = counts.entry(body).or_default();
                *total += 1;
                let included = item["included"] == true;
                *yes += usize::from(included);
                checked.insert((body, copy), included);
                if preview && copies && included && item["mesh_bounds_mm"].is_array() {
                    spans.insert((body, copy), item);
                }
            }
        }
    }
    let status = if let Some(error) = &state.error {
        error.clone()
    } else if let Some(r) = report {
        format!(
            "{}   ·   {} included   ·   {} excluded",
            if preview { "Preview" } else { "Checked" },
            r["printable_instances"],
            r["excluded_instances"]
        )
    } else if preview {
        "Preview   ·   No layout check".to_string()
    } else if copies {
        "Draft   ·   Pick copies, then check".to_string()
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
    if can_switch {
        press(
            world,
            "parts-mode",
            if copies {
                "Show totals by body"
            } else {
                "Choose individual copies"
            },
            if copies { "By body" } else { "Pick copies" },
            parts(Action::Copies(!copies)),
            [102., 7., w - 173.],
            false,
        )?;
    }
    let bw = (w - 32.) / 3.;
    let show_spans = !spans.is_empty();
    if !show_spans {
        press(
            world,
            "parts-all",
            "Include all bodies",
            "Include all",
            parts(Action::All),
            [10., 66., bw],
            rows.is_empty() || preview,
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
    }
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
    let stop = (first + capacity).min(rows.len());
    let footer = h - 36.;
    if rows.len() > capacity {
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
            stop == rows.len(),
        )?;
    }
    let mut labels = Vec::new();
    for (i, &(body, occurrence)) in rows[first..stop].iter().enumerate() {
        let top = 100. + 54. * i as f32;
        let id = body.id.0;
        let target = Target {
            body: id,
            occurrence,
        };
        let key = match occurrence {
            Some(n) => format!("{id}-{n}"),
            None => id.to_string(),
        };
        let included = draft.visible_body_ids.contains(&id)
            && occurrence.is_none_or(|copy| draft.includes_copy(id, copy));
        let change = if included { "Exclude" } else { "Include" };
        let name = match occurrence {
            Some(n) => format!("B{id} · Copy {n}"),
            None => format!("B{id} · {}", body.name),
        };
        let caption = if name.chars().count() > 22 {
            format!("{}…", name.chars().take(21).collect::<String>())
        } else {
            name.clone()
        };
        let detail = if let Some(copy) = occurrence {
            match checked.get(&(id, copy)) {
                Some(true) => "Included",
                Some(false) if included => "Chosen · hidden",
                Some(false) => "Excluded",
                None if report.is_some() => "No checked copy",
                None if included => "Chosen",
                None => "Left out",
            }
            .to_string()
        } else if let Some((yes, total)) = counts.get(&id) {
            format!("{yes} of {total} included")
        } else if report.is_some() {
            "No checked copies".to_string()
        } else if !included {
            "Left out".to_string()
        } else if let Some(order) = draft
            .copy_selections
            .iter()
            .find(|order| order.body_id == id)
        {
            format!("{} chosen", order.occurrence_ids.len())
        } else {
            "Chosen · all copies".to_string()
        };
        if show_spans {
            let extent = occurrence
                .and_then(|copy| spans.get(&(id, copy)))
                .and_then(|row| mesh_spans(row));
            labels.push((top, key, caption, detail, extent));
            continue;
        }
        let scope = if copies { "" } else { "all copies of " };
        press(
            world,
            &format!("parts-switch-{key}"),
            &format!("{change} {scope}{name} · {detail}"),
            change,
            parts(Action::Include(target, !included)),
            [w - 145., top + 8., 73.],
            preview,
        )?;
        press(
            world,
            &format!("parts-only-{key}"),
            &format!("Only {name} in print layout"),
            "Only",
            parts(Action::Only(target)),
            [w - 66., top + 8., 56.],
            preview,
        )?;
        labels.push((top, key, caption, detail, None));
    }
    if !can_switch {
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
    }
    widgets.text(
        world,
        camera,
        "parts-status",
        chrome::rect(x + 11., y + 38., w - 22., 27.),
        &status,
        12.,
        z,
    );
    if show_spans {
        widgets.text(
            world,
            camera,
            "parts-bound-title",
            chrome::rect(x + 11., y + 71., 2. * bw, 26.),
            "Mesh bounds  ·  mm",
            13.,
            z,
        );
    }
    for (top, id, caption, detail, extent) in labels {
        if let Some(limits) = extent {
            for (i, (axis, [lo, hi])) in ["X", "Y", "Z"].into_iter().zip(limits).enumerate() {
                let s = format!("{axis}   {lo} to {hi}");
                let size = if s.len() > 23 { 10. } else { 12. };
                widgets.text(
                    world,
                    camera,
                    &format!("parts-bound-{id}-{axis}"),
                    chrome::rect(
                        x + w * 0.42,
                        y + top + 2. + i as f32 * 16.,
                        w * 0.58 - 8.,
                        17.,
                    ),
                    &s,
                    size,
                    z,
                );
            }
        }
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
            chrome::rect(
                x + 12.,
                y + top + 4.,
                if show_spans { w * 0.42 - 15. } else { w - 163. },
                23.,
            ),
            &caption,
            13.,
            z,
        );
        widgets.text(
            world,
            camera,
            &format!("parts-count-{id}"),
            chrome::rect(
                x + 12.,
                y + top + 26.,
                if show_spans { w * 0.42 - 15. } else { w - 163. },
                21.,
            ),
            &detail,
            12.,
            z,
        );
    }
    let (pad, message) = if rows.len() > capacity {
        (95., format!("{}–{} of {}", first + 1, stop, rows.len()))
    } else if preview {
        (12., "Back to view restores the assembly.".into())
    } else if copies {
        (12., "Only keeps one copy. Check, then preview.".into())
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
