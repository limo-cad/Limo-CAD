//! Background creative work owns isolated engines. A designer opens a finished
//! idea through the normal, receipt-checked document transition.
use super::*;
use crate::session_bridge::{native_interface::workspace::DocumentReceipt, parse_engine_envelope};
use limo_cad_project_file::{ProjectSnapshot, PublicationReceipt};
use limo_cad_session_publication::{committed_receipt, read_committed};
use std::{path::Path, sync::mpsc, time::Instant};

#[path = "annie_cart.rs"]
mod cart;
#[path = "annie_coupons.rs"]
pub(super) mod coupons;
#[path = "annie_covers.rs"]
pub(super) mod covers;
#[path = "annie_drive.rs"]
pub(super) mod drive;
#[path = "annie_lids.rs"]
pub(super) mod lids;
#[path = "annie_links.rs"]
pub(super) mod links;
#[path = "annie_pins.rs"]
pub(super) mod pins;
#[path = "annie_shelves.rs"]
pub(super) mod shelves;

#[path = "annie_clearance.rs"]
pub(super) mod clearance;
#[path = "annie_hinge.rs"]
pub(super) mod hinge;

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Brief {
    Wheel(order::Brief),
    Pins(pins::Plan),
    Coupons(coupons::Plan),
    Covers(covers::Plan),
    Shelves(shelves::Plan),
    Links(links::Plan),
    Lids(lids::Plan),
    Clearance(clearance::Plan),
    Cam(order::Cam),
    Drive(drive::Brief),
    Hinge(hinge::Brief),
}
#[path = "annie_order.rs"]
pub(super) mod order;

const SETTLE: Duration = Duration::from_secs(2);

#[derive(Resource, Default)]
pub(super) struct Mode {
    pub enabled: bool,
    pass: u64,
    order: Option<(DocumentReceipt, Brief)>,
    drafts: HashMap<String, Draft>,
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Kind {
    Solid,
    Clearance {
        body: u64,
        cut: bool,
        span: f64,
        line: section_review::Recheck,
    },
    Compare {
        pass: u64,
        movement: bool,
        recess: bool,
    },
    Drive,
    Cam,
    Arm(super::measure::ArmTarget),
}

struct Draft {
    source: DocumentContext,
    revision: u64,
    note: super::annie::Finding,
    kind: Kind,
}

#[derive(Clone, PartialEq)]
struct Request {
    order: Option<Brief>,
    pass: u64,
    owner: DocumentContext,
    revision: u64,
}

impl Request {
    fn matches(&self, receipt: &PublicationReceipt) -> bool {
        receipt.window_id == self.owner.window_id
            && receipt.document_id == self.owner.document_id
            && receipt.epoch == self.owner.epoch
            && receipt.engine_revision == self.revision
    }
}

pub(super) struct Idea {
    kind: Kind,
    pub name: &'static str,
    pub evidence: String,
    next_check: &'static str,
    pub engine: AppState,
    pub opened: AtomicBool,
}

struct Batch {
    request: Request,
    result: Result<Vec<Arc<Idea>>, &'static str>,
}

#[derive(Clone, Default)]
pub(super) struct Feed(Arc<Mutex<Shared>>);

#[derive(Default)]
struct Shared {
    request: Option<Request>,
    batch: Option<Batch>,
}

#[derive(Resource, Clone)]
pub(super) struct Display(Feed);

#[derive(Default)]
pub(super) struct Watch {
    stable: Option<(Request, Instant)>,
    pending: Option<mpsc::Receiver<Batch>>,
}

impl Feed {
    pub fn configure(
        &self,
        world: &mut World,
        owner: &DocumentContext,
        revision: u64,
        eligible: bool,
    ) {
        if !world.contains_resource::<Display>() {
            world.insert_resource(Display(self.clone()));
        }
        let next = world.get_resource::<Mode>().and_then(|mode| {
            // Never replace an explicit brief with a generic suggestion after an edit.
            if mode.order.as_ref().is_some_and(|(receipt, _)| {
                receipt.owner.document_id == owner.document_id
                    && (receipt.owner != *owner || receipt.revision != revision)
            }) {
                return None;
            }
            (eligible && mode.enabled && !mode.drafts.contains_key(&owner.document_id)).then(|| {
                Request {
                    order: mode.order.as_ref().and_then(|(receipt, order)| {
                        (receipt.owner == *owner && receipt.revision == revision).then_some(*order)
                    }),
                    pass: mode.pass,
                    owner: owner.clone(),
                    revision,
                }
            })
        });
        if let Ok(mut shared) = self.0.lock() {
            if shared.request != next {
                shared.request = next;
            }
        }
    }

