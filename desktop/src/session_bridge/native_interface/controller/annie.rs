use super::*;
use crate::native_viewport::{AnnieExpression, AnnieTarget};
use limo_cad_project_file::PublicationReceipt;
use limo_cad_session_publication::{
    annie::{self, finding, Review},
    committed_receipt, read_committed,
};
use std::{path::Path, time::Instant};

pub(super) use limo_cad_session_publication::annie::Finding;

use annie_tutor::{Progress, Step, Topic};
#[path = "annie_bench.rs"]
mod bench;
#[path = "annie_panel.rs"]
mod panel;
pub(crate) use bench::Local;
pub(super) use bench::{hinge_copy, pin_moved, shelf_depths, WidthPlan};
pub(super) fn reviewing_measurement(world: &World) -> bool {
    bench::reviewing_measurement(world)
}
pub(crate) fn answering_edit(world: &World) -> bool {
    bench::answering_edit(world)
}
pub(super) fn answering_joint(world: &World) -> bool {
    bench::answering_joint(world)
}
pub(super) fn answering_cam(world: &World) -> bool {
    bench::answering_cam(world)
}
pub(super) fn answering_paper(world: &World) -> bool {
    bench::answering_paper(world)
}
pub(super) fn answering_order(world: &World) -> bool {
    bench::answering_order(world)
}
pub(super) fn can_ask_here(world: &World, owner: &DocumentContext) -> bool {
    bench::offered(world, owner)
}

#[derive(Clone, PartialEq)]
struct Note {
    stock: Option<annie_tutor::ladder::ChangedStock>,
    part: Option<annie_tutor::Evidence>,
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
    let missing_face = details.and_then(|detail| {
        detail
            .strip_prefix("referenced face ")?
            .strip_suffix(" is not available")?
            .parse::<u64>()
            .ok()
    });
    let Some(finding) = annie_tutor::rejection(operation, missing_face) else {
        return;
    };
    // Two failures can have different causes without any change in the CAD revision.
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    world.insert_resource(Rejection {
        serial: NEXT.fetch_add(1, Ordering::Relaxed),
        event: json!({"phase":"rejected","operation":operation,"missing_face":missing_face}),
        owner: owner.clone(),
        generation,
        finding,
    });
}

struct Card {
    entity: Entity,
    visual: Visual,
}

