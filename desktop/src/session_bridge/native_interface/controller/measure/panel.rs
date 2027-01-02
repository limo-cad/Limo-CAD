use super::*;

fn guide(state: &State) -> &'static str {
    if state.target.is_some() {
        "measure_target"
    } else if state.turn.is_some()
        || state.filter == "rim" && state.fit.is_none() && state.selections.len() != 1
    {
        "measure_turn"
    } else if state.gate.as_ref().is_some_and(gate::Gate::tilted) {
        "measure_tilt"
    } else if state.gate.as_ref().is_some_and(gate::Gate::inside) {
        "measure_inside"
    } else if gate::size(state).is_some() {
        "measure_gate"
    } else if cam::foot::bore::active(state) {
        "measure_bore_move"
    } else if cam::foot::active(state) {
        "measure_foot"
    } else if state.cam.is_some() && cam::eligible(state) {
        "measure_lift"
    } else if let Some(study) = &state.fit {
        study.guide()
    } else if fit::pair_candidate(state) {
        "measure_two_pins"
    } else if state.rim.is_some()
        && state
            .selections
            .first()
            .is_some_and(|s| matches!(s.target, MeasurementTarget::Face { .. }))
    {
        "measure_wall"
    } else if fit::diameter(state).is_some() {
        "measure_rim"
    } else if state.planes.is_some() || state.filter == "face" {
        "measure_planes"
    } else if state.selections.len() == 2 {
        "measure_delta"
    } else {
        "measure_precision"
    }
}

const BROWSER_WIDTH: f32 = 240.;
const SIDE_INSET: f32 = 12.;

pub(super) fn panel_width(width: f32) -> f32 {
    // In a scaled window the Browser already takes up 240 logical pixels.
    // Leave the centre and both sides of a centred hole available for picking.
    ((width - BROWSER_WIDTH) * 0.35)
        .clamp(216., 324.)
        .min((width - 2. * SIDE_INSET).max(200.))
}

pub(super) fn fits_over_browser(width: f32) -> bool {
    panel_width(width) + SIDE_INSET <= BROWSER_WIDTH
}

