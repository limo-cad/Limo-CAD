//! The CAD window owns the consent and consumes revision-scoped coaching.
use super::*;
use limo_cad_annie_ai::{Coaching, CredentialSlot, DeviceApproval, Grok};
use serde_json::Map;
use std::{
    sync::{mpsc, OnceLock},
    time::Instant,
};

type Client = Arc<Mutex<Grok>>;

#[derive(Resource, Default)]
struct Cloud {
    client: Option<Client>,
    model: Option<String>,
    approval: Option<DeviceApproval>,
    setup: Option<Setup>,
    coaching: Option<CoachingJob>,
    answer: Option<(
        workspace::DocumentReceipt,
        annie_live::Focus,
        annie::Finding,
    )>,
    status: Option<&'static str>,
    operation: Option<(workspace::DocumentReceipt, String)>,
}

struct Setup {
    cancel: Arc<AtomicBool>,
    events: Mutex<mpsc::Receiver<SetupEvent>>,
}
impl Drop for Setup {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Release);
    }
}

struct CoachingJob {
    cancel: Arc<AtomicBool>,
    events: Mutex<mpsc::Receiver<Answer>>,
}

impl Drop for CoachingJob {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Release);
    }
}

enum SetupEvent {
    Approval(DeviceApproval),
    Ready(Box<Grok>),
    Failed(&'static str),
}

struct Answer {
    focus: annie_live::Focus,
    receipt: workspace::DocumentReceipt,
    outcome: Result<Option<Coaching>, &'static str>,
    cancelled: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Action {
    Explain,
    Approve,
    Reconnect,
}

pub(super) fn enabled(world: &World) -> bool {
    app_settings::annie_enabled(world)
}

pub(super) fn connected(world: &World) -> bool {
    world
        .get_resource::<Cloud>()
        .is_some_and(|cloud| cloud.client.is_some())
}

pub(super) fn toggle(world: &mut World) -> Value {
    // The local course and practice checks do not need a cloud account.
    world.init_resource::<Cloud>();
    let result = app_settings::toggle_annie(world);
    if !enabled(world) {
        annie_live::clear(world);
        if let Some(mut cloud) = world.get_resource_mut::<Cloud>() {
            cloud.answer = None;
            cloud.operation = None;
            cloud.setup = None;
            cloud.approval = None;
            if let Some(job) = &cloud.coaching {
                job.cancel.store(true, Ordering::Release);
            }
            cloud.status = None;
        }
    }
    result
}

fn start_setup(
    world: &mut World,
    handle: &NativeInterfaceHandle,
    allow_approval: bool,
) -> Result<(), String> {
    let slot = crate::app_preferences::Store::native()
        .ok()
        .map(|store| CredentialSlot::for_profile(store.path()));
    let mut cloud = world.resource_mut::<Cloud>();
    let (send, events) = mpsc::channel();
    let cancel = Arc::new(AtomicBool::new(false));
    let worker_cancel = cancel.clone();
    let wake = handle.clone();
    std::thread::Builder::new()
        .name("annie-sign-in".into())
        .spawn(move || {
            let connected = Grok::connect_in_profile(
                None,
                false,
                slot,
                allow_approval,
                |approval| {
                    if !worker_cancel.load(Ordering::Acquire) {
                        let _ = send.send(SetupEvent::Approval(approval));
                        wake.request_redraw();
                    }
                },
                || worker_cancel.load(Ordering::Acquire),
            );
            if !worker_cancel.load(Ordering::Acquire) {
                let event = match connected {
                    Ok(client) => SetupEvent::Ready(Box::new(client)),
                    Err(error) => SetupEvent::Failed(public_error(&format!("{error:#}"))),
                };
                let _ = send.send(event);
                wake.request_redraw();
            }
        })
        .map_err(|_| "Cannot start Annie setup")?;
    cloud.setup = Some(Setup {
        cancel,
        events: Mutex::new(events),
    });
    cloud.status = Some("Connecting to Grok");
    Ok(())
}

pub(super) fn status(world: &World) -> Option<(String, &'static str, Option<Action>)> {
    let cloud = world.get_resource::<Cloud>()?;
    if let Some(approval) = &cloud.approval {
        return Some((
            format!("Open Grok approval for code {}", approval.code),
            "Approve Grok",
            Some(Action::Approve),
        ));
    }
    if !app_settings::annie_enabled(world) && cloud.status.is_none() {
        return None;
    }
    if enabled(world)
        && !connected(world)
        && cloud.setup.is_none()
        && cloud.status.is_none()
        && !crate::native_viewport::annie_enabled()
    {
        return Some((
            "Connect Annie to Grok".into(),
            "Connect Grok",
            Some(Action::Reconnect),
        ));
    }
    if connected(world) && enabled(world) && cloud.coaching.is_none() && !can_show_answer(world) {
        return Some((
            "Finish the active tool to ask Annie".into(),
            "Finish tool",
            None,
        ));
    }
    if let Some(status) = cloud.status {
        if app_settings::annie_enabled(world) && !connected(world) && cloud.setup.is_none() {
            return Some((
                format!("Reconnect Annie to Grok ({status})"),
                "Reconnect Grok",
                Some(Action::Reconnect),
            ));
        }
        let action = (enabled(world) && connected(world) && cloud.coaching.is_none())
            .then_some(Action::Explain);
        let caption = match status {
            "Annie is thinking" => "Thinking",
            "Connecting to Grok" => "Connecting",
            "Grok sign-in needed" => "Sign in needed",
            "Grok is rate-limited" => "Rate limited",
            "Grok is unavailable" => "Grok offline",
            "Annie reached her hourly cloud limit" => "Hourly limit",
            "Try Annie again in a moment" => "Ask shortly",
            _ => "Ask again",
        };
        return Some((status.into(), caption, action));
    }
    if enabled(world) && cloud.coaching.is_none() {
        if let Some(model) = &cloud.model {
            return Some((
                format!("Ask Annie for help ({model})"),
                "Ask Annie",
                Some(Action::Explain),
            ));
        }
    }
    None
}

pub(super) fn setup_pending(world: &World) -> bool {
    world
        .get_resource::<Cloud>()
        .is_some_and(|cloud| cloud.setup.is_some())
}

fn can_show_answer(world: &World) -> bool {
    let document = native_viewport::interface_view(world).0;
    workbench::workspace(world) == workbench::Workspace::Solid
        && !measure::active(world)
        && feature::panel(world).is_none()
        && !assembly::joint::active(world)
        && !named_views::active(world)
        && !print_intent::active(world)
        && !section_review::active(world)
        && native_viewport::annie_review_visible(world, document, None)
}

pub(super) fn act(
    world: &mut World,
    handle: &NativeInterfaceHandle,
    receipt: workspace::DocumentReceipt,
    action: Action,
) -> Result<Value, String> {
    match action {
        Action::Reconnect => {
            if !app_settings::annie_enabled(world) || connected(world) || setup_pending(world) {
                return Err("Grok setup is unavailable".into());
            }
            start_setup(world, handle, true)?;
            Ok(json!({"setup_started": true}))
        }
        Action::Explain => {
            if !can_show_answer(world) {
                return Err("Finish the active tool before asking Annie".into());
            }
            let event = annie::rejection_event(world, &receipt);
            let intent = if event.is_some() {
                "explain_rejected_operation"
            } else {
                "explain_current_design"
            };
            ask(world, handle, receipt, intent, event)
        }
        Action::Approve => {
            let url = &world
                .get_resource::<Cloud>()
                .and_then(|cloud| cloud.approval.as_ref())
                .ok_or("Grok approval is no longer pending")?
                .url;
            open_approval(url).map_err(|_| "Could not open the Grok approval page")?;
            Ok(json!({"approval_opened":true}))
        }
    }
}

fn open_approval(url: &str) -> std::io::Result<()> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let root = std::env::var_os("SystemRoot")
            .ok_or_else(|| std::io::Error::other("Missing Windows path"))?;
        std::process::Command::new(std::path::PathBuf::from(root).join("System32/rundll32.exe"))
            .args(["url.dll,FileProtocolHandler", url])
            .creation_flags(0x0800_0000)
            .spawn()?;
    }
    #[cfg(not(windows))]
    std::process::Command::new(if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    })
    .arg(url)
    .spawn()?;
    Ok(())
}

