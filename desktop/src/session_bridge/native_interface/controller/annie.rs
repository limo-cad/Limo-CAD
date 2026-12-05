use super::*;
use crate::native_viewport::AnnieTarget;
use limo_cad_session_publication::annie::{self, Finding, Review};
use std::{path::Path, time::Instant};

const POLL_PERIOD: Duration = Duration::from_millis(700);
const SURFACE: &str = "annie/review";

#[derive(Clone, Default)]
pub(super) struct Feed(Arc<Mutex<Option<Arc<Review>>>>);

#[derive(Default)]
pub(super) struct State {
    pub(super) feed: Feed,
    card: Option<Card>,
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
    voice_status: &'static str,
    voice_active: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Command {
    Dismiss,
    Read,
    Listen,
    Stop,
}

#[derive(Resource, Default)]
struct Interaction {
    current: Option<Arc<Review>>,
    dismissed: VecDeque<Arc<Review>>,
    job: Option<annie_voice::Job>,
    status: &'static str,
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
        self.job = None;
        self.status = "";
    }

    fn dismiss(&mut self) {
        if let Some(note) = self.current.take() {
            self.dismissed
                .retain(|seen| seen.session_id != note.session_id);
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
    let revision = bridge
        .native_document_receipt(engine, &action.context)?
        .revision;
    let mut current = world
        .get_resource_mut::<Interaction>()
        .ok_or("Annie has no current note")?;
    let review = current
        .current
        .as_ref()
        .ok_or("Annie has no current note")?;
    if revision != review.generation
        || !bridge.annie_model_is_current(&action.context, &review.session_id, revision)
    {
        current.reset();
        return Err("Annie is waiting for the current design".into());
    }
    match command {
        Command::Dismiss => current.dismiss(),
        Command::Stop => {
            current.job = None;
            current.status = "";
        }
        Command::Read if annie_voice::AVAILABLE && current.job.is_none() => {
            current.speak(annie_voice::Intent::Read, handle);
        }
        Command::Listen if annie_voice::AVAILABLE && current.job.is_none() => current.start(
            annie_voice::Request::Listen,
            "Listening for read note, next check, or dismiss note.",
            handle,
        ),
        _ => return Err("Annie's voice control is unavailable".into()),
    }
    handle.request_redraw();
    Ok(json!({"handled":true}))
}

impl Feed {
    /// Runs on the existing inbox watcher. The UI consumes only a bounded
    /// decoded report. A missing or superseded publication clears the card.
    pub(super) fn poll(&self, directory: &Path, next: &mut Instant) -> bool {
        let now = Instant::now();
        if now < *next {
            return false;
        }
        *next = now + POLL_PERIOD;
        let review = annie::read(directory).ok().filter(|review| {
            directory.file_name().and_then(std::ffi::OsStr::to_str)
                == Some(review.session_id.as_str())
        });
        let Ok(mut latest) = self.0.lock() else {
            return false;
        };
        if latest.as_deref() == review.as_ref() {
            return false;
        }
        *latest = review.map(Arc::new);
        true
    }

    fn current(
        &self,
        services: &NativeServices,
        owner: &DocumentContext,
        generation: u64,
    ) -> Option<Arc<Review>> {
        let review = self.0.lock().ok()?.clone()?;
        (review.generation == generation
            && review.finding.is_some()
            && services
                .bridge
                .annie_model_is_current(owner, &review.session_id, generation))
        .then_some(review)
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
        let review = self.feed.current(services, owner, generation);
        let finding = review.as_deref().and_then(|review| review.finding.as_ref());
        let Some(finding) = finding.filter(|finding| {
            sidebar.width() >= 214.
                && sidebar.height() >= 462.
                && native_viewport::annie_review_visible(world, &owner.document_id, finding.body_id)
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
        let voice_status = interaction.status;
        let voice_active = interaction.job.is_some();

        let target = finding
            .body_id
            .filter(|&id| native_viewport::interface_visible_occurrences(world, id).len() == 1)
            .map(|body_id| AnnieTarget {
                document: owner.document_id.clone(),
                body_id,
            });
        if world.get_resource::<AnnieTarget>() != target.as_ref() {
            if let Some(target) = target {
                world.insert_resource(target);
            } else {
                world.remove_resource::<AnnieTarget>();
            }
        }
        let lesson = match finding.lesson.as_deref() {
            Some("box-width") => Some("box-width"),
            Some("hole-edge-clearance") => Some("hole-edge-clearance"),
            _ => None,
        };
        let height: f32 = if lesson.is_some() { 310. } else { 278. };
        let origin = Vec2::new(sidebar.min.x + 8., sidebar.max.y - height - 8.);
        let bounds = Rect::from_corners(origin, origin + Vec2::new(sidebar.width() - 16., height));
        let theme = crate::native_viewport::ui::theme(world);
        let visual = Visual {
            bounds,
            camera,
            palette: [theme.header, theme.edge, theme.ink, theme.mute],
            lines: card_lines(finding),
            lesson,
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
    let mut buttons = vec![("Dismiss", Command::Dismiss)];
    if annie_voice::AVAILABLE {
        if visual.voice_active {
            buttons.push(("Stop voice", Command::Stop));
        } else {
            buttons.extend([("Read note", Command::Read), ("Listen", Command::Listen)]);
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
