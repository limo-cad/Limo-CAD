//! Disposable Fusion-style inspection. Ordered selections are distinct from
//! parent-body ownership, and may reference two occurrences of the same body.
use super::*;
use bevy::math::{DQuat, DVec3};
use limo_cad_core::{BodyId, FaceId, UnitSystem};
use limo_cad_interface::{ChoiceOption, Field as ControlField, KeyChord};
use limo_cad_occt::measurement::{
    MeasurementReport, MeasurementRequest, MeasurementSelection, MeasurementTarget,
};
use native_viewport::{
    NativePick, NativePickPurpose, ViewportMeasurementLine, ViewportPresentation,
};

enum FieldKeys {
    EnterAndEscape,
    EscapeOnly,
}

fn measure_input(label: impl Into<String>, value: String, keys: FieldKeys) -> InterfaceControl {
    let mut control = InterfaceControl::button("solid/measure", label);
    control.field = ControlField::Text {
        value,
        read_only: false,
        selection: None,
    };
    control.owned_keys = match keys {
        FieldKeys::EnterAndEscape => vec![KeyChord::plain("Enter"), KeyChord::plain("Escape")],
        FieldKeys::EscapeOnly => vec![KeyChord::plain("Escape")],
    };
    control
}

// A paint pass binds every action to the same measurement generation.
struct MeasurePanel<'a> {
    world: &'a mut World,
    widgets: &'a mut chrome::Widgets,
    camera: Entity,
    generation: u64,
}

impl MeasurePanel<'_> {
    fn text(&mut self, key: &str, bounds: Node, value: &str, size: f32) {
        self.widgets.text(
            self.world,
            self.camera,
            key,
            bounds,
            value,
            size,
            MEASURE_CONTENT,
        );
    }

    fn button(
        &mut self,
        key: &str,
        control: InterfaceControl,
        caption: Option<&str>,
        action: Command,
        bounds: Node,
    ) -> Result<Entity, String> {
        self.widgets.button(
            self.world,
            self.camera,
            key,
            control,
            caption,
            NativeCommand::Measure(self.generation, action),
            bounds,
            None,
            MEASURE_CONTENT,
        )
    }
}

// Keep the book live under the Help card (60) so Close can restore focus.
const MEASURE_CONTENT: i32 = 56;
const KEPT_PAIR: &str = "Missed. Both picks kept.";
mod cam;
mod fit;
pub(crate) use fit::post::{post_goal, Margin as PostMargin, PostGoal};
pub(crate) use fit::{hole_edit, number as fit_number, FitRange, HoleEdit, HoleGoal};
mod gate;
pub(super) use fit::{
    caption as fit_caption, example_pin, hole_spacing, number as gate_number, pair_position,
    paper_gap, paper_limits,
};
mod overlay;
mod panel;
mod readout;
mod sight;
mod turn;
use overlay::present;
use panel::paint;
use readout::{rows, Guide};
pub(super) use sight::{drawing_span, pick_camera, DrawingSpan};
pub(super) use turn::{inspect_arm, ArmTarget};
#[cfg(test)]
mod tests;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Field {
    Filter,
    Precision,
    Secondary,
    Delta,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Command {
    Open,
    Close,
    Clear,
    SnapPoints,
    ChangeAnchor(usize),
    KeepFace(usize),
    Angle(Option<sight::View>),
    MovePanel,
    Pin,
    Cam(cam::Action),
    Foot(cam::foot::Action),
    Turn(turn::Action),
    Target(turn::TargetAction),
    Gate(gate::Action),
    Allowance(usize),
    CheckGap,
    ExamplePin,
    SlidePin,
    SizeHole,
    Post,
    Rule,
    Reach,
    BodyHistory,
    TurnHistory(usize),
    Swap(fit::swaps::Action),
    AnchorFirst,
    LidIdeas,
    BackToMeasure,
    Trace(bool),
    Field(Field),
    Copy(usize),
    Scroll(i32),
}

enum Requested {
    Fit(Option<f64>),
    Arm(ArmTarget, Option<limo_cad_core::EdgeId>),
}

#[derive(Clone, Copy)]
enum GuidedEdge {
    Other,
    Opening(passage::Channel),
}

#[derive(Resource)]
struct State {
    owner: Option<DocumentContext>,
    revision: u64,
    generation: u64,
    // Display choices rebind controls, but do not retire a pending geometry job.
    selection_generation: u64,
    visible: bool,
    filter: String,
    precision: String,
    units: UnitSystem,
    secondary: String,
    delta: String,
    snaps: bool,
    on_left: bool,
    panel_moved: bool,
    selections: Vec<MeasurementSelection>,
    report: Option<MeasurementReport>,
    requested: Option<Requested>,
    proposed_lip: Option<f64>,
    rim_trace: Option<bool>,
    guided_edge: Option<GuidedEdge>,
    rim: Option<passage::Rim>,
    shoulder: Option<passage::Shoulder>,
    border: Option<Border>,
    planes: Option<PlanePair>,
    cam: Option<cam::Cam>,
    turn: Option<turn::Turn>,
    target: Option<turn::Target>,
    gate: Option<gate::Gate>,
    fit: Option<fit::Study>,
    bodies: Arc<Vec<limo_cad_sketch::BodyPoseDto>>,
    instances: Arc<Vec<limo_cad_sketch::InstanceBodyPoseDto>>,
    hover_points: Vec<[f32; 3]>,
    message: String,
    scroll: usize,
    widgets: chrome::Widgets,
    original: Option<ViewportPresentation>,
    angle: Option<sight::Comparison>,
    overlay_key: Option<OverlayKey>,
    overlay_lines: Arc<Vec<ViewportMeasurementLine>>,
    overlay_points: Arc<Vec<[f32; 3]>>,
}
#[derive(PartialEq)]
struct OverlayKey {
    generation: u64,
    appearance: u64,
    units: UnitSystem,
    hovered: Option<Guide>,
    hover_points: Vec<[f32; 3]>,
}
impl Default for State {
    fn default() -> Self {
        Self {
            owner: None,
            revision: 0,
            generation: 0,
            selection_generation: 0,
            visible: false,
            filter: "geometry".into(),
            precision: "3".into(),
            units: UnitSystem::Mm,
            secondary: "none".into(),
            delta: "global".into(),
            snaps: true,
            on_left: false,
            panel_moved: false,
            selections: vec![],
            report: None,
            requested: None,
            proposed_lip: None,
            rim_trace: None,
            guided_edge: None,
            rim: None,
            shoulder: None,
            border: None,
            planes: None,
            cam: None,
            turn: None,
            target: None,
            gate: None,
            fit: None,
            bodies: Arc::default(),
            instances: Arc::default(),
            hover_points: vec![],
            message: String::new(),
            scroll: 0,
            widgets: default(),
            original: None,
            angle: None,
            overlay_key: None,
            overlay_lines: Arc::default(),
            overlay_points: Arc::default(),
        }
    }
}
impl State {
    // The Browser side leaves the middle of a scaled viewport clear.
    // Respect a manual move and return with the camera on Back.
    fn panel_left(&self) -> bool {
        self.on_left || self.angle.is_some() && !self.panel_moved
    }
    fn choose(&mut self, field: Field, value: String) {
        match field {
            Field::Filter => {
                self.filter = value;
                self.clear();
                return;
            }
            Field::Precision => self.precision = value,
            Field::Secondary => self.secondary = value,
            Field::Delta => self.delta = value,
        }
        self.generation = self.generation.saturating_add(1);
        self.scroll = 0;
        if self.report.is_some() {
            self.message.clear();
        }
    }
    fn invalidate(&mut self) {
        self.selection_generation = self.selection_generation.wrapping_add(1);
        self.generation = self.generation.saturating_add(1);
        self.report = None;
        self.rim_trace = None;
        self.rim = None;
        self.shoulder = None;
        self.border = None;
        self.planes = None;
        self.cam = None;
        self.turn = None;
        self.target = None;
        self.gate = None;
        self.fit = None;
        self.requested = None;
        self.proposed_lip = None;
        self.hover_points.clear();
        self.scroll = 0;
        self.message.clear();
    }
    fn clear(&mut self) {
        self.guided_edge = None;
        self.selections.clear();
        self.invalidate();
    }
    // Faces disables snaps. With two explicit face picks the same space
    // can restore either one, even after the camera hides it.
    fn face_pair(&self) -> bool {
        self.filter == "face"
            && self.selections.len() == 2
            && self
                .selections
                .iter()
                .all(|s| matches!(s.target, MeasurementTarget::Face { .. }))
            && self.fit.is_none()
            && self.report.is_some()
    }

    fn face_problem(&self) -> Option<FaceProblem> {
        if !self.face_pair() || self.planes.is_some() {
            return None;
        }
        let [a, b] = self.selections.as_slice() else {
            return None;
        };
        Some(
            if a.body_id != b.body_id || a.occurrence_id != b.occurrence_id {
                FaceProblem::Different
            } else if let Some(angle) = self
                .report
                .as_ref()
                .and_then(|r| r.angle_degrees)
                .filter(|a| a.is_finite() && a.abs() > 1e-6 && a.abs() < 180. - 1e-6)
            {
                FaceProblem::Angle(angle)
            } else {
                FaceProblem::Unknown
            },
        )
    }

