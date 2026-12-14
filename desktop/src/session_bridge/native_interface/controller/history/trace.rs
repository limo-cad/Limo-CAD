//! Inspect the engine's ordering constraints without editing or rolling back.
//! Only the explicit "Find step" action moves the selection in Design History.
use super::*;
use limo_cad_core::{BodyId, FeatureId, FeatureStatus};
use limo_cad_sketch::{HistoryLinks, HistorySetting};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Action {
    Open(u64),
    Follow(u64),
    Page(bool),
    Back,
    Find,
}

pub(super) struct Trace {
    links: HistoryLinks,
    cursor: FeatureId,
    page: usize,
    trail: Vec<(FeatureId, usize)>,
    body: bool,
}

fn snapshot(
    engine: &AppState,
    bridge: &SessionBridgeState,
    receipt: &DocumentReceipt,
) -> Result<HistoryLinks, String> {
    bridge.with_native_document_receipt(engine, &receipt.owner, |current| {
        if current != receipt.revision {
            return Err("The design changed. Choose a feature again.".into());
        }
        Ok(engine.history_links())
    })
}

fn open(
    world: &mut World,
    receipt: DocumentReceipt,
    links: HistoryLinks,
    cursor: FeatureId,
    body: bool,
) -> Result<Value, String> {
    let mut state = world
        .get_resource_mut::<History>()
        .ok_or("Wait for Design History")?;
    let (_, tree) = state
        .snapshot
        .as_ref()
        .filter(|(source, _)| *source == receipt)
        .ok_or("Design History is refreshing")?;
    feature(tree, cursor.0)?;
    state.menu = Some(Target {
        receipt,
        id: cursor.0,
        anchor: [0., 0.],
    });
    state.trace = Some(Trace {
        links,
        cursor,
        page: 0,
        trail: Vec::new(),
        body,
    });
    state.error = None;
    Ok(json!({"inspecting_feature":cursor.0}))
}

pub(in super::super) fn body_history(
    world: &mut World,
    engine: &AppState,
    bridge: &SessionBridgeState,
    receipt: DocumentReceipt,
    body: u64,
) -> Result<Value, String> {
    let links = snapshot(engine, bridge, &receipt)?;
    let Some(&cursor) = links.last_active_writer.get(&BodyId(body)) else {
        return Ok(
            json!({"status_message":"No active history step was found for this body. Inspect the build cursor and failed steps in Design History."}),
        );
    };
    open(world, receipt, links, cursor, true)
}

fn relation(links: &HistoryLinks, cursor: FeatureId, other: FeatureId) -> Option<&'static str> {
    if links
        .inputs
        .get(&cursor)
        .is_some_and(|set| set.contains(&other))
    {
        Some("Needs")
    } else if links
        .inputs
        .get(&other)
        .is_some_and(|set| set.contains(&cursor))
    {
        Some("Used by")
    } else {
        None
    }
}

pub(super) fn act(
    world: &mut World,
    engine: &AppState,
    bridge: &SessionBridgeState,
    receipt: DocumentReceipt,
    action: Action,
) -> Result<Value, String> {
    if let Action::Open(id) = action {
        let links = snapshot(engine, bridge, &receipt)?;
        return open(world, receipt, links, FeatureId(id), false);
    }
    let mut state = world.resource_mut::<History>();
    let History {
        trace,
        snapshot,
        selected,
        scroll,
        ..
    } = &mut *state;
    let trace = trace.as_mut().ok_or("Open Trace dependencies again")?;
    let (_, tree) = snapshot
        .as_ref()
        .filter(|(source, _)| *source == receipt)
        .ok_or("Design History is refreshing")?;
    match action {
        Action::Open(_) => unreachable!(),
        Action::Follow(id) => {
            let next = FeatureId(id);
            relation(&trace.links, trace.cursor, next).ok_or("Choose a linked history step")?;
            feature(tree, id)?;
            if let Some(index) = trace.trail.iter().position(|(node, _)| *node == next) {
                trace.page = trace.trail[index].1;
                trace.trail.truncate(index);
            } else {
                trace.trail.push((trace.cursor, trace.page));
                trace.page = 0;
            }
            trace.cursor = next;
        }
        Action::Page(next) => {
            trace.page = if next {
                trace.page.saturating_add(1)
            } else {
                trace.page.saturating_sub(1)
            };
        }
        Action::Back => {
            (trace.cursor, trace.page) = trace.trail.pop().ok_or("Already at the first step")?;
        }
        Action::Find => {
            let index = tree
                .features
                .iter()
                .position(|f| f.id == trace.cursor)
                .ok_or("The step is no longer present")?;
            *selected = Some(trace.cursor.0);
            *scroll = index;
            escape(world);
            return Ok(json!({"history_step":index+1}));
        }
    }
    Ok(json!({"inspecting_feature":trace.cursor.0}))
}

