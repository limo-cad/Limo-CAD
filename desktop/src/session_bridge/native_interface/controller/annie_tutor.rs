//! Native session state. Authored prompts and CAD assessment live in separate modules.
use super::*;
use workspace::DocumentReceipt;
mod assessment;
mod content;
pub(super) mod ladder;
pub(super) mod pins;
mod pose;
mod questions;
pub(super) mod recap;
pub(crate) use assessment::Topic;
pub(super) use assessment::{checked_extrusion, mm};
pub(super) use assessment::{discuss, feedback, Evidence};
pub(super) use content::Card;
use content::Task;
pub(super) use content::{recipes, Activity, Demonstration};
pub(super) use questions::{magnitude, reply, Query, Size};

pub(super) type Progress = (Activity, Phase);

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Step {
    Predict,
    Reading,
    Practice,
    Inspect,
    Repair,
    Adjust,
    Transfer,
    Complete,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Phase {
    Predict,
    RetryPrediction,
    Reset,
    Edit,
    Partial,
    Face,
    Edge,
    Inspect(u64),
    Sample(usize),
    Observed,
    RetryReading,
    ReadRim,
    ReadPins,
    PinsChecked,
    RetryTransfer,
    Complete,
    Explain,
}

#[derive(Resource, Default)]
struct Audio {
    muted: bool,
}

#[derive(Component)]
pub(super) struct DemoButton;

/// Requests are observations about this guided session. A learner can ask
/// about a term, or ask for a demonstration and close its preview. Neither
/// tells us who solved a fresh problem.
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq, serde::Serialize)]
struct Support {
    show_me_requested: bool,
    question_requested: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
struct Attempt {
    option: usize,
    correct: bool,
    revision: u64,
    support: Support,
}

#[derive(Resource)]
struct Lesson {
    document: String,
    activity: Activity,
    phase: Phase,
    evidence: Option<DocumentReceipt>,
    support: Support,
    first_prediction: Option<Attempt>,
    first_transfer: Option<Attempt>,
    first_reading: Option<Attempt>,
    pins: pins::Study,
    spoken: Option<String>,
}

pub(super) fn rim_trace(diameter: bool) -> &'static str {
    let lines = &content::COURSE.rim_trace;
    if diameter {
        &lines.diameter
    } else {
        &lines.radius
    }
}

pub(super) fn start(world: &mut World, owner: &DocumentContext, activity: Activity) {
    world.insert_resource(Lesson {
        document: owner.document_id.clone(),
        activity,
        phase: Phase::Predict,
        evidence: None,
        support: Support::default(),
        first_prediction: None,
        first_transfer: None,
        first_reading: None,
        pins: default(),
        spoken: None,
    });
}

pub(super) fn active(world: &World, owner: &DocumentContext) -> Option<Progress> {
    world
        .get_resource::<Lesson>()
        .filter(|l| l.document == owner.document_id)
        .map(|l| (l.activity, l.phase))
}
pub(super) fn phase(world: &World, owner: &DocumentContext) -> Option<Phase> {
    active(world, owner).map(|(_, phase)| phase)
}

/// A score from a different document or an earlier revision cannot unlock an
/// idea. Keep practice quiet until both the solid and the follow-up pass.
pub(super) fn can_explore(world: &World, owner: &DocumentContext, revision: u64) -> bool {
    let Some(progress) = active(world, owner) else {
        return annie::practice_document(world) != Some(owner.document_id.as_str());
    };
    if progress.1 != Phase::Complete {
        return false;
    }
    let Some(receipt) = world.resource::<Lesson>().evidence.as_ref() else {
        return false;
    };
    receipt.owner == *owner
        && receipt.revision == revision
        && annie::visible_step(world, receipt, progress) == Some(Step::Complete)
}

pub(super) fn requested_demo(world: &mut World, owner: &DocumentContext) {
    if active(world, owner).is_some() {
        world.resource_mut::<Lesson>().support.show_me_requested = true;
    }
}

pub(super) fn requested_question(world: &mut World, owner: &DocumentContext, topic: Option<Topic>) {
    if !matches!(
        topic,
        None | Some(Topic::Menu | Topic::Write | Topic::Order | Topic::Recap(_))
    ) && active(world, owner).is_some()
    {
        world.resource_mut::<Lesson>().support.question_requested = true;
    }
}