    fn missed_pick(&mut self) {
        // Do not hide a pending calculation or its diagnostic.
        if self.report.is_none() && !self.message.is_empty() {
            return;
        }
        self.message = match (self.filter.as_str(), self.selections.len()) {
            ("face", 0) => "Missed. Pick inside a face.",
            ("face", 1) => "Missed. First face kept.",
            ("edge", 0) => "Missed. Pick a line or rim.",
            ("edge", 1) => "Missed. First edge kept.",
            ("rim", 0) => "Pick the outline of a full circle.",
            ("rim", 1) => "No rim there. First rim kept.",
            ("vertex", 0) => "No vertex there. Pick a corner.",
            ("body", 0) => "No body there. Pick a solid.",
            (_, 0) => "Missed. Pick a face, edge or point.",
            ("vertex", 1) => "Missed. First corner kept.",
            (_, 1) => "Missed. First pick kept.",
            _ => KEPT_PAIR,
        }
        .into();
    }
    fn select(&mut self, selection: MeasurementSelection) {
        if let Some(index) = self.selections.iter().position(|s| *s == selection) {
            // A second pick or a centre/rim toggle doesn't make the assisted
            // first edge independent. Retire its provenance with that pick.
            if index == 0 {
                self.guided_edge = None;
            }
            self.selections.remove(index);
        } else {
            if self.selections.len() == 2 {
                self.guided_edge = None;
                self.selections.clear();
            }
            self.selections.push(selection);
        }
        self.invalidate();
    }
    fn value(&self, field: Field) -> &str {
        match field {
            Field::Filter => &self.filter,
            Field::Precision => &self.precision,
            Field::Secondary => &self.secondary,
            Field::Delta => &self.delta,
        }
    }
    fn options(field: Field) -> Vec<ChoiceOption> {
        let items: Vec<(String, String)> = match field {
            Field::Filter => [
                ("geometry", "Faces / Edges / Vertices"),
                ("edge", "Edges"),
                ("face", "Faces"),
                ("body", "Bodies"),
                ("vertex", "Vertices"),
                ("rim", "Circular rims"),
            ]
            .map(|(v, l)| (v.into(), l.into()))
            .into(),
            Field::Precision => (0..=6)
                .map(|i| (i.to_string(), format!("{i} decimal places")))
                .collect(),
            Field::Secondary => [
                ("none", "None"),
                ("mm", "Millimetres"),
                ("cm", "Centimetres"),
                ("in", "Inches"),
            ]
            .map(|(v, l)| (v.into(), l.into()))
            .into(),
            Field::Delta => [
                ("none", "None"),
                ("global", "Global"),
                ("first", "Selection 1"),
                ("second", "Selection 2"),
            ]
            .map(|(v, l)| (v.into(), l.into()))
            .into(),
        };
        items
            .into_iter()
            .map(|(value, label)| ChoiceOption {
                value,
                label,
                disabled: false,
            })
            .collect()
    }
    fn rotation(&self, index: usize) -> DQuat {
        let Some(s) = self.selections.get(index) else {
            return DQuat::IDENTITY;
        };
        let rotation = s
            .occurrence_id
            .and_then(|id| {
                self.instances
                    .iter()
                    .find(|p| p.occurrence_id.0 == id && p.body_id == s.body_id)
                    .map(|p| p.rotation)
            })
            .or_else(|| {
                self.bodies
                    .iter()
                    .find(|p| p.body_id == s.body_id)
                    .map(|p| p.rotation)
            })
            .unwrap_or([0., 0., 0., 1.]);
        DQuat::from_array(rotation).normalize()
    }
    fn delta_rotation(&self) -> DQuat {
        match self.delta.as_str() {
            "first" => self.rotation(0),
            "second" => self.rotation(1),
            _ => DQuat::IDENTITY,
        }
    }
}

pub(crate) fn active(world: &World) -> bool {
    world.get_resource::<State>().is_some_and(|s| s.visible)
}
fn ordinary_pick(state: &State) -> bool {
    state.report.is_some()
        && state.fit.is_none()
        && state.cam.is_none()
        && state.gate.is_none()
        && state.rim_trace.is_none()
        && (state.planes.is_some()
            || matches!(state.selections.as_slice(), [p] if matches!(p.target,MeasurementTarget::Body|MeasurementTarget::Edge{..}|MeasurementTarget::Face{..})))
}

pub(super) struct HistoryPick {
    pub(super) selection: MeasurementSelection,
    pub(super) line: String,
    pub(super) planes: Option<PlanePair>,
    pub(super) shoulder: Option<passage::Shoulder>,
}

pub(super) fn history_pick(
    world: &World,
    receipt: &workspace::DocumentReceipt,
    body: BodyId,
) -> Option<HistoryPick> {
    let state = world.get_resource::<State>()?;
    if !state.visible
        || state.owner.as_ref() != Some(&receipt.owner)
        || receipt.revision != state.revision
    {
        return None;
    }
    let selection = state.selections.first().filter(|p| p.body_id == body)?;
    if let Some(turn) = state.turn {
        return turn.history(state);
    }
    if cam::foot::bore::active(state) {
        let r = state.rim?;
        let n = fit::number;
        return Some(HistoryPick {
            selection: MeasurementSelection {
                target: MeasurementTarget::Edge {
                    edge_id: r.bore_edge,
                },
                ..selection.clone()
            },
            line: format!(
                "Now · Offset {} mm · Wall {} mm\nWide card rise {} mm",
                n(r.offset),
                n(r.minimum()),
                n(2. * r.offset)
            ),
            planes: None,
            shoulder: None,
        });
    }
    let post = state.fit.as_ref().and_then(fit::Study::post_margin);
    let plan = state.fit.as_ref().and_then(fit::Study::hole_note);
    if !ordinary_pick(state) && post.is_none() && plan.is_none() {
        return None;
    }
    let line = if let Some(plan) = plan {
        plan
    } else if let Some(m) = post {
        m.history_line()
    } else if let Some(pair) = state.planes {
        pair.label()
    } else if let Some(pin) = state.shoulder {
        use annie_tutor::mm;
        let lengths = format!(
            "Stem {} · Head {} · Overall {} mm",
            mm(pin.stem),
            mm(pin.head),
            mm(pin.stem + pin.head)
        );
        match state
            .report
            .as_ref()
            .and_then(|r| r.selections.first())
            .and_then(|p| p.radius)
        {
            Some(radius) if lengths.chars().count() <= 43 => {
                format!("Picked Ø{} mm\n{lengths}", mm(2. * radius))
            }
            _ => lengths,
        }
    } else if let Some(border) = state.border {
        format!(
            "Outside {} · Inner {} mm",
            annie_tutor::mm(border.outside),
            annie_tutor::mm(border.inside)
        )
    } else {
        let r = readout::reading(state)?;
        let details = state.report.as_ref()?.selections.first()?;
        if let (Some(center), Some(radius)) = (details.center, details.radius) {
            let [x, y, z] = center.map(annie_tutor::mm);
            let coords = format!(
                "Ø{} · Center ({x}, {y}, {z}) mm",
                annie_tutor::mm(2. * radius)
            );
            if coords.chars().count() <= 61 {
                coords
            } else {
                format!("Diameter · {}", r.metric)
            }
        } else {
            format!("{} · {}", r.label, r.metric)
        }
    };
    Some(HistoryPick {
        selection: selection.clone(),
        planes: state.planes,
        line,
        shoulder: state.shoulder,
    })
}

pub(super) fn cam_bore_in_view(world: &World) -> bool {
    world
        .get_resource::<State>()
        .is_some_and(|s| s.visible && cam::foot::bore::active(s))
}

pub(super) fn has_hole_plan(world: &World, receipt: &workspace::DocumentReceipt) -> bool {
    for_annie(world, receipt)
        .and_then(|state| state.fit.as_ref())
        .is_some_and(fit::Study::has_checked_hole)
}

pub(super) fn post_in_view(world: &World) -> bool {
    world
        .get_resource::<State>()
        .filter(|s| s.visible)
        .and_then(|s| s.fit.as_ref())
        .and_then(fit::Study::post_margin)
        .is_some()
}

pub(super) fn depth_in_view(world: &World) -> Option<Insertion> {
    let state = world.get_resource::<State>().filter(|s| s.visible)?;
    fit::reach::reading(state.fit.as_ref()?)
}
pub(crate) fn available(world: &World) -> bool {
    workbench::workspace(world) == workbench::Workspace::Solid
        && feature::panel(world).is_none()
        && !assembly::joint::active(world)
        && !named_views::active(world)
        && !print_intent::active(world)
        && !section_review::active(world)
        && native_viewport::interface_geometry(world)
            .active_sketch
            .is_none()
}
pub(super) fn initial(
    view: &ViewportPresentation,
    scene: &limo_cad_solid::SolidSceneDto,
) -> Vec<MeasurementSelection> {
    let mut selections = vec![];
    let occurrence = |body_id| {
        view.selected_occurrence_id.or_else(|| {
            let mut poses = view
                .instance_body_poses
                .iter()
                .filter(|p| p.body_id == body_id && p.visible);
            let id = poses.next()?.occurrence_id.0;
            poses.next().is_none().then_some(id)
        })
    };
    for body in &scene.bodies {
        for edge in &body.edges {
            if view.selected_edge_ids.contains(&edge.id.0) {
                selections.push(MeasurementSelection {
                    body_id: body.id,
                    occurrence_id: occurrence(body.id),
                    target: MeasurementTarget::Edge { edge_id: edge.id },
                });
            }
        }
        for face in &body.faces {
            if view.selected_face_ids.contains(&face.id.0) {
                selections.push(MeasurementSelection {
                    body_id: body.id,
                    occurrence_id: occurrence(body.id),
                    target: MeasurementTarget::Face { face_id: face.id },
                });
            }
        }
    }
    if selections.is_empty() {
        selections = view
            .selected_body_ids
            .iter()
            .map(|id| MeasurementSelection {
                body_id: BodyId(*id),
                occurrence_id: occurrence(BodyId(*id)),
                target: MeasurementTarget::Body,
            })
            .collect();
    }
    selections.truncate(2);
    selections
}

fn open(
    world: &mut World,
    engine: &AppState,
    owner: &DocumentContext,
    revision: u64,
    selected: Option<MeasurementSelection>,
) -> Result<(), String> {
    let mut state = world.remove_resource::<State>().unwrap_or_default();
    state.clear();
    state.owner = Some(owner.clone());
    state.revision = revision;
    state.visible = true;
    state.angle = None;
    // Decide once per session. At high UI scales the panel can share the
    // Browser's footprint and leave the entire modelling area pickable.
    state.on_left = body_appearance::received::checking(world, owner, revision)
        || interface_shell::window_ui_size(world)
            .is_some_and(|size| panel::fits_over_browser(size.x));
    state.panel_moved = false;
    state.units = engine.document_units();
    let (_, _, view, _) = native_viewport::interface_view(world);
    state.selections = selected.map_or_else(
        || initial(view, native_viewport::interface_geometry(world).scene),
        |selection| vec![selection],
    );
    state.bodies = view.body_poses.clone();
    state.instances = view.instance_body_poses.clone();
    state.original = Some(view.clone());
    let mut cleared = view.clone();
    super::super::clear_selection(&mut cleared);
    native_viewport::apply_interface_view(world, &owner.document_id, None, Some(cleared))?;
    world.insert_resource(state);
    workbench::execute(world, &workbench::Command::Dismiss)?;
    Ok(())
}

// Show me uses the ordinary measurement queue. Tag this selection until a
// learner picks something else or the presentation loses its receipt.
pub(super) fn show_rim(
    world: &mut World,
    engine: &AppState,
    bridge: &SessionBridgeState,
    owner: &DocumentContext,
    body: u64,
    edge: limo_cad_core::EdgeId,
) -> Result<Value, String> {
    let result = inspect_edge(world, engine, bridge, owner, body, edge)?;
    world.resource_mut::<State>().rim_trace = Some(false);
    Ok(result)
}

// A CAD shortcut selected this edge. Keep ordinary Measure controls available
// with Annie off and withhold independent credit until a fresh pick.
pub(super) fn inspect_edge(
    world: &mut World,
    engine: &AppState,
    bridge: &SessionBridgeState,
    owner: &DocumentContext,
    body: u64,
    edge_id: limo_cad_core::EdgeId,
) -> Result<Value, String> {
    let result = inspect(
        world,
        engine,
        bridge,
        owner,
        body,
        MeasurementTarget::Edge { edge_id },
    )?;
    // Read the straight wall once on entry. The title bar only consults
    // this value when the matching Measure report is on screen.
    let wall = native_viewport::interface_geometry(world)
        .scene
        .bodies
        .iter()
        .find(|part| part.id.0 == body)
        .and_then(|part| passage::channel(part, part.edges.iter().find(|e| e.id == edge_id)?));
    world.resource_mut::<State>().guided_edge =
        Some(wall.map_or(GuidedEdge::Other, GuidedEdge::Opening));
    Ok(result)
}

pub(super) fn tracing(world: &World) -> bool {
    world
        .get_resource::<State>()
        .is_some_and(|s| s.visible && (s.rim_trace.is_some() || s.guided_edge.is_some()))
}

pub(super) fn inspect_cam(
    world: &mut World,
    engine: &AppState,
    bridge: &SessionBridgeState,
    owner: &DocumentContext,
    body: u64,
) -> Result<Value, String> {
    let model = native_viewport::interface_geometry(world);
    let part = model
        .scene
        .bodies
        .iter()
        .find(|b| b.id.0 == body)
        .ok_or("The disk changed")?;
    let face = part
        .faces
        .iter()
        .filter(|f| f.plane.is_some())
        .find_map(|f| {
            let target = MeasurementTarget::Face { face_id: f.id };
            passage::Rim::read(part, &target)?
                .disk_depth
                .map(|_| target)
        })
        .ok_or("Select a plain disk with a through hole")?;
    let result = inspect(world, engine, bridge, owner, body, face)?;
    world.resource_mut::<State>().cam = Some(cam::Cam::default());
    Ok(result)
}

pub(super) fn inspect(
    world: &mut World,
    engine: &AppState,
    bridge: &SessionBridgeState,
    owner: &DocumentContext,
    body: u64,
    target: MeasurementTarget,
) -> Result<Value, String> {
    if !available(world) {
        return Err("Finish the current tool before opening Measure".into());
    }
    let occurrences = native_viewport::interface_visible_occurrences(world, body);
    let [occurrence_id] = occurrences.as_slice() else {
        return Err("Choose the occurrence you want to measure in the viewport".into());
    };
    bridge.with_native_document_receipt(engine, owner, |revision| {
        open(
            world,
            engine,
            owner,
            revision,
            Some(MeasurementSelection {
                body_id: BodyId(body),
                occurrence_id: *occurrence_id,
                target,
            }),
        )
    })?;
    queue(world, engine, bridge, owner)
}

/// An interference search can skip separated parts. Carry the chosen
/// occurrences into Measure without changing the assembly's warning limit.
pub(super) fn inspect_body_pair(
    world: &mut World,
    engine: &AppState,
    bridge: &SessionBridgeState,
    owner: &DocumentContext,
    expected: u64,
    pair: [(u64, u64); 2],
) -> Result<Value, String> {
    if active(world) || !available(world) {
        return Err("Finish the current tool before measuring the pair".into());
    }
    bridge.with_native_document_receipt(engine, owner, |revision| {
        if revision != expected
            || pair.iter().any(|&(occurrence, body)| {
                !native_viewport::interface_visible_occurrences(world, body)
                    .contains(&Some(occurrence))
            })
        {
            return Err("The assembly changed. Choose both bodies again.".into());
        }
        let [a, b] = pair.map(|(occurrence, body)| MeasurementSelection {
            body_id: BodyId(body),
            occurrence_id: Some(occurrence),
            target: MeasurementTarget::Body,
        });
        open(world, engine, owner, revision, Some(a))?;
        world.resource_mut::<State>().selections.push(b);
        Ok(())
    })?;
    queue(world, engine, bridge, owner)
}

/// A local question can suggest a pin size. Only show the gap study once
/// the ordinary measurement worker has verified the picked rim.
pub(super) fn inspect_pin(
    world: &mut World,
    engine: &AppState,
    bridge: &SessionBridgeState,
    owner: &DocumentContext,
    pick: MeasurementSelection,
    pin: f64,
) -> Result<Value, String> {
    let pending = inspect(world, engine, bridge, owner, pick.body_id.0, pick.target)?;
    world.resource_mut::<State>().requested = Some(Requested::Fit(Some(pin)));
    Ok(pending)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Revisit {
    Rim,
    Plane,
    Snap,
    Strip,
    Planes,
    Pins,
    Points,
}

pub(super) fn link_spans(
    picks: &[MeasurementSelection],
    report: &MeasurementReport,
) -> Option<(f64, f64)> {
    let span = sight::point_pair(picks, report)?;
    Some((span.across, span.rise))
}

pub(super) fn revisit(
    world: &World,
    picks: &[MeasurementSelection],
    report: &MeasurementReport,
) -> Option<Revisit> {
    if !available(world)
        || active(world)
        || picks.is_empty()
        || picks.iter().any(|pick| {
            !native_viewport::interface_visible_occurrences(world, pick.body_id.0)
                .contains(&pick.occurrence_id)
        })
    {
        return None;
    }
    let scene = native_viewport::interface_geometry(world).scene;
    match picks {
        [pick] if circle_snap(scene, pick).is_some() => Some(Revisit::Snap),
        [pick] if sight::comparable(scene, pick) => match pick.target {
            MeasurementTarget::Edge { .. } => Some(Revisit::Rim),
            MeasurementTarget::Face { .. } => Some(Revisit::Plane),
            _ => None,
        },
        [_, _] if report.distance.is_some_and(f64::is_finite) => {
            if link_spans(picks, report).is_some() {
                Some(Revisit::Points)
            } else if PlanePair::read(world, picks, report).is_some() {
                Some(Revisit::Planes)
            } else if passage::strip(scene, picks).is_some() {
                Some(Revisit::Strip)
            } else {
                hole_spacing(world, picks).map(|_| Revisit::Pins)
            }
        }
        _ => None,
    }
}

/// Recheck the saved pick or ordered pair against the current document.
/// Leave a different viewport selection intact when Measure closes.
pub(super) fn inspect_reading(
    world: &mut World,
    engine: &AppState,
    bridge: &SessionBridgeState,
    receipt: &workspace::DocumentReceipt,
    expected: Revisit,
    proposed_lip: Option<f64>,
) -> Result<Value, String> {
    bridge.with_native_document_receipt(engine, &receipt.owner, |revision| {
        let stale = "Measure the visible geometry again";
        let (picks, report) = annie_live::last_report(world, receipt).ok_or(stale)?;
        if revision != receipt.revision || revisit(world, picks, report) != Some(expected) {
            return Err(stale.into());
        }
        let picks = picks.to_vec();
        open(
            world,
            engine,
            &receipt.owner,
            revision,
            Some(picks[0].clone()),
        )?;
        let mut state = world.resource_mut::<State>();
        state.selections = picks;
        if expected == Revisit::Planes {
            state.proposed_lip = proposed_lip;
            state.filter = "face".into();
        }
        if expected == Revisit::Points
            && state
                .selections
                .iter()
                .all(|s| matches!(s.target, MeasurementTarget::Vertex { .. }))
        {
            state.filter = "vertex".into();
        }
        if expected == Revisit::Pins {
            state.requested = Some(Requested::Fit(None));
        }
        state.on_left = expected != Revisit::Planes;
        Ok(())
    })?;
    queue(world, engine, bridge, &receipt.owner)
}

fn copy_result(
    state: &State,
    units: UnitSystem,
    index: usize,
    write: impl FnOnce(String) -> Result<(), String>,
) -> Result<(), String> {
    let row = rows(state, units)
        .into_iter()
        .nth(index)
        .filter(|row| !row.value.is_empty())
        .ok_or("The measurement result changed")?;
    write(row.value)
}

pub(crate) fn reduce(
    world: &mut World,
    handle: &NativeInterfaceHandle,
    engine: &AppState,
    bridge: &SessionBridgeState,
    action: &NativeInterfaceAction,
    generation: u64,
    command: &Command,
) -> Result<Value, String> {
    handle.validate_action(action)?;
    let mut trace = None;
    bridge
        .with_native_document_receipt(engine, &action.context, |revision| {
            if *command == Command::Open {
                if !super::super::is_activation(&action.control.input) || !available(world) {
                    return Err("Finish the current tool before opening Measure".into());
                }
                open(world, engine, &action.context, revision, None)?;
                // Queue after the publisher fence is released below.
                return Ok(json!({"opened":true}));
            }
            let state = world.get_resource::<State>().ok_or("Open Measure")?;
            if !state.visible
                || state.owner.as_ref() != Some(&action.context)
                || state.revision != revision
                || state.generation != generation
            {
                return Err("The measurement controls or document changed".into());
            }
            if *command == Command::LidIdeas {
                if !super::super::is_activation(&action.control.input)
                    || !annie_cloud::enabled(world)
                {
                    return Err("Enable Annie to compare local plate layouts".into());
                }
                let plan = state
                    .fit
                    .as_ref()
                    .and_then(fit::Study::lid_plan)
                    .ok_or("Check two round through holes and the pin order again")?;
                let mut state = world.resource_mut::<State>();
                state.visible = false;
                state.clear();
                annie_creative::plan_lids(
                    world,
                    workspace::DocumentReceipt {
                        owner: action.context.clone(),
                        revision,
                    },
                    plan,
                );
                return Ok(json!({"local_plate_ideas":true}));
            }
            if let Command::TurnHistory(i) = command {
                if !super::super::is_activation(&action.control.input) {
                    return Err("Choose a numbered hole.".into());
                }
                let mut turn = state.turn.ok_or("Open Turn first.")?;
                turn.trace(*i)?;
                let body = state.selections[0].body_id.0;
                world.resource_mut::<State>().turn = Some(turn);
                trace = Some((
                    workspace::DocumentReceipt {
                        owner: action.context.clone(),
                        revision,
                    },
                    body,
                ));
                return Ok(json!({"handled":true}));
            }
            if *command == Command::BodyHistory {
                let rim = state
                    .selections
                    .first()
                    .ok_or("Pick a body, edge or face first.")?;
                if !super::super::is_activation(&action.control.input)
                    || !(ordinary_pick(state)
                        || cam::foot::bore::active(state)
                        || state.selections.len() == 1
                            && state.fit.as_ref().is_some_and(fit::Study::trace_ready))
                {
                    return Err("Finish the measurement or check the proposed pin first.".into());
                }
                trace = Some((
                    workspace::DocumentReceipt {
                        owner: action.context.clone(),
                        revision,
                    },
                    rim.body_id.0,
                ));
                return Ok(json!({"handled":true}));
            }
            if matches!(
                command,
                Command::Pin
                    | Command::Allowance(_)
                    | Command::CheckGap
                    | Command::ExamplePin
                    | Command::SlidePin
                    | Command::SizeHole
                    | Command::Post
                    | Command::Rule
                    | Command::Reach
                    | Command::Swap(_)
                    | Command::AnchorFirst
                    | Command::BackToMeasure
            ) {
                let result = fit::act(world, *command, &action.control.input)?;
                if *command == Command::SlidePin {
                    annie::pin_moved(world);
                }
                return Ok(result);
            }
            if let Command::Turn(op) = command {
                if !super::super::is_activation(&action.control.input) {
                    return Err("Activate a Turn control".into());
                }
                turn::act(world, *op)?;
                return Ok(json!({"handled":true}));
            }
            if let Command::Target(op) = command {
                return turn::target::act(
                    &mut world.resource_mut::<State>(),
                    *op,
                    &action.control.input,
                );
            }
            if let Command::Foot(op) = command {
                return cam::foot::act(
                    &mut world.resource_mut::<State>(),
                    *op,
                    &action.control.input,
                );
            }
            if let Command::Gate(op) = command {
                return gate::act(
                    &mut world.resource_mut::<State>(),
                    *op,
                    &action.control.input,
                );
            }
            if let Command::Field(field) = command {
                let options = State::options(*field);
                let value =
                    workbench::cam::choose(&options, state.value(*field), &action.control.input)?;
                world.resource_mut::<State>().choose(*field, value);
                if matches!(field, Field::Precision | Field::Secondary) {
                    annie_live::refresh_reading(
                        world,
                        &workspace::DocumentReceipt {
                            owner: action.context.clone(),
                            revision,
                        },
                    );
                }
                return Ok(json!({"changed":true}));
            }
            if !super::super::is_activation(&action.control.input) {
                return Err("Activate a Measure control".into());
            }
            if let Command::Angle(view) = command {
                return sight::change(world, &action.context, *view);
            }
            if let Command::ChangeAnchor(index) = command {
                let (slot, target) = alternate_anchor(world, state)
                    .filter(|(slot, _)| slot == index)
                    .ok_or("This selection no longer identifies the same circle")?;
                let mut state = world.resource_mut::<State>();
                state.selections[slot].target = target;
                state.invalidate();
                return Ok(json!({"changed": true}));
            }
            if let Command::Copy(index) = command {
                world.resource_scope(|world, state: Mut<State>| {
                    copy_result(&state, engine.document_units(), *index, |value| {
                        world
                            .get_resource_mut::<bevy::clipboard::Clipboard>()
                            .ok_or("Native clipboard unavailable")?
                            .set_text(value)
                            .map_err(|e| format!("Cannot copy measurement: {e:?}"))
                    })
                })?;
                world.resource_mut::<State>().message = "Measurement copied".into();
                return Ok(json!({"copied":true}));
            }
            if *command == Command::Clear && state.turn.is_some() {
                turn::restore(world, &action.context)?;
            }
            let mut state = world.resource_mut::<State>();
            match command {
                Command::Close => {
                    state.visible = false;
                    state.clear();
                }
                Command::Clear => state.clear(),
                Command::KeepFace(slot) if *slot < 2 && state.face_pair() => {
                    state.selections.remove(1 - *slot);
                    state.invalidate();
                }
                Command::Cam(action) => cam::act(&mut state, *action)?,
                Command::MovePanel => {
                    state.on_left = !state.panel_left();
                    state.panel_moved = true;
                    state.generation = state.generation.saturating_add(1);
                }
                Command::Trace(diameter) if state.rim_trace.is_some() && state.report.is_some() => {
                    state.rim_trace = Some(*diameter);
                    state.generation = state.generation.saturating_add(1);
                }
                Command::SnapPoints => {
                    state.snaps = !state.snaps;
                    state.hover_points.clear();
                }
                Command::Scroll(amount) => {
                    state.scroll = state.scroll.saturating_add_signed(*amount as isize)
                }
                _ => return Err("Unsupported Measure control".into()),
            }
            Ok(json!({"handled":true}))
        })
        .and_then(|value| {
            // History takes its own revision-checked snapshot. Release the
            // measurement receipt before following the body's last writer.
            if let Some((receipt, body)) = trace {
                let result = history::body_history(world, engine, bridge, receipt, body)?;
                if history::tracing(world) {
                    let mut state = world.resource_mut::<State>();
                    state.generation = state.generation.saturating_add(1);
                }
                return Ok(result);
            }
            if matches!(command, Command::ChangeAnchor(_) | Command::KeepFace(_)) {
                present(world, &action.context)?;
                return queue(world, engine, bridge, &action.context);
            }
            if *command == Command::Open && !world.resource::<State>().selections.is_empty() {
                queue(world, engine, bridge, &action.context)
            } else {
                if matches!(
                    command,
                    Command::Close
                        | Command::LidIdeas
                        | Command::Clear
                        | Command::Trace(_)
                        | Command::Turn(_)
                        | Command::Target(_)
                        | Command::Field(Field::Filter)
                ) {
                    if matches!(command, Command::Close | Command::LidIdeas) {
                        restore_selection(world, &action.context)?;
                    }
                    present(world, &action.context)?;
                }
                Ok(value)
            }
        })
}

// A circle has a seam vertex. Its distance can legitimately differ from
// the rim's. Keep the exact edge and occurrence supplied by the pick and
// offer the change explicitly, even if the other end is already selected.
pub(super) fn circle_snap(
    scene: &limo_cad_solid::SolidSceneDto,
    pick: &MeasurementSelection,
) -> Option<MeasurementTarget> {
    let edge_id = match pick.target {
        MeasurementTarget::Vertex { edge_id, .. } | MeasurementTarget::Center { edge_id } => {
            edge_id
        }
        _ => return None,
    };
    let body = scene.bodies.iter().find(|b| b.id == pick.body_id)?;
    if !scene.errors.is_empty() || !body.display_warnings.is_empty() {
        return None;
    }
    body.edges
        .iter()
        .find(|e| e.id == edge_id)?
        .circle
        .filter(|c| c.closed)?;
    Some(MeasurementTarget::Edge { edge_id })
}

fn alternate_anchor(world: &World, state: &State) -> Option<(usize, MeasurementTarget)> {
    // A detached readout has no live topology to revisit.
    state.owner.as_ref()?;
    if !matches!(state.filter.as_str(), "geometry" | "edge") || state.selections.is_empty() {
        return None;
    }
    let scene = native_viewport::interface_geometry(world).scene;
    if let Some((slot, _)) = passage::strip(scene, &state.selections) {
        let target = match state.selections[slot].target {
            MeasurementTarget::Edge { edge_id } => MeasurementTarget::Center { edge_id },
            MeasurementTarget::Center { edge_id } | MeasurementTarget::Vertex { edge_id, .. } => {
                MeasurementTarget::Edge { edge_id }
            }
            _ => return None,
        };
        return Some((slot, target));
    }
    if state.filter != "geometry" || !scene.errors.is_empty() {
        return None;
    }
    state
        .selections
        .iter()
        .enumerate()
        .find_map(|(index, pick)| {
            let rim = MeasurementSelection {
                target: circle_snap(scene, pick)?,
                ..pick.clone()
            };
            (!state.selections.contains(&rim)).then_some((index, rim.target))
        })
}

/// Positions are in the part's own frame. Measuring the trimmed faces may
/// give a longer diagonal than the separation of their supporting planes.
#[derive(Clone, Copy)]
pub(super) struct PlanePair {
    pub(super) same_facing: bool,
    pub(super) positive: bool,
    pub(super) levels: Option<(&'static str, [f64; 2])>,
    pub(super) spacing: f64,
    pub(super) minimum: f64,
}

impl PlanePair {
    pub(super) fn read(
        world: &World,
        picks: &[MeasurementSelection],
        report: &MeasurementReport,
    ) -> Option<Self> {
        let [a, b] = picks else { return None };
        if a.body_id != b.body_id
            || a.occurrence_id != b.occurrence_id
            || a.target == b.target
            || report.selections.len() != 2
        {
            return None;
        }
        let minimum = report.distance.filter(|v| v.is_finite() && *v >= 0.)?;
        let scene = native_viewport::interface_geometry(world).scene;
        let body = scene.bodies.iter().find(|body| body.id == a.body_id)?;
        if !scene.errors.is_empty() || !body.display_warnings.is_empty() {
            return None;
        }
        let plane = |pick: &MeasurementSelection| {
            let MeasurementTarget::Face { face_id } = pick.target else {
                return None;
            };
            let f = body
                .faces
                .iter()
                .find(|f| f.id == face_id)?
                .plane
                .as_ref()?;
            let p = DVec3::from_array(f.origin);
            let n = DVec3::from_array(f.normal).try_normalize()?;
            p.is_finite().then_some((p, n))
        };
        let (pa, na) = plane(a)?;
        let (pb, nb) = plane(b)?;
        if na.cross(nb).length() > 1e-9 {
            return None;
        }
        let spacing = (pb - pa).dot(na).abs();
        if !spacing.is_finite() || spacing > minimum + 1e-6 {
            return None;
        }
        let levels = [DVec3::X, DVec3::Y, DVec3::Z]
            .iter()
            .position(|axis| na.cross(*axis).length() < 1e-9 && nb.cross(*axis).length() < 1e-9)
            .map(|i| (["X", "Y", "Z"][i], [pa[i], pb[i]]));
        Some(Self {
            same_facing: na.dot(nb) > 0.,
            positive: na.max_element() > 0.5,
            levels,
            spacing,
            minimum,
        })
    }

    pub(super) fn across(self) -> f64 {
        ((self.minimum - self.spacing).max(0.) * (self.minimum + self.spacing)).sqrt()
    }

    pub(super) fn diagonal(self) -> bool {
        self.minimum > self.spacing + 1e-6
    }

    fn label(self) -> String {
        use annie_tutor::mm;
        let first = if let Some((axis, [a, b])) = self.levels {
            format!("Part {axis} · {} → {} mm", mm(a), mm(b))
        } else {
            "Parallel planes · part frame".into()
        };
        let second = format!("Spacing {} · Min {} mm", mm(self.spacing), mm(self.minimum));
        if first.chars().count() > 38 || second.chars().count() > 38 {
            return "Parallel faces · see Measure for minimum".into();
        }
        format!("{first}\n{second}")
    }
}

#[derive(Clone, Copy)]
pub(super) struct Border {
    pub(super) outside: f64,
    pub(super) inside: f64,
}

// OCCT counts every boundary of a face, including inner wires. Subtract
// complete circular wires only if they account for *all* the inner loops.
// No assumption about drilling depth, rectangular stock or mesh accuracy.
pub(super) fn face_border(
    world: &World,
    pick: &MeasurementSelection,
    total: f64,
) -> Option<Border> {
    let MeasurementTarget::Face { face_id } = pick.target else {
        return None;
    };
    let scene = native_viewport::interface_geometry(world).scene;
    let body = scene.bodies.iter().find(|b| b.id == pick.body_id)?;
    let face = body.faces.iter().find(|f| f.id == face_id)?;
    let rings = &face.planar_inner_ring_edge_keys;
    let signature = face.signature.as_ref()?;
    if !scene.errors.is_empty()
        || !body.display_warnings.is_empty()
        || face.plane.is_none()
        || face.outer_shell != Some(true)
        || rings.is_empty()
        || signature.wire_count as usize != rings.len() + 1
        || !total.is_finite()
        || !signature.perimeter.is_finite()
        || (signature.perimeter - total).abs() > 1e-6 * total.max(1.)
    {
        return None;
    }
    let mut inside = 0.;
    let mut seen = std::collections::HashSet::new();
    for key in rings {
        if !seen.insert(key) || !face.edge_keys.contains(key) {
            return None;
        }
        let c = body.edges.iter().find(|e| e.key == *key)?.circle?;
        if !c.closed || !c.radius.is_finite() || c.radius <= 0. {
            return None;
        }
        inside += std::f64::consts::TAU * c.radius;
    }
    let outside = total - inside;
    (outside > 0.).then_some(Border { outside, inside })
}

fn single_rim(world: &World, state: &State) -> Option<passage::Rim> {
    let [pick] = state.selections.as_slice() else {
        return None;
    };
    if !matches!(
        pick.target,
        MeasurementTarget::Edge { .. } | MeasurementTarget::Face { .. }
    ) {
        return None;
    }
    let scene = native_viewport::interface_geometry(world).scene;
    if !scene.errors.is_empty() {
        return None;
    }
    let body = scene.bodies.iter().find(|b| b.id == pick.body_id)?;
    passage::Rim::read(body, &pick.target)
}

fn queue(
    world: &mut World,
    engine: &AppState,
    bridge: &SessionBridgeState,
    owner: &DocumentContext,
) -> Result<Value, String> {
    let revision = bridge.native_document_receipt(engine, owner)?.revision;
    let state = world.resource::<State>();
    let request = MeasurementRequest {
        selections: state.selections.clone(),
    };
    let selection_generation = state.selection_generation;
    let expected = owner.clone();
    if request.selections.is_empty() {
        return Ok(json!({"cleared":true}));
    }
    world.resource_mut::<State>().message = "Measuring…".into();
    worker::enqueue_measurement_review(
        world,
        owner.clone(),
        revision,
        request,
        move |world, services, result| {
            let state = world.get_resource::<State>().ok_or("Measure was closed")?;
            if !state.visible
                || state.owner.as_ref() != Some(&expected)
                || state.selection_generation != selection_generation
                || state.revision != revision
            {
                return Ok(json!({"retired":true}));
            }
            let result = result.and_then(|finished| {
                services.bridge.with_native_document_receipt(
                    &services.engine,
                    &expected,
                    |current| {
                        if current != revision {
                            return Err("The measurement source changed".into());
                        }
                        services.engine.validate_measurement_review(&finished)
                    },
                )?;
                Ok(finished.into_report())
            });
            let rim = if result.is_ok() {
                single_rim(world, world.resource::<State>())
            } else {
                None
            };
            let shoulder = result.as_ref().ok().and_then(|_| {
                let [pick] = world.resource::<State>().selections.as_slice() else {
                    return None;
                };
                passage::Shoulder::read(native_viewport::interface_geometry(world).scene, pick)
            });
            let border = result.as_ref().ok().and_then(|report| {
                let [pick] = world.resource::<State>().selections.as_slice() else {
                    return None;
                };
                face_border(world, pick, report.selections.first()?.loop_length?)
            });
            let planes = result.as_ref().ok().and_then(|report| {
                PlanePair::read(world, &world.resource::<State>().selections, report)
            });
            let mut state = world.resource_mut::<State>();
            state.planes = planes;
            state.border = border;
            state.rim = rim;
            state.shoulder = shoulder;
            if !cam::eligible(&state) {
                state.cam = None;
            }
            match result {
                Ok(report) => {
                    state.report = Some(report);
                    state.message.clear();
                }
                Err(error) => {
                    state.report = None;
                    state.message = error;
                }
            }
            state.generation = state.generation.saturating_add(1);
            if let Some(request) = state.requested.take() {
                match request {
                    Requested::Arm(goal, third) if state.report.is_some() => {
                        if let Err(message) = turn::check_arm(world, &expected, goal, third) {
                            world.resource_mut::<State>().message = message;
                        }
                    }
                    Requested::Arm(..) => {}
                    Requested::Fit(pin) => {
                        let study = fit::study(world, pin);
                        world.resource_mut::<State>().fit = study;
                    }
                }
            }
            if annie_cloud::enabled(world) {
                let state = world.resource::<State>();
                if let Some(report) = state.report.clone() {
                    let targets = state.selections.clone();
                    annie_live::measured(
                        world,
                        workspace::DocumentReceipt {
                            owner: expected.clone(),
                            revision,
                        },
                        targets,
                        report,
                    );
                }
            }
            present(world, &expected)?;
            Ok(json!({"measured":world.resource::<State>().report.is_some()}))
        },
    )
}

// Leave the dial available when comparing a body to the X, Y and Z readings.
pub(super) fn right_body_panel(world: &World, width: f32) -> Option<f32> {
    let state = world.get_resource::<State>()?;
    (state.visible && gate::size(state).is_some() && !state.panel_left())
        .then(|| panel::panel_width(width))
}

fn for_annie<'a>(world: &'a World, receipt: &workspace::DocumentReceipt) -> Option<&'a State> {
    let state = world.get_resource::<State>()?;
    (state.visible
        && state.owner.as_ref() == Some(&receipt.owner)
        && state.revision == receipt.revision)
        .then_some(state)
}
pub(super) fn annie_generation(
    world: &World,
    receipt: &workspace::DocumentReceipt,
) -> Option<(u64, bool)> {
    let state = for_annie(world, receipt)?;
    // A field edit retires the checked proposal while keeping the textbox focused.
    Some((
        state.generation,
        state.fit.as_ref().is_some_and(fit::Study::trace_ready)
            || cam::foot::checked(state)
            || cam::foot::bore::checked(state)
            || state.gate.as_ref().is_some_and(gate::Gate::checked)
            || state.target.as_ref().is_some_and(turn::Target::checked),
    ))
}
pub(super) use fit::reach::{Insertion, Reach as DepthGuide};

/// Keep a live comparison and its editable inputs side by side when there
/// is room. Moving Measure to the left moves its guide to the other side.
pub(super) fn help_on_left(world: &World, width: f32, card_width: f32) -> bool {
    world
        .get_resource::<State>()
        .is_some_and(|s| s.visible && !s.panel_left())
        && width >= card_width + panel::panel_width(width) + 44.
}

#[derive(Clone, Copy)]
pub(super) enum FaceProblem {
    Different,
    Angle(f64),
    Unknown,
}

impl FaceProblem {
    fn hint(self) -> &'static str {
        match self {
            Self::Different => "Different parts. Keep one face.",
            Self::Angle(_) => "Angled faces. Keep one to retry.",
            Self::Unknown => "Need two parallel flats.",
        }
    }