fn status(tree: &FeatureTree, index: usize) -> &'static str {
    let step = &tree.features[index];
    if index >= tree.rollback_index {
        "rolled back"
    } else if step.suppressed {
        "suppressed"
    } else if matches!(step.status, FeatureStatus::Error { .. }) {
        "failed"
    } else {
        "active"
    }
}

fn short(name: &str, limit: usize) -> String {
    let one_line = name.split_whitespace().collect::<Vec<_>>().join(" ");
    if one_line.chars().count() <= limit {
        one_line
    } else {
        format!("{}…", one_line.chars().take(limit - 1).collect::<String>())
    }
}

fn setting_text(setting: HistorySetting) -> String {
    use limo_cad_solid::{ExtrudeExtent, ExtrudeOperation, HoleExtent};
    let value = match setting {
        HistorySetting::Sketch {
            entities,
            constraints,
        } => format!("Entities {entities} · Constraints {constraints}"),
        HistorySetting::Hole {
            diameter,
            extent,
            saved_start,
            ..
        } => {
            let mut value = match extent {
                HoleExtent::ThroughAll => format!("Ø{diameter} mm · Through all"),
                HoleExtent::Distance { depth } => format!("Ø{diameter} mm · Depth {depth} mm"),
            };
            if let Some(start) = saved_start.and_then(|(origin, direction)| {
                crate::native_forms::SolidForm::hole_start_text(origin, direction)
            }) {
                value.push_str(&format!("\nSaved start · {start}"));
            }
            value
        }
        HistorySetting::Extrude(operation, extent) => {
            let op = match operation {
                ExtrudeOperation::NewBody => "New body",
                ExtrudeOperation::Join => "Join",
                ExtrudeOperation::Cut => "Cut",
                ExtrudeOperation::Intersect => "Intersect",
            };
            let length = match extent {
                ExtrudeExtent::Distance { distance } => format!("{distance} mm"),
                ExtrudeExtent::TwoSides {
                    distance,
                    second_distance,
                } => format!("Two sides · {distance} and {second_distance} mm"),
                ExtrudeExtent::Symmetric { distance } => format!("Symmetric {distance} mm"),
                ExtrudeExtent::ThroughAll => "Through all".into(),
                ExtrudeExtent::ToFace { .. } => "To face".into(),
            };
            format!("{op} · {length}")
        }
        HistorySetting::Revolve { degrees } => format!("Turn {degrees}°"),
        HistorySetting::Fillet { radius } => format!("Radius {radius} mm"),
        HistorySetting::Chamfer { distance } => format!("Distance {distance} mm"),
    };
    format!("Setting · {value}")
}

