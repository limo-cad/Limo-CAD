//! Motion studio: named poses, typed driver drafts and bounded live playback.
use super::*;
use crate::native_forms::motion_study::{self as form, Edit, Form};
use crate::native_viewport::ViewportPresentation;
use limo_cad_sketch::{JointMotionStateDto, MotionStudyEvaluationDto};
use std::time::{Duration, Instant};
mod csv_operation;
pub(super) mod panel;
#[cfg(test)]
mod tests;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Choice {
    Study,
    Joint(u64),
    Coordinate(u64),
    Interpolation(u64, usize),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Action {
    Field(Edit),
    PositionName(u64),
    Rename(u64),
    Capture,
    ApplyPosition(u64),
    DeletePosition(u64),
    Create,
    Delete,
    Apply,
    Revert,
    Loop,
    AddDriver,
    DeleteDriver(u64),
    Enabled(u64),
    Law(u64, bool),
    AddKey(u64),
    DeleteKey(u64, usize),
    KeyPose(u64, usize),
    Choice(Choice),
    Select(Choice, String),
    Play,
    Stop,
    Time,
    Export,
}
struct Picker {
    operation: csv_operation::Lease,
    revision: u64,
    study: u64,
    receive: Mutex<std::sync::mpsc::Receiver<Option<std::path::PathBuf>>>,
}
#[derive(Default)]
pub(super) struct State {
    // Inspect borrows playback without replacing the open study or its draft.
    pub(super) review: Option<(u64, f32)>,
    selected: Option<u64>,
    form: Option<Form>,
    validation: Option<Result<limo_cad_sketch::MotionStudyDto, String>>,
    names: HashMap<u64, String>,
    choice: Option<Choice>,
    original: Option<ViewportPresentation>,
    evaluation: Option<MotionStudyEvaluationDto>,
    time: f64,
    started: Option<(Instant, f64)>,
    next_frame: Option<Instant>,
    serial: u64,
    error: Option<String>,
    picker: Option<Picker>,
    csv_operation: csv_operation::Authority,
}
pub(in super::super) struct TimeConflict {
    pub driver: u64,
    pub seconds: f64,
    pub positions: [String; 2],
    pub revision: u64,
    pub rows: [(usize, Option<Entity>); 2],
}

/// Only the Motion book can offer a return to the visible fields of this
/// draft. Finder diagrams and other documents stay independent of it.
pub(in super::super) fn time_conflict(
    world: &World,
    owner: &DocumentContext,
    book: limo_cad_interface::ControlKey,
) -> Option<TimeConflict> {
    let b = world.get_resource::<Browser>()?;
    if !b.enabled
        || b.tab != Tab::Motion
        || b.owner.as_ref()? != owner
        || b.widgets.entity("assembly-help")?.to_bits() != book.0
        || b.studies.validation.as_ref()?.is_ok()
        || worker::busy(world)
    {
        return None;
    }
    for d in &b.studies.form.as_ref()?.drivers {
        if d.is_motor {
            continue;
        }
        let driver = d.record.id.0;
        let mut times = d
            .keys
            .iter()
            .enumerate()
            .map(|(i, k)| Some((i, form::number(&k.time).ok()?)))
            .collect::<Option<Vec<_>>>()?;
        times.sort_by(|a, b| a.1.total_cmp(&b.1));
        if let Some(pair) = times.windows(2).find(|p| p[0].1 == p[1].1) {
            let rows = [pair[0].0, pair[1].0].map(|i| {
                let name = format!("driver-{driver}-key-{i}-time");
                (i + 1, b.widgets.entity(&name))
            });
            use limo_cad_sketch::MotionCoordinateDto::*;
            let unit = match d.record.coordinate {
                PrimaryLinear | SecondaryLinear => "mm",
                PrimaryAngle | SecondaryAngle | TertiaryAngle => "°",
            };
            let positions = rows.map(|(row, _)| match form::number(&d.keys[row - 1].value) {
                Ok(value) if value.to_string().len() <= 12 => format!("{value} {unit}"),
                Ok(_) => "See value".into(),
                Err(_) => "Check value".into(),
            });
            return Some(TimeConflict {
                driver,
                positions,
                seconds: pair[0].1,
                revision: b.revision,
                rows,
            });
        }
    }
    None
}

impl State {
    pub(super) fn changed(&mut self, a: &AssemblyDocumentDto) {
        self.cancel_export();
        self.validation = None;
        self.started = None;
        self.next_frame = None;
        self.original = None;
        self.review = None;
        self.evaluation = None;
        self.time = 0.;
        self.choice = None;
        self.error = None;
        self.serial = self.serial.wrapping_add(1);
        self.names = a
            .positions
            .iter()
            .map(|p| (p.id.0, p.name.clone()))
            .collect();
        let study = a
            .motion_studies
            .iter()
            .find(|s| Some(s.id.0) == self.selected)
            .or_else(|| a.motion_studies.first());
        self.selected = study.map(|s| s.id.0);
        self.form = study.cloned().map(Form::new);
    }

