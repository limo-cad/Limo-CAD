//! Compare one source line with two complete solids in their solved positions.
use super::*;
use reading::{number, PairProbe};
use workspace::DocumentReceipt;

pub(super) enum Check {
    Waiting,
    Failed(String),
    Ready {
        label: String,
        result: String,
        lesson: &'static str,
        nearby: Option<[f64; 2]>,
        source_gap: Option<f64>,
        order: Option<room::Order>,
    },
}

// A closest point on a shared edge can give only a boundary cut. Suggest a
// small step towards the interior of the selected bounds, then let a fresh
// section test it. The suggestion is never evidence of a hit.
fn nearby(state: &State, point: [f64; 3]) -> Option<[f64; 2]> {
    let (lo, hi) = state.bounds?;
    let request = state.request(state.units).ok()?;
    let n = state.plane_axis();
    let v = if n == 2 { 1 } else { 2 };
    let [offset, probe] = [n, v].map(|i| {
        let step = (hi[i] - lo[i]) * 0.01;
        let d = lo[i].midpoint(hi[i]) - point[i];
        point[i] + d.signum() * d.abs().min(step.min(0.1))
    });
    if !offset.is_finite()
        || !probe.is_finite()
        || ((request.offset_mm - offset).abs() < 1e-7 && (request.probe_mm? - probe).abs() < 1e-7)
    {
        return None;
    }
    Some([offset, probe])
}

pub(super) fn try_nearby(state: &mut State) -> Result<Value, String> {
    let Some(Check::Ready {
        nearby: Some([offset, probe]),
        ..
    }) = state.whole.as_ref()
    else {
        return Err("Check the current pair again.".into());
    };
    let (offset, probe) = (*offset, *probe);
    if !state.report_current() || !state.ends {
        return Err("Return to the current section ends.".into());
    }
    if state.kept.is_none() {
        reading::act(state, reading::Action::Keep)?;
    }
    state.set_value(Field::Offset, format!("{offset} mm"));
    state.set_value(Field::Probe, format!("{probe} mm"));
    state.controls_generation = state.controls_generation.saturating_add(1);
    state.ends = true;
    Ok(json!({"trying_nearby":true}))
}

pub(super) fn toggle(world: &mut World, receipt: DocumentReceipt) -> Result<Value, String> {
    let instances = native_viewport::interface_view(world)
        .2
        .instance_body_poses
        .clone();
    let mut state = world.resource_mut::<State>();
    let pair = state
        .pair
        .filter(|_| state.comparing && state.ends && state.report_current())
        .ok_or("Choose Ends on a current pair first.")?;
    state.controls_generation = state.controls_generation.saturating_add(1);
    let generation = state.controls_generation;
    if state.whole.take().is_some() {
        return Ok(json!({"whole":false}));
    }
    for body in pair.ids {
        let mut matches = instances.iter().filter(|p| p.body_id == body && p.visible);
        let recovery = if matches.next().is_none() {
            Some(format!(
                "Show body {} in the assembly. Then return to Ends and try again.",
                body.0
            ))
        } else if matches.next().is_some() {
            Some(format!("Body {} has several copies. Choose the two instances in Assembly → Inspect → Body pair.",body.0))
        } else {
            None
        };
        if let Some(reason) = recovery {
            state.whole = Some(Check::Failed(reason));
            return Ok(json!({"whole":false,"choose_instances":true}));
        }
    }
    state.whole = Some(Check::Waiting);
    let revision = receipt.revision;
    let result = worker::enqueue_interference_review(
        world,
        receipt.owner.clone(),
        revision,
        worker::InterferenceInput::PlacedPair(pair.ids),
        |finished| Ok((finished, ())),
        move |world, services, result| {
            services
                .bridge
                .with_native_document_receipt(&services.engine, &receipt.owner, |now| {
                    let mut state = world.resource_mut::<State>();
                    if now != revision
                        || !state.controls_current(&receipt.owner, revision, generation)
                        || !matches!(state.whole, Some(Check::Waiting))
                        || !state.report_current()
                    {
                        return Err(
                            "The section changed. Return to Ends before checking again.".into()
                        );
                    }
                    let reply = result.and_then(|(finished, ())| {
                        services.engine.validate_interference_review(&finished)?;
                        let [p] = finished.report().pairs.as_slice() else {
                            return Err("No single pair. Choose two visible parts.".into());
                        };
                        if !finished.report().exact || [p.body_a, p.body_b] != pair.ids {
                            return Err("The pair changed. Select the two bodies again.".into());
                        }
                        let gap = p.minimum_clearance_mm;
                        let volume = p.overlap_volume_mm3;
                        if !gap.is_finite() || !volume.is_finite() || gap < 0. || volume < 0. {
                            return Err("Unable to measure this pair. Check the solids.".into());
                        }
                        let value = if p.interfering {
                            format!("Shared volume ≈ {} mm³", number(volume))
                        } else if gap <= 1e-7 {
                            "No measurable gap".into()
                        } else {
                            format!("Minimum gap ≈ {} mm", number(gap))
                        };
                        let key = match pair.separation() {
                            _ if !finished.pair_at_source() => "different_pose",
                            Some(d) if p.interfering && d < 0. => "volume",
                            _ if p.interfering => "missed_overlap",
                            _ if gap <= 1e-7 => "whole_touch",
                            None => "missed_parts",
                            Some(d) if d - gap > 1e-6 => "closer_elsewhere",
                            Some(d) if (d - gap).abs() <= 1e-6 => "same_gap",
                            _ => "different_results",
                        };
                        let label = format!("Placed bodies {} and {}", p.body_a.0, p.body_b.0);
                        Ok(Check::Ready {
                            label,
                            result: value,
                            lesson: key,
                            source_gap: finished.pair_at_source().then_some(gap),
                            order: None,
                            nearby: if key == "missed_overlap" {
                                nearby(&state, p.closest_point_a)
                            } else {
                                None
                            },
                        })
                    });
                    match reply {
                        Ok(answer) => {
                            state.whole = Some(answer);
                            Ok(json!({"whole":true}))
                        }
                        Err(error) => {
                            state.whole = Some(Check::Failed(error.clone()));
                            Err(error)
                        }
                    }
                })
        },
    );
    if let Err(error) = &result {
        world.resource_mut::<State>().whole = Some(Check::Failed(error.clone()));
    }
    result
}