pub(super) fn inspection(world: &World, receipt: &DocumentReceipt) -> Option<Value> {
    let progress = active(world, &receipt.owner)?;
    let (activity, phase) = progress;
    let lesson = world.resource::<Lesson>();
    let step = annie::visible_step(world, receipt, progress);
    Some(
        json!({"id":activity.plan().id,"goal":activity.plan().goal,"recipe":activity.recipe(),
        "phase":phase,"visible_step":step,"question":annie::question(world,receipt,progress),"help":activity.help_query(),"help_id":activity.help_id(),"concept":activity.plan().concept,"muted":muted(world),
        "first_prediction_correct":lesson.first_prediction.map(|a| a.correct),
        "first_reading_correct":lesson.first_reading.map(|a| a.correct),
        "first_transfer_correct":lesson.first_transfer.map(|a| a.correct),
        "guided_attempts":{
            "support":lesson.support,
            "prediction":lesson.first_prediction,
            "reading":lesson.first_reading,
            "transfer":lesson.first_transfer,
            "independent_transfer":"unassessed"
        }}),
    )
}

pub(super) fn measured(world: &mut World, receipt: &DocumentReceipt, body: u64, size: [f64; 3]) {
    let Some((activity, Phase::Inspect(id))) = active(world, &receipt.owner) else {
        return;
    };
    if id == body
        && matches!(activity.plan().task, Task::Measure { .. })
        && world.resource::<Lesson>().evidence.as_ref() == Some(receipt)
        && size
            .into_iter()
            .zip([30., 20., 8.])
            .all(|(a, b)| (a - b).abs() < 1e-5)
    {
        world.resource_mut::<Lesson>().phase = Phase::Observed;
    }
}

// Face and edge hits also populate selected_body_ids with their parent.
fn whole_body(view: &native_viewport::ViewportPresentation) -> Option<u64> {
    let [body] = view.selected_body_ids.as_slice() else {
        return None;
    };
    (view.selected_face_ids.is_empty()
        && view.selected_edge_ids.is_empty()
        && view.selected_sketch_entity_ids.is_empty()
        && view.selected_finished_sketch_entities.is_empty()
        && view.selected_profiles.is_empty()
        && view.selected_sketch_points.is_empty()
        && view.selected_origin_plane.is_none()
        && view.selected_datum_plane_id.is_none()
        && view.selected_surface_point.is_none())
    .then_some(*body)
}
// A viewport hit also lights up its owner in the Browser. The two
// selections can share the same document, revision and body ID.
fn selection_phase(view: &native_viewport::ViewportPresentation) -> Phase {
    match (
        view.selected_face_ids.as_slice(),
        view.selected_edge_ids.as_slice(),
    ) {
        ([_], []) => Phase::Face,
        ([], [_]) => Phase::Edge,
        ([], []) => whole_body(view).map_or(Phase::Edit, Phase::Inspect),
        _ => Phase::Partial,
    }
}

fn selected(world: &World, receipt: &DocumentReceipt) -> Option<u64> {
    let (document, _, view, _) = native_viewport::interface_view(world);
    let id = whole_body(view)?;
    let scene = native_viewport::interface_geometry(world).scene;
    (document == receipt.owner.document_id
        && annie_live::installed(world, receipt)
        && !native_viewport::interface_transient(world)
        && scene.errors.is_empty()
        && scene.bodies.len() == 1
        && scene.bodies[0].id.0 == id)
        .then_some(id)
}
fn top(world: &World, owner: &DocumentContext) -> bool {
    let (document, camera) = native_viewport::interface_camera_snapshot(world);
    let gaze = Vec3::from_array(camera.position) - Vec3::from_array(camera.target);
    document == owner.document_id && gaze.normalize_or_zero().dot(Vec3::Z) >= 0.9999
}

pub(super) fn can_inspect(world: &World, receipt: &DocumentReceipt, body: u64) -> bool {
    let Some((activity, phase)) = active(world, &receipt.owner) else {
        return true;
    };
    !matches!(activity.plan().task, Task::Measure { .. })
        || (phase == Phase::Inspect(body)
            && world.resource::<Lesson>().evidence.as_ref() == Some(receipt)
            && selected(world, receipt) == Some(body))
}