    pub(super) fn finding(self) -> String {
        match self {
            Self::Different => "You picked different solids or copies. Minimum can check the gap between them. History needs both flats on one copy.".into(),
            Self::Angle(n) => format!("Angle reads {}°. These faces point in different directions. If the faces meet, Minimum is zero even on a thick part.",annie_tutor::mm(n)),
            Self::Unknown => "These picks don’t establish two parallel planes. A rounded wall can look straight from the side. Turn the part to see its shape.".into()
        }
    }

    pub(super) fn guidance(self, step: usize) -> &'static str {
        match step {
            0 => "For a height, which face should stay? Keep 1 means the first face you picked. Keep 2 means the second. Clear would drop both.",
            1 => "Close this guide and keep one flat. Turn the part. Click inside a parallel flat on the same copy, away from the rim.",
            _ => "Look for History. Compare Spacing and Minimum. If the tops are side by side, could the shortest line run at a slant?",
        }
    }
}

pub(super) fn coupon_guide(
    world: &World,
    owner: &DocumentContext,
    book: limo_cad_interface::ControlKey,
) -> Option<FitRange> {
    let state = world.get_resource::<State>()?;
    let doc =
        world.get_resource::<crate::session_bridge::native_interface::NativeRenderedDocument>()?;
    if !state.visible
        || worker::busy(world)
        || state.owner.as_ref()? != owner
        || doc.owner != *owner
        || doc.revision != state.revision
        || state.report.is_none()
        || state.widgets.entity("measure-help")?.to_bits() != book.0
    {
        return None;
    }
    let study = state.fit.as_ref()?;
    if study.guide() != "print_limit_coupon" {
        return None;
    }
    study.fit_range()
}