    fn idea(&self) -> Result<(Arc<Idea>, usize), &'static str> {
        let shared = self.0.lock().map_err(|_| "Creative mode unavailable")?;
        let Some(current) = &shared.request else {
            return Err("Creative mode is paused here");
        };
        let Some(batch) = shared
            .batch
            .as_ref()
            .filter(|batch| &batch.request == current)
        else {
            return Err("Exploring ideas");
        };
        let mut remaining = batch
            .result
            .as_ref()
            .map_err(|&reason| reason)?
            .iter()
            .filter(|idea| !idea.opened.load(Ordering::Acquire));
        let first = remaining.next().ok_or("Ideas opened")?;
        Ok((Arc::clone(first), remaining.count() + 1))
    }
}

impl Watch {
    pub fn poll(&mut self, feed: &Feed, directory: &Path) -> bool {
        if let Some(pending) = &self.pending {
            match pending.try_recv() {
                Ok(batch) => {
                    self.pending = None;
                    if let Ok(mut shared) = feed.0.lock() {
                        if shared.request.as_ref() == Some(&batch.request) {
                            shared.batch = Some(batch);
                            return true;
                        }
                    }
                }
                Err(mpsc::TryRecvError::Empty) => return false,
                Err(mpsc::TryRecvError::Disconnected) => self.pending = None,
            }
        }
        let Some(request) = feed.0.lock().ok().and_then(|shared| {
            shared.request.clone().filter(|request| {
                shared
                    .batch
                    .as_ref()
                    .is_none_or(|batch| &batch.request != request)
            })
        }) else {
            self.stable = None;
            return false;
        };
        let now = Instant::now();
        let Some((stable, since)) = self
            .stable
            .as_ref()
            .filter(|(stable, _)| *stable == request)
        else {
            self.stable = Some((request, now));
            return false;
        };
        if now.duration_since(*since) < SETTLE
            || !committed_receipt(directory).is_ok_and(|receipt| stable.matches(&receipt))
        {
            return false;
        }
        let request = stable.clone();
        let directory = directory.to_owned();
        let (send, receive) = mpsc::sync_channel(1);
        let request_for_worker = request.clone();
        match std::thread::Builder::new()
            .name("annie-creative".into())
            .spawn(move || {
                let result = std::panic::catch_unwind(|| prepare(&directory, &request_for_worker))
                    .unwrap_or(Err("CAD could not build an idea"));
                let _ = send.send(Batch {
                    request: request_for_worker,
                    result,
                });
            }) {
            Ok(_) => self.pending = Some(receive),
            Err(_) => {
                if let Ok(mut shared) = feed.0.lock() {
                    shared.batch = Some(Batch {
                        request,
                        result: Err("Creative worker unavailable"),
                    });
                    return true;
                }
            }
        }
        false
    }
}