pub(super) fn show_top(
    world: &mut World,
    engine: &AppState,
    owner: &DocumentContext,
    revision: u64,
) -> Result<Value, String> {
    let (activity, phase) = active(world, owner).ok_or("Lesson closed")?;
    if activity.plan().show != Demonstration::TopView
        || annie::has_rejection(world, owner, revision)
    {
        return Err("The demonstration has changed".into());
    }
    let result = view::apply(
        engine,
        world,
        owner,
        revision,
        NativeCommand::Orient(ViewDirection::Top),
    )?;
    // A demonstration must never earn the learner's own camera observation.
    if phase == Phase::Edit {
        world.resource_mut::<Lesson>().phase = Phase::Reset;
    }
    Ok(result)
}

pub(super) fn observe_view(world: &mut World, owner: &DocumentContext, revision: u64) {
    let Some((activity, phase)) = active(world, owner) else {
        return;
    };
    if matches!(phase, Phase::Predict | Phase::RetryPrediction) {
        return;
    }
    let lesson = world.resource::<Lesson>();
    if lesson
        .evidence
        .as_ref()
        .is_some_and(|r| r.owner != *owner || r.revision != revision)
    {
        if activity.pins() {
            pins::invalidate(world, owner);
            return;
        }
        let mut lesson = world.resource_mut::<Lesson>();
        lesson.phase = Phase::Edit;
        lesson.evidence = None;
        return;
    }
    let next = match &activity.plan().task {
        Task::Top { .. } => {
            if camera_motion_active(world) {
                return;
            }
            let is_top = top(world, owner);
            match phase {
                Phase::Reset if !is_top => Phase::Edit,
                Phase::Edit if is_top => Phase::Observed,
                _ => return,
            }
        }
        Task::Measure { .. }
            if !measure::active(world)
                && matches!(
                    phase,
                    Phase::Edit
                        | Phase::Partial
                        | Phase::Face
                        | Phase::Edge
                        | Phase::Reset
                        | Phase::Inspect(_)
                ) =>
        {
            let receipt = DocumentReceipt {
                owner: owner.clone(),
                revision,
            };
            let (document, _, view, _) = native_viewport::interface_view(world);
            if document != owner.document_id
                || !annie_live::installed(world, &receipt)
                || native_viewport::interface_transient(world)
            {
                return;
            }
            let pick = selection_phase(view);
            if pick == phase {
                return;
            }
            if let Phase::Inspect(id) = pick {
                // A demonstration or a preselected body must be cleared first.
                if phase == Phase::Reset || selected(world, &receipt) != Some(id) {
                    return;
                }
            }
            pick
        }
        _ => return,
    };
    let mut lesson = world.resource_mut::<Lesson>();
    lesson.phase = next;
    lesson.evidence = (next != Phase::Edit).then(|| DocumentReceipt {
        owner: owner.clone(),
        revision,
    });
}

pub(super) fn explain(world: &mut World, receipt: &DocumentReceipt) -> Result<Value, String> {
    let progress = active(world, &receipt.owner).ok_or("Lesson closed")?;
    if annie::visible_step(world, receipt, progress) != Some(Step::Complete)
        || world.resource::<Lesson>().evidence.as_ref() != Some(receipt)
    {
        return Err("Check the current design first".into());
    }
    let phase = match progress.1 {
        Phase::Complete => Phase::Explain,
        Phase::Explain => Phase::Complete,
        _ => return Err("No explanation is open".into()),
    };
    world.resource_mut::<Lesson>().phase = phase;
    Ok(json!({"phase":phase,"help_id":progress.0.help_id()}))
}