#[derive(PartialEq, Clone, Copy)]
struct SweepControls {
    show_timing: bool,
    plan: Option<(&'static str, bool)>,
    generation: u64,
    before: bool,
    flag: bool,
    offer_rate: bool,
    show_extreme: Option<(usize, bool)>,
}

#[derive(PartialEq)]
struct Visual {
    bounds: Rect,
    camera: Entity,
    palette: [Color; 4],
    lines: Vec<String>,
    lesson: Option<&'static str>,
    local: bool,
    turn: Option<bench::Turn>,
    inspectable: bool,
    last_cut: bool,
    sweep: Option<SweepControls>,
    fit: Option<[&'static str; 3]>,
    openings: bool,
    restored_rim: bool,
    wheel_order: bool,
    draft_kind: Option<annie_creative::Kind>,
    draft_source: Option<DocumentContext>,
    can_build: bool,
    practice: bool,
    tutor: bool,
    choices: Option<([&'static str; 2], Step)>,
    interrupted: bool,
    explanation: Option<&'static str>,
    has_reading: bool,
    next_lesson: Option<&'static str>,
    transfer_copy: Option<&'static str>,
    demonstration: Option<annie_tutor::Demonstration>,
    muted: bool,
    topic: Option<Topic>,
    wonder: &'static str,
    page: usize,
    pages: usize,
    voice_status: &'static str,
    voice_active: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Command {
    Toggle,
    Here(Local),
    CloudApprove,
    CloudExplain,
    CloudReconnect,
    ToggleCreative,
    OpenIdea,
    OpenClearance { pass: u64, cut: bool },
    Inspect,
    ShowRim,
    ShowPins,
    Opening(usize),
    CopyFeedback,
    EndPractice,
    TutorAnswer(Step, usize),
    OpenTransfer(&'static str),
    ResumeLesson,
    ShowTop,
    ExplainLesson,
    Discuss(Option<Topic>),
    QuestionInput,
    OrderInput(usize),
    BuildOrder,
    BuildDrives,
    ViewDrive,
    ViewCam,
    ViewArm,
    Ask,
    Page(usize),
    TutorAudio,
    Dismiss,
    Read,
    Listen,
    Stop,
}

#[derive(Resource, Default)]
struct Interaction {
    rim: Option<(u64, f64)>,
    coupon: Option<(u64, u16)>,
    order: [Option<u16>; 3],
    query: annie_tutor::Query,
    topic: Option<Topic>,
    page: usize,
    pages: usize,
    words: String,
    auto_read: bool,
    extra: Option<Finding>,
    current: Option<Arc<Review>>,
    assessment: Option<(Progress, Step)>,
    dismissed: VecDeque<Arc<Review>>,
    job: Option<annie_voice::Job>,
    status: &'static str,
}

pub(super) fn question(
    world: &World,
    receipt: &workspace::DocumentReceipt,
    progress: Progress,
) -> Option<Topic> {
    let state = world.get_resource::<Interaction>()?;
    (state.assessment?.0 == progress
        && state.current.as_ref()?.generation == receipt.revision
        && !has_rejection(world, &receipt.owner, receipt.revision))
    .then_some(state.topic)
    .flatten()
}

pub(super) fn visible_step(
    world: &World,
    receipt: &workspace::DocumentReceipt,
    progress: Progress,
) -> Option<Step> {
    let interaction = world.get_resource::<Interaction>()?;
    let review = interaction.current.as_ref()?;
    let (shown, step) = interaction.assessment?;
    (interaction.topic.is_none()
        && interaction.page == 0
        && shown == progress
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
        self.order = [None; 3];
        self.rim = None;
        self.coupon = None;
        self.topic = None;
        self.query = Default::default();
        self.extra = None;
        self.page = 0;
        self.pages = 0;
        self.words.clear();
        self.auto_read = false;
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
    if !super::super::is_activation(&action.control.input)
        && !matches!(
            (command, &action.control.input),
            (
                Command::QuestionInput | Command::OrderInput(_),
                ControlInput::SetValue(_)
            )
        )
    {
        return Err("Activate an Annie note control".into());
    }
    handle.validate_action(action)?;
    if command == Command::Toggle {
        bridge.native_document_receipt(engine, &action.context)?;
        let result = annie_cloud::toggle(world);
        if !annie_cloud::enabled(world) {
            world.remove_resource::<bench::Session>();
            world.remove_resource::<bench::Pending>();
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
    if let Command::OpenClearance { pass, cut } = command {
        let receipt = bridge.native_document_receipt(engine, &action.context)?;
        let result = annie_creative::clearance::open(world, receipt, pass, cut);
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
    let receipt = bridge.native_document_receipt(engine, &action.context)?;
    if let Command::Here(local) = command {
        let result = if local == Local::Edit {
            let id = bench::edit_target(world, &receipt)?;
            let change = history::reduce(
                world,
                handle,
                engine,
                bridge,
                action,
                &history::HistoryCommand::Edit(id),
            )?;
            // Only the prediction survives the switch into the real editor.
            // Never leave a spoken result attached to an editable preview.
            world.remove_resource::<bench::Session>();
            if let Some(mut state) = world.get_resource_mut::<Interaction>() {
                state.reset();
            }
            Ok(change)
        } else {
            bench::act(world, engine, bridge, receipt, local)
        };
        handle.request_redraw();
        return result;
    }
    let local = world.contains_resource::<bench::Session>();
    if local && !bench::valid(world, &receipt) {
        return Err("The workbench changed. Choose Ask here again.".into());
    }
    if command == Command::BuildDrives {
        if !bench::displayed(world).is_some_and(|(_, _, page)| page == Local::PlanDrives) {
            return Err("Review the motion plan first".into());
        }
        let plan = assembly::sweep(world, &receipt.owner, receipt.revision)
            .as_ref()
            .and_then(annie_creative::motion_brief)
            .ok_or("The sweep changed. Check it again.")?;
        assembly::reduce(
            world,
            handle,
            engine,
            bridge,
            action,
            &assembly::Command::Show(false),
        )?;
        world.remove_resource::<bench::Session>();
        world.resource_mut::<Interaction>().reset();
        let hinge = matches!(plan, annie_creative::Brief::Hinge(_));
        annie_creative::plan_motion(world, receipt, plan);
        handle.request_redraw();
        return Ok(if hinge {
            json!({"creative":true,"hinge_layouts":true})
        } else {
            json!({"creative":true,"slide_drives":true})
        });
    }
    let revision = receipt.revision;
    let rejected = world
        .get_resource::<Rejection>()
        .filter(|note| note.owner == action.context && note.generation == revision)
        .map(|note| note.finding.clone());
    if command == Command::ViewArm {
        let Some(annie_creative::Kind::Arm(target)) =
            annie_creative::draft_kind(world, &action.context, revision)
                .filter(|_| bench::offered(world, &action.context))
        else {
            return Err("Return to the unchanged arm to check its travel".into());
        };
        let body = annie_creative::draft_note(world, &action.context, revision)
            .and_then(|v| v.body_id)
            .ok_or("Choose the pivot and the flag again in Measure")?;
        let result = measure::inspect_arm(world, engine, bridge, &receipt, body, target)?;
        handle.request_redraw();
        return Ok(result);
    }
    if command == Command::ViewCam {
        if !bench::offered(world, &action.context)
            || annie_creative::draft_kind(world, &action.context, revision)
                != Some(annie_creative::Kind::Cam)
        {
            return Err("Return to the current cam before opening Measure".into());
        }
        let body = annie_creative::draft_note(world, &action.context, revision)
            .and_then(|v| v.body_id)
            .ok_or("Pick the flat end of the disk in Measure")?;
        let result = measure::inspect_cam(world, engine, bridge, &action.context, body)?;
        handle.request_redraw();
        return Ok(result);
    }
    if command == Command::ViewDrive {
        if annie_creative::draft_kind(world, &action.context, revision)
            != Some(annie_creative::Kind::Drive)
            || !bench::offered(world, &action.context)
        {
            return Err("Return to the current drive before opening Motion".into());
        }
        let result = assembly::reduce(
            world,
            handle,
            engine,
            bridge,
            action,
            &assembly::Command::Show(true),
        )?;
        assembly::select_motion(world);
        handle.request_redraw();
        return Ok(result);
    }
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
        || (!local
            && rejected.as_ref() != review.finding.as_ref()
            && draft.as_ref() != review.finding.as_ref()
            && cloud.as_ref() != review.finding.as_ref()
            && !bridge.annie_model_is_current(&action.context, &review.session_id, revision))
    {
        current.reset();
        return Err("Annie is waiting for the current design".into());
    }
    if matches!(
        command,
        Command::Discuss(_)
            | Command::QuestionInput
            | Command::Ask
            | Command::OrderInput(_)
            | Command::BuildOrder
    ) {
        if local {
            if !matches!(
                command,
                Command::Discuss(None | Some(Topic::Write)) | Command::Ask | Command::QuestionInput
            ) {
                return Err("Choose a local question".into());
            }
            let result = panel::discuss(world, handle, action, command)?;
            if command == Command::Ask
                && world.resource::<Interaction>().topic == Some(Topic::Reply)
            {
                bench::sample_requested(world, engine, bridge, &receipt);
            }
            return Ok(result);
        }
        let (shown, shown_step) = current.assessment.ok_or("The task has changed")?;
        if matches!(command, Command::Discuss(Some(Topic::Recap(_))))
            && shown_step != Step::Complete
        {
            return Err("Finish the guided check first".into());
        }
        if tutor != Some(shown.1) || rejected.is_some() || current.page != 0 {
            return Err("Return to the current task first".into());
        }
        if command == Command::BuildOrder {
            let (body, bore) = current.coupon.ok_or("Check your coupon again")?;
            if current.topic != Some(Topic::Quote) || shown.1 != annie_tutor::Phase::Complete {
                return Err("Review the current order first".into());
            }
            let (_, order) = annie_creative::order::quote(bore, current.order, false);
            let receipt = workspace::DocumentReceipt {
                owner: action.context.clone(),
                revision,
            };
            if !annie_tutor::ladder::coupon(world, &receipt, body, bore) {
                return Err("Check the opening again".into());
            }
            let result =
                annie_creative::submit(world, receipt, order.ok_or("Check the wheel sizes")?)?;
            panel::discuss(world, handle, action, Command::Discuss(None))?;
            return Ok(result);
        }
        return panel::discuss(world, handle, action, command);
    }
    if let Command::Page(page) = command {
        if page >= current.pages
            || current.topic.is_some()
            || (tutor.is_some() && cloud != current.extra)
        {
            return Err("The answer has changed".into());
        }
        current.job = None;
        current.status = "";
        current.page = page;
        handle.request_redraw();
        return Ok(json!({"page":page+1}));
    }
    if let Command::OpenTransfer(name) = command {
        let offered = annie_tutor::active(world, &action.context).and_then(|progress| {
            progress
                .0
                .transfer_copy(visible_step(world, &receipt, progress)?)
        });
        if offered != Some(name) {
            return Err("Return to the current lesson question first".into());
        }
        return files::open_workshop_copy(world, &action.context, name, |_| {});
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
    if command == Command::ShowPins {
        current.job = None;
        current.status = "";
        if rejected.is_some()
            || !annie_tutor::active(world, &action.context).is_some_and(|(a, _)| a.pins())
        {
            return Err("The demonstration has changed".into());
        }
        let result = view::apply(
            engine,
            world,
            &action.context,
            revision,
            NativeCommand::Orient(ViewDirection::Top),
        )?;
        assembly::show_pins(world);
        handle.request_redraw();
        return Ok(result);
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
    if command == Command::ShowRim {
        let (body, diameter) = current.rim.ok_or("Find the current rim first")?;
        let receipt = workspace::DocumentReceipt {
            owner: action.context.clone(),
            revision,
        };
        let edge = annie_tutor::ladder::demonstration(world, &receipt, body, diameter)
            .ok_or("Check the current opening again")?;
        return measure::show_rim(world, engine, bridge, &action.context, body, edge);
    }
    if let Command::Opening(index) = command {
        let body = review
            .finding
            .as_ref()
            .and_then(|f| f.body_id)
            .ok_or("No current opening")?;
        let receipt = workspace::DocumentReceipt {
            owner: action.context.clone(),
            revision,
        };
        let edge = annie_tutor::ladder::pick(world, &receipt, body, index)
            .ok_or("Check the current opening again")?;
        return measure::inspect(
            world,
            engine,
            bridge,
            &action.context,
            body,
            limo_cad_occt::measurement::MeasurementTarget::Edge { edge_id: edge },
        );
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
            return measure::inspect(
                world,
                engine,
                bridge,
                &action.context,
                body,
                limo_cad_occt::measurement::MeasurementTarget::Body,
            );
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
            if tutor.is_some() || local {
                let words = current.words.clone();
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
                        stock: None,
                        part: None,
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
        let (finding, assessment, part) = match tutor {
            Some(progress) => {
                let (finding, step, part) = annie_tutor::feedback(&model, progress);
                (Some(finding), Some((progress, step)), part)
            }
            None => (
                finding::for_model(&model, practice)
                    .map(finding::Candidate::into_finding)
                    .or_else(|| practice.then(annie_tutor::open_practice)),
                None,
                None,
            ),
        };
        let stock = match assessment {
            Some(((activity, _), Step::Repair)) if activity.fit_coupon() && part.is_none() => {
                annie_tutor::ladder::ChangedStock::read(&model)
            }
            _ => None,
        };
        let note = Note {
            stock,
            part,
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

pub(super) fn answering_pick(world: &World) -> bool {
    world.contains_resource::<bench::Session>()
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
        bench::observe(world, owner);
        if world.contains_resource::<bench::Session>()
            && !bench::valid(
                world,
                &workspace::DocumentReceipt {
                    owner: owner.clone(),
                    revision: generation,
                },
            )
        {
            self.hide(world);
        }
        let local = bench::displayed(world);
        // A requested answer or an active lesson can use the compact Browser
        // layout. Unsolicited observations must still yield on small displays.
        let rejection = world
            .get_resource::<Rejection>()
            .filter(|note| note.owner == *owner && note.generation == generation);
        let has_rejection = rejection.is_some();
        let coaching = annie_cloud::finding(world, owner, generation);
        let progress = annie_tutor::active(world, owner);
        let in_lesson = progress.is_some();
        let show_design = local.is_none() && !has_rejection && !in_lesson && coaching.is_none();
        let comparison = show_design
            .then(|| annie_creative::clearance::choices(world, owner, generation))
            .flatten();
        let draft_kind = comparison.as_ref().map(|(kind, _)| *kind).or_else(|| {
            show_design
                .then(|| annie_creative::draft_kind(world, owner, generation))
                .flatten()
        });
        let local_note = local
            .as_ref()
            .map(|(_, f, _)| f.text.clone())
            .or_else(|| (!in_lesson).then(|| coaching.clone()).flatten())
            .or_else(|| rejection.map(|note| note.finding.clone()))
            .or_else(|| comparison.map(|(_, finding)| finding))
            .or_else(|| annie_creative::draft_note(world, owner, generation));
        let mut note = if let Some(finding) = local_note {
            services
                .bridge
                .session_id_for_window(&owner.window_id)
                .ok()
                .flatten()
                .map(|session_id| Note {
                    stock: None,
                    part: None,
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
        let mut compare_ends = None;
        let mut entrance = None;
        if let Some(Note {
            stock: Some(stock),
            review,
            ..
        }) = &mut note
        {
            let receipt = workspace::DocumentReceipt {
                owner: owner.clone(),
                revision: generation,
            };
            if !annie_live::installed(world, &receipt)
                || native_viewport::interface_transient(world)
            {
                self.hide(world);
                return (0., None);
            }
            if let Some((diagnosis, opening)) = stock.diagnosis(world, &receipt) {
                entrance = Some(opening);
                Arc::make_mut(review).finding = Some(diagnosis);
                let (_, camera) = native_viewport::interface_camera_snapshot(world);
                let gaze = Vec3::from_array(camera.position) - Vec3::from_array(camera.target);
                compare_ends = Some(annie_tutor::Demonstration::GuideEnd {
                    bottom: gaze.normalize_or_zero().dot(Vec3::Z) > -0.9999,
                });
            }
        }
        let pin_reading = annie_tutor::pins::current(
            world,
            &workspace::DocumentReceipt {
                owner: owner.clone(),
                revision: generation,
            },
        );
        if let Some(Note {
            part: Some(part),
            assessment: Some(((activity, _), step)),
            review,
            ..
        }) = &mut note
        {
            if activity.pins()
                || activity.ladder()
                || activity.restore()
                || activity.pose()
                || activity.fit_coupon()
            {
                let receipt = workspace::DocumentReceipt {
                    owner: owner.clone(),
                    revision: generation,
                };
                if !annie_live::installed(world, &receipt)
                    || native_viewport::interface_transient(world)
                {
                    self.hide(world);
                    return (0., None);
                }
                if !annie_tutor::ladder::verified(world, &receipt, *activity, *part) {
                    *step = Step::Repair;
                    Arc::make_mut(review).finding = Some(annie_tutor::ladder::repair(*activity));
                    note.as_mut().unwrap().part = None;
                } else if let Some(reading) = pin_reading {
                    if let Some(finding) = Arc::make_mut(review).finding.as_mut() {
                        reading.fill(finding);
                    }
                }
            }
        }
        let part = note.as_ref().and_then(|n| n.part);
        let assessment = note.as_ref().and_then(|n| n.assessment);
        let review = note.map(|n| n.review);
        let finding = review.as_deref().and_then(|review| review.finding.as_ref());
        let Some(finding) = finding.filter(|finding| {
            sidebar.width() >= 214.
                && (sidebar.height() >= 462.
                    || ((in_lesson || local.is_some() || draft_kind.is_some())
                        && sidebar.height() >= 310.))
                && (has_rejection
                    || (local.is_some() && answering_edit(world))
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
        let recap = match world.resource::<Interaction>().topic {
            Some(Topic::Recap(page))
                if !has_rejection && assessment.is_some_and(|(_, s)| s == Step::Complete) =>
            {
                annie_tutor::recap::note(world, owner, generation, page)
            }
            _ => None,
        };
        let mut interaction = world.resource_mut::<Interaction>();
        if !interaction.update(
            Arc::clone(review.as_ref().expect("the finding belongs to this review")),
            &handle,
        ) {
            self.hide(world);
            return (0., None);
        }
        if interaction.assessment != assessment
            || (matches!(interaction.topic, Some(Topic::Recap(_))) && recap.is_none())
        {
            interaction.topic = None;
            interaction.query = Default::default();
            interaction.page = 0;
        }
        interaction.assessment = assessment;
        interaction.rim = assessment
            .filter(|((a, _), _)| a.fit_coupon())
            .and(part)
            .map(|p| (p.body, p.actual));
        let coupon = assessment.and_then(|((a, phase), step)| {
            (a.fit_coupon() && phase == annie_tutor::Phase::Complete && step == Step::Complete)
                .then_some(part)
                .flatten()
                .map(|p| (p.body, (p.actual * 100.).round() as u16))
        });
        interaction.coupon = coupon;
        let extra = coaching.as_ref().filter(|_| in_lesson && !has_rejection);
        if interaction.extra.as_ref() != extra {
            if interaction.page > 0 {
                interaction.job = None;
                interaction.status = "";
            }
            interaction.extra = extra.cloned();
            interaction.page = 0;
        }
        let topic = interaction.topic;
        let mut can_build = false;
        let mut expression = None;
        let mut turn = None;
        let aside = if let Some((answers, primary, section)) = &local {
            turn = answers.turn(*section, topic, interaction.query);
            let response = topic.and_then(|t| answers.aside(t, interaction.query));
            expression = Some(response.as_ref().unwrap_or(primary).cue);
            response.map(|a| a.text)
        } else if matches!(topic, Some(Topic::Recap(_))) {
            recap
        } else {
            progress.zip(topic).map(|(p, q)| {
                if let (Some((_, bore)), Topic::Order | Topic::Quote) = (coupon, q) {
                    let (note, study) =
                        annie_creative::order::quote(bore, interaction.order, q == Topic::Order);
                    can_build = study.is_some();
                    note
                } else if assessment.is_some_and(|(_, step)| step == Step::Repair)
                    && (q == Topic::Part
                        || (q == Topic::Reply
                            && entrance.is_some()
                            && interaction.query == annie_tutor::Query::Lesson("why"))
                        || (q == Topic::Reply
                            && matches!(
                                interaction.query,
                                annie_tutor::Query::Lesson("history" | "missing" | "part")
                            )))
                {
                    // Keep the specific failed feature or marker position when
                    // the learner asks what happened to this part.
                    finding.clone()
                } else if q == Topic::Wonder && p.0.pins() {
                    pin_reading
                        .filter(|_| part.is_some())
                        .and_then(|s| s.answer(annie_tutor::Query::Lesson("pins_warning")))
                        .unwrap_or_else(|| annie_tutor::discuss(p, part, q))
                } else if q == Topic::Reply {
                    pin_reading
                        .filter(|_| part.is_some())
                        .and_then(|study| study.answer(interaction.query))
                        .or_else(|| {
                            entrance.and_then(|opening| {
                                opening.answer(p.0, interaction.query, finding.body_id)
                            })
                        })
                        .unwrap_or_else(|| annie_tutor::reply(p, part, interaction.query))
                } else {
                    annie_tutor::discuss(p, part, q)
                }
            })
        };
        let finding = aside.as_ref().unwrap_or(finding);
        let pages = panel::pages(
            finding,
            (in_lesson || local.is_some()) && !has_rejection,
            extra.filter(|_| topic.is_none()),
        );
        interaction.pages = pages.len();
        let page = interaction.page.min(pages.len() - 1);
        interaction.page = page;
        let lines = pages.into_iter().nth(page).unwrap();
        let words = lines[1..].join(" ");
        interaction.words.clone_from(&words);
        let auto_read = interaction.auto_read;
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
            world.resource_mut::<Interaction>().auto_read = false;
            let speak = if topic.is_some() {
                auto_read && !annie_tutor::muted(world)
            } else {
                page == 0 && annie_tutor::narration(world, &words)
            };
            if speak {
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
        let page_count = interaction.pages;

        let mut target = AnnieTarget {
            document: owner.document_id.clone(),
            measure_focus: local
                .as_ref()
                .filter(|_| topic.is_none())
                .and_then(|(_, _, page)| {
                    let endpoint = match page {
                        Local::FitResult | Local::FitNext => true,
                        Local::FitLimits | Local::MatchBores | Local::PlanLinks => false,
                        _ => return None,
                    };
                    measure::turn_focus(world, owner, generation, endpoint)
                }),
            body_id: finding
                .body_id
                .filter(|&id| native_viewport::interface_visible_occurrences(world, id).len() == 1),
            teaching: in_lesson || turn.is_some(),
            answering_edit: local.is_some() && answering_edit(world),
            portrait: None,
            viseme: interaction.job.as_ref().and_then(annie_voice::Job::viseme),
            expression: if matches!(
                topic,
                Some(Topic::Menu | Topic::Challenge | Topic::Write | Topic::Order)
            ) {
                AnnieExpression::Question
            } else if let Some(cue) = expression {
                cue
            } else if topic.is_some() || page > 0 {
                AnnieExpression::Explain
            } else if has_rejection
                || annie_tutor::phase(world, owner).is_some_and(|phase| {
                    matches!(
                        phase,
                        annie_tutor::Phase::RetryPrediction
                            | annie_tutor::Phase::RetryReading
                            | annie_tutor::Phase::RetryTransfer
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
        let lesson = match finding.lesson.as_deref() {
            Some("box-width") => Some("box-width"),
            Some("hole-edge-clearance") => Some("hole-edge-clearance"),
            _ => None,
        };
        // Reserve enough space for the answer chooser and a running voice.
        let height: f32 = if tutor.is_some() || local.is_some() {
            if turn.is_some()
                || page_count > 1
                || matches!(topic, Some(Topic::Menu | Topic::Order | Topic::Recap(_)))
            {
                394.
            } else {
                362.
            }
        } else if page_count > 1 || lesson.is_some() {
            330.
        } else {
            288.
        };
        // Keep the Browser title and document visible, plus a scrollable row
        // whenever the available height allows one.
        let available = if (local.is_some() || draft_kind.is_some()) && sidebar.height() < 462. {
            // On a short display leave the title and document accessible above
            // Ask here. Closing it immediately gives the Browser its rows back.
            sidebar.height() - 72.
        } else {
            (sidebar.height() - 106.)
                .max(242.)
                .min(sidebar.height() - 72.)
        };
        let height = height.min(available);
        let clearance = if print_intent::local_zone_active(world) {
            60.
        } else {
            8.
        };
        let origin = Vec2::new(sidebar.min.x + 8., sidebar.max.y - height - clearance);
        let bounds = Rect::from_corners(origin, origin + Vec2::new(sidebar.width() - 16., height));
        if answering_paper(world) {
            // Portrait mode borrows the CAD render target. Only Drawing
            // replaces that view. Joint answers keep Annie beside the solids.
            let h = (origin.y - sidebar.min.y - 6.).min(134.);
            if h >= 42. {
                target.portrait = Some(Rect::from_center_size(
                    Vec2::new(sidebar.center().x, origin.y - 3. - h * 0.5),
                    Vec2::new(h * 1.5, h),
                ));
            }
        }
        if world.get_resource::<AnnieTarget>() != Some(&target) {
            world.insert_resource(target);
        }
        let theme = crate::native_viewport::ui::theme(world);
        let visual = Visual {
            bounds,
            camera,
            palette: [theme.header, theme.edge, theme.ink, theme.mute],
            lines,
            lesson,
            wheel_order: coupon.is_some(),
            draft_kind,
            draft_source: draft_kind
                .and_then(|_| annie_creative::draft_source(world, services, owner)),
            can_build,
            restored_rim: step == Some(Step::Inspect)
                && tutor.is_some_and(|a| a.restore() || a.fit_coupon()),
            openings: step == Some(Step::Inspect) && tutor.is_some_and(|a| a.ladder()),
            local: local.is_some(),
            last_cut: local.as_ref().is_some_and(|(a, _, _)| a.cut.is_some()),
            fit: local
                .as_ref()
                .and_then(|(answers, _, _)| answers.fit.as_ref().map(|f| f.labels)),
            sweep: local.as_ref().and_then(|(answers, _, page)| {
                answers.sweep.as_ref()?;
                let study = assembly::sweep(world, owner, generation)?;
                Some(SweepControls {
                    show_timing: *page == Local::TripResult
                        && !study.stop_first
                        && study.report.first_flag.is_some(),
                    plan: answers
                        .plan
                        .as_ref()
                        .map(|(label, _)| (*label, *page == Local::PlanDrives)),
                    generation: study.generation,
                    before: study.report.previous_sample.is_some(),
                    flag: study.report.first_flag.is_some(),
                    show_extreme: study
                        .first_event()
                        .filter(|_| *page == Local::TripResult && !study.stop_first)
                        .and_then(|(i, event)| {
                            event
                                .extreme_time_seconds
                                .map(|_| (i, event.maximum_overlap_volume_mm3 > 1e-7))
                        }),
                    offer_rate: *page == Local::BeforeFlag
                        && study.missed.is_some_and(|key| key.finer.is_some()),
                })
            }),
            turn,
            inspectable: if let Some((answers, _, _)) = &local {
                answers.selection.is_some()
            } else {
                (!has_rejection
                    && finding.body_id.is_none()
                    && history::annie_has_failure(world, owner, generation))
                    || (tutor.is_none_or(|a| !a.pins())
                        && (step == Some(Step::Inspect)
                            || tutor.is_none_or(|a| !a.needs_measurement()))
                        && finding.body_id.is_some_and(|id| {
                            native_viewport::interface_visible_occurrences(world, id).len() == 1
                        }))
            },
            interrupted: has_rejection && in_lesson,
            has_reading: passed.is_some_and(|a| a.choices(Step::Reading).is_some()),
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
            transfer_copy: assessment
                .and_then(|((activity, _), step)| activity.transfer_copy(step)),
            next_lesson: passed
                .and_then(annie_tutor::Activity::next)
                .map(annie_tutor::Activity::recipe),
            demonstration: tutor.map(|a| compare_ends.unwrap_or_else(|| a.demonstration(step))),
            muted: tutor.is_some() && annie_tutor::muted(world),
            page,
            pages: page_count,
            topic,
            wonder: tutor.map_or("", annie_tutor::Activity::wonder),
            voice_status,
            voice_active,
        };
        // Keep focus, composition and unsent text through a window resize.
        if let Some(card) = self.card.as_mut().filter(|c| {
            matches!(visual.topic, Some(Topic::Write | Topic::Order))
                && c.visual.topic == visual.topic
                && c.visual.bounds != visual.bounds
        }) {
            if let Some(mut node) = world.get_mut::<Node>(card.entity) {
                card.visual.bounds = visual.bounds;
                node.left = px(visual.bounds.min.x);
                node.top = px(visual.bounds.min.y);
                node.width = px(visual.bounds.width());
                node.height = px(visual.bounds.height());
            }
        }
        if self.card.as_ref().is_none_or(|card| card.visual != visual) {
            self.remove_panel(world);
            let entity = panel::spawn_panel(world, theme, &visual);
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
                    if let Some(extra) = extra.filter(|_| topic.is_none()) {
                        text.push_str(&format!("\n{}\n{}", extra.observation, extra.action));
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

    /// Following a link is read-only. Stop narration while the trace owns
    /// focus and restore the question only if the original pick is still current.
    pub(super) fn pause_for_trace(
        &mut self,
        world: &mut World,
        owner: &DocumentContext,
        revision: u64,
    ) {
        let receipt = workspace::DocumentReceipt {
            owner: owner.clone(),
            revision,
        };
        if !bench::valid(world, &receipt) {
            self.hide(world);
            return;
        }
        if let Some(mut review) = world.get_resource_mut::<Interaction>() {
            review.job = None;
            review.status = "";
            review.auto_read = false;
        }
        self.remove_panel(world);
        world.remove_resource::<AnnieTarget>();
    }

    pub(super) fn hide(&mut self, world: &mut World) {
        world.remove_resource::<bench::Session>();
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