pub(super) fn paint(
    world: &mut World,
    camera: Entity,
    state: &mut History,
    tree: &FeatureTree,
    width: f32,
    height: f32,
) -> Result<(), String> {
    let trace = state.trace.as_mut().ok_or("Open a trace first")?;
    let i = tree
        .features
        .iter()
        .position(|f| f.id == trace.cursor)
        .ok_or("Feature changed")?;
    let focus = &tree.features[i];
    let linked = tree
        .features
        .iter()
        .enumerate()
        .filter_map(|(j, f)| relation(&trace.links, focus.id, f.id).map(|kind| (j, f, kind)))
        .collect::<Vec<_>>();
    let inputs = linked
        .iter()
        .filter(|(_, _, kind)| *kind == "Needs")
        .count();
    let users = linked.len() - inputs;
    // Use the Browser side so the part and build marker remain visible together.
    let w = (width * 0.40).clamp(312., 388.).min(width - 16.);
    let x = 8.;
    let setting = trace
        .links
        .settings
        .get(&focus.id)
        .copied()
        .map(setting_text);
    let insertion = measure::depth_in_view(world).filter(|_| trace.body);
    let from_depth = insertion.is_some();
    let comparison = insertion.as_ref().map(|r| {
        let end = if r.floor { "Floor" } else { "Exit" };
        format!("{end} at {} mm   ·   Goal {} mm", r.end, r.wanted)
    });
    let settings_h = setting.as_ref().map_or(0., |line| {
        if line.contains('\n') || line.chars().count() > 38 {
            36.
        } else {
            21.
        }
    });
    let extra = settings_h
        + comparison
            .as_ref()
            .map_or(0., |s| if s.chars().count() > 37 { 36. } else { 21. });
    let rows = ((height - 258. - extra) / 32.).clamp(1., 5.) as usize;
    let pages = linked.len().div_ceil(rows).max(1);
    trace.page = trace.page.min(pages - 1);
    let h = 164. + extra + 32. * linked.len().min(rows) as f32 + if pages > 1 { 32. } else { 0. };
    let y = (height - h - 54.).max(4.);
    let widgets = &mut state.widgets;
    let theme = native_viewport::ui::theme(world);
    let scope = "history-menu";
    widgets.backdrop(
        (world, camera),
        "history-backdrop",
        scope,
        NativeCommand::History(HistoryCommand::Cancel),
        rect(0., 0., width, height),
        59,
    )?;
    let mut bounds = rect(x, y, w, h);
    bounds.border = UiRect::all(px(1.));
    widgets.panel(
        world,
        camera,
        "trace-panel",
        bounds,
        theme.panel.with_alpha(1.),
        60,
    );
    let source = if trace.body && trace.trail.is_empty() {
        "Last on body · step"
    } else {
        "Step"
    };
    let caption = format!(
        "{source} {} · {}",
        i + 1,
        short(
            &focus.name,
            if trace.body && trace.trail.is_empty() {
                13
            } else {
                22
            }
        )
    );
    widgets.text(
        world,
        camera,
        "trace-name",
        rect(x + 14., y + 10., w - 28., 22.),
        &caption,
        14.,
        61,
    );
    let summary = format!(
        "{:?} · {}    Needs {inputs}    Used by {users}",
        focus.kind,
        status(tree, i)
    );
    widgets.text(
        world,
        camera,
        "trace-count",
        rect(x + 14., y + 34., w - 28., 18.),
        &summary,
        12.,
        61,
    );
    if let Some(setting) = &setting {
        widgets.text(
            world,
            camera,
            "trace-setting",
            rect(x + 14., y + 55., w - 28., settings_h),
            setting,
            12.,
            61,
        );
    }
    if let Some(line) = &comparison {
        widgets.colored_text(
            world,
            camera,
            "trace-goal",
            rect(x + 14., y + 55. + settings_h, w - 28., extra - settings_h),
            line,
            12.,
            61,
            theme.ink,
        );
    }
    let floor = insertion.as_ref().is_some_and(|r| r.floor);
    let note = if i >= tree.rollback_index {
        "This step is past the marker. Find it, then roll forward before deciding whether to replace it."
    } else if focus.suppressed {
        "This step is skipped. Its saved links can still constrain the order."
    } else if matches!(focus.status, FeatureStatus::Error { .. }) {
        "Follow Needs. Check the earliest failed or missing input before changing the later steps."
    } else if floor
        && matches!(
            trace.links.settings.get(&focus.id),
            Some(HistorySetting::Hole {
                extent: limo_cad_solid::HoleExtent::ThroughAll,
                ..
            })
        )
    {
        "Through all cuts from a start in one direction. Is material behind it? Check the rim and follow Needs."
    } else if floor && focus.kind == FeatureKind::Extrude && !trace.trail.is_empty() {
        "Did the solid grow past the start of the cut? Compare that start with the face before editing."
    } else if linked.is_empty() {
        "No direct order links found. This alone cannot establish that moving or deleting the step is safe."
    } else if inputs == 0 {
        "Which step would you check after an edit here? Follow Used by to see what takes this step as an input."
    } else if focus.kind == FeatureKind::Hole {
        "Does the hole reach the far side? Check both ends. Follow Needs to see what made the solid."
    } else if focus.kind == FeatureKind::Extrude {
        "Which size comes from the sketch? Follow Needs for the profile. Use Edit to inspect the extent."
    } else {
        "Follow Needs to see which inputs come first. Used by shows what to check after a change."
    };
    widgets.text(
        world,
        camera,
        "trace-note",
        rect(x + 14., y + 57. + extra, w - 28., 54.),
        note,
        12.,
        61,
    );
    let mut top = y + 115. + extra;
    let locked = idle(world).is_err();
    let mut button = |key: &str,
                      label: &str,
                      caption: &str,
                      cmd: HistoryCommand,
                      disabled: bool,
                      bounds: Node|
     -> Result<(), String> {
        widgets.button(
            world,
            camera,
            key,
            control(label, Some(scope), disabled),
            Some(caption),
            NativeCommand::History(cmd),
            bounds,
            None,
            61,
        )?;
        Ok(())
    };
    for (j, f, kind) in linked.iter().skip(trace.page * rows).take(rows) {
        let step = j + 1;
        let label = format!(
            "{kind} step {step}, {}, {:?}, {}",
            f.name,
            f.kind,
            status(tree, *j)
        );
        let caption = format!(
            "{kind}  ·  {step}  {}  ·  {}",
            short(&f.name, if w < 350. { 12 } else { 18 }),
            status(tree, *j)
        );
        button(
            &format!("trace-{}", f.id.0),
            &label,
            &caption,
            HistoryCommand::Trace(Action::Follow(f.id.0)),
            false,
            rect(x + 12., top, w - 24., 28.),
        )?;
        top += 32.;
    }
    if pages > 1 {
        let half = (w - 30.) / 2.;
        button(
            "trace-prev",
            "Previous links",
            "Previous links",
            HistoryCommand::Trace(Action::Page(false)),
            trace.page == 0,
            rect(x + 12., top, half, 28.),
        )?;
        button(
            "trace-next",
            "Next links",
            &format!("More · {} / {pages}", trace.page + 1),
            HistoryCommand::Trace(Action::Page(true)),
            trace.page + 1 == pages,
            rect(x + 18. + half, top, half, 28.),
        )?;
        top += 32.;
    }
    let editable = i < tree.rollback_index
        && !focus.suppressed
        && (focus.kind == FeatureKind::Sketch
            || feature::SolidFormKind::from_feature_kind(focus.kind).is_some());
    let count = if editable { 4. } else { 3. };
    let slot = (w - 18.) / count;
    let footer = |col: f32| rect(x + 12. + slot * col, top, slot - 6., 30.);
    button(
        "trace-back",
        "Back to previous step",
        "Back",
        HistoryCommand::Trace(Action::Back),
        trace.trail.is_empty(),
        footer(0.),
    )?;
    button(
        "trace-find",
        &format!("Find {} in Design History", focus.name),
        "Find step",
        HistoryCommand::Trace(Action::Find),
        false,
        footer(1.),
    )?;
    if editable {
        button(
            "trace-edit",
            &format!("Edit {} from dependency trace", focus.name),
            "Edit",
            HistoryCommand::Edit(focus.id.0),
            locked,
            footer(2.),
        )?;
    }
    button(
        "trace-close",
        if from_depth {
            "Return to insertion depth"
        } else {
            "Close dependency trace"
        },
        if from_depth { "Depth" } else { "Close" },
        HistoryCommand::Cancel,
        false,
        footer(count - 1.),
    )?;
    Ok(())
}