fn prepare(directory: &Path, request: &Request) -> Result<Vec<Arc<Idea>>, &'static str> {
    let publication = read_committed(directory).map_err(|_| "Waiting for a completed design")?;
    if !request.matches(publication.receipt()) {
        return Err("Waiting for a completed design");
    }
    let snapshot = publication.snapshot();
    let model: Value =
        serde_json::from_str(snapshot.model_json()).map_err(|_| "Cannot read design")?;
    let features = model["document"]["history"]["features"]
        .as_array()
        .ok_or("Cannot read history")?;
    let mut results = Vec::with_capacity(3);
    // Domain studies may rely on unchanged geometry. Branch only geometry-only models.
    if !snapshot.intents().is_empty() {
        return Err("Ideas are available for geometry-only designs");
    }
    if let Some(brief) = request.order {
        if model["document"]["history"]["rollback_index"].as_u64() != Some(features.len() as u64)
            || features
                .iter()
                .any(|f| f["suppressed"] == true || f["status"]["state"] != "ok")
        {
            return Err("Finish the history and fix failed features first");
        }
        match brief {
            Brief::Drive(plan) => return plan.studies(snapshot),
            Brief::Hinge(plan) => return plan.studies(snapshot),
            Brief::Cam(cam) => return cam.studies(),
            Brief::Pins(plan) => return plan.studies(),
            Brief::Coupons(plan) => return plan.studies(),
            Brief::Covers(plan) => return plan.studies(),
            Brief::Shelves(plan) => return plan.studies(),
            Brief::Links(plan) => return plan.studies(),
            Brief::Lids(plan) => return plan.studies(),
            Brief::Clearance(plan) => return plan.studies(snapshot),
            Brief::Wheel(_) => {}
        }
    }
    let sketches = model["sketches"].as_array().ok_or("Cannot read sketches")?;
    if features.is_empty() && sketches.is_empty() {
        for (name, width, height, depth, spacing) in [
            ("Compact two-hole plate", 42., 24., 4., 24.),
            ("Wide two-hole plate", 72., 28., 5., 50.),
        ] {
            results.extend(
                build_plate(name, width, height, depth, Some(spacing))
                    .ok()
                    .map(Arc::new),
            );
        }
        results.extend(
            build_plate("Pin fit ladder", 48., 18., 4., None)
                .ok()
                .map(Arc::new),
        );
    } else {
        let [source] = model["extrudes"]
            .as_array()
            .map(Vec::as_slice)
            .unwrap_or_default()
        else {
            return Err("Try a blank tab or a single straight extrusion");
        };
        let thickness = source["extent"]["distance"]
            .as_f64()
            .filter(|d| (0.5..=500.).contains(d));
        let stock = features.iter().find(|feature| feature["kind"] == "extrude");
        let Some((thickness, feature_id)) = thickness.zip(stock.and_then(|f| f["id"].as_u64()))
        else {
            return Err("Try a straight distance extrusion");
        };
        let hole_count = model["holes"].as_array().map_or(0, Vec::len);
        if hole_count > 1
            || sketches.len() != 1
            || features.len() != 2 + hole_count
            || model["document"]["history"]["rollback_index"].as_u64()
                != Some(features.len() as u64)
            || source["operation"] != "new_body"
            || source["extent"]["type"] != "distance"
            || source["taper_angle_deg"].as_f64() != Some(0.)
            || !source["source_face"].is_null()
            || features
                .iter()
                .any(|f| f["suppressed"] == true || f["status"]["state"] != "ok")
        {
            return Err("Try a single straight extrusion with at most one hole");
        }
        let coupon = model
            .as_object()
            .and_then(limo_cad_session_publication::annie::finding::plate_through_hole);
        if let Some(Brief::Wheel(order)) = request.order {
            return order.studies(&coupon.ok_or("Check the coupon again")?);
        }
        if let Some(plate) = coupon {
            results.extend(cart::studies(&plate).map(Arc::new));
        }
        for (name, ratio) in [("Thinner stock", 0.8), ("Thicker stock", 1.25)] {
            let revised = (thickness * ratio * 100.).round() / 100.;
            results.extend(
                edit_stock(snapshot, source, feature_id, name, thickness, revised)
                    .ok()
                    .map(Arc::new),
            );
        }
    }
    if results.is_empty() {
        Err("CAD rejected the explored ideas")
    } else {
        Ok(results)
    }
}