pub(super) fn paint(
    world: &mut World,
    camera: Entity,
    state: &mut State,
    units: UnitSystem,
    width: f32,
    height: f32,
) -> Result<(), String> {
    if state.units != units && state.target.take().is_some() {
        state.generation = state.generation.saturating_add(1);
    }
    state.units = units;
    let w = panel_width(width);
    let narrow = w < 294.;
    let compact = height < 650.;
    let x = if state.panel_left() {
        SIDE_INSET
    } else {
        (width - w - SIDE_INSET).max(0.)
    };
    // Keep the controls stationary as units change. Reserve enough vertical
    // room for a section heading and three paired rim readings at 175%.
    let y = (height - 438.).clamp(38., 128.);
    let h = match state.fit.as_ref() {
        Some(study) => study.height(height - y - 72.),
        None if gate::size(state).is_some() => {
            (workbench::navigation_top(height) - y - 6.).max(260.)
        }
        None if state.turn.is_some() => (height - y - 72.).clamp(260., 420.),
        None => (height - y - 72.).max(260.),
    };
    let field_x = if narrow { 98. } else { 127. };
    let pitch = if compact { 27. } else { 32. };
    let snap_y = 42. + pitch * 4. + 4.;
    let rows_y = snap_y + 34.;
    let outlined = |node: Node| Node {
        border: UiRect::all(px(1.)),
        border_radius: BorderRadius::all(px(5.)),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..node
    };
    let theme = native_viewport::ui::theme(world);
    state.widgets.panel(
        world,
        camera,
        "measure-panel",
        Node {
            border: UiRect::all(px(1.)),
            border_radius: BorderRadius::all(px(9.)),
            ..chrome::rect(x, y, w, h)
        },
        theme.panel.with_alpha(1.),
        MEASURE_CONTENT - 2,
    );
    let title = if state.turn.is_some() {
        "Turn"
    } else if state.gate.is_some() {
        "Gate"
    } else {
        state.fit.as_ref().map_or("Measure", fit::Study::title)
    };
    let (direction, heading) = if state.panel_left() {
        ("right", format!("{title} →"))
    } else {
        ("left", format!("← {title}"))
    };
    let end = x + w - 8.;
    let close = if narrow { 44. } else { 52. };
    let clear = if narrow { 41. } else { 52. };
    let book = end - close - clear - 34.;
    let move_button = state.widgets.button(
        world,
        camera,
        "measure-side",
        InterfaceControl::button("solid/measure", format!("Move {title} panel {direction}")),
        Some(&heading),
        NativeCommand::Measure(state.generation, Command::MovePanel),
        outlined(chrome::rect(x + 8., y + 7., book - x - 12., 26.)),
        None,
        MEASURE_CONTENT,
    )?;
    interface_shell::caption_size(world, move_button, if narrow { 12. } else { 14. });
    let anchor = alternate_anchor(world, state);
    let page = if state.angle.is_some_and(|a| {
        matches!(a.view, sight::View::Map | sight::View::Link) && a.step(state).is_some()
    }) {
        "measure_link"
    } else if state.shoulder.is_some() && state.rim_trace.is_none() {
        "measure_stem"
    } else if state.border.is_some() && state.rim.is_none() && state.fit.is_none() {
        "measure_border"
    } else if state.angle.is_some()
        && state.cam.is_none()
        && state.fit.is_none()
        && matches!(state.selections.as_slice(), [pick] if matches!(pick.target,MeasurementTarget::Edge{..}))
    {
        "measure_view"
    } else if anchor.is_some() || state.filter == "edge" && state.selections.is_empty() {
        "measure_strip"
    } else {
        guide(state)
    };
    if let Some(article) = limo_cad_help::guides::find(page) {
        let mut help = InterfaceControl::button("solid/measure", format!("{} help", article.title));
        help.disabled = worker::busy(world);
        state.widgets.button(
            world,
            camera,
            "measure-help",
            help,
            Some(""),
            NativeCommand::File(files::FileCommand::ScriptPreview(
                files::TutorPreviewAction::panel_help(page),
            )),
            outlined(chrome::rect(book, y + 7., 26., 26.)),
            Some(interface_shell::ribbon::Icon::Book),
            MEASURE_CONTENT,
        )?;
    }
    for (key, label, caption, command, bx, bw) in [
        (
            "clear",
            "Clear measurement selections",
            "Clear",
            Command::Clear,
            book + 30.,
            clear,
        ),
        (
            "close",
            "Close Measure",
            "Close",
            Command::Close,
            end - close,
            close,
        ),
    ] {
        let button = state.widgets.button(
            world,
            camera,
            &format!("measure-{key}"),
            InterfaceControl::button("solid/measure", label),
            Some(caption),
            NativeCommand::Measure(state.generation, command),
            outlined(chrome::rect(bx, y + 7., bw, 26.)),
            None,
            MEASURE_CONTENT,
        )?;
        if narrow {
            interface_shell::caption_size(world, button, 12.);
        }
    }
    if state.turn.is_some() {
        return turn::paint(world, camera, state, [x, y, w, h]);
    }
    if state.gate.is_some() {
        return gate::paint(world, camera, state, [x, y, w, h]);
    }
    if state.cam.is_some() && cam::eligible(state) {
        return cam::paint(world, camera, state, [x, y, w, h]);
    }
    if state.fit.is_some() {
        return fit::paint(world, camera, state, [x, y, w, h]);
    }
    for (i, field) in [
        Field::Filter,
        Field::Precision,
        Field::Secondary,
        Field::Delta,
    ]
    .iter()
    .enumerate()
    {
        let label = match field {
            Field::Filter => "Selection filter",
            Field::Precision => "Precision",
            Field::Secondary => "Secondary units",
            Field::Delta => "XYZ delta",
        };
        let short = match field {
            Field::Filter => "Pick",
            Field::Secondary => "Also show",
            _ => label,
        };
        let options = State::options(*field);
        let caption = options
            .iter()
            .find(|o| o.value == state.value(*field))
            .map(|o| o.label.clone())
            .unwrap_or_default();
        state.widgets.text(
            world,
            camera,
            &format!("measure-field-label-{i}"),
            chrome::rect(
                x + 10.,
                y + 42. + i as f32 * pitch + (pitch - 18.) * 0.5,
                field_x - 12.,
                22.,
            ),
            if narrow { short } else { label },
            if narrow { 11. } else { 12. },
            MEASURE_CONTENT,
        );
        let mut control = InterfaceControl::button("solid/measure", label);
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
        control.field = ControlField::Choice {
            value: state.value(*field).into(),
            options,
        };
        state.widgets.button(
            world,
            camera,
            &format!("measure-field-{i}"),
            control,
            Some(
                if narrow && matches!(field, Field::Filter) && state.filter == "geometry" {
                    "Geometry"
                } else {
                    &caption
                },
            ),
            NativeCommand::Measure(state.generation, Command::Field(*field)),
            outlined(chrome::rect(
                x + field_x,
                y + 42. + i as f32 * pitch,
                w - field_x - 10.,
                pitch - 3.,
            )),
            None,
            MEASURE_CONTENT,
        )?;
    }
    let two = fit::pair_candidate(state);
    let cam_mode = cam::eligible(state);
    let gate_mode = gate::size(state).is_some();
    let pin_mode = two || fit::diameter(state).is_some() || cam_mode || gate_mode;
    // Keep the circle controls and result rows in place when History appears.
    let compare = ordinary_pick(state) && anchor.is_none() && state.owner.is_some();
    let action_width = if compare && narrow { 62. } else { 80. };
    let history_x = x + w - 10. - if pin_mode { action_width + 4. } else { 0. } - action_width;
    if compare {
        let b = state.widgets.button(
            world,
            camera,
            "measure-step",
            InterfaceControl::button("solid/measure", "Compare measurement with Design History"),
            Some("History"),
            NativeCommand::Measure(state.generation, Command::BodyHistory),
            outlined(chrome::rect(history_x, y + snap_y, action_width, 26.)),
            None,
            MEASURE_CONTENT,
        )?;
        interface_shell::caption_size(world, b, 12.);
    }
    if state.face_pair() {
        let room = if compare {
            history_x - x - 14.
        } else {
            w - 20.
        };
        let each = (room - 4.) * 0.5;
        for (i, (name, caption)) in [
            ("Keep first face and pick another", "Keep 1"),
            ("Keep second face and pick another", "Keep 2"),
        ]
        .into_iter()
        .enumerate()
        {
            let b = state.widgets.button(
                world,
                camera,
                &format!("measure-keep-{i}"),
                InterfaceControl::button("solid/measure", name),
                Some(caption),
                NativeCommand::Measure(state.generation, Command::KeepFace(i)),
                outlined(chrome::rect(
                    x + 10. + i as f32 * (each + 4.),
                    y + snap_y,
                    each,
                    26.,
                )),
                None,
                MEASURE_CONTENT,
            )?;
            interface_shell::caption_size(world, b, 12.);
        }
    } else if two && state.filter == "rim" {
        let button = state.widgets.button(
            world,
            camera,
            "measure-turn",
            InterfaceControl::button("solid/measure", "Turn about first hole"),
            Some("Turn"),
            NativeCommand::Measure(state.generation, Command::Turn(turn::Action::Open)),
            outlined(chrome::rect(x + 10., y + snap_y, w - 105., 26.)),
            None,
            MEASURE_CONTENT,
        )?;
        interface_shell::caption_size(world, button, 12.);
    } else {
        let mut snap = InterfaceControl::button("solid/measure", "Show snap points");
        snap.disabled = matches!(state.filter.as_str(), "body" | "edge" | "face" | "rim");
        let snaps = state.snaps && !snap.disabled;
        snap.field = ControlField::Toggle(snaps);
        let snap_button = state.widgets.button(
            world,
            camera,
            "measure-snaps",
            snap,
            Some(
                match (
                    (pin_mode || anchor.is_some()) && narrow || compare && (narrow || pin_mode),
                    snaps,
                ) {
                    (true, true) => "☑ Snaps",
                    (true, false) => "☐ Snaps",
                    (false, true) => "☑ Show snap points",
                    (false, false) => "☐ Show snap points",
                },
            ),
            NativeCommand::Measure(state.generation, Command::SnapPoints),
            chrome::rect(
                x + 10.,
                y + snap_y,
                if compare {
                    history_x - x - 14.
                } else {
                    w - if anchor.is_some() {
                        138.
                    } else if pin_mode {
                        105.
                    } else {
                        20.
                    }
                },
                26.,
            ),
            None,
            MEASURE_CONTENT,
        )?;
        if compare && pin_mode && narrow {
            interface_shell::caption_size(world, snap_button, 11.);
        }
    }
    if let Some((slot, target)) = &anchor {
        let label = if matches!(target, MeasurementTarget::Center { .. }) {
            "From center"
        } else {
            "Use whole rim"
        };
        let button = state.widgets.button(
            world,
            camera,
            "measure-anchor",
            InterfaceControl::button("solid/measure", format!("{label} for pick {}", slot + 1)),
            Some(label),
            NativeCommand::Measure(state.generation, Command::ChangeAnchor(*slot)),
            outlined(chrome::rect(x + w - 123., y + snap_y, 113., 26.)),
            None,
            MEASURE_CONTENT,
        )?;
        interface_shell::caption_size(world, button, 12.);
    } else if gate_mode {
        let b = state.widgets.button(
            world,
            camera,
            "measure-gate",
            InterfaceControl::button("solid/measure", "Check a rectangular gate"),
            Some("Gate"),
            NativeCommand::Measure(state.generation, Command::Gate(gate::Action::Open)),
            outlined(chrome::rect(
                x + w - 10. - action_width,
                y + snap_y,
                action_width,
                26.,
            )),
            None,
            MEASURE_CONTENT,
        )?;
        interface_shell::caption_size(world, b, 12.);
    } else if cam_mode {
        state.widgets.button(
            world,
            camera,
            "measure-cam",
            InterfaceControl::button("solid/measure", "Cam lift"),
            Some("Cam lift"),
            NativeCommand::Measure(state.generation, Command::Cam(cam::Action::Open)),
            outlined(chrome::rect(
                x + w - 10. - action_width,
                y + snap_y,
                action_width,
                26.,
            )),
            None,
            MEASURE_CONTENT,
        )?;
    } else if pin_mode {
        state.widgets.button(
            world,
            camera,
            "measure-pin",
            InterfaceControl::button(
                "solid/measure",
                if two {
                    "Two pins and hole spacing"
                } else {
                    "Pin gap and tolerances"
                },
            ),
            Some(if two { "Two pins" } else { "Pin gap" }),
            NativeCommand::Measure(state.generation, Command::Pin),
            outlined(chrome::rect(
                x + w - 10. - action_width,
                y + snap_y,
                action_width,
                26.,
            )),
            None,
            MEASURE_CONTENT,
        )?;
    }
    let mut offset = 0.;
    if let (Some(diameter), Some(radius)) = (
        state.rim_trace,
        state
            .report
            .as_ref()
            .and_then(|r| r.selections.first()?.radius),
    ) {
        let half = (w - 24.) * 0.5;
        for (full, label, bx) in [
            (false, "Trace radius", x + 10.),
            (true, "Trace diameter", x + 14. + half),
        ] {
            let mut control = InterfaceControl::button("solid/measure", label);
            control.field = ControlField::Toggle(full == diameter);
            // These nodes are retained while switching traces. The selected
            // trace changes on every click, unlike a persistent primary button.
            control.selected = Some(full == diameter);
            state.widgets.button(
                world,
                camera,
                label,
                control,
                Some(label),
                NativeCommand::Measure(state.generation, Command::Trace(full)),
                outlined(chrome::rect(bx, y + rows_y, half, 26.)),
                None,
                MEASURE_CONTENT,
            )?;
        }
        state.widgets.text(
            world,
            camera,
            "measure-trace-help",
            chrome::rect(x + 10., y + rows_y + 30., w - 20., 32.),
            if diameter {
                "Edge to edge through the center."
            } else {
                "From the center to the edge."
            },
            if narrow { 11. } else { 13. },
            MEASURE_CONTENT,
        );
        let length = if diameter { 2. * radius } else { radius };
        state.widgets.text(
            world,
            camera,
            "measure-trace-reading",
            chrome::rect(x + 10., y + rows_y + 60., w - 20., 21.),
            &readout::format_value(length, 1, units, state),
            15.,
            MEASURE_CONTENT,
        );
        offset = 85.;
    }
    let link_views = sight::link(state).is_some();
    let kept = state.message == KEPT_PAIR
        && (link_views || state.angle.is_some() || sight::offers_step(state));
    if kept {
        state.widgets.text(
            world,
            camera,
            "measure-kept",
            chrome::rect(x + 10., y + rows_y + offset, w - 20., 20.),
            KEPT_PAIR,
            12.,
            MEASURE_CONTENT,
        );
        offset += 22.;
    }
    let lip = state.angle.and_then(|a| a.step(state)?.lip);
    if let Some(depth) = lip {
        state.widgets.text(
            world,
            camera,
            "measure-contact-pair",
            chrome::rect(x + 10., y + rows_y + offset, w - 20., 20.),
            &format!(
                "Two faces only · lip {}",
                readout::trial_length(depth, units)
            ),
            if narrow { 11. } else { 12. },
            MEASURE_CONTENT,
        );
        offset += 22.;
    }
    let row_list = rows(state, units);
    // Keep results above the footer and leave the CAD navigation bar clear.
    // At 175% a short panel still needs its heading and all three rim
    // readings on the same page. Use this pitch for layout and paging alike.
    // Both units belong to a single copy button. A second baseline keeps the
    // conversion visible at high scale, without covering more of the part.
    let paired = row_list.iter().any(|row| row.value.contains(" ("));
    let row_height = if paired && narrow {
        30.
    } else if paired {
        36.
    } else if compact {
        22.
    } else {
        24.
    };
    // In a lip preview the action buttons start 38 px from the bottom.
    // Leave 8 px above them. At 175% this keeps the last axis beside
    // the other two without shrinking a value or changing its copy target.
    let footer = if lip.is_some() && state.message.is_empty() {
        46.
    } else {
        56.
    };
    let capacity = ((h - rows_y - footer - offset) / row_height)
        .floor()
        .max(1.) as usize;
    let col = if narrow { 86. } else { 119. };
    state.scroll = state.scroll.min(row_list.len().saturating_sub(capacity));
    if row_list.is_empty() {
        let prompt = if state.message.is_empty() {
            match state.filter.as_str(){
                "face"=>"Pick inside a flat face. For a step, pick the other top. For thickness, turn the part and pick the back.",
                "body"=>"Pick a solid to see its properties. Add another solid to check the gap.",
                "rim"=>"Pick the outline of a round hole. Add another rim to compare the gap and the center distance.",
                "edge"=>"Pick the rim first. Add a straight edge on the same face to read the narrowest strip.",
                "vertex"=>"Pick two corners. Try Plan for the span from above and Link for the straight distance.",
                _=>"Pick a circular edge for its diameter. For wall thickness, pick the two opposite faces.",
            }
        } else {
            &state.message
        };
        state.widgets.text(
            world,
            camera,
            "measure-prompt",
            chrome::rect(x + 10., y + rows_y, w - 20., (h - rows_y - 48.).max(30.)),
            prompt,
            if narrow { 12. } else { 13. },
            MEASURE_CONTENT,
        );
    }
    for (visible, (index, row)) in row_list
        .iter()
        .enumerate()
        .skip(state.scroll)
        .take(capacity)
        .enumerate()
    {
        let top = y + rows_y + offset + visible as f32 * row_height;
        if row.value.is_empty() {
            state.widgets.text(
                world,
                camera,
                &format!("measure-section-{index}"),
                chrome::rect(x + 12., top, w - 24., row_height),
                &row.label,
                12.,
                MEASURE_CONTENT,
            );
        } else {
            state.widgets.text(
                world,
                camera,
                &format!("measure-label-{index}"),
                chrome::rect(x + 10., top + (row_height - 14.) * 0.5, col - 12., 16.),
                match row.label.as_str() {
                    "Minimum distance" if narrow => "Min distance",
                    "Maximum distance" if narrow => "Max distance",
                    "Center distance" if narrow => "Center span",
                    _ => &row.label,
                },
                if narrow { 10. } else { 12. },
                MEASURE_CONTENT,
            );
            let control = InterfaceControl::button(
                "solid/measure",
                format!("Copy {}: {}", row.label, row.value),
            );
            let e = state.widgets.button(
                world,
                camera,
                &format!("measure-row-{index}"),
                control,
                Some(&row.value.replace(" (", "\n(")),
                NativeCommand::Measure(state.generation, Command::Copy(index)),
                chrome::rect(x + col, top, w - col - 10., row_height),
                None,
                MEASURE_CONTENT,
            )?;
            interface_shell::caption_size(world, e, if narrow { 11. } else { 12. });
        }
    }
    if row_list.len() > capacity {
        let delta = capacity.min(3) as i32;
        for (key, caption, amount, bx) in [
            ("up", "↑", -delta, x + w - 70.),
            ("down", "↓", delta, x + w - 40.),
        ] {
            state.widgets.button(
                world,
                camera,
                &format!("measure-{key}"),
                InterfaceControl::button("solid/measure", format!("Scroll {key}")),
                Some(caption),
                NativeCommand::Measure(state.generation, Command::Scroll(amount)),
                outlined(chrome::rect(bx, y + h - 38., 28., 26.)),
                None,
                MEASURE_CONTENT,
            )?;
        }
    }
    // Keep the eye controls away from Copy values and the page arrows.
    // A failed pick or engine diagnostic still gets the entire hint line.
    let offered = sight::offered(world, state);
    let step_views = sight::offers_step(state);
    if (state.message.is_empty() || kept)
        && (offered || step_views || link_views || state.angle.is_some())
    {
        use sight::View;
        let plan = (
            "plan",
            "Look down on both measured faces",
            "Plan",
            Some(View::Plan),
        );
        let profile = (
            "profile",
            "See the rise between measured faces in profile",
            "Profile",
            Some(View::Profile),
        );
        let on_rise = state
            .proposed_lip
            .zip(state.planes)
            .is_some_and(|(n, p)| (n - p.spacing).abs() <= 1e-6);
        let trial = (
            "try-lip",
            if state.proposed_lip.is_some() && !on_rise {
                "Try the proposed lip on two faces"
            } else {
                "Try minimum distance as the lip on two faces"
            },
            "Try lip",
            Some(View::TryLip),
        );
        let matched = (
            "match-rise",
            "Match the lip to the rise between the two faces",
            "Match",
            Some(View::MatchRise),
        );
        let first = if on_rise {
            (
                "your-lip",
                "Try the proposed lip on two faces",
                "Try lip",
                Some(View::MatchRise),
            )
        } else {
            trial
        };
        let face = (
            "face",
            "Look straight at measured geometry",
            "Face on",
            Some(View::Square),
        );
        let tilt = (
            "tilt",
            "Tilt measured view 60 degrees",
            "Tilt 60°",
            Some(View::Tilt),
        );
        let back = (
            "back",
            "Restore view before measurement comparison",
            "Back",
            None,
        );
        let map = (
            "map",
            "See the two points in global XY from above",
            "Plan",
            Some(View::Map),
        );
        let link = (
            "link",
            "See the straight link between the two points",
            "Link",
            Some(View::Link),
        );
        let current = state.angle.map(|a| a.view);
        let choices: &[_] = if link_views {
            match current {
                None => &[map, link],
                Some(View::Map) => &[link, back],
                Some(View::Link) => &[map, back],
                Some(_) => &[map, link, back],
            }
        } else {
            match (step_views, offered, current) {
                (true, _, None) => &[plan, profile],
                (true, _, Some(View::Profile)) => &[plan, first, back],
                (true, _, Some(View::TryLip)) => &[profile, matched, back],
                (true, _, Some(View::MatchRise)) => &[profile, trial, back],
                (true, _, _) => &[profile, back],
                (_, true, None) => &[face, tilt],
                (_, true, Some(View::Square)) => &[tilt, back],
                (_, true, _) => &[face, back],
                _ => &[back],
            }
        };
        let room = w - if row_list.len() > capacity { 86. } else { 20. };
        let step = (room + 4.) / choices.len() as f32;
        for (index, &(key, label, caption, angle)) in choices.iter().enumerate() {
            let button = state.widgets.button(
                world,
                camera,
                &format!("measure-angle-{key}"),
                InterfaceControl::button("solid/measure", label),
                Some(caption),
                NativeCommand::Measure(state.generation, Command::Angle(angle)),
                outlined(chrome::rect(
                    x + 10. + index as f32 * step,
                    y + h - 38.,
                    step - 4.,
                    26.,
                )),
                None,
                MEASURE_CONTENT,
            )?;
            interface_shell::caption_size(world, button, if narrow { 11. } else { 12. });
        }
        return Ok(());
    }
    state.widgets.text(
        world,
        camera,
        "measure-pick-hint",
        chrome::rect(
            x + 10.,
            y + h - 44.,
            w - if row_list.len() > capacity { 86. } else { 20. },
            42.,
        ),
        if row_list.is_empty() {
            match state.filter.as_str() {
                "face" => "Faces only. Edges and snaps are off.",
                "edge" => "Edges only. Point snaps are off.",
                "rim" => "Straight edges and arcs are off.",
                "vertex" => "Pick a highlighted corner.",
                "body" => "Only solids can be picked.",
                _ => "Hold Ctrl to snap. Hold Shift to hide snap points.",
            }
        } else if !state.message.is_empty() {
            &state.message
        } else if let Some((slot, _)) = anchor {
            match (slot, &state.selections[slot].target) {
                (0, MeasurementTarget::Edge { .. }) => "Pick 1 uses the whole rim.",
                (_, MeasurementTarget::Edge { .. }) => "Pick 2 uses the whole rim.",
                (0, MeasurementTarget::Center { .. }) => "Pick 1 is the center.",
                (_, MeasurementTarget::Center { .. }) => "Pick 2 is the center.",
                (0, _) => "Pick 1 is a point on the rim.",
                _ => "Pick 2 is a point on the rim.",
            }
        } else if state.filter == "rim" && state.selections.len() == 1 {
            "Pick another rim on this side."
        } else if state.planes.is_some() {
            "History shows plane spacing."
        } else if let Some(problem) = state.face_problem() {
            problem.hint()
        } else if gate_mode {
            "Gate checks an opening. Pick a second body to measure a gap."
        } else if state.selections.len() == 1 {
            "Pick a second item or click a value to copy."
        } else if state.report.as_ref().and_then(|r| r.distance) == Some(0.)
            && state
                .selections
                .iter()
                .all(|s| matches!(s.target, MeasurementTarget::Body))
        {
            "Touch or overlap? Check current in Inspect."
        } else {
            "Click a value to copy."
        },
        11.,
        MEASURE_CONTENT,
    );
    Ok(())
}
