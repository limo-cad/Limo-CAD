use super::*;
use crate::native_viewport::{AnnieExpression, AnnieTarget};
use limo_cad_project_file::PublicationReceipt;
use limo_cad_session_publication::{
    annie::{self, finding, Review},
    committed_receipt, read_committed,
};
use std::{path::Path, time::Instant};

pub(super) use limo_cad_session_publication::annie::Finding;

use annie_tutor::{Progress, Step};

#[derive(Clone, PartialEq)]
struct Note {
    review: Arc<Review>,
    assessment: Option<(Progress, Step)>,
}

const POLL_PERIOD: Duration = Duration::from_millis(700);
const SURFACE: &str = "annie/review";

#[derive(Clone, Default)]
pub(super) struct Feed {
    enabled: Arc<AtomicBool>,
    practice: Arc<Mutex<Option<String>>>,
    tutor: Arc<Mutex<Option<(String, annie_tutor::Progress)>>>,
    latest: Arc<Mutex<Option<Note>>>,
    pub(super) creative: annie_creative::Feed,
}

pub(super) struct Watch {
    next: Instant,
    local: Option<(PublicationReceipt, bool, Note)>,
}

impl Default for Watch {
    fn default() -> Self {
        Self {
            next: Instant::now(),
            local: None,
        }
    }
}

#[derive(Default)]
pub(super) struct State {
    pub(super) feed: Feed,
    card: Option<Card>,
}

#[derive(Resource)]
struct PracticeDocument(String);

pub(super) fn practice_document(world: &World) -> Option<&str> {
    world
        .get_resource::<PracticeDocument>()
        .map(|practice| practice.0.as_str())
}

pub(super) fn start_practice(world: &mut World, owner: &DocumentContext) {
    world.insert_resource(PracticeDocument(owner.document_id.clone()));
}

#[derive(Resource)]
struct Rejection {
    owner: DocumentContext,
    generation: u64,
    serial: u64,
    event: Value,
    finding: Finding,
}

pub(super) fn has_rejection(world: &World, owner: &DocumentContext, generation: u64) -> bool {
    world
        .get_resource::<Rejection>()
        .is_some_and(|note| note.owner == *owner && note.generation == generation)
}

pub(super) fn rejection_id(world: &World, receipt: &workspace::DocumentReceipt) -> Option<u64> {
    let note = world.get_resource::<Rejection>()?;
    (note.owner == receipt.owner && note.generation == receipt.revision).then_some(note.serial)
}

pub(super) fn rejection_event(
    world: &World,
    receipt: &workspace::DocumentReceipt,
) -> Option<Value> {
    rejection_id(world, receipt)?;
    Some(world.resource::<Rejection>().event.clone())
}

pub(super) fn record_rejection(
    world: &mut World,
    owner: &DocumentContext,
    generation: u64,
    operation: &str,
    details: Option<&str>,
) {
    if !annie_cloud::enabled(world) {
        return;
    }
    let (kind, action) = match operation {
        "solid_extrude" | "solid_edit_extrude" | "extrude_profile" => (
            "Extrude",
            "Check the closed profile, direction, extent, and target body before retrying.",
        ),
        "solid_hole" | "solid_edit_hole" => (
            "Hole",
            "Check that the support face and hole center still exist on the selected body.",
        ),
        "solid_fillet" | "solid_edit_fillet" | "solid_chamfer" | "solid_edit_chamfer" => (
            "Edge treatment",
            "Check the selected edges and compare the size with the nearby faces.",
        ),
        "solid_combine" | "solid_edit_combine" => (
            "Combine",
            "Check which bodies are tools and targets, and whether the intended volumes intersect.",
        ),
        name if name.starts_with("solid_") => (
            "Solid operation",
            "Check the operation inputs and referenced geometry, then retry the same step.",
        ),
        name if name.starts_with("assembly_") => (
            "Assembly operation",
            "Check the component occurrences, joint references, and existing constraints.",
        ),
        name if name.starts_with("sketch_") => (
            "Sketch operation",
            "Check the active sketch, selected entities, and driving constraints.",
        ),
        _ => return,
    };
    let missing_face = details.and_then(|detail| {
        detail
            .strip_prefix("referenced face ")?
            .strip_suffix(" is not available")?
            .parse::<u64>()
            .ok()
    });
    // Two failures can have different causes without any change in the CAD revision.
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    world.insert_resource(Rejection {
        serial: NEXT.fetch_add(1, Ordering::Relaxed),
        event: json!({"phase":"rejected","operation":operation,"missing_face":missing_face}),
        owner: owner.clone(),
        generation,
        finding: Finding {
            title: format!("{kind} was rejected"),
            observation: missing_face.map_or_else(
                || format!("{kind} made no change to this revision."),
                |face| format!("CAD could not find face {face} in this revision."),
            ),
            action: action.into(),
            body_id: None,
            lesson: None,
        },
    });
}