pub(super) fn poll(world: &mut World, services: &NativeServices) {
    if !crate::native_viewport::annie_enabled()
        && app_settings::annie_enabled(world)
        && !world.contains_resource::<Cloud>()
    {
        world.init_resource::<Cloud>();
        let handle = world.resource::<NativeInterfaceHandle>().clone();
        if start_setup(world, &handle, false).is_err() {
            world.resource_mut::<Cloud>().status = Some("Grok is unavailable");
        }
    }
    while let Some(event) = world
        .get_resource::<Cloud>()
        .and_then(|cloud| cloud.setup.as_ref())
        .and_then(|setup| setup.events.lock().ok()?.try_recv().ok())
    {
        let mut cloud = world.resource_mut::<Cloud>();
        match event {
            SetupEvent::Approval(approval) => cloud.approval = Some(approval),
            SetupEvent::Ready(client) => {
                cloud.model = Some(client.model().into());
                cloud.client = Some(Arc::new(Mutex::new(*client)));
                cloud.approval = None;
                cloud.setup = None;
                cloud.status = None;
                if !app_settings::annie_enabled(world) {
                    let _ = app_settings::toggle_annie(world);
                }
            }
            SetupEvent::Failed(status) => {
                cloud.approval = None;
                cloud.setup = None;
                cloud.status = Some(status);
            }
        }
    }

    let answer = world
        .get_resource::<Cloud>()
        .and_then(|cloud| cloud.coaching.as_ref())
        .and_then(|job| job.events.lock().ok()?.try_recv().ok());
    if let Some(answer) = answer {
        let current = !answer.cancelled
            && enabled(world)
            && services
                .bridge
                .native_document_receipt(&services.engine, &answer.receipt.owner)
                .as_ref()
                == Ok(&answer.receipt)
            && annie_live::Focus::read(world, &answer.receipt).as_ref() == Some(&answer.focus);
        let mut cloud = world.resource_mut::<Cloud>();
        cloud.coaching = None;
        cloud.status = None;
        if current {
            match answer.outcome {
                Err("Grok sign-in needed") => {
                    cloud.client = None;
                    cloud.model = None;
                    cloud.status = Some("Grok sign-in needed");
                }
                Ok(Some(coaching)) => {
                    if let (Some(observation), Some(action)) = (
                        teach_text(&coaching.observation),
                        teach_text(&coaching.next_step),
                    ) {
                        cloud.answer = Some((
                            answer.receipt,
                            answer.focus,
                            annie::Finding {
                                title: "Annie’s suggestion".into(),
                                observation,
                                action,
                                body_id: None,
                                lesson: None,
                            },
                        ));
                    } else {
                        cloud.status = Some("Annie had no usable suggestion");
                    }
                }
                Ok(None) => cloud.status = Some("Annie has no extra suggestion"),
                Err(status) => cloud.status = Some(status),
            }
        }
    }
}

