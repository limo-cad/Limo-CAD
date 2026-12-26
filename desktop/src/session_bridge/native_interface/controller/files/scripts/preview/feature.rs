//! Contextual hints and Help use the shared operation lessons.
use super::super::super::super::chrome::{self, rect};
use super::super::super::super::measure;
use super::*;
use crate::native_editor::{
    CreateTool, EditorCommand as SketchCommand, FormKind, InteractionCommand, ModifyTool, Relation,
};
use crate::session_bridge::native_interface::feature::{FeatureCommand, SolidFormKind};
use std::sync::OnceLock;

#[derive(Clone, Copy)]
enum Offer {
    Model(lesson::Id),
    Illustrated(&'static str),
}
impl Offer {
    fn key(self) -> &'static str {
        match self {
            Self::Model(id) => id.key(),
            Self::Illustrated(key) => key,
        }
    }
    fn items(&self) -> impl Iterator<Item = Self> + '_ {
        let (models, guide) = match self {
            Self::Model(id @ lesson::Id::Sketch) => {
                (entries(id), Some(Self::Illustrated("first_block")))
            }
            Self::Model(id) => (entries(id), None),
            Self::Illustrated(_) => (&[][..], Some(*self)),
        };
        models.iter().copied().map(Self::Model).chain(guide)
    }
}

const HOVER_DELAY: Duration = Duration::from_millis(700);
fn entries(id: &lesson::Id) -> &[lesson::Id] {
    match id {
        lesson::Id::Extrude | lesson::Id::Cut => &[lesson::Id::Extrude, lesson::Id::Cut],
        _ => std::slice::from_ref(id),
    }
}

// One typed mapping for every native solid/datum creation command. Exhaustive
// over SolidFormKind so a new native form cannot silently open another guide.
macro_rules! solid_guides {
    ($($kind:ident => $guide:ident),+ $(,)?) => {
        fn solid_lesson(kind: SolidFormKind) -> lesson::Id {
            match kind { $(SolidFormKind::$kind => lesson::Id::$guide,)+ }
        }
        #[cfg(test)]
        pub(super) fn solid_kind(id: lesson::Id) -> Option<SolidFormKind> {
            match id {
                $(lesson::Id::$guide => Some(SolidFormKind::$kind),)+
                lesson::Id::Cut => Some(SolidFormKind::Extrude),
                _ => None,
            }
        }
    };
}
solid_guides! {
    Extrude => Extrude,
    Revolve => Revolve,
    Sweep => Sweep,
    Loft => Loft,
    Rib => Rib,
    Fillet => Fillet,
    Chamfer => Chamfer,
    Shell => Shell,
    ExternalThread => ExternalThread,
    Hole => Hole,
    MoveCopy => MoveCopy,
    Combine => Combine,
    OffsetPlane => OffsetPlane,
    Midplane => Midplane,
    AnglePlane => PlaneAtAngle,
    Mirror => Mirror,
    SplitBody => SplitBody,
    RectangularPattern => RectangularPattern,
    CircularPattern => CircularPattern,
}

// Match the actual native editor command types. Menu headings, feature edits,
// pending tools and form-control actions never inherit a generic guide.
fn sketch_lesson(command: &SketchCommand) -> Option<lesson::Id> {
    Some(match command {
        SketchCommand::Support(crate::native_editor::support::Command::Start) => lesson::Id::Sketch,
        SketchCommand::Tool(tool) => match tool {
            CreateTool::Line => lesson::Id::SketchLine,
            CreateTool::MidpointLine => lesson::Id::SketchMidpointLine,
            CreateTool::Point => lesson::Id::SketchPoint,
            CreateTool::Rectangle(_) => lesson::Id::SketchRectangle,
            CreateTool::Circle(_) => lesson::Id::SketchCircle,
            CreateTool::Arc3Point | CreateTool::ArcCenter => lesson::Id::SketchArc,
            CreateTool::Spline => lesson::Id::SketchSpline,
            CreateTool::Slot(_) => lesson::Id::SketchSlot,
        },
        SketchCommand::Interaction(command) => match command {
            InteractionCommand::Form(kind) => match kind {
                FormKind::Fillet => lesson::Id::SketchFillet,
                FormKind::Chamfer => lesson::Id::SketchChamfer,
                FormKind::Offset => lesson::Id::SketchOffset,
                FormKind::MoveCopy => lesson::Id::SketchMoveCopy,
                FormKind::Scale => lesson::Id::SketchScale,
                FormKind::Mirror => lesson::Id::SketchMirror,
                FormKind::RectangularPattern => lesson::Id::SketchRectangularPattern,
                FormKind::CircularPattern => lesson::Id::SketchCircularPattern,
                FormKind::Polygon => lesson::Id::SketchPolygon,
            },
            InteractionCommand::Modify(tool) => match tool {
                ModifyTool::Trim => lesson::Id::SketchTrim,
                ModifyTool::Extend => lesson::Id::SketchExtend,
                ModifyTool::Break => lesson::Id::SketchBreak,
            },
            InteractionCommand::Relation(relation) => match relation {
                Relation::Align => lesson::Id::SketchHorizontalVertical,
                Relation::Coincident => lesson::Id::SketchCoincident,
                Relation::Tangent => lesson::Id::SketchTangent,
                Relation::Equal => lesson::Id::SketchEqual,
                Relation::Parallel => lesson::Id::SketchParallel,
                Relation::Perpendicular => lesson::Id::SketchPerpendicular,
                Relation::Fix => lesson::Id::SketchFixUnfix,
                Relation::Midpoint => lesson::Id::SketchMidpoint,
                Relation::Concentric => lesson::Id::SketchConcentric,
                Relation::Collinear => lesson::Id::SketchCollinear,
                Relation::Symmetry => lesson::Id::SketchSymmetry,
            },
            InteractionCommand::Dimension => lesson::Id::SketchDimension,
            InteractionCommand::Select => lesson::Id::SelectionSketch,
            _ => return None,
        },
        _ => return None,
    })
}

fn construction_reference_command(operation: &str, arguments: &serde_json::Value) -> bool {
    // The actual ribbon emits project_set_visibility with a complete snapshot.
    // Body-only Browser mutations must not acquire this construction guide.
    operation == "project_set_visibility"
        && arguments
            .get("hidden_sketch_names")
            .is_some_and(serde_json::Value::is_array)
        && arguments
            .get("hidden_datum_plane_ids")
            .is_some_and(serde_json::Value::is_array)
}

fn command_lesson(command: &NativeCommand) -> Option<lesson::Id> {
    match command {
        NativeCommand::Sketch(command) => sketch_lesson(command),
        NativeCommand::Workbench(super::super::super::super::workbench::Command::Navigation(
            super::super::super::super::workbench::NavigationTool::Select,
        )) => Some(lesson::Id::SelectionSolid),
        NativeCommand::Measure(_, super::super::super::super::measure::Command::Open) => {
            Some(lesson::Id::Measure)
        }
        NativeCommand::SectionReview(
            _,
            super::super::super::super::section_review::Command::Open,
        ) => Some(lesson::Id::SectionAnalysis),
        NativeCommand::Mutation {
            operation,
            arguments,
        } if construction_reference_command(operation, arguments) => {
            Some(lesson::Id::ConstructionVisibility)
        }
        NativeCommand::Feature(FeatureCommand::Open {
            kind,
            feature_id: None,
        }) => Some(solid_lesson(*kind)),
        _ => None,
    }
}