pub(super) fn plane_guide(
    world: &World,
    owner: &DocumentContext,
    book: limo_cad_interface::ControlKey,
) -> Option<Result<PlanePair, FaceProblem>> {
    let state = world.get_resource::<State>()?;
    if !state.visible
        || state.owner.as_ref()? != owner
        || state.widgets.entity("measure-help")?.to_bits() != book.0
        || worker::busy(world)
    {
        return None;
    }
    if ordinary_pick(state) {
        state.planes.map(Ok)
    } else {
        state.face_problem().map(Err)
    }
}

impl PlanePair {
    pub(super) fn guidance(self, step: usize) -> String {
        use annie_tutor::mm;
        match step {
            0=>if let Some((axis,[a,b]))=self.levels {
                format!("Part {axis} goes from {} to {} mm in pick order. Reverse the picks. Would the signed change or the distance switch sign?",mm(a),mm(b))
            }else{"Your two flats are parallel. Imagine sliding a pencil straight across, square to the first face. Can its tip reach the other flat?".into()},
            1 if self.spacing < 1e-7 && self.diagonal()=>"The flats share a plane. Their edges are apart. The shortest path runs along that plane. Which distance describes the gap?".into(),
            1 if self.diagonal() && self.same_facing && self.spacing > 1e-6 => "Try Plan, then Profile. Which view hides the rise? Try a lip. Which end floats? Only the two picked faces count. Back restores the view.".into(),
            1 if self.diagonal() => "A line perpendicular to one face misses the other. The shortest line between them runs at an angle. Turn the part to see both edges.".into(),
            1 if self.minimum < 1e-7 => "The flats meet. A zero minimum at an edge cannot tell you how much material lies behind either face.".into(),
            1 => "The two lengths agree. A line perpendicular to one face reaches the other. Could there be an empty space inside? Check a section.".into(),
            _ if self.diagonal()=> "Need the step in level? Use Spacing. Need the closest approach? Use Minimum. Close this page and follow History to check the outlines.".into(),
            _=>"Close this page. Choose History and follow Needs. Compare the pull with Spacing. If they match, try another pull on a copy. Which end stays put?".into()
        }
    }
}