pub(super) fn finding(
    world: &World,
    owner: &DocumentContext,
    revision: u64,
) -> Option<annie::Finding> {
    let (receipt, focus, finding) = world.get_resource::<Cloud>()?.answer.as_ref()?;
    (receipt.owner == *owner
        && receipt.revision == revision
        && annie_live::Focus::read(world, receipt).as_ref() == Some(focus))
    .then(|| finding.clone())
}

pub(super) fn last_operation(
    world: &World,
    receipt: &workspace::DocumentReceipt,
) -> Option<String> {
    let (last, operation) = world.get_resource::<Cloud>()?.operation.as_ref()?;
    (last == receipt).then(|| operation.clone())
}

/// The native worker calls this for commits from the UI, scripts, or MCP.
pub(crate) fn record_operation(
    world: &mut World,
    owner: &DocumentContext,
    revision: u64,
    operation: &str,
) {
    if enabled(world) {
        world.init_resource::<Cloud>();
        world.resource_mut::<Cloud>().operation = Some((
            workspace::DocumentReceipt {
                owner: owner.clone(),
                revision,
            },
            operation.into(),
        ));
    }
}

fn ask(
    world: &mut World,
    handle: &NativeInterfaceHandle,
    receipt: workspace::DocumentReceipt,
    intent: &'static str,
    event: Option<Value>,
) -> Result<Value, String> {
    let client = world
        .get_resource::<Cloud>()
        .filter(|cloud| enabled(world) && cloud.coaching.is_none())
        .and_then(|cloud| cloud.client.clone())
        .ok_or("Annie’s cloud helper is unavailable")?;
    let focus = annie_live::Focus::read(world, &receipt)
        .ok_or("Wait for the current view to finish updating")?;
    let event = event.or_else(|| {
        last_operation(world, &receipt)
            .map(|operation| json!({"operation":operation,"phase":"committed"}))
    });
    if let Err(status) = reserve() {
        world.resource_mut::<Cloud>().status = Some(status);
        return Err(status.into());
    }
    let services = world.resource::<NativeServices>().clone();
    let mut preferences = app_settings::coaching_preferences(world);
    preferences["viewport"] = focus.evidence(world, &receipt);
    let tutor = annie_tutor::active(world, &receipt.owner).map(|(activity, _)| activity);
    let wake = handle.clone();
    let (send, receive) = mpsc::channel();
    let cancel = Arc::new(AtomicBool::new(false));
    let worker_cancel = cancel.clone();
    std::thread::Builder::new()
        .name("annie-coaching".into())
        .spawn(move || {
            let outcome = (|| {
                let evidence = evidence(&services, &receipt, preferences, tutor, intent, event)?;
                let mut client = client
                    .lock()
                    .map_err(|_| "Annie’s cloud helper is unavailable")?;
                let key = client
                    .cache_key(Some(&receipt.owner.document_id), None, None)
                    .map_err(|_| "Annie could not prepare the request")?;
                if worker_cancel.load(Ordering::Acquire) {
                    return Ok(None);
                }
                client
                    .coach(&evidence, &key)
                    .map_err(|error| public_error(&format!("{error:#}")))
            })();
            let _ = send.send(Answer {
                focus,
                receipt,
                outcome,
                cancelled: worker_cancel.load(Ordering::Acquire),
            });
            wake.request_redraw();
        })
        .map_err(|_| "Cannot start the coaching worker")?;
    let mut cloud = world.resource_mut::<Cloud>();
    cloud.coaching = Some(CoachingJob {
        cancel,
        events: Mutex::new(receive),
    });
    cloud.answer = None;
    cloud.status = Some("Annie is thinking");
    Ok(json!({"coaching_started":true}))
}

