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
    },
}

pub(super) fn toggle(world: &mut World, receipt: DocumentReceipt) -> Result<Value, String> {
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
                        let label = format!(
                            "Placed O{}/B{} + O{}/B{}",
                            p.occurrence_a.0, p.body_a.0, p.occurrence_b.0, p.body_b.0
                        );
                        Ok(Check::Ready {
                            label,
                            result: value,
                            lesson: key,
                        })
                    });
                    state.whole = Some(reply.unwrap_or_else(Check::Failed));
                    Ok(json!({"whole":true}))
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
        } => (
            label.as_str(),
            result.as_str(),
            reading::whole_guide(lesson),
        ),
    };
    let inner = w - 24.;
    let z = 72;
    let theme = native_viewport::ui::theme(world);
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
    text(
        widgets,
        world,
        "whole-value",
        117.,
        result,
        theme.accent,
        12.,
    );
    widgets.text(
        world,
        camera,
        "whole-hint",
        chrome::rect(x + 12., y + 147., inner, h - 187.),
        advice,
        if h < 300. { 11. } else { 12. },
        z,
    );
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
            ..chrome::rect(x + 12., y + h - 34., inner, 26.)
        },
        None,
        z,
    )?;
    Ok(())
}