pub(super) fn answer(
    world: &mut World,
    receipt: DocumentReceipt,
    step: Step,
    index: usize,
) -> Result<Value, String> {
    let (activity, phase) = active(world, &receipt.owner).ok_or("Lesson closed")?;
    let question = activity.question(step).ok_or("No question is open")?;
    if index >= question.options.len()
        || annie::visible_step(world, &receipt, (activity, phase)) != Some(step)
    {
        return Err("The question has changed".into());
    }
    let correct = question.answer == index;
    let next = match step {
        Step::Predict if !correct => Phase::RetryPrediction,
        Step::Predict => match &activity.plan().task {
            Task::Top { .. } if top(world, &receipt.owner) => Phase::Reset,
            Task::Measure { .. } if selected(world, &receipt).is_some() => Phase::Reset,
            _ => Phase::Edit,
        },
        Step::Reading if correct && activity.pins() => {
            world.resource_mut::<Lesson>().pins.keep_first()?;
            Phase::ReadPins
        }
        Step::Reading if correct => Phase::ReadRim,
        Step::Reading => Phase::RetryReading,
        Step::Transfer if correct => Phase::Complete,
        Step::Transfer => Phase::RetryTransfer,
        _ => return Err("No question is open".into()),
    };
    let mut lesson = world.resource_mut::<Lesson>();
    let attempt = Attempt {
        option: index,
        correct,
        revision: receipt.revision,
        support: lesson.support,
    };
    if step == Step::Reading {
        lesson.first_reading.get_or_insert(attempt);
    } else if step == Step::Transfer {
        lesson.first_transfer.get_or_insert(attempt);
        lesson.evidence = Some(receipt);
    } else {
        lesson.first_prediction.get_or_insert(attempt);
    }
    lesson.phase = next;
    Ok(json!({"correct":correct,"question":step}))
}

/// Match only CAD operations. Kernel diagnostic text is never a spoken prompt.
pub(super) fn rejection(operation: &str, missing_face: Option<u64>) -> Option<annie::Finding> {
    let cards = &content::COURSE.rejection;
    let card = match operation {
        "solid_extrude" | "solid_edit_extrude" | "extrude_profile" => &cards.extrude,
        "solid_hole" | "solid_edit_hole" if missing_face.is_some() => &cards.lost_face,
        "solid_hole" | "solid_edit_hole" => &cards.hole,
        "solid_fillet" | "solid_edit_fillet" | "solid_chamfer" | "solid_edit_chamfer" => {
            &cards.edge
        }
        "solid_combine" | "solid_edit_combine" => &cards.combine,
        "solid_box" => &cards.box_placement,
        "sketch_set_grid_snap" => &cards.snap,
        "sketch_add_circle" | "sketch_add_circle_locked" => &cards.circle,
        name if name.starts_with("solid_") => &cards.solid,
        name if name.starts_with("assembly_") => &cards.assembly,
        name if name.starts_with("sketch_") => &cards.sketch,
        _ => return None,
    };
    let observation = if let Some(face) = missing_face {
        if card.observation.contains("{face}") {
            card.observation.replace("{face}", &face.to_string())
        } else {
            format!("CAD could not find face {face} in this revision.")
        }
    } else {
        card.observation.clone()
    };
    Some(annie::Finding {
        title: card.title.clone(),
        observation,
        action: card.action.clone(),
        body_id: None,
        lesson: None,
    })
}

pub(super) fn open_practice() -> annie::Finding {
    let card = &content::COURSE.open_practice;
    annie::Finding {
        title: card.title.clone(),
        observation: card.observation.clone(),
        action: card.action.clone(),
        body_id: None,
        lesson: None,
    }
}
pub(super) fn finish(world: &mut World) {
    world.remove_resource::<Lesson>();
}
pub(super) fn toggle_audio(world: &mut World) -> bool {
    let mut audio = world.get_resource_or_init::<Audio>();
    audio.muted = !audio.muted;
    audio.muted
}
pub(super) fn muted(world: &World) -> bool {
    world.get_resource::<Audio>().is_some_and(|a| a.muted)
}
pub(super) fn narration(world: &mut World, words: &str) -> bool {
    let mut lesson = world.resource_mut::<Lesson>();
    if lesson.spoken.as_deref() == Some(words) {
        return false;
    }
    lesson.spoken = Some(words.into());
    !muted(world)
}
#[cfg(test)]
mod tests {
    use super::*;
    use workspace::DocumentReceipt;

    #[test]
    fn annie_recovery_is_specific_and_fits_one_spoken_turn() {
        for (operation, face) in [
            ("solid_edit_hole", Some(u64::MAX)),
            ("solid_hole", None),
            ("solid_extrude", None),
            ("solid_fillet", None),
            ("solid_combine", None),
            ("solid_cut", None),
            ("assembly_create_joint", None),
            ("solid_box", None),
            ("sketch_set_grid_snap", None),
            ("sketch_add_circle", None),
            ("sketch_add_circle_locked", None),
            ("sketch_edit", None),
        ] {
            let card = rejection(operation, face).unwrap();
            assert!(
                card.action.chars().count() <= 73 && card.observation.chars().count() <= 75,
                "{operation}"
            );
            assert!(!card.observation.contains('{'));
            if let Some(id) = face {
                assert!(card.observation.contains(&id.to_string()));
            }
        }
        assert!(rejection("cad_refresh", None).is_none());
    }