fn build_plate(
    name: &'static str,
    width: f64,
    height: f64,
    depth: f64,
    spacing: Option<f64>,
) -> Result<Idea, String> {
    let engine = plate_stock(width, height, depth)?;
    let bores = match spacing {
        Some(pitch) => vec![((width - pitch) / 2., 5.5), ((width + pitch) / 2., 5.5)],
        None => vec![(8., 6.), (24., 6.3), (40., 6.6)],
    };
    for (x, diameter) in bores {
        drill(&engine, x, height / 2., diameter)?;
    }
    let Some(spacing) = spacing else {
        return finish(engine, name,
            "One print compares three holes for a 6 mm pin. From the left in Top view, try 6, 6.3 and 6.6 mm.".into(),
            "Measure each bore. Which is the smallest that slides without forcing? Check for wobble with a parent.");
    };
    finish(
        engine,
        name,
        format!(
            "{width} × {height} × {depth} mm plate, two Ø5.5 mm holes on {spacing} mm centers."
        ),
        "Measure the hole spacing against the mating part's mounting points.",
    )
}

fn plate_stock(width: f64, height: f64, depth: f64) -> Result<AppState, String> {
    let engine = AppState::new();
    call(
        &engine,
        "sketch_begin",
        json!({"name":"Plate outline","plane":{"type":"origin_plane","plane":"xy"}}),
    )?;
    call(
        &engine,
        // These are specified sizes. A pointer-style opposite corner can
        // snap to a nearby grid point while leaving the bores in place.
        "sketch_add_rectangle_locked",
        json!({"mode":"two_point","anchor":{"x":0,"y":0},
            "corner_hint":{"x":width,"y":height},
            "width_text":annie_tutor::mm(width),"height_text":annie_tutor::mm(height),
            "ctrl_held":false}),
    )?;
    call(&engine, "sketch_finish", json!({}))?;
    call(
        &engine,
        "solid_extrude",
        json!({
            "sketch_name":"Plate outline","profile_indices":[0],"operation":"new_body",
            "extent":{"type":"distance","distance":depth},"taper_angle_deg":0,"flip":false,"target_body_ids":[]
        }),
    )?;
    let stock = engine.solid_scene_snapshot();
    let [body] = stock.bodies.as_slice() else {
        return Err("Expected one blank".into());
    };
    if !stock.errors.is_empty() || !plate_extents(body, [width, height, depth]) {
        return Err("Check the outside dimensions of the blank".into());
    }
    Ok(engine)
}

// Compare each opposing pair of finished planes with the specified stock.
// Mesh bounds can lose precision and a valid hole needn't leave enough wall.
fn plate_extents(body: &limo_cad_solid::BodyDto, size: [f64; 3]) -> bool {
    size.into_iter().enumerate().all(|(axis, end)| {
        [(-1., 0.), (1., end)].into_iter().all(|(sign, position)| {
            body.faces
                .iter()
                .filter_map(|face| face.plane)
                .any(|plane| {
                    (plane.normal[axis] - sign).abs() < 1e-9
                        && (plane.origin[axis] - position).abs() < 1e-6
                })
        })
    })
}

fn drill(engine: &AppState, x: f64, y: f64, diameter: f64) -> Result<(), String> {
    let scene = engine.solid_scene_snapshot();
    let body = scene.bodies.first().ok_or("Cannot locate the part")?;
    // A direct Hole retains its creation plane. Start on the fixed underside
    // so an increased Extrude distance cannot bury the entry.
    let (face, plane) = body
        .faces
        .iter()
        .filter_map(|face| Some((face, face.plane?)))
        .find(|(_, plane)| plane.normal[2] < -0.9999 && plane.origin[2].abs() < 1e-6)
        .ok_or("Cannot locate the bottom face")?;
    let [u, v] = plane.to_2d([x, y, 0.]);
    call(
        engine,
        "solid_hole",
        json!({
        "body_id":body.id, "face_id":face.id, "position":{"x":u,"y":v},
        "diameter":diameter,"extent":{"type":"through_all"},"style":"simple","flip":false,
            "counterbore_diameter":0,"counterbore_depth":0,"countersink_diameter":0,
            "countersink_angle_deg":90,"bottom_style":"flat","drill_point_angle_deg":118,"thread":null
        }),
    )?;

    Ok(())
}