    pub(super) fn cancel_export(&mut self) {
        self.csv_operation.revoke();
        self.picker = None;
    }
}
pub(super) fn restore(
    world: &mut World,
    s: &mut State,
    owner: &DocumentContext,
) -> Result<(), String> {
    s.cancel_export();
    s.review = None;
    if let Some(original) = s.original.take() {
        let (id, _, mut view, _) = native_viewport::interface_view_snapshot(world);
        if id == owner.document_id {
            view.body_poses = original.body_poses;
            view.instance_body_poses = original.instance_body_poses;
            native_viewport::apply_interface_view(world, &id, None, Some(view))?;
        }
    }
    s.started = None;
    s.next_frame = None;
    s.evaluation = None;
    s.time = 0.;
    s.serial = s.serial.wrapping_add(1);
    Ok(())
}
/// The Motion tab can follow a document switch. Only offer a shortcut
/// out when it is showing the unchanged driver of the original brief.
pub(in super::super) fn at_saved_study(
    world: &World,
    owner: &DocumentContext,
    revision: u64,
) -> bool {
    world.get_resource::<Browser>().is_some_and(|b| {
        let s = &b.studies;
        b.enabled
            && b.tab == Tab::Motion
            && b.owner.as_ref() == Some(owner)
            && b.revision == revision
            && !active(world)
            && !motion::active(world)
            && !joint::active(world)
            && !worker::busy(world)
            && s.form.as_ref().is_some_and(|f| {
                s.validation.as_ref().and_then(|v| v.as_ref().ok()) == Some(&f.original)
            })
    })
}

pub(crate) fn active(world: &World) -> bool {
    world.get_resource::<Browser>().is_some_and(|b| {
        b.studies.started.is_some() || b.studies.original.is_some() || b.studies.picker.is_some()
    })
}
pub(crate) fn cancel(
    world: &mut World,
    owner: &DocumentContext,
    revision: u64,
) -> Result<(), String> {
    let Some(mut b) = world.remove_resource::<Browser>() else {
        return Ok(());
    };
    let result = if b.owner.as_ref() == Some(owner) && b.revision == revision {
        restore(world, &mut b.studies, owner)
    } else {
        Ok(())
    };
    world.insert_resource(b);
    result
}
pub(super) fn view_sample(
    world: &mut World,
    owner: &DocumentContext,
    revision: u64,
    s: &mut State,
    study: u64,
    time: f64,
    scroll: f32,
) -> Result<Value, String> {
    s.review.get_or_insert((study, scroll));
    s.evaluation = None;
    let result = evaluate(world, owner, revision, s, time);
    if result.is_err() {
        restore(world, s, owner)?;
    }
    result
}

impl State {
    pub(super) fn sample_time(&self) -> Option<f64> {
        self.evaluation.as_ref().map(|e| e.sample.time_seconds)
    }