    #[test]
    fn placement_recovery_checks_state_before_retrying() {
        for (operation, check) in [
            ("sketch_set_grid_snap", "Restore"),
            ("sketch_add_circle", "center and radius"),
            ("sketch_add_circle_locked", "center and radius"),
            ("solid_box", "corner positions"),
        ] {
            let card = rejection(operation, None).unwrap();
            assert!(card.observation.contains("Snap"));
            assert!(card.action.contains(check));
        }
    }

    #[test]
    fn annie_same_owner_can_change_pick_without_a_model_edit() {
        let mut view = native_viewport::ViewportPresentation {
            selected_body_ids: vec![7],
            ..Default::default()
        };
        assert_eq!(selection_phase(&view), Phase::Inspect(7));
        view.selected_face_ids.push(4);
        assert_eq!(selection_phase(&view), Phase::Face);
        view.selected_edge_ids.push(8);
        assert_eq!(selection_phase(&view), Phase::Partial);
        view.selected_face_ids.clear();
        assert_eq!(selection_phase(&view), Phase::Edge);
        view.selected_edge_ids.push(9);
        assert_eq!(selection_phase(&view), Phase::Partial);
        view.selected_edge_ids.clear();
        view.selected_body_ids.clear();
        assert_eq!(selection_phase(&view), Phase::Edit);
    }

    #[test]
    fn annie_parent_body_cannot_substitute_for_a_face_or_edge_pick() {
        let mut view = native_viewport::ViewportPresentation {
            selected_body_ids: vec![7],
            ..default()
        };
        assert_eq!(whole_body(&view), Some(7));
        view.selected_face_ids.push(98);
        assert_eq!(whole_body(&view), None);
        view.selected_face_ids.clear();
        view.selected_edge_ids.push(99);
        assert_eq!(whole_body(&view), None);
        view.selected_edge_ids.clear();
        view.selected_body_ids.clear();
        assert_eq!(whole_body(&view), None);
    }

    #[test]
    fn guided_support_stays_with_its_lesson_and_excludes_navigation() {
        let mut world = World::new();
        let owner = DocumentContext {
            window_id: "qa".into(),
            document_id: "tile".into(),
            epoch: 1,
        };
        let other = DocumentContext {
            document_id: "other".into(),
            ..owner.clone()
        };
        let activity = Activity::for_recipe("annie-look-around").unwrap();
        start(&mut world, &owner, activity);
        for topic in [
            None,
            Some(Topic::Menu),
            Some(Topic::Write),
            Some(Topic::Order),
        ] {
            requested_question(&mut world, &owner, topic);
        }
        requested_demo(&mut world, &other);
        requested_question(&mut world, &other, Some(Topic::Part));
        assert_eq!(world.resource::<Lesson>().support, Support::default());
        requested_question(&mut world, &owner, Some(Topic::Reply));
        requested_demo(&mut world, &owner);
        let lesson = world.resource::<Lesson>();
        assert!(lesson.support.question_requested && lesson.support.show_me_requested);
        assert_eq!(lesson.phase, Phase::Predict);
        assert!(lesson.first_prediction.is_none() && lesson.first_transfer.is_none());
        start(&mut world, &owner, activity);
        assert_eq!(world.resource::<Lesson>().support, Support::default());
    }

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
        start(
            &mut world,
            &receipt.owner,
            Activity::for_recipe("annie-select").unwrap(),
        );
        let size = [30., 20., 8.];
        measured(&mut world, &receipt, 4, size);
        assert_eq!(phase(&world, &receipt.owner), Some(Phase::Predict));

        let mut lesson = world.resource_mut::<Lesson>();
        lesson.evidence = Some(receipt.clone());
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
        assert_eq!(phase(&world, &receipt.owner), Some(Phase::Observed));
        observe_view(&mut world, &receipt.owner, receipt.revision + 1);
        assert_eq!(phase(&world, &receipt.owner), Some(Phase::Edit));
    }
}
