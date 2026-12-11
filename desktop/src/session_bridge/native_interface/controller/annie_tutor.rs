//! The first Annie exercise. Authored questions and CAD checks run locally.
use super::*;
use limo_cad_session_publication::annie::finding::rectangular_profile_bounds;

pub(super) const RECIPE: &str = "annie-first-design";
const PROFILE: &str = "Tile outline";

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Phase {
    Predict,
    RetryPrediction,
    Edit,
}

#[derive(Resource)]
struct Lesson {
    document: String,
    phase: Phase,
    muted: bool,
    spoken: Option<String>,
}

pub(super) fn start(world: &mut World, owner: &DocumentContext) {
    world.insert_resource(Lesson {
        document: owner.document_id.clone(),
        phase: Phase::Predict,
        muted: false,
        spoken: None,
    });
}

pub(super) fn phase(world: &World, owner: &DocumentContext) -> Option<Phase> {
    world
        .get_resource::<Lesson>()
        .filter(|lesson| lesson.document == owner.document_id)
        .map(|lesson| lesson.phase)
}

pub(super) fn answer(
    world: &mut World,
    owner: &DocumentContext,
    taller_only: bool,
) -> Result<Value, String> {
    if !matches!(
        phase(world, owner),
        Some(Phase::Predict | Phase::RetryPrediction)
    ) {
        return Err("The prediction is no longer open".into());
    }
    let mut lesson = world.resource_mut::<Lesson>();
    lesson.phase = if taller_only {
        Phase::Edit
    } else {
        Phase::RetryPrediction
    };
    Ok(json!({"correct": taller_only}))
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

pub(super) fn feedback(model: &serde_json::Map<String, Value>, phase: Phase) -> annie::Finding {
    let part = checked_tile(model);
    let body_id = part.map(|(body, _)| body);
    let (title, observation, action) = match (phase, part) {
        (Phase::Predict, _) => (
            "Make a taller tile",
            "The sketch sets the shape of the bottom. Extrude gives it height.",
            "If we double the extrusion, what will change?",
        ),
        (Phase::RetryPrediction, _) => (
            "Look at the bottom",
            "Picture lifting a stack of matching tiles. The bottom keeps the same outline.",
            "Try your prediction again.",
        ),
        (Phase::Edit, Some((_, depth))) if (depth - 16.).abs() < 1e-6 => (
            "You made it taller",
            "Your tile is 16 mm tall. Its bottom is still 30 by 20 mm.",
            "Find the Sketch and Extrude steps. Which would you edit to make it wider?",
        ),
        (Phase::Edit, Some((_, depth))) if (depth - 8.).abs() < 1e-6 => (
            "Try it in Design History",
            "The tile is 8 mm tall. The sketch still sets the size of the bottom.",
            "Edit Extrude1 at the bottom. Change its distance to 16 mm and apply.",
        ),
        (Phase::Edit, Some(_)) => (
            "Check the extrusion distance",
            "You changed the height. The bottom is still 30 by 20 mm.",
            "Set Extrude1 to 16 mm. Inspect can show the current size.",
        ),
        (Phase::Edit, None) => (
            "Find the original tile",
            "The practice tile has a different shape or a rebuild error.",
            "Undo until the starting tile returns. Change only the Extrude1 distance.",
        ),
    };
    annie::Finding {
        title: title.into(),
        observation: observation.into(),
        action: action.into(),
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