    fn owns_preview(&self, tab: Tab, study: u64) -> bool {
        match self.review {
            Some((id, _)) => tab == Tab::Inspect && id == study,
            None => tab == Tab::Motion && self.selected == Some(study),
        }
    }
}

fn evaluate(
    world: &mut World,
    owner: &DocumentContext,
    revision: u64,
    s: &mut State,
    time: f64,
) -> Result<Value, String> {
    let study = s
        .review
        .map(|(id, _)| id)
        .or(s.selected)
        .ok_or("Create a motion study")?;
    if s.original.is_none() {
        s.original = Some(native_viewport::interface_view_snapshot(world).2);
    }
    let previous = s.sample_time();
    s.serial = s.serial.wrapping_add(1);
    let serial = s.serial;
    let query_owner = owner.clone();
    s.error = None;
    worker::enqueue_motion_evaluation(
        world,
        owner.clone(),
        revision,
        json!({"study_id":study,"time_seconds":time,"previous_time_seconds":previous,"enforce_contacts":s.review.is_none()}),
        |finished| Ok((finished, ())),
        move |world, services, result| {
            adopt_evaluation(
                world,
                services,
                &query_owner,
                revision,
                serial,
                study,
                result.map(|(finished, ())| finished),
            )
        },
    )
}
fn adopt_evaluation(
    world: &mut World,
    services: &NativeServices,
    owner: &DocumentContext,
    revision: u64,
    serial: u64,
    study: u64,
    result: Result<limo_cad_native_engine::FinishedMotionEvaluation, String>,
) -> Result<Value, String> {
    services.bridge.with_native_document_receipt(&services.engine,owner,|current| {
        if current!=revision { return Err("Motion study changed during playback".into()); }
        let mut b=world.remove_resource::<Browser>().ok_or("Assembly browser closed")?;
        let result=(|| {
            if b.owner.as_ref()!=Some(owner)||b.revision!=revision||!b.enabled||b.studies.serial!=serial||!b.studies.owns_preview(b.tab,study) { return Err("Motion preview was superseded".into()); }
            let s=&mut b.studies;
            match result {
                Ok(finished)=> {
                    services.engine.validate_motion_evaluation(&finished)?;
                    let e=finished.into_report();
                    if !e.sample.solution.solved {return Err("Motion study has an unsolved position".into());}
                    let (_,_,mut view,_)=native_viewport::interface_view_snapshot(world);
                    view.body_poses=e.sample.solution.body_poses.clone().into();
                    view.instance_body_poses=e.sample.solution.instance_body_poses.clone().into();
                    native_viewport::apply_interface_view(world,&owner.document_id,None,Some(view))?;
                    s.time=e.sample.time_seconds;
                    if e.stopped_by_contact.is_some() {s.started=None;}
                    let value=json!({"time_seconds":s.time,"stopped_by_contact":e.stopped_by_contact,"preview":true});
                    s.evaluation=Some(e);Ok(value)
                }
                Err(error)=> {restore(world,s,owner)?;s.error=Some(error.clone());Err(error)}
            }
        })();
        world.insert_resource(b);result
    })
}

fn key<T: serde::Serialize>(value: T) -> String {
    serde_json::to_value(value)
        .unwrap()
        .as_str()
        .unwrap()
        .into()
}
fn options(s: &State, a: &AssemblyDocumentDto, choice: Choice) -> Vec<(String, String)> {
    match choice {
        Choice::Study => a
            .motion_studies
            .iter()
            .map(|v| (v.id.0.to_string(), v.name.clone()))
            .collect(),
        Choice::Joint(_) => a
            .joints
            .iter()
            .filter(|j| !form::coordinates(a, j).is_empty())
            .map(|j| (j.id.0.to_string(), j.name.clone()))
            .collect(),
        Choice::Coordinate(id) => s
            .form
            .as_ref()
            .and_then(|f| f.driver(id).ok())
            .and_then(|d| a.joints.iter().find(|j| j.id == d.record.joint_id))
            .map(|j| {
                form::coordinates(a, j)
                    .into_iter()
                    .map(|(c, label)| (key(c), label.into()))
                    .collect()
            })
            .unwrap_or_default(),
        Choice::Interpolation(..) => ["step", "linear", "smooth"]
            .map(|v| (v.into(), v.into()))
            .into(),
    }
}
fn selected(s: &State, choice: Choice) -> String {
    match choice {
        Choice::Study => s.selected.map(|id| id.to_string()).unwrap_or_default(),
        Choice::Joint(id) => s
            .form
            .as_ref()
            .and_then(|f| f.driver(id).ok())
            .map(|d| d.record.joint_id.0.to_string())
            .unwrap_or_default(),
        Choice::Coordinate(id) => s
            .form
            .as_ref()
            .and_then(|f| f.driver(id).ok())
            .map(|d| key(d.record.coordinate))
            .unwrap_or_default(),
        Choice::Interpolation(id, i) => s
            .form
            .as_ref()
            .and_then(|f| f.driver(id).ok())
            .and_then(|d| d.keys.get(i))
            .map(|k| key(k.interpolation))
            .unwrap_or_default(),
    }
}
pub(super) fn reduce(
    world: &mut World,
    handle: &NativeInterfaceHandle,
    (engine, bridge, owner): (&AppState, &SessionBridgeState, &DocumentContext),
    revision: u64,
    s: &mut State,
    a: &AssemblyDocumentDto,
    (action, input): (&Action, &ControlInput),
) -> Result<Value, String> {
    let activate = super::super::super::is_activation(input);
    if !matches!(
        action,
        Action::Time | Action::Play | Action::Stop | Action::Choice(_)
    ) {
        s.validation = None;
    }
    if let Action::Time = action {
        if let ControlInput::SetValue(v) = input {
            s.started = None;
            let time = form::number(v)?;
            let duration = s
                .form
                .as_ref()
                .ok_or("Create a study")?
                .original
                .duration_seconds;
            if !(0. ..=duration).contains(&time) {
                return Err("Time is outside the study duration".into());
            }
            return evaluate(world, owner, revision, s, time);
        }
        return if activate {
            Ok(json!({"focused":true}))
        } else {
            Err("Set the timeline position".into())
        };
    }
    if let Action::Field(edit) = action {
        match input {
            ControlInput::SetValue(text) => {
                restore(world, s, owner)?;
                s.form
                    .as_mut()
                    .ok_or("Create a study")?
                    .set(*edit, text.clone())?;
                return Ok(json!({"draft":true}));
            }
            ControlInput::Key(key) if key.key == "Enter" => {
                return reduce(
                    world,
                    handle,
                    (engine, bridge, owner),
                    revision,
                    s,
                    a,
                    (&Action::Apply, &ControlInput::Click),
                )
            }
            _ if activate => return Ok(json!({"focused":true})),
            _ => return Err("Edit the study field with text".into()),
        }
    }
    if let Action::PositionName(id) = action {
        match input {
            ControlInput::SetValue(value) => {
                *s.names.get_mut(id).ok_or("Position no longer exists")? = value.clone();
                return Ok(json!({"draft":true}));
            }
            ControlInput::Key(key) if key.key == "Enter" => {
                return reduce(
                    world,
                    handle,
                    (engine, bridge, owner),
                    revision,
                    s,
                    a,
                    (&Action::Rename(*id), &ControlInput::Click),
                )
            }
            _ if activate => return Ok(json!({"focused":true})),
            _ => return Err("Edit the position name with text".into()),
        }
    }
    if let Action::Choice(choice) = action {
        let value = match input {
            ControlInput::SetValue(v) => Some(v.clone()),
            ControlInput::Key(k) if !activate => {
                if k.ctrl || k.alt || k.meta || k.shift {
                    return Err("Unsupported choice key".into());
                }
                let options = options(s, a, *choice);
                let index = options
                    .iter()
                    .position(|(v, _)| *v == selected(s, *choice))
                    .unwrap_or(0);
                let index = match k.key.as_str() {
                    "Home" => 0,
                    "End" => options.len().saturating_sub(1),
                    "ArrowDown" => index.saturating_add(1).min(options.len().saturating_sub(1)),
                    "ArrowUp" => index.saturating_sub(1),
                    _ => return Err("Unsupported choice key".into()),
                };
                Some(options.get(index).ok_or("No available choices")?.0.clone())
            }
            _ if activate => {
                s.choice = if s.choice == Some(*choice) {
                    None
                } else {
                    Some(*choice)
                };
                return Ok(json!({"opened":s.choice.is_some()}));
            }
            _ => return Err("Choose an available option".into()),
        };
        return reduce(
            world,
            handle,
            (engine, bridge, owner),
            revision,
            s,
            a,
            (
                &Action::Select(*choice, value.unwrap()),
                &ControlInput::Click,
            ),
        );
    }
    if !activate {
        return Err("Activate a motion control".into());
    }
    if let Action::Select(choice, value) = action {
        if !options(s, a, *choice).iter().any(|(v, _)| v == value) {
            return Err("Choice no longer available".into());
        }
        restore(world, s, owner)?;
        s.choice = None;
        match *choice {
            Choice::Study => {
                s.selected = Some(value.parse().map_err(|_| "Choose a study")?);
                s.changed(a);
            }
            Choice::Joint(id) => {
                let joint = a
                    .joints
                    .iter()
                    .find(|j| j.id.0.to_string() == *value)
                    .ok_or("Joint missing")?;
                let d = s.form.as_mut().unwrap().driver_mut(id)?;
                d.record.joint_id = joint.id;
                d.record.coordinate = form::coordinates(a, joint)[0].0;
            }
            Choice::Coordinate(id) => {
                s.form.as_mut().unwrap().driver_mut(id)?.record.coordinate =
                    serde_json::from_value(json!(value)).map_err(|e| e.to_string())?
            }
            Choice::Interpolation(id, index) => {
                s.form
                    .as_mut()
                    .unwrap()
                    .driver_mut(id)?
                    .keys
                    .get_mut(index)
                    .ok_or("Keyframe missing")?
                    .interpolation =
                    serde_json::from_value(json!(value)).map_err(|e| e.to_string())?
            }
        }
        return Ok(json!({"selected":value}));
    }
    let request = match *action {
        Action::Capture => {
            let motions = s
                .evaluation
                .as_ref()
                .map(|e| e.sample.joint_motions.clone())
                .unwrap_or_else(|| {
                    a.joints
                        .iter()
                        .map(|j| JointMotionStateDto {
                            joint_id: j.id,
                            angle_offset_deg: j.angle_offset_deg,
                            linear_offset_mm: j.linear_offset_mm,
                            secondary_angle_offset_deg: j.advanced.secondary_angle_offset_deg,
                            tertiary_angle_offset_deg: j.advanced.tertiary_angle_offset_deg,
                            secondary_linear_offset_mm: j.advanced.secondary_linear_offset_mm,
                        })
                        .collect()
                });
            (
                "assembly_create_position",
                json!({"name":format!("Position {}",a.next_position_id),"motions":motions}),
            )
        }
        Action::Rename(id) => {
            let mut p = a
                .positions
                .iter()
                .find(|p| p.id.0 == id)
                .ok_or("Position missing")?
                .clone();
            p.name = s.names.get(&id).ok_or("Position missing")?.trim().into();
            if p.name.is_empty() {
                return Err("Enter a position name".into());
            }
            ("assembly_update_position", json!(p))
        }
        Action::ApplyPosition(id) => ("assembly_apply_position", json!({"position_id":id})),
        Action::DeletePosition(id) => ("assembly_delete_position", json!({"position_id":id})),
        Action::Create => {
            s.selected = Some(a.next_motion_study_id);
            (
                "assembly_create_motion_study",
                json!({"name":format!("Study {}",a.next_motion_study_id),"duration_seconds":5.}),
            )
        }
        Action::Delete => (
            "assembly_delete_motion_study",
            json!({"study_id":s.selected.ok_or("Choose a study")?}),
        ),
        Action::Apply => (
            "assembly_update_motion_study",
            json!(s.form.as_ref().ok_or("Create a study")?.value(a)?),
        ),
        Action::Revert => {
            restore(world, s, owner)?;
            s.changed(a);
            return Ok(json!({"reverted":true}));
        }
        Action::KeyPose(id, index) => {
            let f = s.form.as_ref().ok_or("Choose a study")?;
            if f.value(a)? != f.original {
                return Err("Apply or revert changes before viewing a keyframe".into());
            }
            let d = f.driver(id)?;
            if d.is_motor || !d.record.enabled {
                return Err("Choose an enabled keyframe driver".into());
            }
            let time = form::number(&d.keys.get(index).ok_or("Keyframe missing")?.time)?;
            s.started = None;
            s.next_frame = None;
            return evaluate(world, owner, revision, s, time);
        }
        Action::Play => {
            let f = s.form.as_ref().ok_or("Create a study")?;
            if f.value(a)? != f.original {
                return Err("Apply the study changes before playback".into());
            }
            s.serial = s.serial.wrapping_add(1);
            if s.started.take().is_some() {
                return Ok(json!({"playing":false}));
            }
            if s.time >= f.original.duration_seconds {
                s.time = 0.;
                s.evaluation = None;
            }
            s.started = Some((Instant::now(), s.time));
            s.next_frame = None;
            return Ok(json!({"playing":true}));
        }
        Action::Stop => {
            restore(world, s, owner)?;
            return Ok(json!({"stopped":true}));
        }
        Action::Export => {
            if s.picker.is_some() {
                return Err("The export chooser is already open".into());
            }
            let f = s.form.as_ref().ok_or("Create a study")?;
            let name = format!(
                "{}-motion-path.csv",
                f.original
                    .name
                    .replace(['<', '>', ':', '"', '/', '\\', '|', '?', '*'], "_")
            );
            let (dialog, parent) = super::super::files::parented_dialog(
                world,
                rfd::FileDialog::new()
                    .add_filter("Motion path CSV", &["csv"])
                    .set_file_name(name),
            )?;
            let operation = s.csv_operation.begin()?;
            let (tx, rx) = std::sync::mpsc::channel();
            let wake = handle.clone();
            std::thread::Builder::new()
                .name("cad-motion-path-picker".into())
                .spawn(move || {
                    let _parent = parent;
                    let path = dialog.save_file();
                    let _ = tx.send(path);
                    wake.request_redraw();
                })
                .map_err(|e| e.to_string())?;
            s.picker = Some(Picker {
                operation,
                revision,
                study: f.original.id.0,
                receive: Mutex::new(rx),
            });
            return Ok(json!({"awaiting_input":true}));
        }
        _ => {
            restore(world, s, owner)?;
            let f = s.form.as_mut().ok_or("Create a study")?;
            match *action {
                Action::Loop => f.looped = !f.looped,
                Action::AddDriver => f.add_driver(a)?,
                Action::DeleteDriver(id) => f.drivers.retain(|d| d.record.id.0 != id),
                Action::Enabled(id) => {
                    let d = f.driver_mut(id)?;
                    d.record.enabled = !d.record.enabled;
                }
                Action::Law(id, motor) => f.driver_mut(id)?.is_motor = motor,
                Action::AddKey(id) => {
                    let duration = f.original.duration_seconds;
                    f.driver_mut(id)?.add_key(duration)?;
                }
                Action::DeleteKey(id, index) => {
                    let d = f.driver_mut(id)?;
                    if d.keys.len() <= 1 || index >= d.keys.len() {
                        return Err("Keep at least one keyframe".into());
                    }
                    d.keys.remove(index);
                }
                _ => unreachable!(),
            }
            return Ok(json!({"draft":true}));
        }
    };
    restore(world, s, owner)?;
    mutation(world, engine, bridge, owner, revision, request.0, request.1)
}
fn export_csv(
    services: &NativeServices,
    source: (&DocumentContext, u64),
    study: u64,
    path: &std::path::Path,
    operation: &csv_operation::Lease,
    admission: impl FnOnce() -> Result<(), String>,
    completed: impl FnOnce(&limo_cad_native_engine::FinishedMotionPathExport),
) -> Result<NativeMutationResult, String> {
    let (owner, revision) = source;
    let prepared =
        services
            .bridge
            .with_native_document_receipt(&services.engine, owner, |current| {
                if current != revision {
                    return Err("The study changed while choosing its export path".into());
                }
                admission()?;
                services.engine.prepare_motion_path_export(
                    &json!({"study_id":study,"sample_rate_hz":60,"occurrence_ids":[]}).to_string(),
                )
            })?;
    let finished = prepared.export()?;
    completed(&finished);
    let value = json!({"path":path,"exported":true});
    services
        .bridge
        .with_native_document_receipt(&services.engine, owner, |current| {
            if current != revision {
                return Err("The study changed before its export could be written".into());
            }
            operation.commit(|| {
                services.engine.validate_motion_path_export(&finished)?;
                limo_cad_project_file::write_binary_file_atomic(path, finished.csv().as_bytes())
                    .map_err(|error| error.to_string())?;
                Ok(NativeMutationResult {
                    context: owner.clone(),
                    engine_revision: revision,
                    value,
                })
            })
        })
}

pub(crate) fn tick(
    world: &mut World,
    handle: &NativeInterfaceHandle,
    services: &NativeServices,
    owner: &DocumentContext,
) -> Result<(), String> {
    let Some(mut b) = world.remove_resource::<Browser>() else {
        return Ok(());
    };
    let result = (|| {
        if b.owner.as_ref() != Some(owner) {
            b.studies.cancel_export();
            return Ok(());
        }
        let s = &mut b.studies;
        if !b.enabled || b.tab != Tab::Motion {
            s.cancel_export();
        }
        if let Some(picker) = &s.picker {
            let path = match picker
                .receive
                .lock()
                .map_err(|_| "Export chooser lock poisoned")?
                .try_recv()
            {
                Ok(p) => Some(p),
                Err(std::sync::mpsc::TryRecvError::Empty) => None,
                Err(_) => return Err("Export chooser disconnected".into()),
            };
            if let Some(path) = path {
                let picker = s.picker.take().unwrap();
                if let Some(path) = path {
                    let owner = owner.clone();
                    worker::enqueue_document_io(
                        world,
                        "assembly_export_motion_path_csv".into(),
                        move |services, guard| {
                            export_csv(
                                services,
                                (&owner, picker.revision),
                                picker.study,
                                &path,
                                &picker.operation,
                                || guard.validate(),
                                |_| {},
                            )
                        },
                        |_, _, r| Ok(r?.value),
                    )?;
                    return Ok(());
                }
            }
        }
        let Some((started, base)) = s.started else {
            return Ok(());
        };
        if !b.enabled || b.tab != Tab::Motion {
            return restore(world, s, owner);
        }
        handle.request_redraw();
        if s.next_frame.is_some_and(|next| Instant::now() < next) {
            return Ok(());
        }
        let revision = services
            .bridge
            .native_document_receipt(&services.engine, owner)?
            .revision;
        if revision != b.revision {
            s.started = None;
            return Ok(());
        }
        let f = s.form.as_ref().ok_or("Motion study disappeared")?;
        let duration = f.original.duration_seconds;
        let mut time = base + started.elapsed().as_secs_f64() * f.original.playback_speed;
        if time >= duration {
            if f.original.looped {
                time %= duration;
                s.evaluation = None;
                s.started = Some((Instant::now(), time));
            } else {
                time = duration;
                s.started = None;
            }
        }
        s.next_frame = Some(Instant::now() + Duration::from_millis(32));
        evaluate(world, owner, revision, s, time)?;
        Ok(())
    })();
    world.insert_resource(b);
    result
}