// Evidence/tests must bind a real entry command for each guide. This helper is
// absent from the production hover path and never executes the command.
#[cfg(test)]
pub(super) fn command_for_guide(id: lesson::Id) -> Option<NativeCommand> {
    match id {
        lesson::Id::SelectionSolid => {
            return Some(NativeCommand::Workbench(
                super::super::super::super::workbench::Command::Navigation(
                    super::super::super::super::workbench::NavigationTool::Select,
                ),
            ))
        }
        lesson::Id::Measure => {
            return Some(NativeCommand::Measure(
                0,
                super::super::super::super::measure::Command::Open,
            ))
        }
        lesson::Id::SectionAnalysis => {
            return Some(NativeCommand::SectionReview(
                0,
                super::super::super::super::section_review::Command::Open,
            ))
        }
        lesson::Id::ConstructionVisibility => {
            return Some(NativeCommand::Mutation {
                operation: "project_set_visibility".into(),
                arguments: json!({"hidden_body_ids":[],"hidden_sketch_names":[],"hidden_datum_plane_ids":[]}),
            })
        }
        _ => {}
    }
    if let Some(kind) = solid_kind(id) {
        return Some(NativeCommand::Feature(FeatureCommand::Open {
            kind,
            feature_id: None,
        }));
    }
    Some(NativeCommand::Sketch(match id {
        lesson::Id::Sketch => SketchCommand::Support(crate::native_editor::support::Command::Start),
        lesson::Id::SketchLine => SketchCommand::Tool(CreateTool::Line),
        lesson::Id::SketchMidpointLine => SketchCommand::Tool(CreateTool::MidpointLine),
        lesson::Id::SketchPoint => SketchCommand::Tool(CreateTool::Point),
        lesson::Id::SketchRectangle => SketchCommand::Tool(CreateTool::Rectangle(
            limo_cad_sketch::RectangleMode::TwoPoint,
        )),
        lesson::Id::SketchCircle => SketchCommand::Tool(CreateTool::Circle(
            limo_cad_sketch::CircleMode::CenterDiameter,
        )),
        lesson::Id::SketchArc => SketchCommand::Tool(CreateTool::Arc3Point),
        lesson::Id::SketchSpline => SketchCommand::Tool(CreateTool::Spline),
        lesson::Id::SketchSlot => {
            SketchCommand::Tool(CreateTool::Slot(limo_cad_sketch::SlotMode::CenterToCenter))
        }
        lesson::Id::SketchFillet => {
            SketchCommand::Interaction(InteractionCommand::Form(FormKind::Fillet))
        }
        lesson::Id::SketchChamfer => {
            SketchCommand::Interaction(InteractionCommand::Form(FormKind::Chamfer))
        }
        lesson::Id::SketchOffset => {
            SketchCommand::Interaction(InteractionCommand::Form(FormKind::Offset))
        }
        lesson::Id::SketchMoveCopy => {
            SketchCommand::Interaction(InteractionCommand::Form(FormKind::MoveCopy))
        }
        lesson::Id::SketchScale => {
            SketchCommand::Interaction(InteractionCommand::Form(FormKind::Scale))
        }
        lesson::Id::SketchMirror => {
            SketchCommand::Interaction(InteractionCommand::Form(FormKind::Mirror))
        }
        lesson::Id::SketchRectangularPattern => {
            SketchCommand::Interaction(InteractionCommand::Form(FormKind::RectangularPattern))
        }
        lesson::Id::SketchCircularPattern => {
            SketchCommand::Interaction(InteractionCommand::Form(FormKind::CircularPattern))
        }
        lesson::Id::SketchPolygon => {
            SketchCommand::Interaction(InteractionCommand::Form(FormKind::Polygon))
        }
        lesson::Id::SketchTrim => {
            SketchCommand::Interaction(InteractionCommand::Modify(ModifyTool::Trim))
        }
        lesson::Id::SketchExtend => {
            SketchCommand::Interaction(InteractionCommand::Modify(ModifyTool::Extend))
        }
        lesson::Id::SketchBreak => {
            SketchCommand::Interaction(InteractionCommand::Modify(ModifyTool::Break))
        }
        lesson::Id::SketchHorizontalVertical => {
            SketchCommand::Interaction(InteractionCommand::Relation(Relation::Align))
        }
        lesson::Id::SketchCoincident => {
            SketchCommand::Interaction(InteractionCommand::Relation(Relation::Coincident))
        }
        lesson::Id::SketchTangent => {
            SketchCommand::Interaction(InteractionCommand::Relation(Relation::Tangent))
        }
        lesson::Id::SketchEqual => {
            SketchCommand::Interaction(InteractionCommand::Relation(Relation::Equal))
        }
        lesson::Id::SketchParallel => {
            SketchCommand::Interaction(InteractionCommand::Relation(Relation::Parallel))
        }
        lesson::Id::SketchPerpendicular => {
            SketchCommand::Interaction(InteractionCommand::Relation(Relation::Perpendicular))
        }
        lesson::Id::SketchFixUnfix => {
            SketchCommand::Interaction(InteractionCommand::Relation(Relation::Fix))
        }
        lesson::Id::SketchMidpoint => {
            SketchCommand::Interaction(InteractionCommand::Relation(Relation::Midpoint))
        }
        lesson::Id::SketchConcentric => {
            SketchCommand::Interaction(InteractionCommand::Relation(Relation::Concentric))
        }
        lesson::Id::SketchCollinear => {
            SketchCommand::Interaction(InteractionCommand::Relation(Relation::Collinear))
        }
        lesson::Id::SketchSymmetry => {
            SketchCommand::Interaction(InteractionCommand::Relation(Relation::Symmetry))
        }
        lesson::Id::SketchDimension => SketchCommand::Interaction(InteractionCommand::Dimension),
        lesson::Id::SelectionSketch => SketchCommand::Interaction(InteractionCommand::Select),
        _ => return None,
    }))
}
#[derive(Resource, Default)]
struct Hint {
    anchor: Option<Entity>,
    open: bool,
    wake: Option<Wake>,
}
fn contains(point: Vec2, bounds: [f32; 4]) -> bool {
    point.x >= bounds[0]
        && point.y >= bounds[1]
        && point.x <= bounds[0] + bounds[2]
        && point.y <= bounds[1] + bounds[3]
}
// Open beside the entire menu, including separators and the second drawing
// column. A card directly below the focused row would hide the next command.
fn menu_hint([x, y, w, h]: [f32; 4], row_y: f32, window: Vec2, card: Vec2) -> Option<[f32; 3]> {
    let left = x - 6.;
    let right = x + w + 6.;
    let after = window.x - right - 8.;
    let before = left - 8.;
    let width = card.x.min(after.max(before));
    if width < 216. {
        // A two-column drawing menu can use most of the window width.
        let cx = x.min(window.x - card.x - 8.).max(0.);
        if y >= card.y + 10. {
            return Some([cx, y - card.y - 6., card.x]);
        }
        return (y + h + card.y + 10. <= window.y).then_some([cx, y + h + 6., card.x]);
    }
    if card.y + 16. > window.y {
        return None;
    }
    let cx = if after >= width { right } else { left - width };
    Some([cx, row_y.clamp(8., window.y - card.y - 8.), width])
}

fn keep_hint(point: Vec2, anchor: [f32; 4], card: [f32; 4], open: bool) -> bool {
    // Only bridge the active row. Moving vertically must release the hint.
    let gap = if card[0] >= anchor[0] + anchor[2]
        && card[1] < anchor[1] + anchor[3]
        && card[1] + card[3] > anchor[1]
    {
        [
            anchor[0] + anchor[2],
            anchor[1],
            card[0] - anchor[0] - anchor[2],
            anchor[3],
        ]
    } else if card[0] + card[2] <= anchor[0]
        && card[1] < anchor[1] + anchor[3]
        && card[1] + card[3] > anchor[1]
    {
        [
            card[0] + card[2],
            anchor[1],
            anchor[0] - card[0] - card[2],
            anchor[3],
        ]
    } else if card[1] < anchor[1] {
        [
            anchor[0],
            card[1] + card[3],
            anchor[2],
            (anchor[1] - card[1] - card[3]).max(0.),
        ]
    } else {
        [
            anchor[0],
            anchor[1] + anchor[3],
            anchor[2],
            (card[1] - anchor[1] - anchor[3]).max(0.),
        ]
    };
    contains(point, anchor)
        || (open && (contains(point, card) || (gap[3] <= anchor[3] && contains(point, gap))))
}
fn ready_hint(
    hint: &mut Hint,
    anchor: Entity,
    keyboard: bool,
    hovered: bool,
    now: Instant,
) -> bool {
    if hint.anchor != Some(anchor) {
        hint.anchor = Some(anchor);
        hint.open = false;
        hint.wake = None;
    }
    if keyboard {
        hint.open = true;
        hint.wake = None;
    } else if !hovered {
        hint.open = false;
        hint.wake = None;
    } else if hint.wake.as_ref().is_some_and(|wake| now >= wake.due) {
        hint.open = true;
    }
    hint.open
}

fn active_scope(world: &World) -> Option<&'static str> {
    active_scope_with_menu(world, false)
}

fn active_scope_with_menu(world: &World, detached_menu: bool) -> Option<&'static str> {
    scope::owner(
        super::super::super::modal(world),
        workbench::modal(world),
        detached_menu,
        super::super::super::super::history::modal(world),
        crate::native_editor::panel::modal(world),
        crate::native_editor::support::modal(world),
    )
}

pub(super) fn dismiss_hint_menu(world: &mut World) -> Option<&'static str> {
    let scope = active_scope(world);
    let dismissed = match scope {
        Some("sketch-menu") => {
            crate::native_editor::panel::escape(world);
            scope
        }
        Some("workbench-menu") => {
            workbench::dismiss_menu(world);
            scope
        }
        _ => None,
    };
    if let Some(mut hint) = world.get_resource_mut::<Hint>() {
        *hint = Hint::default();
    }
    dismissed
}

#[cfg(test)]
pub(crate) fn paint_hint(
    world: &mut World,
    camera: Entity,
    _extrude: Option<Entity>,
    widgets: &mut chrome::Widgets,
    width: f32,
) -> Result<(), String> {
    paint_scoped_hint(world, camera, widgets, width, false)
}

