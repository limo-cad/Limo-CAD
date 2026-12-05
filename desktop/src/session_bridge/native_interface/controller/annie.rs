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
                && sidebar.height() >= 402.
                && native_viewport::annie_review_visible(world, &owner.document_id, finding.body_id)
        }) else {
            self.hide(world);
            return (0., None);
        };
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
        let lesson = (finding.lesson.as_deref() == Some("box-width")).then_some("box-width");
        let height: f32 = if lesson.is_some() { 254. } else { 216. };
        let origin = Vec2::new(sidebar.min.x + 8., sidebar.max.y - height - 8.);
        let bounds = Rect::from_corners(origin, origin + Vec2::new(sidebar.width() - 16., height));
        let theme = crate::native_viewport::ui::theme(world);
        let visual = Visual {
            bounds,
            camera,
            palette: [theme.header, theme.edge, theme.ink, theme.mute],
            lines: card_lines(finding),
            lesson,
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
                text: Some(format!(
                    "{}\n{}\nNext check · {}",
                    finding.title, finding.observation, finding.action
                )),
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
        compact(&finding.observation, 117),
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
            InterfaceControl::button(SURFACE, "Open box-width lesson"),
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