pub(super) fn rim_guide(
    world: &World,
    owner: &DocumentContext,
    book: limo_cad_interface::ControlKey,
) -> Option<(passage::Rim, bool)> {
    let state = world.get_resource::<State>()?;
    if !state.visible
        || state.owner.as_ref()? != owner
        || state.widgets.entity("measure-help")?.to_bits() != book.0
        || state.fit.is_some()
        || worker::busy(world)
        || state.report.is_none()
    {
        return None;
    }
    let rim = state.rim?;
    let pick = state.selections.first()?;
    let transform =
        native_viewport::interface_body_transform(world, pick.body_id.0, pick.occurrence_id);
    let (_, camera) = native_viewport::interface_camera_snapshot(world);
    let eye = Vec3::from_array(camera.position);
    let forward = (Vec3::from_array(camera.target) - eye).try_normalize()?;
    let right = forward.cross(Vec3::from_array(camera.up)).try_normalize()?;
    let [disk, bore] = rim.spans()[2].map(|p| transform.transform_point(p.as_vec3()) - eye);
    // Compare projected centers. An occurrence can have its own rotation,
    // and turning a part over can reverse the order of the two strips.
    let near_left = bore.dot(right) * disk.dot(forward) < disk.dot(right) * bore.dot(forward);
    Some((rim, near_left))
}

