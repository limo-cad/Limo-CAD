//! Authored mechanical design activities and checks against completed CAD revisions.
use super::*;
use limo_cad_session_publication::annie::finding::{
    plate_through_hole, rectangular_profile_bounds,
};

pub(super) const FIRST_RECIPE: &str = COURSE[0].recipe();
const PROFILE: &str = "Tile outline";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Activity {
    Explore,
    Select,
    Axle,
    Tile,
    Hole,
    Fit,
}

pub(super) type Progress = (Activity, Phase);

pub(super) const COURSE: [Activity; 6] = [
    Activity::Explore,
    Activity::Select,
    Activity::Tile,
    Activity::Hole,
    Activity::Fit,
    Activity::Axle,
];

impl Activity {
    pub(super) fn for_recipe(id: &str) -> Option<Self> {
        COURSE.into_iter().find(|lesson| lesson.recipe() == id)
    }
    pub(super) const fn recipe(self) -> &'static str {
        match self {
            Self::Select => "annie-select",
            Self::Axle => "annie-wheel",
            Self::Explore => "annie-look-around",
            Self::Tile => "annie-first-design",
            Self::Hole => "annie-hole-size",
            Self::Fit => "annie-print-fit",
        }
    }
    pub(super) fn next(self) -> Option<Self> {
        let current = COURSE.iter().position(|lesson| *lesson == self)?;
        COURSE.get(current + 1).copied()
    }
    pub(super) fn choices(self) -> [&'static str; 2] {
        match self {
            Self::Select => ["Body", "Sketch"],
            Self::Axle => ["Same gap", "Double gap"],
            Self::Explore => ["The view", "The part"],
            Self::Tile => ["Only taller", "Wider too"],
            Self::Hole => ["Hole only", "Whole plate"],
            Self::Fit => ["Give it room", "Same size"],
        }
    }
    pub(super) fn reverse_choices(self) -> bool {
        matches!(self, Self::Select | Self::Tile | Self::Fit)
    }

    pub(super) fn prompt(self, question: &str) -> String {
        let mut options = self.choices();
        if self.reverse_choices() {
            options.reverse();
        }
        format!("{question} {} or {}?", options[0], options[1])
    }

    pub(super) fn title(self) -> &'static str {
        match self {
            Self::Select => "Find the solid",
            Self::Axle => "Fit an axle",
            Self::Explore => "Look around a part",
            Self::Tile => "Make a taller tile",
            Self::Hole => "Fit a pin through",
            Self::Fit => "Give a printed pin room",
        }
    }
    pub(super) fn hint(self) -> &'static str {
        match self {
            Self::Select => "Look for the heavy piece",
            Self::Axle => "Save room on both sides",
            Self::Explore => "Walk around a chair",
            Self::Tile => "Look at the bottom",
            Self::Hole => "Look at the rim",
            Self::Fit => "Think about the layers",
        }
    }
    pub(super) fn pass(self) -> &'static str {
        match self {
            Self::Select => "You measured the solid",
            Self::Axle => "You kept the allowance",
            Self::Explore => "You found the top view",
            Self::Tile => "You made it taller",
            Self::Hole => "You widened the hole",
            Self::Fit => "You added room for the pin",
        }
    }
    pub(super) fn demonstration(self) -> files::TutorPreviewAction {
        use limo_cad_mcp::lessons::Id;
        match self {
            Self::Select => files::TutorPreviewAction::Lesson(Id::SelectionSolid),
            Self::Axle => files::TutorPreviewAction::Lesson(Id::Measure),
            Self::Explore => files::TutorPreviewAction::Lesson(Id::SelectionSolid),
            Self::Tile => files::TutorPreviewAction::Extrude,
            Self::Hole => files::TutorPreviewAction::Lesson(Id::Hole),
            Self::Fit => files::TutorPreviewAction::Lesson(Id::Measure),
        }
    }
    pub(super) fn help_query(self) -> &'static str {
        match self {
            Self::Select => "Browser select bodies sketch Measure",
            Self::Axle => "FDM orientation diametral clearance",
            Self::Explore => "CAD history drawing views orbit browser selection",
            Self::Tile => "extrude sketch design history measure",
            Self::Hole => "hole diameter through solid editing",
            Self::Fit => "printed holes fit allowances clearance FDM",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Phase {
    Predict,
    RetryPrediction,
    Edit,
    Inspect(u64),
    Complete,
}

#[derive(Resource)]
struct Lesson {
    document: String,
    selection: Option<workspace::DocumentReceipt>,
    phase: Phase,
    activity: Activity,
    muted: bool,
    spoken: Option<String>,
}

pub(super) fn start(world: &mut World, owner: &DocumentContext, activity: Activity) {
    world.insert_resource(Lesson {
        document: owner.document_id.clone(),
        selection: None,
        phase: Phase::Predict,
        activity,
        muted: false,
        spoken: None,
    });
}

pub(super) fn active(world: &World, owner: &DocumentContext) -> Option<(Activity, Phase)> {
    world
        .get_resource::<Lesson>()
        .filter(|lesson| lesson.document == owner.document_id)
        .map(|lesson| (lesson.activity, lesson.phase))
}

pub(super) fn phase(world: &World, owner: &DocumentContext) -> Option<Phase> {
    active(world, owner).map(|(_, phase)| phase)
}

pub(super) fn measured(
    world: &mut World,
    receipt: &workspace::DocumentReceipt,
    body: u64,
    size: [f64; 3],
) {
    if active(world, &receipt.owner) != Some((Activity::Select, Phase::Inspect(body))) {
        return;
    }
    let mut lesson = world.resource_mut::<Lesson>();
    if lesson.selection.as_ref() == Some(receipt)
        && size
            .into_iter()
            .zip([30., 20., 8.])
            .all(|(a, b)| (a - b).abs() < 1e-5)
    {
        lesson.phase = Phase::Complete;
    }
}

pub(super) fn observe_view(world: &mut World, owner: &DocumentContext, revision: u64) {
    if let Some((Activity::Select, phase)) = active(world, owner) {
        if matches!(phase, Phase::Predict | Phase::RetryPrediction) {
            return;
        }
        let receipt = workspace::DocumentReceipt {
            owner: owner.clone(),
            revision,
        };
        if phase != Phase::Edit && world.resource::<Lesson>().selection.as_ref() != Some(&receipt) {
            let mut lesson = world.resource_mut::<Lesson>();
            lesson.selection = None;
            lesson.phase = Phase::Edit;
        }
        if phase == Phase::Edit
            && !measure::active(world)
            && annie_live::installed(world, &receipt)
            && !native_viewport::interface_transient(world)
        {
            let (document, _, view, _) = native_viewport::interface_view(world);
            if let [id] = view.selected_body_ids.as_slice() {
                if document == owner.document_id
                    && native_viewport::interface_geometry(world)
                        .scene
                        .bodies
                        .iter()
                        .any(|b| b.id.0 == *id)
                {
                    let phase = Phase::Inspect(*id);
                    let mut lesson = world.resource_mut::<Lesson>();
                    lesson.phase = phase;
                    lesson.selection = Some(receipt);
                }
            }
        }
        return;
    }
    if active(world, owner) != Some((Activity::Explore, Phase::Edit)) {
        return;
    }
    let (document, camera) = native_viewport::interface_camera_snapshot(world);
    let gaze = Vec3::from_array(camera.position) - Vec3::from_array(camera.target);
    if document == owner.document_id && gaze.normalize_or_zero().dot(Vec3::Z) >= 0.9999 {
        world.resource_mut::<Lesson>().phase = Phase::Complete;
    }
}

pub(super) fn answer(
    world: &mut World,
    owner: &DocumentContext,
    correct: bool,
) -> Result<Value, String> {
    if !matches!(
        phase(world, owner),
        Some(Phase::Predict | Phase::RetryPrediction)
    ) {
        return Err("The prediction is no longer open".into());
    }
    let mut lesson = world.resource_mut::<Lesson>();
    // Keep prediction retries separate from model edits.
    lesson.phase = if correct {
        Phase::Edit
    } else {
        Phase::RetryPrediction
    };
    Ok(json!({"correct": correct}))
}

pub(super) fn finish(world: &mut World) {
    world.remove_resource::<Lesson>();
}

pub(super) fn toggle_audio(world: &mut World) -> bool {
    let mut lesson = world.resource_mut::<Lesson>();
    lesson.muted = !lesson.muted;
    // Re-enabling waits for a new coaching step. Read aloud can replay this one.
    lesson.muted
}

pub(super) fn muted(world: &World) -> bool {
    world
        .get_resource::<Lesson>()
        .is_some_and(|lesson| lesson.muted)
}

pub(super) fn narration(world: &mut World, title: &str) -> bool {
    let mut lesson = world.resource_mut::<Lesson>();
    if lesson.spoken.as_deref() == Some(title) {
        return false;
    }
    lesson.spoken = Some(title.into());
    !lesson.muted
}

pub(super) fn feedback(
    model: &serde_json::Map<String, Value>,
    activity: Activity,
    phase: Phase,
) -> annie::Finding {
    if matches!(activity, Activity::Explore | Activity::Select) {
        return explore_feedback(model, activity, phase);
    }
    if activity != Activity::Tile {
        return hole_feedback(model, activity, phase);
    }
    // Only a completed, unchanged footprint qualifies.
    let part = checked_tile(model);
    let body_id = part.map(|(body, _)| body);
    let (title, observation, action) = match (phase, part) {
        (Phase::Predict, Some(_)) => (
            "Make a taller tile",
            "The sketch sets the shape of the bottom. Extrude gives it height.",
            "If we double the extrusion, what will change?",
        ),
        (Phase::RetryPrediction, Some(_)) => (
            "Look at the bottom",
            "Picture lifting a stack of matching tiles. The bottom keeps the same outline.",
            "Try your prediction again.",
        ),
        (Phase::Edit | Phase::Inspect(_) | Phase::Complete, Some((_, depth)))
            if (depth - 16.).abs() < 1e-6 =>
        {
            (
                "You made it taller",
                "Your tile is 16 mm tall. Its bottom is still 30 by 20 mm.",
                "Find the Sketch and Extrude steps. Which would you edit to make it wider?",
            )
        }
        (Phase::Edit, Some((_, depth))) if (depth - 8.).abs() < 1e-6 => (
            "Try it in Design History",
            "The tile is 8 mm tall. The sketch still sets the size of the bottom.",
            "Edit Extrude1 at the bottom. Change its distance to 16 mm and apply.",
        ),
        (Phase::Edit | Phase::Inspect(_) | Phase::Complete, Some((_, depth))) => {
            return annie::Finding {
                title: "Check the extrusion distance".into(),
                observation: format!(
                    "I see {} mm. The bottom stayed 30 by 20 mm.",
                    millimeters(depth)
                ),
                action: format!(
                    "{} Extrude1 by {} mm to reach 16 mm.",
                    if depth < 16. { "Increase" } else { "Decrease" },
                    millimeters((depth - 16.).abs())
                ),
                body_id,
                lesson: None,
            }
        }
        (_, None) => (
            "Find the original tile",
            "The practice tile has a different shape or a rebuild error.",
            "Undo until the starting tile returns. Change only the Extrude1 distance.",
        ),
    };
    annie::Finding {
        title: title.into(),
        observation: observation.into(),
        action: if [activity.title(), activity.hint()].contains(&title) {
            activity.prompt(action)
        } else {
            action.into()
        },
        body_id,
        lesson: None,
    }
}

fn explore_feedback(
    model: &serde_json::Map<String, Value>,
    activity: Activity,
    phase: Phase,
) -> annie::Finding {
    let checked = checked_tile(model).filter(|(_, depth)| (*depth - 8.).abs() <= 1e-6);
    let (title, observation, action) = match (phase, checked) {
        (_, None) => ("Find the practice tile", "The original tile is missing or changed.", "Undo the edit to bring the tile back."),
        (Phase::Predict, _) if activity==Activity::Select => (activity.title(),"The Browser lists what we have. Design History shows how we made it.","Which would you pick to measure the whole solid?"),
        (Phase::RetryPrediction, _) if activity==Activity::Select => (activity.hint(),"A sketch is like a cookie cutter outline. I want the whole cookie.","Which one has thickness?"),
        (Phase::Edit, _) if activity==Activity::Select => ("Pick the tile","Let’s check the whole piece before we change it.","Select Body1 in the Browser."),
        (Phase::Inspect(_), _) => ("Measure the tile","You picked a solid. I wonder which number tells us how tall it is.","Choose Inspect. Find the height in Measure, then close Measure."),
        (Phase::Complete, _) if activity==Activity::Select => (activity.pass(),"Measure found 30 by 20 by 8 millimeters. The last number is the height.","Which step in Design History would you change to make it taller?"),
        (Phase::Predict, _) => (activity.title(), "CAD means computer-aided design. Designers used to draw top and side views on paper. In Limo you can look at the same model from either direction.", "If you look straight down, what changes?"),
        (Phase::RetryPrediction, _) => (activity.hint(), "A chair looks different from behind. The chair itself stays the same shape.", "Try the prediction again."),
        (Phase::Edit, _) => ("Look straight down", "Let’s find a view that hides the sides.", "Choose Top in the view controls. Look for the rectangle."),
        (Phase::Complete, _) => (activity.pass(), "The shape is still the same tile. From above we can see its length and width.", "Try Isometric to see the sides again. Look for the steps that built the tile in Design History."),
    };
    annie::Finding {
        title: title.into(),
        observation: observation.into(),
        action: if [activity.title(), activity.hint()].contains(&title) {
            activity.prompt(action)
        } else {
            action.into()
        },
        body_id: checked
            .filter(|_| activity != Activity::Select || phase != Phase::Edit)
            .map(|(body, _)| body),
        lesson: None,
    }
}

// Keep spoken decimals short without announcing floating-point subtraction noise.
fn millimeters(value: f64) -> String {
    let rounded = format!("{value:.6}");
    rounded.trim_end_matches('0').trim_end_matches('.').into()
}

fn hole_feedback(
    model: &serde_json::Map<String, Value>,
    activity: Activity,
    phase: Phase,
) -> annie::Finding {
    let print = activity != Activity::Hole;
    let target = if activity == Activity::Axle {
        8.3
    } else if print {
        6.3
    } else {
        6.
    };
    let part = plate_through_hole(model).filter(|plate| {
        plate
            .size
            .iter()
            .zip([30., 20., 8.])
            .all(|(actual, expected)| (actual - expected).abs() <= 1e-6)
            && plate
                .center
                .iter()
                .zip([15., 10.])
                .all(|(actual, expected)| (actual - expected).abs() <= 1e-6)
    });
    let body_id = part.as_ref().map(|plate| plate.body_id);
    let (title, observation, action) = match (phase, part.as_ref(), print) {
        (_, None, _) => (
            "Find the starting plate",
            "The centered through-hole or the original plate is missing.",
            "Undo to the original plate, then edit only the hole diameter.",
        ),
        (Phase::Predict, _, _) if activity==Activity::Axle => (activity.title(),
            "Our new axle is 8 mm across. Keep the same 0.15 mm on each side.",
            "Which allowance matches the drawing?"),
        (Phase::RetryPrediction, _, _) if activity==Activity::Axle => (activity.hint(),
            "Trace a line across the hole. Gap, axle, gap. Each little gap is still 0.15 mm.",
            "What changed when we swapped pins?"),
        (Phase::Edit | Phase::Inspect(_) | Phase::Complete, Some(hole), _) if activity==Activity::Axle && (hole.diameter-target).abs()<=1e-6 => (activity.pass(),
            "I see 8.3 mm. That leaves 0.15 mm on each side of a centered 8 mm axle.",
            "Would printing the hole sideways change the roof? Compare two samples with a parent."),
        (Phase::Edit, Some(hole), _) if activity==Activity::Axle && (hole.diameter-8.).abs()<=1e-6 => (
            "Make a fit sample", "I see an 8 mm hole. Our axle fills it.",
            "Edit Hole1. Add 0.15 mm on each side. What diameter will you try?"),
        (Phase::Edit, Some(hole), _) if activity==Activity::Fit && (hole.diameter-6.).abs()<=1e-6 => (
            "Make a fit sample", "The 6 mm pin fills this hole on paper.",
            "Edit Hole1. Add 0.3 mm across the diameter for our first print."),
        (Phase::Edit, Some(hole), _) if activity==Activity::Hole && (hole.diameter-4.).abs()<=1e-6 => (
            "Edit the hole in Design History", "I see a 4 mm hole for a 6 mm pin.",
            "Edit Hole1 at the bottom. Scroll to Diameter. Match the pin and apply."),
        (Phase::Edit | Phase::Inspect(_) | Phase::Complete, Some(hole), true)
            if (hole.diameter - (target - 0.15)).abs() <= 1e-6 =>
        {
            return annie::Finding {
                title: "Count both gaps".into(),
                observation: format!(
                    "I see {} mm. That leaves 0.15 mm across the whole hole.",
                    millimeters(hole.diameter)
                ),
                action: "Trace from rim to rim. Gap, pin, gap. Edit Hole1 to widen the bore by 0.15 mm for the second gap.".into(),
                body_id,
                lesson: None,
            };
        }
        (Phase::Edit | Phase::Inspect(_) | Phase::Complete, Some(hole), _) if (hole.diameter-target).abs()>1e-6 => {
            let direction=if hole.diameter<target {"widen"}else{"shrink"};
            return annie::Finding {
                title: if activity==Activity::Hole {"Edit the hole in Design History"} else {"Make a fit sample"}.into(),
                observation:format!("I measure {} mm across. The center stayed put.",millimeters(hole.diameter)),
                action:format!("Edit Hole1 to {direction} the bore by {} mm. Set Diameter to {target} mm and apply.",millimeters((hole.diameter-target).abs())),
                body_id, lesson:None,
            };
        }
        (Phase::Predict, _, false) => (activity.title(),
            "A 6 mm pin needs to pass through a 4 mm hole.",
            "If we widen the hole, what changes in this design?"),
        (Phase::Predict, _, true) => (activity.title(),
            "The pin and the CAD hole are both 6 mm. A real print can differ a little.",
            "What would you try first?"),
        (Phase::RetryPrediction, _, false) => (activity.hint(),
            "The hole cuts out material from the middle. The outside edges stay where they are.",
            "Try your prediction again."),
        (Phase::RetryPrediction, _, true) => (activity.hint(),
            "The plastic is laid down in lines. Small bumps can make a same-size hole tight.",
            "Try your prediction again."),
        (Phase::Edit | Phase::Inspect(_) | Phase::Complete, _, false) => (activity.pass(),
            "The hole is 6 mm across, and the plate is still 30 by 20 mm.",
            "The pin and hole now match in CAD. What might change when we make them?"),
        (Phase::Edit | Phase::Inspect(_) | Phase::Complete, _, true) => (activity.pass(),
            "The 6.3 mm hole gives a 6 mm pin 0.3 mm of space across the diameter.",
            "Check a real test print with a parent. The same setting may fit differently on another printer."),
    };
    annie::Finding {
        title: title.into(),
        observation: observation.into(),
        action: if [activity.title(), activity.hint()].contains(&title) {
            activity.prompt(action)
        } else {
            action.into()
        },
        body_id,
        lesson: None,
    }
}

fn checked_tile(model: &serde_json::Map<String, Value>) -> Option<(u64, f64)> {
    let [sketch] = model.get("sketches")?.as_array()?.as_slice() else {
        return None;
    };
    let [extrude] = model.get("extrudes")?.as_array()?.as_slice() else {
        return None;
    };
    let history = &model.get("document")?["history"];
    let [shape_step, solid_step] = history["features"].as_array()?.as_slice() else {
        return None;
    };
    if history["rollback_index"] != 2
        || shape_step["kind"] != "sketch"
        || solid_step["kind"] != "extrude"
        || solid_step["id"] != extrude["feature_id"]
        || [shape_step, solid_step]
            .iter()
            .any(|step| step["status"]["state"] != "ok" || step["suppressed"] == true)
        || sketch["name"] != PROFILE
        || sketch["plane"] != json!({"type":"origin_plane","plane":"xy"})
        || extrude["sketch_name"] != PROFILE
        || extrude["profile_indices"] != json!([0])
        || extrude["operation"] != "new_body"
        || !extrude["source_face"].is_null()
        || extrude["flip"] != false
        || extrude["taper_angle_deg"].as_f64()? != 0.
        || extrude["extent"]["type"] != "distance"
    {
        return None;
    }
    let bounds = rectangular_profile_bounds(&sketch["snapshot"])?;
    if bounds
        .iter()
        .zip([0., 0., 30., 20.])
        .any(|(actual, expected)| (actual - expected).abs() > 1e-6)
    {
        return None;
    }
    let [body] = extrude["new_body_ids"].as_array()?.as_slice() else {
        return None;
    };
    Some((body.as_u64()?, extrude["extent"]["distance"].as_f64()?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use workspace::DocumentReceipt;

    #[test]
    fn annie_selection_needs_the_same_solid_revision_and_extents() {
        let mut world = World::new();
        let receipt = DocumentReceipt {
            owner: DocumentContext {
                window_id: "qa".into(),
                document_id: "tile".into(),
                epoch: 3,
            },
            revision: 7,
        };
        world.insert_resource(NativeRenderedDocument {
            owner: receipt.owner.clone(),
            revision: receipt.revision,
            bodies: vec![],
        });
        assert!(annie_live::installed(&world, &receipt));
        start(&mut world, &receipt.owner, Activity::Select);
        let size = [30., 20., 8.];
        measured(&mut world, &receipt, 4, size);
        assert_eq!(phase(&world, &receipt.owner), Some(Phase::Predict));

        let mut lesson = world.resource_mut::<Lesson>();
        lesson.selection = Some(receipt.clone());
        lesson.phase = Phase::Inspect(4);
        let mut stale = receipt.clone();
        stale.revision -= 1;
        assert!(!annie_live::installed(&world, &stale));
        measured(&mut world, &stale, 4, size);
        let mut other = receipt.clone();
        other.owner.epoch += 1;
        assert!(!annie_live::installed(&world, &other));
        measured(&mut world, &other, 4, size);
        measured(&mut world, &receipt, 5, size);
        measured(&mut world, &receipt, 4, [30., 20., 8.15]);
        assert_eq!(phase(&world, &receipt.owner), Some(Phase::Inspect(4)));

        measured(&mut world, &receipt, 4, [30., 20., 8.0000001]);
        assert_eq!(phase(&world, &receipt.owner), Some(Phase::Complete));
        observe_view(&mut world, &receipt.owner, receipt.revision + 1);
        assert_eq!(phase(&world, &receipt.owner), Some(Phase::Edit));
    }
}