/// Workbench owns its detached state while painting. Carry just that transient
/// menu scope, and still require the matching presented owner and anchor scope.
pub(crate) fn paint_workbench_hint(
    world: &mut World,
    camera: Entity,
    widgets: &mut chrome::Widgets,
    width: f32,
    menu_open: bool,
) -> Result<(), String> {
    paint_scoped_hint(world, camera, widgets, width, menu_open)
}

fn paint_scoped_hint(
    world: &mut World,
    camera: Entity,
    widgets: &mut chrome::Widgets,
    width: f32,
    detached_menu: bool,
) -> Result<(), String> {
    world.init_resource::<Hint>();
    let scope = active_scope_with_menu(world, detached_menu);
    // The Measure inspector occupies the same edge at a higher layer.
    // Do not leave a book for a ribbon control peeking out behind it.
    // A lingering keyboard anchor can put a second lesson over the local answer.
    // A Browser hover card can hide both the Project controls and the
    // reason for a rejected drag. Project has its own contextual Help.
    // The plane picker and live drawing fields need the next canvas click.
    // A book attached to the previous tool or Browser row can intercept it.
    let allowed = !crate::native_editor::support::picking(world)
        && crate::native_editor::creation_context(world).is_none()
        && !crate::native_editor::showing_projection_or_error(world)
        && !super::super::super::super::annie::answering_pick(world)
        && !super::super::super::super::measure::active(world)
        && !world.resource::<Files>().script.preview.open
        && scope::allows(scope, scope)
        && world
            .get_resource::<NativeInterfaceHandle>()
            .is_none_or(|handle| {
                handle.presented_context().map_or(scope.is_none(), |owner| {
                    handle.presented_focus_matches(&owner, scope)
                })
            })
        && crate::session_bridge::native_interface::feature::panel(world).is_none();
    if !allowed {
        *world.resource_mut::<Hint>() = Hint::default();
        return Ok(());
    }
    let scale = world
        .get_resource::<bevy::ui::UiScale>()
        .map_or(1., |s| s.0);
    let window = world
        .query_filtered::<&Window, With<PrimaryWindow>>()
        .iter(world)
        .next();
    let height = window.map_or(f32::INFINITY, |w| w.height() / scale);
    let point = window
        .filter(|w| w.focused)
        .and_then(Window::cursor_position)
        .map(|p| p / scale);
    let focused = world
        .get_resource::<NativeInterfaceHandle>()
        .and_then(NativeInterfaceHandle::focused_key)
        .filter(|_| window.is_none_or(|w| w.focused));
    let menu = widgets
        .entity("menu-card")
        .filter(|_| scope == Some("workbench-menu"))
        .and_then(|e| world.get::<Node>(e))
        .and_then(
            |node| match (node.left, node.top, node.width, node.height) {
                (Val::Px(x), Val::Px(y), Val::Px(w), Val::Px(h)) => Some([x, y, w, h]),
                _ => None,
            },
        );
    let mut selected = None;
    // One query across visible commands, independent of the number of guides.
    // Typed Sketch variants and Solid forms share this scan and hover worker.
    let mut anchors = world.query::<(Entity, &NativeCommandBinding, &InterfaceControl, &Node)>();
    for (entity, binding, control, node) in anchors.iter(world) {
        // These panels have their own book. A second flyout can obscure
        // the target of a pick after a view change, or the active draft.
        if !control.visible
            || control.disabled
            || matches!(
                binding.command,
                NativeCommand::NamedView(..) | NativeCommand::Orient(_)
            )
            || !scope::allows(scope, control.modal_scope.as_deref())
        {
            continue;
        }
        let Some(id) = command_lesson(&binding.command)
            .map(Offer::Model)
            .or_else(|| routes::guide(world, &binding.command).map(Offer::Illustrated))
        else {
            continue;
        };
        // These drawing panels have their own book beside the live input.
        // A focus-triggered card hides the values the user is comparing.
        if matches!(
            id,
            Offer::Illustrated("drawing_mates" | "drawing_slide" | "drawing_order")
        ) || (matches!(id, Offer::Illustrated("appearance"))
            && matches!(binding.command, NativeCommand::BodyAppearance(..)))
            || (matches!(binding.command, NativeCommand::PrintIntent(..))
                && super::super::super::super::print_intent::docked(world))
        {
            continue;
        }
        let (Val::Px(x), Val::Px(y), Val::Px(w), Val::Px(h)) =
            (node.left, node.top, node.width, node.height)
        else {
            continue;
        };
        // The Scripts opener stays focused when it reveals the panel.
        // Its own book would cover the panel's instructions. Keep contextual
        // help for controls within the panel beside the active row.
        let in_scripts =
            world.resource::<Files>().scripts && matches!(id, Offer::Illustrated("scripts"));
        if in_scripts && control.selected == Some(true) {
            continue;
        }
        let anchor = [x, y, w, h];
        let in_browser = menu.is_none() && x < 240. && matches!(id, Offer::Illustrated("browser"));
        let cw = if in_browser {
            232.
        } else {
            (width - 24.).clamp(260., 280.)
        };
        let ch = 44. + id.items().count() as f32 * 36.;
        // Keep the next field and the Apply/Reset row reachable. The
        // short Work zero button shares its row with New setup.
        let side = if in_browser {
            // Expanding a folder puts its children immediately below the
            // focused arrow. Leave the whole tree available for the next pick.
            Some([0., y, 240., h])
        } else if matches!(id, Offer::Illustrated("cam_work_zero")) {
            Some([x, y, w.max(228.), h])
        } else {
            in_scripts.then_some(anchor)
        };
        let [cx, cy, cw] = if let Some(bounds) = menu.or(side) {
            let Some(placement) = menu_hint(bounds, y, Vec2::new(width, height), Vec2::new(cw, ch))
            else {
                continue;
            };
            placement
        } else {
            let cy = if y + h + 6. + ch > height && y >= ch + 6. {
                y - ch - 6.
            } else {
                y + h + 6.
            };
            [x.min((width - cw - 8.).max(4.)), cy, cw]
        };
        let keyboard = focused.is_some_and(|key| {
            key.0 == entity.to_bits()
                || (world.resource::<Hint>().anchor == Some(entity)
                    && id.items().any(|id| {
                        widgets
                            .entity(&format!("{}-show-me", id.key()))
                            .is_some_and(|e| e.to_bits() == key.0)
                    }))
        });
        // When Measure closes over a Creative comparison, the pointer
        // can land on the Browser and obscure the pivot. Keep deliberate
        // keyboard help available while the two designs are on offer.
        if in_browser
            && !keyboard
            && world
                .get_resource::<super::super::super::super::annie_creative::Mode>()
                .is_some_and(|mode| mode.enabled)
        {
            continue;
        }
        let hovered = point.is_some_and(|p| {
            keep_hint(
                p,
                anchor,
                [cx, cy, cw, ch],
                world.resource::<Hint>().anchor == Some(entity) && world.resource::<Hint>().open,
            )
        });
        if keyboard
            || (hovered && (selected.is_none() || world.resource::<Hint>().anchor == Some(entity)))
        {
            selected = Some((entity, id, cx, cy, cw, keyboard, hovered));
            if keyboard {
                break;
            }
        }
    }
    let Some((anchor, id, x, y, w, keyboard, hovered)) = selected else {
        *world.resource_mut::<Hint>() = Hint::default();
        return Ok(());
    };
    let now = Instant::now();
    let open = ready_hint(
        &mut world.resource_mut::<Hint>(),
        anchor,
        keyboard,
        hovered,
        now,
    );
    if !open {
        if world.resource::<Hint>().wake.is_none() {
            if let Some(handle) = world.get_resource::<NativeInterfaceHandle>().cloned() {
                let cancelled = Arc::new(AtomicBool::new(false));
                hover::arm(world, handle, now + HOVER_DELAY, cancelled.clone())?;
                world.resource_mut::<Hint>().wake = Some(Wake {
                    due: now + HOVER_DELAY,
                    cancelled,
                });
            }
        }
        return Ok(());
    }
    // After a sheet or view click, leave the result visible. A focused
    // ribbon command can use the space after the last tab for its book.
    // Keep pointer-only hints beside the pointer and menus in their scope.
    let inline = keyboard
        && scope.is_none()
        && matches!(
            id,
            Offer::Illustrated("drawing_sheet" | "drawing_delete" | "drawing_projected_view")
        )
        && world
            .get::<NativeCommandBinding>(anchor)
            .is_some_and(|binding| {
                matches!(&binding.command, NativeCommand::Mutation { operation, .. }
                if operation.starts_with("drawing_"))
            })
        && anchors.iter(world).all(|(_, binding, _, node)| {
            !matches!(&binding.command, NativeCommand::Mutation { operation, .. }
                if operation == "drawing_select_sheet")
                || matches!((node.left, node.width), (Val::Px(left), Val::Px(width_px))
                    if left + width_px + 12. <= width - w - 8.)
        });
    let (x, y) = if inline {
        (width - w - 8., 88.)
    } else {
        (x, y)
    };
    let theme = crate::native_viewport::ui::theme(world);
    let language = lesson::language(world);
    let t = |key: &str| limo_cad_mcp::lessons::text(language, key);
    if !inline {
        widgets.panel(
            world,
            camera,
            "extrude-help-card",
            Node {
                border: UiRect::all(px(1.)),
                border_radius: BorderRadius::all(px(6.)),
                ..rect(x, y, w, 44. + id.items().count() as f32 * 36.)
            },
            theme.panel.with_alpha(1.),
            65,
        );
        // The header only has room for MCP and a dot. Repeat the live
        // accessible name here so the state does not depend on color.
        let heading = if matches!(id, Offer::Illustrated("mcp")) {
            world
                .get::<InterfaceControl>(anchor)
                .map(|c| c.label.clone())
        } else {
            None
        };
        widgets.text(
            world,
            camera,
            "extrude-help-title",
            rect(x + 12., y + 8., w - 24., 20.),
            heading.as_deref().unwrap_or_else(|| t("ui.guidedExamples")),
            12.,
            66,
        );
        widgets.panel(
            world,
            camera,
            "guided-examples-divider",
            rect(x + 12., y + 34., w - 24., 1.),
            theme.edge,
            66,
        );
    }
    let mut previous = anchor;
    for (index, id) in id.items().enumerate() {
        let (caption, action) = match id {
            Offer::Model(id) => (t(&format!("{}.example", id.key())), Action::Lesson(id)),
            Offer::Illustrated(key) => {
                let Some(guide) = limo_cad_help::guides::find(key) else {
                    continue;
                };
                (
                    guide.title.as_str(),
                    Action::Directory(directory::Choice::Guide(key)),
                )
            }
        };
        let mut control = InterfaceControl::button("document/scripts", caption);
        control.disabled = available(world).is_err();
        // Book is a sibling of its command in this menu's modal/tab scope.
        // Background commands and real dialogs keep their normal isolation.
        if let Some(scope) = scope {
            control.modal_scope = Some(scope.into());
            control.role = "menuitem".into();
            control.owned_keys = ["ArrowUp", "ArrowDown", "Home", "End"]
                .map(limo_cad_interface::KeyChord::plain)
                .into();
        }
        let entry = widgets.button(
            world,
            camera,
            &format!("{}-show-me", id.key()),
            control,
            Some(caption),
            NativeCommand::File(FileCommand::ScriptPreview(action)),
            if inline {
                rect(x, y, w, 23.)
            } else {
                rect(x + 8., y + 40. + index as f32 * 36., w - 16., 32.)
            },
            Some(interface_shell::ribbon::Icon::Book),
            66,
        )?;
        if let Some(handle) = world.get_resource::<NativeInterfaceHandle>() {
            handle.place_in_tab_order_after(
                limo_cad_interface::ControlKey(entry.to_bits()),
                limo_cad_interface::ControlKey(previous.to_bits()),
            )?;
        }
        previous = entry;
    }
    Ok(())
}