impl passage::Rim {
    pub(super) fn guidance(self, step: usize) -> String {
        use annie_tutor::mm;
        let remaining = self.minimum() - 0.5;
        match step {
            0 => format!("The two ends of this strip are material. The gap is your {} mm bore. Its center is {} mm from the disk center.",mm(2.*self.inner),mm(self.offset)),
            1 => format!("The widths are {} and {} mm. If the hole gets 1 mm wider, what will the smallest width be?",mm(self.minimum()),mm(self.opposite())),
            _ if remaining < -1e-6 => format!("The radius grows 0.5 mm. The hole would break out by {} mm. Choose a smaller bore or a larger outside.",mm(-remaining)),
            _ if remaining <= 1e-6 => "The radius grows 0.5 mm. The circles would touch. There would be no material left at that point.".into(),
            _ => format!("Each side loses 0.5 mm. The smallest width would be {} mm on this face. Try the edit on a copy and measure again.",mm(remaining)),
        }
    }
}

pub(super) fn depth_guide(
    world: &World,
    owner: &DocumentContext,
    book: limo_cad_interface::ControlKey,
) -> Option<Result<DepthGuide, &'static str>> {
    let state = world.get_resource::<State>()?;
    if !state.visible
        || state.owner.as_ref()? != owner
        || state.widgets.entity("measure-help")?.to_bits() != book.0
        || worker::busy(world)
    {
        return None;
    }
    DepthGuide::for_guide(state.fit.as_ref()?)
}
pub(super) use gate::{draw_gate, Pass};