fn reserve() -> Result<(), &'static str> {
    static SENT: Mutex<VecDeque<Instant>> = Mutex::new(VecDeque::new());
    let now = Instant::now();
    let mut sent = SENT
        .lock()
        .map_err(|_| "Annie’s cloud helper is unavailable")?;
    while sent
        .front()
        .is_some_and(|time| now.duration_since(*time) >= Duration::from_secs(3600))
    {
        sent.pop_front();
    }
    if sent.len() >= 6 {
        return Err("Annie reached her hourly cloud limit");
    }
    if sent
        .back()
        .is_some_and(|time| now.duration_since(*time) < Duration::from_secs(20))
    {
        return Err("Try Annie again in a moment");
    }
    sent.push_back(now);
    Ok(())
}

fn evidence(
    services: &NativeServices,
    receipt: &workspace::DocumentReceipt,
    preferences: Value,
    tutor: Option<annie_tutor::Activity>,
    intent: &str,
    event: Option<Value>,
) -> Result<Value, &'static str> {
    let snapshot = services
        .bridge
        .with_native_document_receipt(&services.engine, &receipt.owner, |revision| {
            if revision != receipt.revision {
                return Err("The CAD revision changed".into());
            }
            services.engine.project_snapshot()
        })
        .map_err(|_| "Finish the current CAD operation and try again")?;
    let model: Map<String, Value> = serde_json::from_str(snapshot.model_json())
        .map_err(|_| "Annie could not read the CAD model")?;

    // The complete local help store and typed operation registry are available
    // before selecting the relevant documents for this review.
    static HELP: OnceLock<limo_cad_help::HelpStore> = OnceLock::new();
    let help = HELP.get_or_init(limo_cad_help::HelpStore::bundled);
    let operation_query = event
        .as_ref()
        .and_then(|event| event["operation"].as_str())
        .map(|name| name.replace('_', " "));
    let query = tutor
        .map(annie_tutor::Activity::help_query)
        .or(operation_query.as_deref())
        .unwrap_or("measure inspect design history sketch extrude fit");
    let pinned = tutor.map(annie_tutor::Activity::help_id);
    let hits = help.search(query, Some(3));
    let related_pages = hits
        .iter()
        .map(|hit| hit.id.as_str())
        .filter(|id| Some(*id) != pinned);
    let excerpts: Vec<_> = pinned.into_iter().chain(related_pages).take(3).filter_map(|id| {
        let language = preferences.pointer("/current/locale").and_then(Value::as_str).unwrap_or("en");
        let page = help.get_localized(id, language).ok()?;
        Some(json!({"id":page.id,"title":page.title,"body":page.body.chars().take(1200).collect::<String>()}))
    }).collect();
    let operations: Vec<_> = limo_cad_mcp::coaching_tool_index()
        .map(|(name, _)| name)
        .collect();
    let related: Vec<_> = limo_cad_mcp::coaching_tool_index()
        .filter(|(name, _)| {
            query
                .split_whitespace()
                .any(|word| name.split('_').any(|part| word.eq_ignore_ascii_case(part)))
        })
        .take(12)
        .collect();
    let mut result = json!({
        "intent": intent, "model_revision":receipt.revision, "canonical_length_unit":"mm",
        "lesson":tutor.map(annie_tutor::Activity::help_query), "event":event, "settings":preferences, "local_help":excerpts,
        "cad_operations":operations, "related_tools":related, "model":{}, "omitted_sections":[],
    });
    let mut keys: Vec<_> = model.keys().collect();
    keys.sort_by_key(|key| {
        if matches!(key.as_str(), "document" | "sketches" | "extrudes" | "holes") {
            0
        } else {
            1
        }
    });
    for key in keys {
        let section = &model[key];
        if result.to_string().len() + section.to_string().len() + key.len() + 20 <= 46 * 1024 {
            result["model"][key] = section.clone();
        } else if let Some(omitted) = result["omitted_sections"].as_array_mut() {
            omitted.push(json!(key));
        }
    }
    Ok(result)
}

fn teach_text(text: &str) -> Option<String> {
    let text = text.trim();
    (!text.is_empty()
        && text.chars().count() <= 280
        && !text.chars().any(|ch| {
            ch.is_control()
                || matches!(ch, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}' | '<' | '>')
        }))
    .then(|| text.to_owned())
}

fn public_error(error: &str) -> &'static str {
    if error.contains("429") {
        "Grok is rate-limited"
    } else if error.contains("401")
        || error.contains("403")
        || error.contains("expired")
        || error.contains("Sign in again")
        || error.contains("Grok sign-in needed")
    {
        "Grok sign-in needed"
    } else {
        "Grok is unavailable"
    }
}