pub(super) fn paint(
    world: &mut World,
    camera: Entity,
    state: &mut State,
    column: SectionColumn,
    h: f32,
    position: &str,
    pair: PairProbe,
) -> Result<(), String> {
    let SectionColumn { x, y, w } = column;
    let offer = room::available(world, state);
    if offer && matches!(&state.whole, Some(Check::Ready { order: Some(_), .. })) {
        return room::paint(world, camera, state, column, h);
    }
    let (label, result, advice) = match state.whole.as_ref().unwrap() {
        Check::Waiting => (
            "Checking both solids…",
            "",
            "Does the line tell the whole story?",
        ),
        Check::Failed(reason) => ("No whole-pair result", "", reason.as_str()),
        Check::Ready {
            label,
            result,
            lesson,
            ..
        } => (
            label.as_str(),
            result.as_str(),
            reading::whole_guide(lesson),
        ),
    };
    let inner = w - 24.;
    let z = 72;
    let theme = native_viewport::ui::theme(world);
    let trial = match state.whole.as_ref() {
        Some(Check::Ready {
            nearby: Some([cut, at]),
            ..
        }) => {
            let [_, v, n] = state.report.as_ref().unwrap().request.plane.labels();
            Some(format!("Try {n} {} · {v} {} mm", number(*cut), number(*at)))
        }
        _ => None,
    };
    let widgets = &mut state.widgets;
    let text = |widgets: &mut chrome::Widgets,
                world: &mut World,
                id: &str,
                top: f32,
                value: &str,
                ink: Color,
                font: f32| {
        widgets.colored_text(
            world,
            camera,
            id,
            chrome::rect(x + 12., y + top, inner, 22.),
            value,
            font,
            z,
            ink,
        );
    };
    text(
        widgets,
        world,
        "whole-line",
        38.,
        &format!("Source · {position}"),
        theme.ink,
        11.,
    );
    text(
        widgets,
        world,
        "whole-span",
        59.,
        &pair.result(),
        theme.ink,
        13.,
    );
    widgets.panel(
        world,
        camera,
        "whole-rule",
        chrome::rect(x + 12., y + 86., inner, 1.),
        theme.edge,
        z,
    );
    text(widgets, world, "whole-label", 96., label, theme.ink, 11.);
    text(widgets, world, "whole-value", 117., result, theme.ink, 13.);
    if let Some(caption) = trial.as_deref() {
        let label = format!("Try a new probe near the contact point. {caption}");
        widgets.button(
            world,
            camera,
            "whole-nearby",
            control(&label),
            Some(if caption.chars().count() > 25 {
                "Try nearby"
            } else {
                caption
            }),
            NativeCommand::SectionReview(state.controls_generation, Command::Nearby),
            Node {
                border: UiRect::all(px(1.)),
                border_radius: BorderRadius::all(px(5.)),
                justify_content: JustifyContent::Center,
                ..chrome::rect(x + 12., y + h - 66., inner, 26.)
            },
            None,
            z,
        )?;
    }
    widgets.text(
        world,
        camera,
        "whole-hint",
        chrome::rect(
            x + 12.,
            y + 147.,
            inner,
            h - if trial.is_some() { 219. } else { 187. },
        ),
        if trial.is_some() && h < 303. {
            "Try near the contact point. It may miss."
        } else {
            advice
        },
        if h < 300. { 11. } else { 12. },
        z,
    );
    let back = if offer {
        let half = (inner - 6.) * 0.5;
        widgets.button(
            world,
            camera,
            "room-ideas",
            control("Ask Annie for two clearance designs on copies"),
            Some("Gap ideas"),
            NativeCommand::SectionReview(
                state.controls_generation,
                Command::Room(room::Action::Open),
            ),
            Node {
                border: UiRect::all(px(1.)),
                border_radius: BorderRadius::all(px(5.)),
                justify_content: JustifyContent::Center,
                ..chrome::rect(x + 18. + half, y + h - 34., half, 26.)
            },
            None,
            z,
        )?;
        half
    } else {
        inner
    };
    widgets.button(
        world,
        camera,
        "whole-back",
        control("Back to the two section ends"),
        Some("Back to ends"),
        NativeCommand::SectionReview(state.controls_generation, Command::Whole),
        Node {
            border: UiRect::all(px(1.)),
            border_radius: BorderRadius::all(px(5.)),
            justify_content: JustifyContent::Center,
            ..chrome::rect(x + 12., y + h - 34., back, 26.)
        },
        None,
        z,
    )?;
    Ok(())
}