/// Read only checked proposals from the visible, current placement.
fn workshop_current(world: &World, state: &State) -> Option<()> {
    if !state.visible || history::tracing(world) || worker::busy(world) {
        return None;
    }
    let services = world.get_resource::<NativeServices>()?;
    let receipt = services
        .bridge
        .native_document_receipt(&services.engine, state.owner.as_ref()?)
        .ok()?;
    let (_, _, view, _) = native_viewport::interface_view(world);
    if receipt.revision != state.revision
        || state.bodies != view.body_poses
        || state.instances != view.instance_body_poses
    {
        return None;
    }
    Some(())
}

pub(super) fn workshop_foot(world: &World) -> Option<cam::foot::Contact> {
    let state = world.get_resource::<State>()?;
    let contact = cam::foot::contact(state)?;
    workshop_current(world, state)?;
    Some(contact)
}

/// A2 holds travel along global X fixed so each trial tests the same two
/// measured spans. A single face or a previous revision cannot supply them.
pub(super) fn workshop_end(world: &World) -> Option<[f64; 2]> {
    let state = world.get_resource::<State>()?;
    let [_, y, z] = gate::size(state)?;
    workshop_current(world, state)?;
    Some([y, z])
}

// A paper trial can start a fresh Gate, never overwrite one in progress.
// Pair the action with the current Measure controls, including the pick.
pub(super) fn fresh_gate(world: &World) -> Option<u64> {
    let state = world.get_resource::<State>()?;
    (state.visible && state.gate.is_none() && gate::size(state).is_some())
        .then_some(state.generation)
}
pub(super) fn try_delivery(
    world: &mut World,
    generation: u64,
    opening: [f64; 2],
    rolled: bool,
) -> Result<(), String> {
    if fresh_gate(world) != Some(generation) || workshop_end(world).is_none() {
        return Err("Measure one body again before opening this gate.".into());
    }
    let mut state = world.resource_mut::<State>();
    state.gate = Some(gate::Gate::delivery(opening, rolled));
    state.generation = state.generation.saturating_add(1);
    Ok(())
}

pub(super) fn workshop_gate(world: &World) -> Option<(Pass, Option<gate::GateTurn>)> {
    let state = world.get_resource::<State>()?;
    let pass = gate::result(state)?;
    workshop_current(world, state)?;
    let turn = state.gate.as_ref()?.turning(pass);
    if turn.is_some_and(|t| t.held.is_some()) {
        return None;
    }
    Some((pass, turn))
}
pub(super) use turn::{Comparison as TravelCheck, Travel};
pub(super) enum FitQuestion {
    Guided(f64, passage::Channel),
    Pin(fit::PinSection),
    Range(fit::FitRange),
    Foot(cam::foot::Contact),
    Bore([cam::foot::bore::Offer; 2]),
    Post(fit::post::Margin),
    Turn(Travel),
    Target(TravelCheck),
    Gate(Pass),
    Best(gate::Choice),
    Inside(gate::GateTurn),
    Swaps(Comparison),
    Oval(fit::swaps::Oval),
    Depth(Insertion),
}
pub(super) use fit::swaps::{swap_predictions, Comparison};
pub(super) use readout::Reading;

pub(super) fn turn_focus(
    world: &World,
    owner: &DocumentContext,
    revision: u64,
    endpoint: bool,
) -> Option<Vec3> {
    let state = world.get_resource::<State>()?;
    if !state.visible
        || state.panel_left()
        || state.owner.as_ref() != Some(owner)
        || state.revision != revision
    {
        return None;
    }
    let target = state.target.as_ref().filter(|target| target.checked())?;
    let pick = state.selections.first()?;
    let pose = native_viewport::interface_body_transform(world, pick.body_id.0, pick.occurrence_id);
    let point = pose.transform_point(state.turn?.focus(target, endpoint).as_vec3());
    point.is_finite().then_some(point)
}

pub(super) fn fit_question(
    world: &World,
    owner: &DocumentContext,
    revision: u64,
) -> Option<FitQuestion> {
    let state = world.get_resource::<State>()?;
    if !state.visible
        || state.panel_left()
        || state.owner.as_ref() != Some(owner)
        || state.revision != revision
    {
        return None;
    }
    if let Some(turn) = state.turn {
        if let Some(target) = &state.target {
            return target.compare(turn, state.units).map(FitQuestion::Target);
        }
        return Some(FitQuestion::Turn(turn.travel(state.units)));
    }
    if let Some(pair) = cam::foot::bore::comparison(state) {
        return Some(FitQuestion::Bore(pair));
    }
    if let Some(contact) = cam::foot::contact(state) {
        return Some(FitQuestion::Foot(contact));
    }
    if let Some(b) = gate::best(state) {
        return Some(FitQuestion::Best(b));
    }
    if let Some(pass) = gate::result(state) {
        if let Some(turn) = state.gate.as_ref()?.turning(pass) {
            return Some(FitQuestion::Inside(turn));
        }
        return Some(FitQuestion::Gate(pass));
    }
    if let Some(GuidedEdge::Opening(wall)) = state.guided_edge {
        if ordinary_pick(state) && state.selections.len() == 1 {
            let radius = state.report.as_ref()?.selections.first()?.radius?;
            return Some(FitQuestion::Guided(2. * radius, wall));
        }
    }
    let study = state.fit.as_ref()?;
    if let Some(section) = study.pin_section() {
        return Some(FitQuestion::Pin(section));
    }
    if let Some(range) = study.fit_range() {
        return Some(FitQuestion::Range(range));
    }
    if let Some(m) = study.post_margin() {
        return Some(FitQuestion::Post(m));
    }
    if let Some(r) = fit::reach::reading(study) {
        return Some(FitQuestion::Depth(r));
    }
    if let Some(oval) = fit::swaps::oval_reading(study) {
        return Some(FitQuestion::Oval(oval));
    }
    fit::swaps::comparison(study).map(FitQuestion::Swaps)
}

pub(super) fn reading(world: &World, receipt: &workspace::DocumentReceipt) -> Option<Reading> {
    readout::reading(for_annie(world, receipt)?)
}

pub(super) fn annie_state(world: &World, receipt: &workspace::DocumentReceipt) -> Option<Value> {
    let state = for_annie(world, receipt)?;
    let mut payload = json!({"targets":state.selections,"report":state.report,
        "display":{"filter":state.filter,"precision":state.precision,"secondary":state.secondary,
            "delta":state.delta,"snap_points":state.snaps && !matches!(state.filter.as_str(),"edge"|"face"|"body"|"rim"),"reading":readout::reading(state)}});
    if let Some(diameter) = state.rim_trace {
        payload["rim_trace"] = json!(if diameter { "diameter" } else { "radius" });
    }
    Some(payload)
}

fn pick(
    world: &World,
    owner: &DocumentContext,
    cursor: [f32; 2],
    lock: bool,
    hide: bool,
) -> Result<Option<(NativePick, bool)>, String> {
    let state = world.resource::<State>();
    let get = |purpose| native_viewport::interface_pick(world, &owner.document_id, cursor, purpose);
    if state.filter == "rim" {
        return Ok(get(NativePickPurpose::CircularRim)?.map(|hit| (hit, false)));
    }
    if state.filter == "edge" {
        return Ok(get(NativePickPurpose::Edge)?.map(|hit| (hit, false)));
    }
    if state.filter == "vertex" || state.filter == "geometry" && (state.snaps && !hide || lock) {
        if let Some(hit) = get(NativePickPurpose::Vertex)? {
            return Ok(Some((hit, true)));
        }
        if state.filter == "geometry" {
            if let Some(hit) = get(NativePickPurpose::CurveCenter)? {
                return Ok(Some((hit, true)));
            }
        }
        if state.filter == "vertex" || lock {
            return Ok(None);
        }
    }
    if state.filter == "geometry" {
        if let Some(hit) = get(NativePickPurpose::Edge)? {
            return Ok(Some((hit, false)));
        }
    }
    Ok(get(NativePickPurpose::Geometry)?.map(|hit| (hit, false)))
}