struct Card {
    entity: Entity,
    visual: Visual,
}

#[derive(PartialEq)]
struct Visual {
    bounds: Rect,
    camera: Entity,
    palette: [Color; 4],
    lines: Vec<String>,
    lesson: Option<&'static str>,
    inspectable: bool,
    practice: bool,
    tutor: bool,
    choices: Option<([&'static str; 2], Step)>,
    interrupted: bool,
    explanation: Option<&'static str>,
    next_lesson: Option<&'static str>,
    demonstration: Option<annie_tutor::Demonstration>,
    muted: bool,
    coaching: Option<String>,
    voice_status: &'static str,
    voice_active: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Command {
    Toggle,
    CloudApprove,
    CloudExplain,
    CloudReconnect,
    ToggleCreative,
    OpenIdea,
    Inspect,
    CopyFeedback,
    EndPractice,
    TutorAnswer(Step, usize),
    ResumeLesson,
    ShowTop,
    ExplainLesson,
    TutorAudio,
    Dismiss,
    Read,
    Listen,
    Stop,
}

#[derive(Resource, Default)]
struct Interaction {
    current: Option<Arc<Review>>,
    assessment: Option<(Progress, Step)>,
    dismissed: VecDeque<Arc<Review>>,
    job: Option<annie_voice::Job>,
    status: &'static str,
}

pub(super) fn visible_step(
    world: &World,
    receipt: &workspace::DocumentReceipt,
    progress: Progress,
) -> Option<Step> {
    let interaction = world.get_resource::<Interaction>()?;
    let review = interaction.current.as_ref()?;
    let (shown, step) = interaction.assessment?;
    (shown == progress
        && review.generation == receipt.revision
        && !has_rejection(world, &receipt.owner, receipt.revision))
    .then_some(step)
}

impl Interaction {
    fn update(&mut self, review: Arc<Review>, handle: &NativeInterfaceHandle) -> bool {
        if self
            .dismissed
            .iter()
            .any(|seen| seen.session_id == review.session_id && seen.finding == review.finding)
        {
            self.reset();
            return false;
        }
        if self.current.as_deref() != Some(review.as_ref()) {
            self.reset();
            self.current = Some(review);
        }
        if let Some(result) = self.job.as_ref().and_then(annie_voice::Job::finished) {
            self.job = None;
            self.status = "";
            match result {
                annie_voice::Result::Spoken => {}
                annie_voice::Result::Heard(annie_voice::Intent::Dismiss) => {
                    self.dismiss();
                    return false;
                }
                annie_voice::Result::Heard(intent) => {
                    self.speak(intent, handle);
                }
                annie_voice::Result::Unrecognized => self.status = "No command recognized.",
                annie_voice::Result::Unavailable => self.status = "Windows speech is unavailable.",
            }
        }
        true
    }

    fn reset(&mut self) {
        self.current = None;
        self.assessment = None;
        self.job = None;
        self.status = "";
    }

    fn dismiss(&mut self) {
        if let Some(note) = self.current.take() {
            if self.dismissed.len() == 32 {
                self.dismissed.pop_front();
            }
            self.dismissed.push_back(note);
        }
        self.reset();
    }

    fn speak(&mut self, intent: annie_voice::Intent, handle: &NativeInterfaceHandle) {
        let Some(finding) = self
            .current
            .as_ref()
            .and_then(|review| review.finding.as_ref())
        else {
            return;
        };
        let words = if matches!(intent, annie_voice::Intent::Next) {
            format!("Next check. {}", finding.action)
        } else {
            format!(
                "{}. Observed. {} Next check. {}",
                finding.title, finding.observation, finding.action
            )
        };
        self.start(
            annie_voice::Request::Speak(words),
            "Reading the note…",
            handle,
        );
    }

    fn start(
        &mut self,
        request: annie_voice::Request,
        status: &'static str,
        handle: &NativeInterfaceHandle,
    ) {
        match annie_voice::Job::start(request, handle.clone()) {
            Ok(job) => {
                self.job = Some(job);
                self.status = status;
            }
            Err(_) => self.status = "Windows speech is unavailable.",
        }
    }
}

pub(crate) fn reduce(
    world: &mut World,
    handle: &NativeInterfaceHandle,
    engine: &AppState,
    bridge: &SessionBridgeState,
    action: &NativeInterfaceAction,
    command: Command,
) -> Result<Value, String> {
    if !super::super::is_activation(&action.control.input) {
        return Err("Activate an Annie note control".into());
    }
    handle.validate_action(action)?;
    if command == Command::Toggle {
        bridge.native_document_receipt(engine, &action.context)?;
        let result = annie_cloud::toggle(world);
        if !annie_cloud::enabled(world) {
            world.remove_resource::<Rejection>();
            world.remove_resource::<PracticeDocument>();
            annie_tutor::finish(world);
            annie_creative::stop(world);
            if let Some(mut interaction) = world.get_resource_mut::<Interaction>() {
                interaction.reset();
            }
        }
        handle.request_redraw();
        return Ok(result);
    }
    if matches!(
        command,
        Command::CloudApprove | Command::CloudExplain | Command::CloudReconnect
    ) {
        let receipt = bridge.native_document_receipt(engine, &action.context)?;
        let next = match command {
            Command::CloudApprove => annie_cloud::Action::Approve,
            Command::CloudReconnect => annie_cloud::Action::Reconnect,
            _ => annie_cloud::Action::Explain,
        };
        let result = annie_cloud::act(world, handle, receipt, next);
        handle.request_redraw();
        return result;
    }
    if matches!(command, Command::ToggleCreative | Command::OpenIdea) {
        let receipt = bridge.native_document_receipt(engine, &action.context)?;
        let result = if command == Command::ToggleCreative {
            annie_creative::toggle(world)
        } else {
            annie_creative::open(world, receipt)
        };
        handle.request_redraw();
        return result;
    }
    let revision = bridge
        .native_document_receipt(engine, &action.context)?
        .revision;
    let rejected = world
        .get_resource::<Rejection>()
        .filter(|note| note.owner == action.context && note.generation == revision)
        .map(|note| note.finding.clone());
    let draft = annie_creative::draft_note(world, &action.context, revision);
    let cloud = annie_cloud::finding(world, &action.context, revision);
    let tutor = annie_tutor::phase(world, &action.context);
    let mut current = world
        .get_resource_mut::<Interaction>()
        .ok_or("Annie has no current note")?;
    let review = current
        .current
        .as_ref()
        .ok_or("Annie has no current note")?;
    if revision != review.generation
        || (rejected.as_ref() != review.finding.as_ref()
            && draft.as_ref() != review.finding.as_ref()
            && cloud.as_ref() != review.finding.as_ref()
            && !bridge.annie_model_is_current(&action.context, &review.session_id, revision))
    {
        current.reset();
        return Err("Annie is waiting for the current design".into());
    }
    if command == Command::ExplainLesson {
        current.job = None;
        current.status = "";
        let receipt = workspace::DocumentReceipt {
            owner: action.context.clone(),
            revision,
        };
        let result = annie_tutor::explain(world, &receipt);
        handle.request_redraw();
        return result;
    }
    if command == Command::ShowTop {
        current.job = None;
        current.status = "";
        let result = annie_tutor::show_top(world, engine, &action.context, revision);
        handle.request_redraw();
        return result;
    }
    if command == Command::ResumeLesson {
        if tutor.is_none() || rejected.is_none() || rejected.as_ref() != review.finding.as_ref() {
            return Err("The interruption has changed".into());
        }
        current.reset();
        world.remove_resource::<Rejection>();
        handle.request_redraw();
        return Ok(json!({"resumed":true}));
    }
    if let Command::TutorAnswer(step, index) = command {
        current.job = None;
        let result = annie_tutor::answer(
            world,
            workspace::DocumentReceipt {
                owner: action.context.clone(),
                revision,
            },
            step,
            index,
        );
        handle.request_redraw();
        return result;
    }
    if command == Command::TutorAudio && tutor.is_some() {
        current.job = None;
        current.status = "";
        let muted = annie_tutor::toggle_audio(world);
        handle.request_redraw();
        return Ok(json!({"muted":muted}));
    }
    if command == Command::EndPractice {
        if tutor.is_some() {
            current.reset();
            annie_tutor::finish(world);
            handle.request_redraw();
            return Ok(json!({"practice_ended":true}));
        }
        if practice_document(world) != Some(action.context.document_id.as_str()) {
            return Err("The practice document changed".into());
        }
        world.remove_resource::<PracticeDocument>();
        handle.request_redraw();
        return Ok(json!({"practice_ended":true}));
    }
    if command == Command::Inspect {
        let finding = review
            .finding
            .as_ref()
            .ok_or("The finding is unavailable")?;
        let body = finding.body_id;
        if let Some(body) = body {
            if !annie_tutor::can_inspect(
                world,
                &workspace::DocumentReceipt {
                    owner: action.context.clone(),
                    revision,
                },
                body,
            ) {
                return Err("Select the whole practice body again".into());
            }
            return measure::inspect_body(world, engine, bridge, &action.context, body);
        }
        let outcome = history::reveal_failure(world, &action.context, revision)?;
        handle.request_redraw();
        return Ok(outcome);
    }
    if command == Command::CopyFeedback {
        let finding = review
            .finding
            .as_ref()
            .ok_or("The finding is unavailable")?;
        let report = format!(
            "Annie prototype feedback · model revision {revision}
{}
Observed · {}
Next check · {}

What worked or needs improvement?
",
            finding.title, finding.observation, finding.action
        );
        world
            .get_resource_mut::<bevy::clipboard::Clipboard>()
            .ok_or("Native clipboard unavailable")?
            .set_text(report)
            .map_err(|error| format!("Cannot copy Annie feedback: {error:?}"))?;
        world.resource_mut::<Interaction>().status = "Feedback note copied.";
        handle.request_redraw();
        return Ok(json!({"copied":true}));
    }
    match command {
        Command::Dismiss => current.dismiss(),
        Command::Stop => {
            current.job = None;
            current.status = "";
        }
        Command::Read if annie_voice::AVAILABLE && current.job.is_none() => {
            if let Some(finding) = review.finding.as_ref().filter(|_| tutor.is_some()) {
                let mut words = format!(
                    "{} {} {}",
                    finding.title, finding.observation, finding.action
                );
                if let Some(extra) = &cloud {
                    words.push(' ');
                    words.push_str(&lesson_caption(extra));
                }
                current.start(annie_voice::Request::Speak(words), "Speaking…", handle);
            } else {
                current.speak(annie_voice::Intent::Read, handle);
            }
        }
        Command::Listen
            if annie_voice::AVAILABLE && voice_input_enabled() && current.job.is_none() =>
        {
            current.start(
                annie_voice::Request::Listen,
                "Listening for read note, next check, or dismiss note.",
                handle,
            )
        }
        _ => return Err("Annie's voice control is unavailable".into()),
    }
    handle.request_redraw();
    Ok(json!({"handled":true}))
}

fn voice_input_enabled() -> bool {
    std::env::var_os("LIMO_CAD_ANNIE_VOICE_INPUT").as_deref() == Some(std::ffi::OsStr::new("1"))
}

impl Watch {
    /// Read the small commit first. Decode and evaluate the model only for
    /// a new owner, revision, or practice request. The UI validates the same
    /// committed revision before exposing the result.
    pub(super) fn poll(&mut self, feed: &Feed, directory: &Path) -> bool {
        if !feed.enabled.load(Ordering::Acquire) {
            self.local = None;
            return feed.replace(None);
        }
        let now = Instant::now();
        if now < self.next {
            return false;
        }
        self.next = now + POLL_PERIOD;
        let local = self.local_review(feed, directory);
        let practice = self
            .local
            .as_ref()
            .is_some_and(|(_, practice, note)| *practice || note.assessment.is_some());
        let external = (!practice).then(|| annie::read(directory).ok()).flatten();
        let review = local
            .filter(|note| note.review.finding.is_some())
            .or_else(|| {
                external
                    .filter(|review| review.finding.is_some())
                    .map(|review| Note {
                        review: Arc::new(review),
                        assessment: None,
                    })
            });
        feed.replace(review)
    }

    fn local_review(&mut self, feed: &Feed, directory: &Path) -> Option<Note> {
        let receipt = committed_receipt(directory).ok()?;
        if directory.file_name().and_then(std::ffi::OsStr::to_str)
            != Some(receipt.session_id.as_str())
        {
            return None;
        }
        let practice = feed.practice.lock().ok()?.as_deref() == Some(receipt.document_id.as_str());
        let tutor = feed
            .tutor
            .lock()
            .ok()?
            .as_ref()
            .filter(|(document, _)| document == &receipt.document_id)
            .map(|(_, phase)| *phase);
        if let Some((previous, was_practice, note)) = &self.local {
            if previous.session_id == receipt.session_id
                && previous.epoch == receipt.epoch
                && previous.engine_revision == receipt.engine_revision
                && *was_practice == practice
                && note.assessment.map(|(progress, _)| progress) == tutor
            {
                return Some(note.clone());
            }
        }
        let publication = read_committed(directory).ok()?;
        if publication.receipt() != &receipt {
            return None;
        }
        let model = serde_json::from_str(publication.snapshot().model_json()).ok()?;
        let (finding, assessment) = match tutor {
            Some(progress) => {
                let (finding, step) = annie_tutor::feedback(&model, progress);
                (Some(finding), Some((progress, step)))
            }
            None => (
                finding::for_model(&model, practice)
                    .map(finding::Candidate::into_finding)
                    .or_else(|| practice.then(annie_tutor::open_practice)),
                None,
            ),
        };
        let note = Note {
            review: Arc::new(Review {
                session_id: receipt.session_id.clone(),
                generation: receipt.engine_revision,
                finding,
            }),
            assessment,
        };
        self.local = Some((receipt, practice, note.clone()));
        Some(note)
    }
}

impl Feed {
    pub(super) fn configure(
        &self,
        enabled: bool,
        practice: Option<&str>,
        tutor: Option<(&str, annie_tutor::Progress)>,
    ) {
        if let Ok(mut state) = self.tutor.lock() {
            if state
                .as_ref()
                .map(|(document, phase)| (document.as_str(), *phase))
                != tutor
            {
                *state = tutor.map(|(document, phase)| (document.into(), phase));
            }
        }
        if let Ok(mut current) = self.practice.lock() {
            if current.as_deref() != practice {
                *current = practice.map(str::to_owned);
            }
        }
        self.enabled.store(enabled, Ordering::Release);
    }

    fn replace(&self, review: Option<Note>) -> bool {
        let Ok(mut latest) = self.latest.lock() else {
            return false;
        };
        if *latest == review {
            return false;
        }
        *latest = review;
        true
    }

    fn current(
        &self,
        services: &NativeServices,
        owner: &DocumentContext,
        generation: u64,
        progress: Option<Progress>,
    ) -> Option<Note> {
        let note = self.latest.lock().ok()?.clone()?;
        if note.assessment.map(|(p, _)| p) != progress {
            return None;
        }
        let review = &note.review;
        (review.generation == generation
            && review.finding.is_some()
            && services
                .bridge
                .annie_model_is_current(owner, &review.session_id, generation))
        .then_some(note)
    }
}

impl State {
    /// Returns the amount of browser space reserved for the current finding
    /// and the corresponding accessible surface caption.
    pub(super) fn synchronize(
        &mut self,
        world: &mut World,
        services: &NativeServices,
        owner: &DocumentContext,
        generation: u64,
        camera: Entity,
        sidebar: Rect,
    ) -> (f32, Option<Surface>) {
        // Give model/browser controls priority on compact windows.
        let rejection = world
            .get_resource::<Rejection>()
            .filter(|note| note.owner == *owner && note.generation == generation);
        let has_rejection = rejection.is_some();
        let coaching = annie_cloud::finding(world, owner, generation);
        let progress = annie_tutor::active(world, owner);
        let in_lesson = progress.is_some();
        let local_note = (!in_lesson)
            .then(|| coaching.clone())
            .flatten()
            .or_else(|| rejection.map(|note| note.finding.clone()))
            .or_else(|| annie_creative::draft_note(world, owner, generation));
        let note = if let Some(finding) = local_note {
            services
                .bridge
                .session_id_for_window(&owner.window_id)
                .ok()
                .flatten()
                .map(|session_id| Note {
                    assessment: None,
                    review: Arc::new(Review {
                        session_id,
                        generation,
                        finding: Some(finding),
                    }),
                })
        } else {
            self.feed.current(services, owner, generation, progress)
        };
        let assessment = note.as_ref().and_then(|n| n.assessment);
        let review = note.map(|n| n.review);
        let finding = review.as_deref().and_then(|review| review.finding.as_ref());
        let Some(finding) = finding.filter(|finding| {
            sidebar.width() >= 214.
                && sidebar.height() >= 462.
                && (has_rejection
                    || native_viewport::annie_review_visible(
                        world,
                        &owner.document_id,
                        finding.body_id,
                    ))
        }) else {
            self.hide(world);
            return (0., None);
        };
        let handle = world.resource::<NativeInterfaceHandle>().clone();
        world.init_resource::<Interaction>();
        let mut interaction = world.resource_mut::<Interaction>();
        if !interaction.update(
            Arc::clone(review.as_ref().expect("the finding belongs to this review")),
            &handle,
        ) {
            self.hide(world);
            return (0., None);
        }
        interaction.assessment = assessment;
        let tutor = progress.map(|(activity, _)| activity);
        let step = assessment.map(|(_, step)| step);
        let choices = tutor
            .zip(step)
            .and_then(|(activity, step)| activity.choices(step).map(|options| (options, step)));
        let passed = tutor.filter(|_| step == Some(Step::Complete));
        if tutor.is_some() && !has_rejection {
            presentation::hide_finished(world, owner);
        }
        if tutor.is_some()
            && !has_rejection
            && !camera_motion_active(world)
            && annie_voice::AVAILABLE
        {
            let words = format!(
                "{} {} {}",
                finding.title, finding.observation, finding.action
            );
            if annie_tutor::narration(world, &words) {
                world.resource_mut::<Interaction>().start(
                    annie_voice::Request::Speak(words),
                    "Speaking…",
                    &handle,
                );
            }
        }
        let interaction = world.resource::<Interaction>();
        let voice_status = interaction.status;
        let voice_active = interaction.job.is_some();

        let target = AnnieTarget {
            document: owner.document_id.clone(),
            body_id: finding
                .body_id
                .filter(|&id| native_viewport::interface_visible_occurrences(world, id).len() == 1),
            teaching: in_lesson,
            viseme: interaction.job.as_ref().and_then(annie_voice::Job::viseme),
            expression: if has_rejection
                || annie_tutor::phase(world, owner).is_some_and(|phase| {
                    matches!(
                        phase,
                        annie_tutor::Phase::RetryPrediction | annie_tutor::Phase::RetryTransfer
                    )
                })
                || matches!(step, Some(Step::Adjust | Step::Repair))
            {
                AnnieExpression::Curious
            } else if annie_tutor::phase(world, owner) == Some(annie_tutor::Phase::Explain) {
                AnnieExpression::Explain
            } else if choices.is_some() {
                AnnieExpression::Question
            } else if passed.is_some() {
                AnnieExpression::Encourage
            } else {
                AnnieExpression::Rest
            },
        };
        if world.get_resource::<AnnieTarget>() != Some(&target) {
            world.insert_resource(target);
        }
        let lesson = match finding.lesson.as_deref() {
            Some("box-width") => Some("box-width"),
            Some("hole-edge-clearance") => Some("hole-edge-clearance"),
            _ => None,
        };
        let lesson_coaching = coaching
            .as_ref()
            .filter(|_| tutor.is_some())
            .map(lesson_caption);
        let height: f32 = if lesson_coaching.is_some() {
            388.
        } else if lesson.is_some() || tutor.is_some() {
            310.
        } else {
            278.
        };
        let origin = Vec2::new(sidebar.min.x + 8., sidebar.max.y - height - 8.);
        let bounds = Rect::from_corners(origin, origin + Vec2::new(sidebar.width() - 16., height));
        let theme = crate::native_viewport::ui::theme(world);
        let visual = Visual {
            bounds,
            camera,
            palette: [theme.header, theme.edge, theme.ink, theme.mute],
            lines: if tutor.is_some() && !has_rejection {
                vec![
                    "Annie".into(),
                    finding.title.clone(),
                    finding.observation.clone(),
                    finding.action.clone(),
                ]
            } else {
                card_lines(finding)
            },
            lesson,
            inspectable: (!has_rejection
                && finding.body_id.is_none()
                && history::annie_has_failure(world, owner, generation))
                || ((step == Some(Step::Inspect) || tutor.is_none_or(|a| !a.needs_measurement()))
                    && finding.body_id.is_some_and(|id| {
                        native_viewport::interface_visible_occurrences(world, id).len() == 1
                    })),
            interrupted: has_rejection && in_lesson,
            explanation: passed.map(|_| {
                if matches!(progress, Some((_, annie_tutor::Phase::Explain))) {
                    "Back"
                } else {
                    "Why?"
                }
            }),
            practice: practice_document(world) == Some(owner.document_id.as_str()),
            tutor: tutor.is_some(),
            choices,
            next_lesson: passed
                .and_then(annie_tutor::Activity::next)
                .map(annie_tutor::Activity::recipe),
            demonstration: tutor.map(|a| a.demonstration(step)),
            muted: tutor.is_some() && annie_tutor::muted(world),
            coaching: lesson_coaching.clone(),
            voice_status,
            voice_active,
        };
        if self.card.as_ref().is_none_or(|card| card.visual != visual) {
            self.remove_panel(world);
            let entity = spawn_panel(world, theme, &visual);
            self.card = Some(Card { entity, visual });
        }
        (
            height + 16.,
            Some(Surface {
                name: SURFACE.into(),
                text: Some({
                    let mut text = format!(
                        "{}\nObserved · {}\nNext check · {}",
                        finding.title, finding.observation, finding.action
                    );
                    if let Some(extra) = lesson_coaching.as_deref() {
                        text.push('\n');
                        text.push_str(extra);
                    }
                    if !voice_status.is_empty() {
                        text.push('\n');
                        text.push_str(voice_status);
                    }
                    text
                }),
            }),
        )
    }

    pub(super) fn clear(&mut self, world: &mut World, handle: &NativeInterfaceHandle) {
        if self.card.is_some() {
            self.hide(world);
            if let Some(mut frame) = handle.frame() {
                frame.surfaces.retain(|surface| surface.name != SURFACE);
                let _ = handle.present(frame);
            }
        }
    }

    pub(super) fn hide(&mut self, world: &mut World) {
        if let Some(mut review) = world.get_resource_mut::<Interaction>() {
            review.reset();
        }
        self.remove_panel(world);
        world.remove_resource::<AnnieTarget>();
    }

    fn remove_panel(&mut self, world: &mut World) {
        if let Some(card) = self.card.take() {
            world.despawn(card.entity);
        }
    }
}

// Use exactly the same bounded words for the extra caption and Read aloud.
fn lesson_caption(note: &Finding) -> String {
    format!(
        "{} {}",
        compact(&note.observation, 55),
        compact(&note.action, 70)
    )
}

fn card_lines(finding: &Finding) -> Vec<String> {
    vec![
        "Annie".into(),
        compact(&finding.title, 50),
        format!("Observed · {}", compact(&finding.observation, 117)),
        format!("Next check · {}", compact(&finding.action, 109)),
    ]
}

fn compact(value: &str, limit: usize) -> String {
    let Some((end, _)) = value.char_indices().nth(limit) else {
        return value.to_owned();
    };
    let prefix = &value[..end];
    let prefix = prefix
        .rsplit_once(char::is_whitespace)
        .filter(|(before, _)| before.chars().count() >= limit / 2)
        .map_or(prefix, |(before, _)| before);
    format!("{prefix}…")
}

fn spawn_panel(world: &mut World, theme: ViewportUiTheme, visual: &Visual) -> Entity {
    let assets = world.resource::<ViewportUiAssets>().clone();
    let panel = world
        .spawn((
            Name::new("Annie review"),
            UiTargetCamera(visual.camera),
            Node {
                position_type: PositionType::Absolute,
                left: px(visual.bounds.min.x),
                top: px(visual.bounds.min.y),
                width: px(visual.bounds.width()),
                height: px(visual.bounds.height()),
                border: UiRect::all(px(1.)),
                padding: UiRect::all(px(10.)),
                flex_direction: FlexDirection::Column,
                row_gap: px(5.),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(theme.header.with_alpha(1.)),
            BorderColor::all(theme.edge),
            ZIndex(18),
            bevy::picking::Pickable::IGNORE,
        ))
        .id();
    for (index, line) in visual.lines.iter().enumerate() {
        let emphasized = index <= 1;
        world.spawn((
            ChildOf(panel),
            Node {
                overflow: Overflow::clip(),
                flex_shrink: 0.,
                max_height: px([16., 35., 66., 65.][index]),
                ..default()
            },
            Text::new(line.clone()),
            TextLayout::new(Justify::Left, bevy::text::LineBreak::WordOrCharacter),
            theme.text(
                &assets,
                if emphasized { 13. } else { 12. },
                if emphasized {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::NORMAL
                },
            ),
            TextColor(if index == 0 { theme.mute } else { theme.ink }),
            bevy::picking::Pickable::IGNORE,
        ));
    }
    if let Some(coaching) = &visual.coaching {
        world.spawn((
            ChildOf(panel),
            Node {
                flex_shrink: 0.,
                overflow: Overflow::clip(),
                max_height: px(82.),
                ..default()
            },
            Text::new(coaching.clone()),
            TextLayout::new(Justify::Left, bevy::text::LineBreak::WordOrCharacter),
            theme.text(&assets, 12., FontWeight::NORMAL),
            TextColor(theme.ink),
            bevy::picking::Pickable::IGNORE,
        ));
    }
    if !visual.voice_status.is_empty() {
        world.spawn((
            ChildOf(panel),
            Node {
                flex_shrink: 0.,
                ..default()
            },
            Text::new(visual.voice_status),
            TextLayout::new(Justify::Left, bevy::text::LineBreak::WordOrCharacter),
            theme.text(&assets, 11., FontWeight::NORMAL),
            TextColor(theme.mute),
            bevy::picking::Pickable::IGNORE,
        ));
    }
    let row = world
        .spawn((
            ChildOf(panel),
            Node {
                width: percent(100),
                column_gap: px(4.),
                flex_shrink: 0.,
                ..default()
            },
            bevy::picking::Pickable::IGNORE,
        ))
        .id();
    let mut buttons = if visual.tutor || visual.practice {
        Vec::new()
    } else {
        vec![("Dismiss", Command::Dismiss)]
    };
    if annie_voice::AVAILABLE {
        if visual.voice_active {
            buttons.push(("Stop voice", Command::Stop));
        } else if visual.tutor {
            buttons.push(("Read aloud", Command::Read));
        } else {
            buttons.push(("Read note", Command::Read));
            if !visual.practice && voice_input_enabled() {
                buttons.push(("Listen", Command::Listen));
            }
        }
        if visual.tutor {
            buttons.push((
                if visual.muted {
                    "Unmute lesson"
                } else {
                    "Mute lesson"
                },
                Command::TutorAudio,
            ));
        }
    }
    for (label, command) in buttons {
        let button = spawn_button(
            &mut world.commands(),
            visual.camera,
            Node {
                flex_grow: 1.,
                height: px(27.),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px(1.)),
                ..default()
            },
            InterfaceControl::button(SURFACE, label),
            theme,
            &assets,
        );
        world.flush();
        world.entity_mut(button).insert(ChildOf(row));
        if bind_command(world, button, NativeCommand::Annie(command)).is_err() {
            world.despawn(button);
        }
    }

    let mut actions = vec![("Copy feedback", NativeCommand::Annie(Command::CopyFeedback))];
    if visual.tutor {
        actions.clear();
        if visual.interrupted {
            actions.push((
                "Back to lesson",
                NativeCommand::Annie(Command::ResumeLesson),
            ));
        } else if let Some(([left, right], step)) = visual.choices {
            actions.extend([
                (left, NativeCommand::Annie(Command::TutorAnswer(step, 0))),
                (right, NativeCommand::Annie(Command::TutorAnswer(step, 1))),
            ]);
        } else if visual.inspectable {
            actions.push(("Inspect", NativeCommand::Annie(Command::Inspect)));
        }
    } else if visual.practice {
        actions.push(("End practice", NativeCommand::Annie(Command::EndPractice)));
    }
    if visual.inspectable && !visual.tutor {
        actions.insert(0, ("Inspect", NativeCommand::Annie(Command::Inspect)));
    }
    if let Some(id) = visual.next_lesson {
        actions.push((
            "Next lesson",
            NativeCommand::File(files::FileCommand::OpenExample(id.into())),
        ));
    }
    let action_row = world
        .spawn((
            ChildOf(panel),
            Node {
                width: percent(100.),
                column_gap: px(4.),
                flex_shrink: 0.,
                ..default()
            },
            bevy::picking::Pickable::IGNORE,
        ))
        .id();
    for (label, command) in actions {
        let button = spawn_button(
            &mut world.commands(),
            visual.camera,
            Node {
                flex_grow: 1.,
                height: px(27.),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px(1.)),
                ..default()
            },
            InterfaceControl::button(SURFACE, label),
            theme,
            &assets,
        );
        world.flush();
        world.entity_mut(button).insert(ChildOf(action_row));
        if bind_command(world, button, command).is_err() {
            world.despawn(button);
        }
    }

    if let Some(demonstration) = visual.demonstration {
        let row = world
            .spawn((
                ChildOf(panel),
                Node {
                    width: percent(100.),
                    column_gap: px(4.),
                    flex_shrink: 0.,
                    ..default()
                },
                bevy::picking::Pickable::IGNORE,
            ))
            .id();
        let mut controls = vec![("Show me", demonstration.command())];
        if let Some(label) = visual.explanation {
            controls.push((label, NativeCommand::Annie(Command::ExplainLesson)));
        }
        controls.push(("End lesson", NativeCommand::Annie(Command::EndPractice)));
        for (label, command) in controls {
            let button = spawn_button(
                &mut world.commands(),
                visual.camera,
                Node {
                    flex_grow: 1.,
                    height: px(27.),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    border: UiRect::all(px(1.)),
                    ..default()
                },
                InterfaceControl::button(SURFACE, label),
                theme,
                &assets,
            );
            world.flush();
            world.entity_mut(button).insert(ChildOf(row));
            if bind_command(world, button, command).is_err() {
                world.despawn(button);
            }
        }
    }

    if let Some(lesson) = visual.lesson {
        let button = spawn_button(
            &mut world.commands(),
            visual.camera,
            Node {
                width: percent(100),
                height: px(27.),
                flex_shrink: 0.,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px(1.)),
                ..default()
            },
            InterfaceControl::button(SURFACE, "Open practice lesson"),
            theme,
            &assets,
        );
        world.flush();
        world.entity_mut(button).insert(ChildOf(panel));
        if bind_command(
            world,
            button,
            NativeCommand::File(files::FileCommand::OpenExample(lesson.into())),
        )
        .is_err()
        {
            world.despawn(button);
        }
    }
    panel
}