fn edit_stock(
    snapshot: &ProjectSnapshot,
    source: &Value,
    feature_id: u64,
    name: &'static str,
    before: f64,
    after: f64,
) -> Result<Idea, String> {
    let engine = AppState::new();
    parse_engine_envelope(engine.project_load_snapshot(snapshot))?;
    call(
        &engine,
        "solid_edit_extrude",
        json!({
            "feature_id":feature_id, "extrude":{
                "sketch_name":source["sketch_name"],"profile_indices":source["profile_indices"],
                "operation":"new_body","extent":{"type":"distance","distance":after},
                "taper_angle_deg":0,"flip":source["flip"],"target_body_ids":[]
            }
        }),
    )?;
    finish(
        engine,
        name,
        format!("Stock thickness {before} → {after} mm. The existing feature history rebuilt."),
        "Compare body volume and required stiffness before choosing a thickness.",
    )
}

fn finish(
    engine: AppState,
    name: &'static str,
    evidence: String,
    next_check: &'static str,
) -> Result<Idea, String> {
    finish_solids(engine, name, evidence, next_check, 1)
}

fn finish_solids(
    engine: AppState,
    name: &'static str,
    evidence: String,
    next_check: &'static str,
    count: usize,
) -> Result<Idea, String> {
    let scene = engine.solid_scene_snapshot();
    if !scene.errors.is_empty() || scene.bodies.len() != count {
        return Err("Idea did not rebuild to the planned number of solids".into());
    }
    call(
        &engine,
        "cad_set_document_name",
        json!({"name":format!("Annie · {name}")}),
    )?;
    Ok(Idea {
        kind: Kind::Solid,
        name,
        evidence,
        next_check,
        engine,
        opened: AtomicBool::new(false),
    })
}

pub(super) fn call(engine: &AppState, operation: &str, arguments: Value) -> Result<Value, String> {
    let spec = limo_cad_mcp_mutate::lookup_mutate(operation).ok_or("Missing CAD operation")?;
    let payload = limo_cad_mcp_mutate::encode_payload(spec.payload, &arguments)?;
    parse_engine_envelope(engine.apply_encoded_mutate(
        spec.engine_method,
        &payload,
        spec.execution == limo_cad_mcp_mutate::ExecutionKind::SolidReplay,
    ))
}

pub(super) fn submit(
    world: &mut World,
    receipt: DocumentReceipt,
    order: order::Brief,
) -> Result<Value, String> {
    if !annie_cloud::enabled(world) || !annie_live::installed(world, &receipt) {
        return Err("Check the current coupon first".into());
    }
    start(world, receipt, Brief::Wheel(order));
    Ok(json!({"creative":true,"wheel_order":true}))
}

pub(super) fn plan_lids(world: &mut World, receipt: DocumentReceipt, plan: lids::Plan) {
    start(world, receipt, Brief::Lids(plan));
}

pub(super) fn plan_links(world: &mut World, receipt: DocumentReceipt, plan: links::Plan) {
    start(world, receipt, Brief::Links(plan));
}

pub(super) fn plan_shelves(world: &mut World, receipt: DocumentReceipt, plan: shelves::Plan) {
    start(world, receipt, Brief::Shelves(plan));
}

pub(super) fn plan_covers(world: &mut World, receipt: DocumentReceipt, plan: covers::Plan) {
    start(world, receipt, Brief::Covers(plan));
}

pub(super) fn plan_coupons(world: &mut World, receipt: DocumentReceipt, plan: coupons::Plan) {
    start(world, receipt, Brief::Coupons(plan));
}

pub(super) fn plan_pins(world: &mut World, receipt: DocumentReceipt, plan: pins::Plan) {
    start(world, receipt, Brief::Pins(plan));
}

pub(super) fn plan_clearance(world: &mut World, receipt: DocumentReceipt, plan: clearance::Plan) {
    start(world, receipt, Brief::Clearance(plan));
}