pub(crate) fn canvas(
    world: &mut World,
    services: &NativeServices,
    owner: &DocumentContext,
    cursor: Option<[f32; 2]>,
    clicked: bool,
    lock: bool,
    hide: bool,
) -> Result<Option<Value>, String> {
    if !active(world) || !available(world) {
        return Ok(None);
    }
    let receipt = services
        .bridge
        .native_document_receipt(&services.engine, owner)?;
    let state = world.resource::<State>();
    if state.owner.as_ref() != Some(owner) || state.revision != receipt.revision {
        let mut state = world.resource_mut::<State>();
        state.visible = false;
        state.clear();
        state.original = None;
        present(world, owner)?;
        return Ok(Some(json!({"handled":true,"retired":true})));
    }
    let hit = cursor
        .map(|p| pick(world, owner, p, lock, hide))
        .transpose()?
        .flatten();
    let mut next = None;
    let mut hover_points = vec![];
    if let Some((hit, vertex)) = &hit {
        let transform =
            native_viewport::interface_body_transform(world, hit.body_id, hit.occurrence_id);
        let body = native_viewport::interface_geometry(world)
            .scene
            .bodies
            .iter()
            .find(|b| b.id.0 == hit.body_id)
            .ok_or("Measurement body disappeared")?;
        let edge = hit
            .edge_id
            .and_then(|id| body.edges.iter().find(|e| e.id.0 == id));
        let target = if *vertex {
            let edge = edge.ok_or("Measurement vertex has no edge")?;
            if hit.connector_kind.as_deref() == Some("measurement_center") {
                MeasurementTarget::Center { edge_id: edge.id }
            } else {
                let at = |p: &limo_cad_solid::Point3Dto| {
                    transform.transform_point(Vec3::new(p.x as f32, p.y as f32, p.z as f32))
                };
                let first = at(edge
                    .points
                    .first()
                    .ok_or("Measurement vertex disappeared")?);
                let last = at(edge.points.last().ok_or("Measurement vertex disappeared")?);
                MeasurementTarget::Vertex {
                    edge_id: edge.id,
                    end: last.distance_squared(Vec3::from_array(hit.point))
                        < first.distance_squared(Vec3::from_array(hit.point)),
                }
            }
        } else if world.resource::<State>().filter == "body" {
            MeasurementTarget::Body
        } else if let Some(edge) = edge.filter(|_| world.resource::<State>().filter != "face") {
            MeasurementTarget::Edge { edge_id: edge.id }
        } else {
            MeasurementTarget::Face {
                face_id: FaceId(hit.face_id),
            }
        };
        if world.resource::<State>().snaps
            && !hide
            && world.resource::<State>().filter == "geometry"
            || *vertex
        {
            for edge in body.edges.iter().filter(|e| {
                hit.edge_id == Some(e.id.0)
                    || hit.edge_id.is_none()
                        && body
                            .faces
                            .iter()
                            .any(|f| f.id.0 == hit.face_id && f.edge_keys.contains(&e.key))
            }) {
                for p in edge.points.first().into_iter().chain(edge.points.last()) {
                    let p = transform
                        .transform_point(Vec3::new(p.x as f32, p.y as f32, p.z as f32))
                        .to_array();
                    if !hover_points.contains(&p) {
                        hover_points.push(p);
                    }
                }
                if let Some(circle) = edge.circle {
                    let p = circle.center;
                    hover_points.push(
                        transform
                            .transform_point(Vec3::new(p.x as f32, p.y as f32, p.z as f32))
                            .to_array(),
                    );
                }
            }
        }
        next = Some(MeasurementSelection {
            body_id: BodyId(hit.body_id),
            occurrence_id: hit.occurrence_id,
            target,
        });
    }
    let (_, _, mut view, _) = native_viewport::interface_view_snapshot(world);
    view.hovered_body_id = hit.as_ref().map(|(h, _)| h.body_id);
    view.hovered_occurrence_id = hit.as_ref().and_then(|(h, _)| h.occurrence_id);
    view.hovered_edge_id = hit.as_ref().and_then(|(h, _)| h.edge_id);
    view.hovered_face_id = hit
        .as_ref()
        .filter(|(h, _)| h.edge_id.is_none())
        .map(|(h, _)| h.face_id);
    native_viewport::apply_interface_view(world, &owner.document_id, None, Some(view))?;
    if clicked {
        if world.resource::<State>().turn.is_some() {
            turn::add(world, next);
            present(world, owner)?;
            return Ok(Some(json!({"handled":true})));
        }
        if let Some(selection) = next {
            world.resource_mut::<State>().select(selection);
            present(world, owner)?;
            return queue(world, &services.engine, &services.bridge, owner).map(Some);
        }
        if cursor.is_some() {
            world.resource_mut::<State>().missed_pick();
        }
    }
    world.resource_mut::<State>().hover_points = hover_points;
    present(world, owner)?;
    Ok(Some(json!({"handled":true})))
}

pub(crate) fn escape(world: &mut World, owner: &DocumentContext) -> Result<bool, String> {
    if !active(world) {
        return Ok(false);
    }
    if world.resource::<State>().target.is_some() {
        let mut state = world.resource_mut::<State>();
        state.target = None;
        state.generation = state.generation.saturating_add(1);
        return Ok(true);
    }
    turn::restore(world, owner)?;
    let mut state = world.resource_mut::<State>();
    if state.gate.as_mut().is_some_and(gate::Gate::leave_turn)
        || state.gate.take().is_some()
        || state.turn.take().is_some()
        || state
            .cam
            .as_mut()
            .is_some_and(|cam| cam::foot::bore::leave(cam) || std::mem::take(&mut cam.foot_open))
        || state.cam.take().is_some()
        || state.fit.as_mut().is_some_and(fit::Study::back_to_gap)
        || state.fit.take().is_some()
    {
        state.generation = state.generation.saturating_add(1);
        return Ok(true);
    }
    state.visible = false;
    state.clear();
    restore_selection(world, owner)?;
    present(world, owner)?;
    Ok(true)
}

pub(crate) fn clear_current(world: &mut World, owner: &DocumentContext) -> Result<Value, String> {
    let mut state = world.resource_mut::<State>();
    if state.owner.as_ref() != Some(owner) {
        return Err("The measurement document changed".into());
    }
    state.clear();
    present(world, owner)?;
    Ok(json!({"cleared":true}))
}

/// A tab can outlive its Measure panel. Remember the user's view, not
/// a temporary comparison whose Back button is about to disappear.
/// Do not change the live camera while a tab switch can still fail.
pub(super) fn return_camera(
    world: &World,
    owner: &DocumentContext,
) -> Option<native_viewport::ViewportCamera> {
    let state = world.get_resource::<State>()?;
    let angle = state.angle?;
    (state.visible && state.owner.as_ref() == Some(owner) && angle.current(world))
        .then_some(angle.before)
}

fn restore_selection(world: &mut World, owner: &DocumentContext) -> Result<(), String> {
    let state = world.resource::<State>();
    let (_, _, view, _) = native_viewport::interface_view(world);
    let current = state.owner.as_ref() == Some(owner)
        && state.bodies == view.body_poses
        && state.instances == view.instance_body_poses
        && world
            .get_resource::<NativeServices>()
            .is_none_or(|services| {
                services
                    .bridge
                    .native_document_receipt(&services.engine, owner)
                    .is_ok_and(|receipt| receipt.revision == state.revision)
            });
    // Only rewind our own camera. An orbit, zoom, named view or other
    // navigation since the comparison is the designer's new viewpoint.
    let angle = world.resource_mut::<State>().angle.take();
    let before = angle.filter(|a| a.current(world)).map(|a| a.before);
    let original = world.resource_mut::<State>().original.take();
    if let Some(original) = original.filter(|_| current) {
        let (_, _, mut view, _) = native_viewport::interface_view_snapshot(world);
        view.selected_body_ids = original.selected_body_ids;
        view.selected_face_ids = original.selected_face_ids;
        view.selected_edge_ids = original.selected_edge_ids;
        view.selected_occurrence_id = original.selected_occurrence_id;
        view.selected_surface_point = original.selected_surface_point;
        native_viewport::apply_interface_view(world, &owner.document_id, before, Some(view))?;
    }
    Ok(())
}

pub(crate) fn synchronize(
    world: &mut World,
    camera: Entity,
    services: &NativeServices,
    owner: &DocumentContext,
    width: f32,
    height: f32,
) -> Result<(), String> {
    let allowed = available(world);
    let mut state = world.remove_resource::<State>().unwrap_or_default();
    state.widgets.begin();
    let result = (|| {
        if state.rim_trace.is_some() && !annie_cloud::enabled(world) {
            state.clear();
        }
        if state.owner.as_ref() != Some(owner) || state.visible && !allowed {
            state.visible = false;
            state.clear();
            state.original = None;
            state.angle = None;
            state.owner = Some(owner.clone());
        }
        if !state.visible {
            return Ok(());
        }
        let revision = services
            .bridge
            .native_document_receipt(&services.engine, owner)?
            .revision;
        let (_, _, view, _) = native_viewport::interface_view(world);
        if state.revision != revision
            || state.bodies != view.body_poses
            || state.instances != view.instance_body_poses
        {
            state.clear();
            state.original = None;
            state.revision = revision;
            state.bodies = view.body_poses.clone();
            state.instances = view.instance_body_poses.clone();
            state.angle = None;
            state.message = "Model or placement changed. Select objects again.".into();
        }
        if state.angle.is_some_and(|a| !a.current(world)) {
            state.angle = None;
            state.generation = state.generation.saturating_add(1);
        }
        // Keep this reading under the trace. Closing it returns to the
        // same position, while opening a feature editor retires Measure.
        if history::tracing(world) {
            return Ok(());
        }
        paint(
            world,
            camera,
            &mut state,
            services.engine.document_units(),
            width,
            height,
        )
    })();
    state.widgets.finish(world);
    world.insert_resource(state);
    present(world, owner)?;
    result
}
