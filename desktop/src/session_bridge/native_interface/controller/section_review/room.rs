//! Ask for a minimum gap only after measuring two current, unplaced solids.
use super::*;
use annie_creative::clearance::Plan;
use workspace::DocumentReceipt;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Action {
    Open,
    Swap,
    Gap,
    Build,
    Back,
}

pub(super) struct Order {
    ids: [BodyId; 2],
    text: String,
}
impl Order {
    fn requested(&self, units: UnitSystem, now: f64) -> Result<f64, &'static str> {
        let gap =
            coordinate(&self.text, units).map_err(|_| "Enter a length, for example 0.5 mm.")?;
        if !gap.is_finite() || gap < 0.001 {
            return Err("Use 0.001 mm or more.");
        }
        if gap <= now + 1e-7 {
            return Err("This pair already has that much space. Try a larger goal.");
        }
        Ok(gap)
    }
}
pub(super) fn available(world: &World, state: &State) -> bool {
    state.bodies.len() == 2
        && state.ends
        && state.report_current()
        && matches!(
            state.whole,
            Some(whole::Check::Ready {
                source_gap: Some(_),
                ..
            })
        )
        && annie_cloud::enabled(world)
        && state.owner.as_ref().is_some_and(|owner| {
            !presentation::lesson_running(world, owner)
                && annie_creative::draft_kind(world, owner, state.revision).is_none()
        })
}

pub(super) fn act(
    world: &mut World,
    receipt: DocumentReceipt,
    action: Action,
    input: &ControlInput,
) -> Result<Value, String> {
    if !available(world, world.resource::<State>()) || !annie_live::installed(world, &receipt) {
        return Err("Return to Whole pair on the current two solids with Annie on.".into());
    }
    let mut state = world.resource_mut::<State>();
    let units = state.units;
    let line = Recheck::read(&state).ok_or("Choose the original line again.")?;
    let axis = usize::from(state.plane == "yz");
    let ids = state.pair.ok_or("Measure both parts first.")?.ids;
    let Some(whole::Check::Ready {
        order,
        source_gap: Some(now),
        ..
    }) = &mut state.whole
    else {
        return Err("Check the original pair again.".into());
    };
    if action == Action::Gap {
        let draft = order.as_mut().ok_or("Open Gap ideas first.")?;
        if let ControlInput::SetValue(value) = input {
            if value.len() > 128 {
                return Err("Enter a shorter gap.".into());
            }
            draft.text.clone_from(value);
        }
        return Ok(json!({"handled":true}));
    }
    if !super::super::super::is_activation(input) {
        return Err("Activate a gap choice.".into());
    }
    match action {
        Action::Open => {
            *order = Some(Order {
                ids,
                text: if *now < 1. {
                    "1 mm".into()
                } else {
                    String::new()
                },
            })
        }
        Action::Back => *order = None,
        Action::Swap => order
            .as_mut()
            .ok_or("Choose Gap ideas first.")?
            .ids
            .swap(0, 1),
        Action::Build => {
            let draft = order.as_ref().ok_or("Choose Gap ideas first.")?;
            let plan = Plan {
                ids: draft.ids,
                line,
                axis,
                gap: draft.requested(units, *now)?,
            };
            super::escape(world);
            annie_creative::plan_clearance(world, receipt, plan);
            return Ok(json!({"clearance_ideas":true}));
        }
        Action::Gap => unreachable!(),
    }
    state.controls_generation = state.controls_generation.saturating_add(1);
    Ok(json!({"handled":true}))
}

pub(super) fn paint(
    world: &mut World,
    camera: Entity,
    state: &mut State,
    column: SectionColumn,
    h: f32,
) -> Result<(), String> {
    let Some(whole::Check::Ready {
        order: Some(draft),
        source_gap: Some(gap),
        ..
    }) = &state.whole
    else {
        return Ok(());
    };
    let SectionColumn { x, y, w } = column;
    let left = x + 12.;
    let width = w - 24.;
    let axis = if state.plane == "yz" { "Y" } else { "X" };
    let [a, b] = draft.ids;
    let generation = state.controls_generation;
    let widgets = &mut state.widgets;
    let request = draft.requested(state.units, *gap);
    let z = 72;
    let mut label = |key: &str, at: f32, value: &str| {
        widgets.text(
            world,
            camera,
            key,
            chrome::rect(left, y + at, width, 22.),
            value,
            12.,
            z,
        );
    };
    label("room-title", 38., "Gap ideas · local drafts");
    label(
        "room-parts",
        63.,
        &format!("Keep body {} · Change body {}", a.0, b.0),
    );
    label("room-input", 96., "Min gap");
    let mut field = control("Minimum gap for the new designs");
    field.field = ControlField::Text {
        value: draft.text.clone(),
        read_only: false,
        selection: None,
    };
    widgets.button(
        world,
        camera,
        "room-input-field",
        field,
        None,
        NativeCommand::SectionReview(generation, Command::Room(Action::Gap)),
        Node {
            border: UiRect::all(px(1.)),
            border_radius: BorderRadius::all(px(5.)),
            padding: UiRect::horizontal(px(4.)),
            align_items: AlignItems::Center,
            ..chrome::rect(left + 57., y + 91., width - 122., 27.)
        },
        None,
        z,
    )?;
    let explanation=format!("Move body {} along {axis} or cut a recess? Predict the outside size. Compare the checked copies before you choose.",b.0);
    let info = match request {
        Ok(_) => explanation.as_str(),
        Err(message) => message,
    };
    widgets.text(
        world,
        camera,
        "room-decision",
        chrome::rect(left, y + 128., width, h - 178.),
        info,
        if h < 297. { 11. } else { 12. },
        z,
    );
    let half = (width - 6.) / 2.;
    for (key, name, caption, action, dx, top, span) in [
        (
            "room-swap",
            "Swap fixed and changing bodies",
            "Swap",
            Action::Swap,
            width - 59.,
            91.,
            59.,
        ),
        (
            "room-back",
            "Return to the whole pair reading",
            "Back",
            Action::Back,
            0.,
            h - 37.,
            half,
        ),
        (
            "room-build",
            "Build clearance ideas on separate copies",
            "Try ideas",
            Action::Build,
            half + 6.,
            h - 37.,
            half,
        ),
    ] {
        let mut button = control(name);
        button.disabled = action == Action::Build && request.is_err();
        widgets.button(
            world,
            camera,
            key,
            button,
            Some(caption),
            NativeCommand::SectionReview(generation, Command::Room(action)),
            Node {
                border: UiRect::all(px(1.)),
                border_radius: BorderRadius::all(px(5.)),
                justify_content: JustifyContent::Center,
                ..chrome::rect(left + dx, y + top, span, 27.)
            },
            None,
            z,
        )?;
    }
    Ok(())
}