pub(super) fn plan_cams(world: &mut World, receipt: DocumentReceipt, plan: order::Cam) {
    start(world, receipt, Brief::Cam(plan));
}

pub(super) fn motion_brief(s: &assembly::Sweep<'_>) -> Option<Brief> {
    drive::Brief::read(s)
        .map(Brief::Drive)
        .or_else(|| hinge::Brief::read(s).map(Brief::Hinge))
}

pub(super) fn plan_motion(world: &mut World, receipt: DocumentReceipt, plan: Brief) {
    start(world, receipt, plan);
}

fn start(world: &mut World, receipt: DocumentReceipt, order: Brief) {
    world.init_resource::<Mode>();
    let mut mode = world.resource_mut::<Mode>();
    mode.enabled = true;
    mode.order = Some((receipt, order));
    mode.pass = mode.pass.wrapping_add(1);
}

pub(super) fn toggle(world: &mut World) -> Result<Value, String> {
    if !annie_cloud::enabled(world) {
        return Err("Connect and enable Annie first".into());
    }
    world.init_resource::<Mode>();
    let mut mode = world.resource_mut::<Mode>();
    mode.enabled = !mode.enabled;
    mode.order = None;
    mode.pass = mode.pass.wrapping_add(1);
    Ok(json!({"creative":mode.enabled}))
}

pub(super) fn stop(world: &mut World) {
    if let Some(mut mode) = world.get_resource_mut::<Mode>() {
        mode.enabled = false;
        mode.order = None;
    }
}

pub(super) fn draft(
    world: &mut World,
    owner: &DocumentContext,
    revision: u64,
    idea: &Idea,
    source: DocumentContext,
    body_id: Option<u64>,
) {
    world.resource_mut::<Mode>().drafts.insert(
        owner.document_id.clone(),
        Draft {
            source,
            revision,
            kind: idea.kind,
            note: super::annie::Finding {
                title: idea.name.into(),
                observation: idea.evidence.clone(),
                action: idea.next_check.into(),
                body_id: match idea.kind {
                    Kind::Drive => None,
                    Kind::Clearance { body, .. } => Some(body),
                    _ => body_id,
                },
                lesson: None,
            },
        },
    );
}

// The source may have been renamed or closed. Never look up a tab by
// caption or assume it is still adjacent to the current draft.
pub(super) fn draft_source(
    world: &World,
    services: &NativeServices,
    owner: &DocumentContext,
) -> Option<DocumentContext> {
    let source = &world
        .get_resource::<Mode>()?
        .drafts
        .get(&owner.document_id)?
        .source;
    files::tabs(world, services, owner)
        .ok()?
        .into_iter()
        .find(|tab| !tab.active && tab.owner == *source)
        .map(|tab| tab.owner)
}

pub(super) fn draft_note(
    world: &World,
    owner: &DocumentContext,
    revision: u64,
) -> Option<super::annie::Finding> {
    let draft = world
        .get_resource::<Mode>()?
        .drafts
        .get(&owner.document_id)?;
    (draft.revision == revision).then(|| draft.note.clone())
}

pub(super) fn draft_kind(world: &World, owner: &DocumentContext, revision: u64) -> Option<Kind> {
    let draft = world
        .get_resource::<Mode>()?
        .drafts
        .get(&owner.document_id)?;
    (draft.revision == revision).then_some(draft.kind)
}

pub(super) fn resume_motion(world: &World, owner: &DocumentContext) -> bool {
    let Some(mode) = world.get_resource::<Mode>() else {
        return false;
    };
    let Some((receipt, Brief::Hinge(_) | Brief::Drive(_))) = &mode.order else {
        return false;
    };
    if receipt.owner != *owner || !assembly::studies::at_saved_study(world, owner, receipt.revision)
    {
        return false;
    }
    let Some(display) = world.get_resource::<Display>() else {
        return false;
    };
    display.0 .0.lock().is_ok_and(|state| {
        state.batch.as_ref().is_some_and(|batch| {
            batch.request.pass == mode.pass
                && batch.request.owner == *owner
                && batch.request.revision == receipt.revision
                && batch
                    .result
                    .as_ref()
                    .is_ok_and(|ideas| ideas.iter().any(|i| !i.opened.load(Ordering::Acquire)))
        })
    })
}