pub(super) fn help(id: lesson::Id, language: &'static str) -> &'static str {
    static PAGES: OnceLock<HashMap<(lesson::Id, &'static str), String>> = OnceLock::new();
    &PAGES.get_or_init(|| {
        lesson::ALL
            .into_iter()
            .flat_map(|id| {
                limo_cad_mcp::lessons::LOCALES
                    .into_iter()
                    .map(move |language| {
                        (
                            (id, language),
                            limo_cad_mcp::lessons::page(language, id).body,
                        )
                    })
            })
            .collect()
    })[&(id, language)]
}

pub(super) fn describe(world: &mut World, entity: Entity, text: &str) {
    if world
        .get::<interface_shell::ControlDescription>(entity)
        .is_none_or(|old| old.0 != text)
    {
        world
            .entity_mut(entity)
            .insert(interface_shell::ControlDescription(text.to_owned()));
    }
}

/// Resolve only after layout publishes this control, against the original owner.
pub(super) fn focus_control(world: &mut World, entity: Entity) {
    let Some(owner) = world.resource::<Files>().script.preview.focus_owner.clone() else {
        return;
    };
    let Some(handle) = world.get_resource::<NativeInterfaceHandle>().cloned() else {
        return;
    };
    if !handle.presented_focus_matches(&owner, None) {
        let menu = world.resource::<Files>().script.preview.focus_from_menu;
        if menu.is_some_and(|menu| handle.presented_focus_matches(&owner, Some(menu))) {
            // The accepted Book command dismissed this menu; its presented
            // frame can lag the new card by one layout. Do not activate through it.
            handle.request_redraw();
            return;
        }
        let preview = &mut world.resource_mut::<Files>().script.preview;
        preview.focus_owner = None;
        preview.focus_from_menu = None;
        return;
    }
    if let Ok(action) = handle.resolve_retained(limo_cad_interface::ControlKey(entity.to_bits())) {
        if action.context == owner && handle.prepare_activation(&action).is_ok() {
            let preview = &mut world.resource_mut::<Files>().script.preview;
            preview.focus_owner = None;
            preview.focus_from_menu = None;
            return;
        }
    }
    handle.request_redraw();
}

#[derive(Default)]
pub(super) struct HelpView {
    pub offset: f32,
    pub(super) return_focus: bool,
    pub(super) restore_offset: Option<f32>,
    max: f32,
    bounds: [f32; 4],
}

pub(super) fn scroll_help_key(
    world: &mut World,
    key: &limo_cad_interface::KeyChord,
) -> Result<(), String> {
    if key.ctrl || key.alt || key.meta || key.shift {
        return Err("Use unmodified navigation keys to scroll help".into());
    }
    let preview = &mut world.resource_mut::<Files>().script.preview;
    if !preview.open || !preview.help {
        return Err("Open help before scrolling".into());
    }
    let view = &mut preview.help_view;
    view.restore_offset = None;
    let page = view.bounds[3] * 0.8;
    view.offset = match key.key.as_str() {
        "ArrowUp" => view.offset - 28.,
        "ArrowDown" => view.offset + 28.,
        "PageUp" => view.offset - page,
        "PageDown" => view.offset + page,
        "Home" => 0.,
        "End" => view.max,
        _ => return Err("Use arrows, Page Up/Down, Home or End to scroll help".into()),
    }
    .clamp(0., view.max);
    Ok(())
}

pub(super) fn help_input(
    world: &mut World,
    handle: &NativeInterfaceHandle,
    event: &NativeHostInput,
) -> Result<bool, String> {
    if !world.resource::<Files>().script.preview.help
        || !handle
            .presented_pointer_context()
            .is_some_and(|(owner, empty, _)| empty && event.context.as_ref() == Some(&owner))
    {
        return Ok(false);
    }
    let WindowEvent::MouseWheel(wheel) = &event.event else {
        return Ok(false);
    };
    let bounds = world.resource::<Files>().script.preview.help_view.bounds;
    if !event.cursor.is_some_and(|point| contains(point, bounds)) {
        return Ok(false);
    }
    let scale = world
        .get::<Window>(wheel.window)
        .map_or(1., |w| w.resolution.scale_factor());
    let amount = match wheel.unit {
        bevy::input::mouse::MouseScrollUnit::Line => wheel.y * 28.,
        bevy::input::mouse::MouseScrollUnit::Pixel => {
            wheel.y / (scale * handle.presented_ui_scale())
        }
    };
    if amount.is_finite() {
        let view = &mut world.resource_mut::<Files>().script.preview.help_view;
        view.restore_offset = None;
        view.offset = (view.offset - amount).clamp(0., view.max);
        handle.request_redraw();
    }
    Ok(true)
}

pub(super) fn paint_instructions(
    world: &mut World,
    camera: Entity,
    widgets: &mut chrome::Widgets,
    bounds: [f32; 4],
    theme: ViewportUiTheme,
) -> Result<(), String> {
    let id = lesson::current(world).unwrap_or(lesson::Id::Sketch);
    let language = lesson::language(world);
    let t = |key: &str| limo_cad_mcp::lessons::text(language, key);
    let body = help(id, language);
    let footer = if id.prerequisite().is_some() { 40. } else { 0. };
    let outer = bounds;
    let bounds = [
        bounds[0],
        bounds[1],
        bounds[2] - 8.,
        (bounds[3] - footer).max(32.),
    ];
    let matching_text = widgets
        .entity("extrude-help-text")
        .and_then(|entity| world.get::<Text>(entity))
        .is_some_and(|text| text.0 == body);
    let content_height = widgets
        .entity("extrude-help-text")
        .and_then(|entity| world.get::<ComputedNode>(entity))
        .map_or(0., |node| node.size.y * node.inverse_scale_factor);
    let view = &mut world.resource_mut::<Files>().script.preview.help_view;
    view.bounds = bounds;
    view.max = (content_height - bounds[3]).max(0.);
    if matching_text && content_height > 0. {
        if let Some(offset) = view.restore_offset.take() {
            view.offset = offset;
        }
    }
    view.offset = view.offset.clamp(0., view.max);
    let (offset, max) = (view.offset, view.max);
    let mut control = InterfaceControl::button(
        "document/scripts",
        format!("{}: {}", id.title(language), t("ui.instructions")),
    );
    control.role = "region".into();
    control.owned_keys = ["ArrowUp", "ArrowDown", "PageUp", "PageDown", "Home", "End"]
        .map(limo_cad_interface::KeyChord::plain)
        .into();
    let clip = widgets.button(
        world,
        camera,
        "extrude-help-body",
        control,
        Some(""),
        NativeCommand::File(FileCommand::ScriptPreview(Action::HelpBody)),
        rect(bounds[0], bounds[1], bounds[2], bounds[3]),
        None,
        61,
    )?;
    describe(world, clip, body);
    widgets.text(
        world,
        camera,
        "extrude-help-text",
        Node {
            height: Val::Auto,
            align_items: AlignItems::Start,
            ..rect(0., -offset, bounds[2] - 4., 0.)
        },
        body,
        12.,
        1,
    );
    widgets.parent(world, "extrude-help-text", clip);
    if max > 0. {
        let thumb_height = (bounds[3] * bounds[3] / content_height).max(20.);
        widgets.panel(
            world,
            camera,
            "extrude-help-scrollbar",
            rect(
                bounds[0] + bounds[2] + 4.,
                bounds[1] + (bounds[3] - thumb_height) * offset / max,
                2.,
                thumb_height,
            ),
            theme.mute.with_alpha(0.6),
            62,
        );
    }
    if let Some(previous) = id.prerequisite() {
        let label = format!("{} {}", t("ui.prerequisite"), previous.title(language));
        widgets.button(
            world,
            camera,
            "lesson-prerequisite",
            InterfaceControl::button("document/scripts", &label),
            Some(&label),
            NativeCommand::File(FileCommand::ScriptPreview(Action::Read(previous))),
            rect(outer[0], outer[1] + outer[3] - 32., outer[2], 32.),
            Some(interface_shell::ribbon::Icon::Book),
            61,
        )?;
    }
    let preview = &world.resource::<Files>().script.preview;
    if !preview.steps_open && !preview.steps_return_focus {
        focus_control(world, clip);
    }
    Ok(())
}

/// Keep the catalog bounded by the actual logical window height, including at
/// large UI scales. Only the visible page creates controls or shapes text.
pub(super) fn index_range(
    page: usize,
    count: usize,
    height: f32,
) -> (usize, std::ops::Range<usize>) {
    // Both the workshop button and Full build use fixed rows. Reserve a
    // navigation row only if the complete catalog cannot fit on one page.
    let whole = ((height - 124.).max(62.) / 62.).floor() as usize;
    let capacity = if count <= whole {
        whole
    } else {
        ((height - 160.).max(62.) / 62.).floor() as usize
    };
    let page = page.min(count.saturating_sub(1) / capacity);
    let start = page * capacity;
    (page, start..(start + capacity).min(count))
}

pub(super) fn guide_icon(id: lesson::Id) -> interface_shell::ribbon::Icon {
    use interface_shell::ribbon::Icon;
    use lesson::Id;
    match id {
        Id::Sketch => Icon::Sketch,
        Id::Extrude => Icon::Extrude,
        Id::Cut => Icon::Scissors,
        Id::Revolve => Icon::Revolve,
        Id::Sweep => Icon::Sweep,
        Id::Fillet => Icon::Fillet,
        Id::Chamfer => Icon::Chamfer,
        Id::Hole => Icon::Hole,
        Id::Measure => Icon::Measure,
        Id::Loft => Icon::Loft,
        Id::Rib => Icon::Rib,
        Id::Shell => Icon::Shell,
        Id::SketchPoint => Icon::Point,
        Id::SketchLine => Icon::Line,
        Id::SketchRectangle => Icon::Rectangle,
        Id::SketchArc => Icon::Arc,
        Id::SketchCircle => Icon::Circle,
        Id::SketchSlot => Icon::Slot,
        Id::SketchSpline => Icon::Spline,
        _ if id.key().starts_with("sketch") => Icon::PenLine,
        _ => Icon::Box,
    }
}

pub(super) fn index_intro(available: f32, width: f32) -> f32 {
    if available >= 370. && width >= 380. {
        58.
    } else {
        16.
    }
}

pub(super) fn paint_index(
    world: &mut World,
    camera: Entity,
    widgets: &mut chrome::Widgets,
    width: f32,
    height: f32,
    theme: ViewportUiTheme,
) -> Result<(), String> {
    let language = lesson::language(world);
    let t = |key: &str| limo_cad_mcp::lessons::text(language, key);
    let mut card = card::Card::library(width, height);
    if measure::help_on_left(world, width, card.width) {
        card.x = 16.;
    }
    let navigation_height = card::navigation_height(world);
    let (x, y, w) = (card.x, card.y + navigation_height, card.width);
    let available = (height - y - 12.).max(186.);
    if let Some(view) = world.resource::<Files>().script.preview.workbook {
        return workshop::paint(world, camera, widgets, width, height, theme, view);
    }
    if world.resource::<Files>().script.preview.directory.open {
        return directory::paint(world, camera, widgets, width, height, theme);
    }
    let intro = index_intro(available, w);
    let (page, range) = index_range(
        world.resource::<Files>().script.preview.index_page,
        lesson::ALL.len(),
        available - intro,
    );
    world.resource_mut::<Files>().script.preview.index_page = page;
    let paged = range.start > 0 || range.end < lesson::ALL.len();
    let rows = range.len();
    let footer = y + 84. + intro + rows as f32 * 62.;
    let panel_height =
        124. + intro + rows as f32 * 62. + if paged { 36. } else { 0. } + navigation_height;
    let capacity = range.start.checked_div(page).unwrap_or(rows);
    directory::remember_list(
        world,
        directory::Library::Examples,
        [x, card.y, w, panel_height],
        capacity,
        range.start,
        lesson::ALL.len(),
    );
    card.paint(
        world,
        camera,
        widgets,
        "index",
        panel_height,
        limo_cad_help::guides::label(language, "Help & learning"),
        theme,
    )?;
    let roomy = intro > 16.;
    let line = y + if roomy { 70. } else { 44. };
    let resume = workshop::return_sheet(world);
    let resume_caption = resume
        .filter(|_| !roomy)
        .map(|id| format!("Workshop · {id}"));
    if roomy {
        widgets.colored_text(
            world,
            camera,
            "help-intro",
            rect(x + 16., y + 40., w - 32., 24.),
            &resume.map_or_else(
                || {
                    limo_cad_help::guides::label(
                        language,
                        "Look up a tool or try a hands-on CAD project.",
                    )
                    .to_string()
                },
                |id| format!("Return to {id} in the workshop."),
            ),
            14.,
            61,
            theme.mute,
        );
    }
    let finder = limo_cad_help::guides::label(language, "Find a tool");
    let find = widgets.button(
        world,
        camera,
        "help-tools",
        InterfaceControl::button("document/scripts", finder),
        Some(finder),
        NativeCommand::File(FileCommand::ScriptPreview(Action::Directory(
            directory::Choice::Open,
        ))),
        card::action(rect(x + 16., line, (w - 40.) * 0.45, 36.)),
        None,
        61,
    )?;
    interface_shell::primary_button(world, find);
    let workshop = widgets.button(
        world,
        camera,
        "help-workshop",
        InterfaceControl::button("document/scripts", "Annie’s workshop"),
        Some(resume_caption.as_deref().unwrap_or("Annie’s workshop")),
        NativeCommand::File(FileCommand::ScriptPreview(Action::Workshop(
            workshop::Choice::Contents(0),
        ))),
        card::action(rect(
            x + 24. + (w - 40.) * 0.45,
            line,
            (w - 40.) * 0.55,
            36.,
        )),
        None,
        61,
    )?;
    if w >= 380. {
        interface_shell::caption_size(world, find, 14.);
        interface_shell::caption_size(world, workshop, 14.);
    }
    if roomy {
        widgets.colored_text(
            world,
            camera,
            "help-chapter",
            rect(x + 16., line + 47., w - 32., 22.),
            limo_cad_help::guides::label(language, "3D examples"),
            13.,
            61,
            theme.mute,
        );
        card::emphasize(world, widgets, "help-chapter");
    }
    card::divider(
        world,
        camera,
        widgets,
        "guide-rule",
        x + 16.,
        y + intro + 77.,
        w - 32.,
    );
    let restored_focus = world.resource::<Files>().script.preview.index_focus;
    let focus_visible =
        restored_focus.is_some_and(|id| range.clone().any(|i| lesson::ALL[i] == id));
    for (row, index) in range.clone().enumerate() {
        let id = lesson::ALL[index];
        let top = y + 80. + intro + row as f32 * 62.;
        let entry = widgets.button(
            world,
            camera,
            &format!("help-{}", id.key()),
            InterfaceControl::button("document/scripts", t(&format!("{}.example", id.key()))),
            Some(t(&format!("{}.example", id.key()))),
            NativeCommand::File(FileCommand::ScriptPreview(Action::Lesson(id))),
            rect(x + 10., top, w - 20., 60.),
            None,
            61,
        )?;
        interface_shell::caption_node(world, entry, rect(36., 5., w - 83., 20.));
        interface_shell::caption_size(world, entry, 14.);
        interface_shell::caption_weight(world, entry, FontWeight::SEMIBOLD);
        widgets.glyph(
            (world, camera),
            &format!("lesson-icon-{row}"),
            rect(x + 18., top + 9., 18., 18.),
            guide_icon(id),
            theme.ink,
            62,
        );
        widgets.glyph(
            (world, camera),
            &format!("lesson-arrow-{row}"),
            rect(x + w - 35., top + 19., 14., 14.),
            interface_shell::ribbon::Icon::ChevronRight,
            theme.mute,
            62,
        );
        let summary = format!("help-summary-{}", id.key());
        widgets.colored_text(
            world,
            camera,
            &summary,
            rect(x + 46., top + 26., w - 86., 32.),
            t(&format!("{}.outcome", id.key())),
            13.,
            62,
            theme.mute,
        );
        if let Some(id) = widgets.entity(&summary) {
            world
                .entity_mut(id)
                .insert_if_new(bevy::picking::Pickable::IGNORE);
        }
        if restored_focus == Some(id) || (!focus_visible && row == 0 && page > 0) {
            focus_control(world, entry);
        }
    }
    if !focus_visible && page == 0 {
        focus_control(world, find);
    }
    card::divider(
        world,
        camera,
        widgets,
        "guide-footer-rule",
        x + 16.,
        footer - 4.,
        w - 32.,
    );
    if paged {
        let label = format!(
            "{}\u{2013}{} / {}",
            range.start + 1,
            range.end,
            lesson::ALL.len()
        );
        widgets.text(
            world,
            camera,
            "help-index-page",
            rect(x + w * 0.5 - 32., footer + 8., 78., 22.),
            &label,
            12.,
            61,
        );
        for (next, key, caption, left, disabled) in [
            (
                false,
                "help-index-previous",
                "ui.previous",
                x + 8.,
                range.start == 0,
            ),
            (
                true,
                "help-index-next",
                "ui.next",
                x + w - 56.,
                range.end == lesson::ALL.len(),
            ),
        ] {
            let mut control = InterfaceControl::button("document/scripts", t(caption));
            control.disabled = disabled;
            widgets.button(
                world,
                camera,
                key,
                control,
                Some(t(caption)),
                NativeCommand::File(FileCommand::ScriptPreview(Action::IndexPage(next))),
                card::action(rect(
                    if next { left - 40. } else { left + 8. },
                    footer + 2.,
                    80.,
                    28.,
                )),
                None,
                61,
            )?;
        }
    }
    widgets.button(
        world,
        camera,
        "help-full-build",
        InterfaceControl::button("document/scripts", t("ui.fullBuild")),
        Some(t("ui.fullBuild")),
        NativeCommand::File(FileCommand::ScriptPreview(Action::FullBuild)),
        card::action(rect(
            x + 16.,
            footer + if paged { 36. } else { 0. },
            w - 32.,
            32.,
        )),
        None,
        61,
    )?;
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn closing_a_guide_returns_to_the_current_menu_opener_without_activating_it() {
        for case in ["same", "disabled", "new owner", "another modal"] {
            let (mut app, handle, opener, _) = interface_shell::tests::fixture();
            initialize(
                app.world_mut(),
                Arc::new(Mutex::new(DocumentWorkspace::default())),
            );
            assert!(handle.focus_next(false).unwrap());
            let key = limo_cad_interface::ControlKey(opener.to_bits());
            assert_eq!(handle.focused_key(), Some(key));
            let mut frame = handle.frame().unwrap();
            frame.surfaces.push(limo_cad_interface::Surface {
                name: "workbench-menu".into(),
                text: None,
            });
            frame.modal_stack.push("workbench-menu".into());
            handle.present(frame.clone()).unwrap();
            app.update();
            open_lesson(app.world_mut(), &handle, None, true).unwrap();
            frame.modal_stack.clear();
            handle.present(frame.clone()).unwrap();
            app.update();
            // The preview takes keyboard focus from the underlying group.
            handle.blur();
            open_lesson(app.world_mut(), &handle, None, true).unwrap();
            match case {
                "disabled" => {
                    app.world_mut()
                        .get_mut::<InterfaceControl>(opener)
                        .unwrap()
                        .disabled = true
                }
                "new owner" => frame.context.epoch += 1,
                "another modal" => frame.modal_stack.push("workbench-menu".into()),
                _ => {}
            }
            handle.present(frame).unwrap();
            app.update();
            command(
                app.world_mut(),
                &handle,
                Action::Close,
                &ControlInput::Click,
            )
            .unwrap();
            assert_eq!(
                handle.focused_key(),
                (case == "same").then_some(key),
                "{case}"
            );
            assert!(handle.take_actions().unwrap().is_empty());
            assert!(app
                .world()
                .resource::<Files>()
                .script
                .preview
                .menu_opener
                .is_none());
        }
    }

    #[test]
    fn native_script_preview_book_focus_waits_only_for_its_dismissed_menu() {
        for unrelated in [false, true] {
            let (mut app, handle, target, _) = interface_shell::tests::fixture();
            initialize(
                app.world_mut(),
                Arc::new(Mutex::new(DocumentWorkspace::default())),
            );
            let owner = handle.presented_context().unwrap();
            {
                let preview = &mut app.world_mut().resource_mut::<Files>().script.preview;
                preview.focus_owner = Some(owner.clone());
                preview.focus_from_menu = Some("sketch-menu");
            }
            let mut frame = handle.frame().unwrap();
            frame.surfaces.push(limo_cad_interface::Surface {
                name: "sketch-menu".into(),
                text: None,
            });
            frame.modal_stack = vec!["sketch-menu".into()];
            handle.present(frame.clone()).unwrap();
            app.update();
            focus_control(app.world_mut(), target);
            assert_eq!(
                app.world()
                    .resource::<Files>()
                    .script
                    .preview
                    .focus_owner
                    .as_ref(),
                Some(&owner)
            );
            assert!(
                handle.focused_key().is_none(),
                "Never focus through the closing menu"
            );
            frame.modal_stack.clear();
            if unrelated {
                frame.surfaces.push(limo_cad_interface::Surface {
                    name: "file-dialog".into(),
                    text: None,
                });
                frame.modal_stack.push("file-dialog".into());
            }
            handle.present(frame).unwrap();
            app.update();
            focus_control(app.world_mut(), target);
            let preview = &app.world().resource::<Files>().script.preview;
            assert!(preview.focus_owner.is_none() && preview.focus_from_menu.is_none());
            assert_eq!(
                handle.focused_key(),
                (!unrelated).then_some(limo_cad_interface::ControlKey(target.to_bits()))
            );
        }
    }

    #[test]
    fn native_script_preview_inspection_commands_keep_real_control_identity() {
        use super::super::super::super::super::{measure, section_review, workbench};
        assert_eq!(
            command_lesson(&NativeCommand::Workbench(workbench::Command::Navigation(
                workbench::NavigationTool::Select
            ))),
            Some(lesson::Id::SelectionSolid)
        );
        assert_eq!(
            command_lesson(&NativeCommand::Sketch(SketchCommand::Interaction(
                InteractionCommand::Select
            ))),
            Some(lesson::Id::SelectionSketch)
        );
        assert_eq!(
            command_lesson(&NativeCommand::Measure(31, measure::Command::Open)),
            Some(lesson::Id::Measure)
        );
        assert_eq!(
            command_lesson(&NativeCommand::SectionReview(
                42,
                section_review::Command::Open
            )),
            Some(lesson::Id::SectionAnalysis)
        );
        for command in [
            NativeCommand::Workbench(workbench::Command::Navigation(
                workbench::NavigationTool::Orbit,
            )),
            NativeCommand::Measure(31, measure::Command::Close),
            NativeCommand::SectionReview(42, section_review::Command::ToggleView),
            NativeCommand::Mutation {
                operation: "project_set_visibility".into(),
                arguments: json!({"hidden_body_ids":[1]}),
            },
            NativeCommand::Mutation {
                operation: "construction_set_visibility".into(),
                arguments: json!({"hidden_sketch_names":[],"hidden_datum_plane_ids":[]}),
            },
        ] {
            assert_eq!(command_lesson(&command), None);
        }
    }

    #[test]
    fn native_script_preview_sketch_variants_preserve_their_operation_identity() {
        use limo_cad_sketch::{CircleMode, RectangleMode, SlotMode};
        for (tool, id) in [
            (CreateTool::Line, lesson::Id::SketchLine),
            (CreateTool::MidpointLine, lesson::Id::SketchMidpointLine),
            (CreateTool::Point, lesson::Id::SketchPoint),
            (
                CreateTool::Rectangle(RectangleMode::TwoPoint),
                lesson::Id::SketchRectangle,
            ),
            (
                CreateTool::Rectangle(RectangleMode::Center),
                lesson::Id::SketchRectangle,
            ),
            (
                CreateTool::Circle(CircleMode::CenterDiameter),
                lesson::Id::SketchCircle,
            ),
            (
                CreateTool::Circle(CircleMode::TwoPoint),
                lesson::Id::SketchCircle,
            ),
            (CreateTool::Arc3Point, lesson::Id::SketchArc),
            (CreateTool::ArcCenter, lesson::Id::SketchArc),
            (CreateTool::Spline, lesson::Id::SketchSpline),
            (
                CreateTool::Slot(SlotMode::CenterToCenter),
                lesson::Id::SketchSlot,
            ),
            (CreateTool::Slot(SlotMode::Overall), lesson::Id::SketchSlot),
            (
                CreateTool::Slot(SlotMode::CenterPoint),
                lesson::Id::SketchSlot,
            ),
        ] {
            assert_eq!(
                command_lesson(&NativeCommand::Sketch(SketchCommand::Tool(tool))),
                Some(id)
            );
        }
        for command in [
            SketchCommand::Edit("existing sketch".into()),
            SketchCommand::Finish,
            SketchCommand::Cancel,
            SketchCommand::Complete,
            SketchCommand::Interaction(InteractionCommand::Menu(Some("draw"))),
            SketchCommand::Interaction(InteractionCommand::Menu(Some("edit"))),
            SketchCommand::Interaction(InteractionCommand::Menu(Some("constrain"))),
            SketchCommand::Interaction(InteractionCommand::DimensionActions),
            SketchCommand::Interaction(InteractionCommand::DimensionReference),
            SketchCommand::Interaction(InteractionCommand::ApplyForm { id: 1 }),
            SketchCommand::Interaction(InteractionCommand::CancelForm { id: 1 }),
        ] {
            assert!(command_lesson(&NativeCommand::Sketch(command)).is_none());
        }
    }
    #[test]
    fn native_script_preview_every_authored_command_routes_only_to_its_guides() {
        for id in lesson::ALL {
            let command =
                command_for_guide(id).expect("Every authored guide has a real entry command");
            let actual = command_lesson(&command).unwrap();
            assert!(entries(&actual).contains(&id), "{id:?}");
            if let Some(kind) = solid_kind(id) {
                assert!(
                    command_lesson(&NativeCommand::Feature(FeatureCommand::Open {
                        kind,
                        feature_id: Some(1),
                    }))
                    .is_none(),
                    "Feature edits cannot masquerade as creation entries"
                );
            }
            if !matches!(id, lesson::Id::Extrude | lesson::Id::Cut) {
                assert_eq!(entries(&id), &[id]);
            }
        }
    }

    #[test]
    fn native_script_preview_catalog_pages_every_guide_at_small_logical_heights() {
        assert_eq!(index_range(0, 3, 310.).1, 0..3);
        assert_eq!(index_range(0, 4, 310.).1, 0..2);
        for height in [186., 222., 240., 310., 330., 600.] {
            for count in [0, 1, 4, 17, lesson::ALL.len(), 200] {
                let mut visited = Vec::new();
                let mut page = 0;
                loop {
                    let (actual, range) = index_range(page, count, height);
                    assert_eq!(actual, page);
                    let pager = if count > range.len() { 36. } else { 0. };
                    assert!(124. + pager + range.len() as f32 * 62. <= height.max(222.));
                    visited.extend(range.clone());
                    if range.end == count {
                        break;
                    }
                    page += 1;
                }
                assert_eq!(visited, (0..count).collect::<Vec<_>>());
                let (_, tail) = index_range(usize::MAX, count, height);
                assert_eq!(tail.end, count);
            }
        }
    }
    #[test]
    fn native_script_preview_long_hover_waits_and_cancels_without_repeated_wakes() {
        let now = Instant::now();
        let anchor = Entity::from_bits(100);
        let mut hint = Hint::default();
        assert!(!ready_hint(&mut hint, anchor, false, true, now));
        let token = Arc::new(AtomicBool::new(false));
        hint.wake = Some(Wake {
            due: now + HOVER_DELAY,
            cancelled: token.clone(),
        });
        assert!(!ready_hint(
            &mut hint,
            anchor,
            false,
            true,
            now + HOVER_DELAY - Duration::from_millis(1)
        ));
        assert!(ready_hint(
            &mut hint,
            anchor,
            false,
            true,
            now + HOVER_DELAY
        ));
        assert!(!ready_hint(
            &mut hint,
            anchor,
            false,
            false,
            now + HOVER_DELAY
        ));
        assert!(token.load(Ordering::Acquire));
        assert!(hint.wake.is_none());
        assert!(ready_hint(&mut hint, anchor, true, false, now));
        assert!(hint.wake.is_none(), "Keyboard entry has no hover timer");
    }
    #[test]
    fn native_script_preview_help_scroll_is_bounded_and_preserves_navigation() {
        let mut world = World::new();
        initialize(
            &mut world,
            Arc::new(Mutex::new(DocumentWorkspace::default())),
        );
        let preview = &mut world.resource_mut::<Files>().script.preview;
        preview.open = true;
        preview.help = true;
        preview.help_view.bounds = [0., 0., 280., 120.];
        preview.help_view.max = 200.;
        let key = limo_cad_interface::KeyChord::plain;
        scroll_help_key(&mut world, &key("PageDown")).unwrap();
        assert_eq!(
            world.resource::<Files>().script.preview.help_view.offset,
            96.
        );
        scroll_help_key(&mut world, &key("End")).unwrap();
        scroll_help_key(&mut world, &key("ArrowDown")).unwrap();
        assert_eq!(
            world.resource::<Files>().script.preview.help_view.offset,
            200.
        );
        scroll_help_key(&mut world, &key("Home")).unwrap();
        scroll_help_key(&mut world, &key("ArrowUp")).unwrap();
        assert_eq!(
            world.resource::<Files>().script.preview.help_view.offset,
            0.
        );
        assert!(scroll_help_key(&mut world, &key("Enter")).is_err());
        assert!(world.resource::<Files>().script.preview.help);
        world.resource_mut::<Files>().script.preview.open = false;
        assert!(scroll_help_key(&mut world, &key("PageDown")).is_err());
    }
    #[test]
    fn native_script_preview_keyboard_can_tab_into_show_me_without_a_pointer() {
        use bevy::ui::{ComputedStackIndex, UiGlobalTransform};
        let (mut app, handle, extrude, _) = interface_shell::tests::fixture();
        initialize(
            app.world_mut(),
            Arc::new(Mutex::new(DocumentWorkspace::default())),
        );
        app.world_mut().init_resource::<ViewportUiAssets>();
        app.world_mut()
            .entity_mut(extrude)
            .insert(rect(110., 34., 48., 54.));
        crate::session_bridge::native_interface::bind_command(
            app.world_mut(),
            extrude,
            NativeCommand::Feature(FeatureCommand::Open {
                kind: SolidFormKind::Extrude,
                feature_id: None,
            }),
        )
        .unwrap();
        app.update();
        let camera = app.world_mut().spawn_empty().id();
        let mut widgets = chrome::Widgets::default();
        let action = handle
            .resolve_retained(limo_cad_interface::ControlKey(extrude.to_bits()))
            .unwrap();
        handle.prepare_activation(&action).unwrap();
        widgets.begin();
        paint_hint(app.world_mut(), camera, Some(extrude), &mut widgets, 1000.).unwrap();
        let entry = widgets.entity("extrude-show-me").unwrap();
        app.world_mut().entity_mut(entry).insert((
            ComputedNode {
                size: Vec2::new(288., 26.),
                inverse_scale_factor: 1.,
                ..default()
            },
            UiGlobalTransform::from_translation(Vec2::new(266., 181.)),
            ComputedStackIndex(10),
            InheritedVisibility::VISIBLE,
        ));
        app.update();
        assert!(handle.focus_next(false).unwrap());
        assert_eq!(
            handle.focused_key(),
            Some(limo_cad_interface::ControlKey(entry.to_bits()))
        );
        widgets.begin();
        paint_hint(app.world_mut(), camera, Some(extrude), &mut widgets, 1000.).unwrap();
        widgets.finish(app.world_mut());
        assert!(app.world().get::<InterfaceControl>(entry).is_some());
        assert!(handle
            .resolve_retained(limo_cad_interface::ControlKey(entry.to_bits()))
            .is_ok());
    }

    #[cfg(feature = "experimental-ui-widgets")]
    #[test]
    fn native_script_preview_widget_tab_keeps_show_me_beside_its_anchor() {
        use crate::native_viewport::winit_host::{HostInputState, Modifiers, NativeHostInput};
        use bevy::{
            input::{
                keyboard::{Key, KeyCode, KeyboardInput},
                ButtonState,
            },
            ui::{ComputedStackIndex, UiGlobalTransform},
        };
        let (mut app, handle, extrude, _) = interface_shell::tests::fixture();
        initialize(
            app.world_mut(),
            Arc::new(Mutex::new(DocumentWorkspace::default())),
        );
        app.world_mut().init_resource::<ViewportUiAssets>();
        interface_shell::widgets::install_test(&mut app);
        let window = app.world_mut().spawn(Window::default()).id();
        app.world_mut()
            .entity_mut(extrude)
            .insert(rect(110., 34., 48., 54.));
        crate::session_bridge::native_interface::bind_command(
            app.world_mut(),
            extrude,
            NativeCommand::Feature(FeatureCommand::Open {
                kind: SolidFormKind::Extrude,
                feature_id: None,
            }),
        )
        .unwrap();
        let neighbor = app
            .world_mut()
            .spawn((
                InterfaceControl::button("Viewport", "Revolve"),
                ComputedNode {
                    size: Vec2::new(48., 54.),
                    inverse_scale_factor: 1.,
                    ..default()
                },
                UiGlobalTransform::from_translation(Vec2::new(200., 61.)),
                ComputedStackIndex(2),
                InheritedVisibility::VISIBLE,
            ))
            .id();
        app.update();
        let camera = app.world_mut().spawn_empty().id();
        let mut widgets = chrome::Widgets::default();
        let action = handle
            .resolve_retained(limo_cad_interface::ControlKey(extrude.to_bits()))
            .unwrap();
        handle.prepare_activation(&action).unwrap();
        widgets.begin();
        paint_hint(app.world_mut(), camera, Some(extrude), &mut widgets, 1000.).unwrap();
        let entry = widgets.entity("extrude-show-me").unwrap();
        app.world_mut().entity_mut(entry).insert((
            ComputedNode {
                size: Vec2::new(288., 26.),
                inverse_scale_factor: 1.,
                ..default()
            },
            UiGlobalTransform::from_translation(Vec2::new(266., 181.)),
            ComputedStackIndex(10),
            InheritedVisibility::VISIBLE,
        ));
        app.update();
        // The physical widget path starts from Bevy's focused anchor, not only
        // the transport's focus snapshot set before the layout schedule.
        app.world_mut()
            .resource_mut::<bevy::input_focus::InputFocus>()
            .set(extrude, bevy::input_focus::FocusCause::Navigated);
        let mut state = HostInputState::default();
        for (backwards, expected) in [(false, entry), (true, extrude), (false, entry)] {
            let input = NativeHostInput {
                ui_scale: 1.,
                context: handle.presented_context(),
                cursor: None,
                modifiers: Modifiers {
                    shift: backwards,
                    ..default()
                },
                event: bevy::window::WindowEvent::KeyboardInput(KeyboardInput {
                    window,
                    key_code: KeyCode::Tab,
                    logical_key: Key::Tab,
                    state: ButtonState::Pressed,
                    text: None,
                    repeat: false,
                }),
                consumed: false,
                actions: vec![],
            };
            assert!(interface_shell::widgets::owns_input(
                app.world_mut(),
                &handle,
                &mut state,
                &input
            ));
            assert_eq!(
                handle.focused_key(),
                Some(limo_cad_interface::ControlKey(expected.to_bits()))
            );
            assert_ne!(
                handle.focused_key(),
                Some(limo_cad_interface::ControlKey(neighbor.to_bits()))
            );
        }
    }

    #[test]
    fn native_script_preview_menu_hint_leaves_other_rows_visible_and_reachable() {
        let card = Vec2::new(280., 80.);
        assert_eq!(
            menu_hint([112., 120., 512., 290.], 180., Vec2::new(686., 430.), card),
            Some([112., 34., 280.])
        );
        for (menu_x, window_width, on_right) in
            [(60., 776., true), (280., 686., false), (490., 776., false)]
        {
            let [x, y, w] = menu_hint(
                [menu_x, 120., 256., 290.],
                375.,
                Vec2::new(window_width, 430.),
                card,
            )
            .unwrap();
            assert!(x >= 8. && x + w <= window_width - 8. && y + card.y <= 422.);
            assert_eq!(x >= menu_x + 256., on_right);
            assert!(on_right || x + w < menu_x);
            let row = [menu_x + 4., 375., 248., 28.];
            let bounds = [x, y, w, card.y];
            let crossing = if on_right { x - 2. } else { x + w + 2. };
            assert!(keep_hint(Vec2::new(crossing, 385.), row, bounds, true));
            assert!(!keep_hint(Vec2::new(crossing, 365.), row, bounds, true));
            assert!(!keep_hint(Vec2::new(crossing, 385.), row, bounds, false));
        }
    }

    #[test]
    fn native_script_preview_hint_can_be_entered_without_running_or_latching_over_other_tools() {
        let anchor = [110., 34., 48., 54.];
        let card = [110., 94., 312., 112.];
        assert!(keep_hint(Vec2::new(125., 50.), anchor, card, false));
        assert!(keep_hint(Vec2::new(125., 91.), anchor, card, true));
        assert!(keep_hint(Vec2::new(250., 180.), anchor, card, true));
        assert!(!keep_hint(Vec2::new(250., 50.), anchor, card, true));
        assert!(!keep_hint(Vec2::new(600., 180.), anchor, card, true));
        assert!(!keep_hint(Vec2::new(250., 180.), anchor, card, false));
        // Controls near the bottom open upwards. Keep the six pixel gap traversable.
        let low = [110., 212., 48., 30.];
        assert!(keep_hint(Vec2::new(125., 209.), low, card, true));
        assert!(!keep_hint(Vec2::new(180., 209.), low, card, true));
    }

    #[test]
    fn native_script_preview_sketch_entries_support_retained_keyboard_focus() {
        for id in lesson::ALL
            .into_iter()
            .filter(|id| id.key().starts_with("sketch_"))
        {
            use bevy::ui::{ComputedStackIndex, UiGlobalTransform};
            let (mut app, handle, extrude, _) = interface_shell::tests::fixture();
            initialize(
                app.world_mut(),
                Arc::new(Mutex::new(DocumentWorkspace::default())),
            );
            app.world_mut().init_resource::<ViewportUiAssets>();
            app.world_mut()
                .entity_mut(extrude)
                .insert(rect(110., 34., 48., 54.));
            let camera = app.world_mut().spawn_empty().id();
            let mut widgets = chrome::Widgets::default();
            crate::session_bridge::native_interface::bind_command(
                app.world_mut(),
                extrude,
                command_for_guide(id).unwrap(),
            )
            .unwrap();
            let action = handle
                .resolve_retained(limo_cad_interface::ControlKey(extrude.to_bits()))
                .unwrap();
            handle.prepare_activation(&action).unwrap();
            widgets.begin();
            paint_hint(app.world_mut(), camera, Some(extrude), &mut widgets, 1000.).unwrap();
            let entry = widgets.entity(&format!("{}-show-me", id.key())).unwrap();
            app.world_mut().entity_mut(entry).insert((
                ComputedNode {
                    size: Vec2::new(288., 26.),
                    inverse_scale_factor: 1.,
                    ..default()
                },
                UiGlobalTransform::from_translation(Vec2::new(266., 181.)),
                ComputedStackIndex(10),
                InheritedVisibility::VISIBLE,
            ));
            app.update();
            assert!(handle.focus_next(false).unwrap());
            assert_eq!(
                handle.focused_key(),
                Some(limo_cad_interface::ControlKey(entry.to_bits()))
            );
            widgets.begin();
            paint_hint(app.world_mut(), camera, Some(extrude), &mut widgets, 1000.).unwrap();
            widgets.finish(app.world_mut());
            assert!(app.world().get::<InterfaceControl>(entry).is_some());
            assert!(handle
                .resolve_retained(limo_cad_interface::ControlKey(entry.to_bits()))
                .is_ok());
        }
    }
}