// Explain only an actual refusal of this request. Pauses, exhausted
// drafts and a result still in flight have their own navigation.
pub(super) fn setback(world: &World, owner: &DocumentContext) -> Option<(u64, &'static str)> {
    let mode = world.get_resource::<Mode>()?;
    let shared = world.get_resource::<Display>()?.0 .0.lock().ok()?;
    let current = shared.request.as_ref()?;
    let batch = shared.batch.as_ref()?;
    if !mode.enabled
        || mode.pass != current.pass
        || current.owner != *owner
        || &batch.request != current
    {
        return None;
    }
    Some((current.revision, *batch.result.as_ref().err()?))
}

pub(super) fn status(
    world: &World,
    owner: &DocumentContext,
) -> Option<Result<(String, String), &'static str>> {
    if !world
        .get_resource::<Mode>()
        .is_some_and(|mode| mode.enabled)
    {
        return None;
    }
    if world
        .get_resource::<Mode>()
        .is_some_and(|mode| mode.drafts.contains_key(&owner.document_id))
    {
        return Some(Err("Draft open"));
    }
    if annie_tutor::phase(world, owner).is_some_and(|phase| phase != annie_tutor::Phase::Complete) {
        return Some(Err("Finish the lesson to see ideas"));
    }
    Some(
        world
            .get_resource::<Display>()
            .ok_or("Exploring ideas")
            .and_then(|display| {
                let (idea, count) = display.0.idea()?;
                Ok((
                    format!("Open Annie idea: {}. {}", idea.name, idea.evidence),
                    if idea.kind == Kind::Drive {
                        idea.name.into()
                    } else {
                        format!("Ideas ({count})")
                    },
                ))
            }),
    )
}

pub(super) fn open(world: &mut World, receipt: DocumentReceipt) -> Result<Value, String> {
    let display = world
        .get_resource::<Display>()
        .ok_or("No creative idea is ready")?;
    let (idea, _) = display.0.idea()?;
    let shared = display
        .0
         .0
        .lock()
        .map_err(|_| "Creative mode unavailable")?;
    if !shared.request.as_ref().is_some_and(|request| {
        request.owner == receipt.owner
            && request.revision == receipt.revision
            && world
                .get_resource::<Mode>()
                .is_some_and(|m| m.enabled && request.pass == m.pass)
    }) {
        return Err("The source design changed. Annie will review the new revision.".into());
    }
    drop(shared);
    files::open_annie_idea(world, receipt, idea)
}

#[cfg(test)]
#[test]
fn annie_ladder_needs_two_ends_on_each_of_three_walls() {
    use super::annie_tutor::ladder::mouths;
    let idea = build_plate("Guide", 48., 18., 8., None).unwrap();
    let original = idea.engine.solid_scene_snapshot();
    let id = original.bodies[0].id.0;
    let ids = mouths(&original, id, 8.).expect("three full external openings");
    assert!(mouths(&original, id, 4.).is_none());
    assert!(mouths(&original, id + 1, 8.).is_none());
    for edge in ids {
        let mut scene: limo_cad_solid::SolidSceneDto = original.as_ref().clone();
        let rim = scene.bodies[0]
            .edges
            .iter_mut()
            .find(|e| e.id == edge)
            .unwrap();
        // A cylinder starting inside the solid still has the right diameter.
        let c = rim.circle.as_mut().unwrap();
        c.center.z = 4.0001;
        assert!(mouths(&scene, id, 8.).is_none());
    }
    let mut scene = original.as_ref().clone();
    let face = scene.bodies[0]
        .faces
        .iter_mut()
        .find(|f| !f.planar_inner_ring_edge_keys.is_empty())
        .unwrap();
    face.planar_inner_ring_edge_keys.pop();
    assert!(mouths(&scene, id, 8.).is_none());
}
