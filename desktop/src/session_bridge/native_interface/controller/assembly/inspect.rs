//! Exact interference and contact-stop controls for the assembly sidebar.
use super::*;
use limo_cad_sketch::{InterferenceReportDto, SweptCollisionReportDto};
pub(super) mod panel;
#[cfg(test)]
mod tests;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Edit {
    Clearance,
    SampleRate,
    ContactName(u64),
    ContactClearance(u64),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Choice {
    First,
    Second,
    Study,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Action {
    Field(Edit),
    Choice(Choice),
    Select(Choice, String),
    StopFirst,
    Check,
    MeasurePair([(u64, u64); 2]),
    Swept,
    Refine(u64),
    CreateContact,
    ApplyContact(u64),
    Enabled(u64),
    Stop(u64),
    Delete(u64),
}
struct ContactDraft {
    name: String,
    clearance: MeasurementInput,
}
pub(super) struct State {
    report_generation: u64,
    swept_generation: u64,
    clearance: MeasurementInput,
    sample_rate: String,
    first: Option<(u64, u64)>,
    second: Option<(u64, u64)>,
    study: Option<u64>,
    choice: Option<Choice>,
    stop_first: bool,
    contacts: HashMap<u64, ContactDraft>,
    report: Option<InterferenceReportDto>,
    swept: Option<SweptCollisionReportDto>,
    pub(super) review_pair: Option<usize>,
    error: Option<String>,
}
impl Default for State {
    fn default() -> Self {
        Self {
            report_generation: 0,
            swept_generation: 0,
            clearance: MeasurementInput::new(DimensionKind::Length, 0., UnitSystem::Mm),
            sample_rate: "120".into(),
            first: None,
            second: None,
            study: None,
            choice: None,
            stop_first: false,
            contacts: default(),
            report: None,
            swept: None,
            review_pair: None,
            error: None,
        }
    }
}
impl State {
    pub(super) fn sample(&self, generation: u64, target: Sample) -> Result<(u64, f64), String> {
        let report = self
            .swept
            .as_ref()
            .filter(|_| self.swept_generation == generation)
            .ok_or("Run the sweep again to view a sample")?;
        let time = match target {
            Sample::Before => report.previous_sample.map(|sample| sample.time_seconds),
            Sample::First => report.first_flag.map(|sample| sample.time_seconds),
            Sample::Extreme(i) if !self.stop_first => report
                .events
                .get(i)
                .and_then(|event| event.extreme_time_seconds),
            Sample::Extreme(_) => None,
        }
        .ok_or("No sample available at that time")?;
        Ok((self.study.ok_or("Select a motion study")?, time))
    }

    // Same time grid as OCCT, including the clamped final sample. An
    // enabled key is a reason to look again, never evidence of a collision.
    fn missed_key(&self, document: &AssemblyDocumentDto) -> Option<MissedKey> {
        let report = self.swept.as_ref()?;
        if !report.exact || (self.stop_first && !report.events.is_empty()) {
            return None;
        }
        let study = document
            .motion_studies
            .iter()
            .find(|s| Some(s.id.0) == self.study)?;
        let rate = self.sample_rate().ok()?;
        let end = study.duration_seconds;
        if (end * rate).ceil() + 1. != f64::from(report.sample_count) {
            return None;
        }
        let on_grid = |time: f64, hz: f64| ((time * hz).round() - time * hz).abs() < 1e-9;
        let time = study
            .drivers
            .iter()
            .filter(|driver| driver.enabled)
            .filter_map(|driver| match &driver.law {
                limo_cad_sketch::MotionDriverLawDto::Keyframes { keyframes } => Some(keyframes),
                _ => None,
            })
            .flatten()
            .map(|key| key.time_seconds)
            .filter(|&t| t > 0. && t < end && !on_grid(t, rate))
            .min_by(f64::total_cmp)?;
        let index = (time * rate).floor();
        // A multiple keeps the old samples too. Never propose a grid
        // outside the limits of the native swept collision check.
        let finer = (2..=240)
            .map(|n| f64::from(n) * rate)
            .take_while(|hz| *hz <= 240. && (end * hz).ceil() <= 100_000.)
            .find(|&hz| on_grid(time, hz));
        Some(MissedKey {
            time,
            before: index / rate,
            after: ((index + 1.) / rate).min(end),
            finer,
        })
    }

    pub(super) fn sweep<'a>(
        &'a self,
        units: UnitSystem,
        document: &'a AssemblyDocumentDto,
    ) -> Option<Sweep<'a>> {
        let report = self.swept.as_ref().filter(|report| report.exact)?;
        Some(Sweep {
            missed: self.missed_key(document),
            document,
            generation: self.swept_generation,
            report,
            limit: self.clearance(units).ok()?,
            rate: self.sample_rate().ok()?,
            stop_first: self.stop_first,
        })
    }

    pub(super) fn for_pins() -> Self {
        Self {
            clearance: MeasurementInput::new(DimensionKind::Length, 0.4, UnitSystem::Mm),
            ..Self::default()
        }
    }
    pub(super) fn invalidate_report(&mut self) {
        self.report_generation = self.report_generation.wrapping_add(1);
        self.report = None;
        self.error = None;
    }
    pub(super) fn invalidate_swept(&mut self) {
        self.swept_generation = self.swept_generation.wrapping_add(1);
        self.swept = None;
        self.review_pair = None;
        self.error = None;
    }
    pub(super) fn invalidate_reviews(&mut self) {
        self.invalidate_report();
        self.invalidate_swept();
    }
    pub(super) fn changed(&mut self) {
        self.invalidate_reviews();
        self.contacts.clear();
        self.error = None;
    }
    fn clearance(&self, units: UnitSystem) -> Result<f64, String> {
        let value = self.clearance.evaluate(units, &[])?;
        if value < 0. {
            return Err("Clearance cannot be negative".into());
        }
        Ok(value)
    }
    fn sample_rate(&self) -> Result<f64, String> {
        let value = self
            .sample_rate
            .parse::<f64>()
            .map_err(|_| "Enter a sample rate from 1 to 240 Hz")?;
        if !value.is_finite() || !(1. ..=240.).contains(&value) {
            return Err("Sample rate must be from 1 to 240 Hz".into());
        }
        Ok(value)
    }
    fn update(&mut self, a: &AssemblyDocumentDto, units: UnitSystem, placed: &[(u64, u64)]) {
        if self.first.is_none_or(|key| !placed.contains(&key)) {
            self.first = placed.first().copied();
        }
        if self.second.is_none_or(|key| !placed.contains(&key)) {
            self.second = placed.iter().copied().find(|key| Some(*key) != self.first);
        }
        if !a.motion_studies.iter().any(|s| Some(s.id.0) == self.study) {
            let study = a.motion_studies.first().map(|s| s.id.0);
            if self.study != study {
                self.invalidate_swept();
            }
            self.study = study;
        }
        for c in &a.contact_sets {
            self.contacts.entry(c.id.0).or_insert_with(|| ContactDraft {
                name: c.name.clone(),
                clearance: MeasurementInput::new(DimensionKind::Length, c.clearance_mm, units),
            });
        }
    }
}
fn choices(kind: Choice, a: &AssemblyDocumentDto, placed: &[(u64, u64)]) -> Vec<(String, String)> {
    if kind == Choice::Study {
        return a
            .motion_studies
            .iter()
            .map(|s| (s.id.0.to_string(), s.name.clone()))
            .collect();
    }
    placed
        .iter()
        .map(|(o, b)| {
            let name = a
                .component_structure
                .occurrences
                .iter()
                .find(|v| v.id.0 == *o)
                .map(|v| v.name.as_str())
                .unwrap_or("Component");
            (format!("{o}:{b}"), format!("{name} · Body {b} (O{o})"))
        })
        .collect()
}
fn selected(s: &State, choice: Choice) -> String {
    match choice {
        Choice::First => s.first.map(|(o, b)| format!("{o}:{b}")).unwrap_or_default(),
        Choice::Second => s
            .second
            .map(|(o, b)| format!("{o}:{b}"))
            .unwrap_or_default(),
        Choice::Study => s.study.map(|id| id.to_string()).unwrap_or_default(),
    }
}
fn placed(world: &World) -> Vec<(u64, u64)> {
    native_viewport::interface_view(world)
        .2
        .instance_body_poses
        .iter()
        .filter(|p| p.visible)
        .map(|p| (p.occurrence_id.0, p.body_id.0))
        .collect()
}
pub(super) fn reduce(
    world: &mut World,
    (engine, bridge, owner): (&AppState, &SessionBridgeState, &DocumentContext),
    revision: u64,
    state: &mut State,
    a: &AssemblyDocumentDto,
    units: UnitSystem,
    (action, input): (&Action, &ControlInput),
) -> Result<Value, String> {
    let placed = placed(world);
    state.update(a, units, &placed);
    let activate = super::super::super::is_activation(input);
    if let Action::Field(field) = action {
        if let ControlInput::SetValue(value) = input {
            match field {
                Edit::Clearance => {
                    annie_tutor::pins::invalidate(world, owner);
                    state.clearance.set_text(value.clone());
                    state.invalidate_reviews();
                }
                Edit::SampleRate => {
                    state.sample_rate = value.clone();
                    state.invalidate_swept();
                }
                Edit::ContactName(id) => {
                    state
                        .contacts
                        .get_mut(id)
                        .ok_or("Contact no longer exists")?
                        .name = value.clone()
                }
                Edit::ContactClearance(id) => state
                    .contacts
                    .get_mut(id)
                    .ok_or("Contact no longer exists")?
                    .clearance
                    .set_text(value.clone()),
            }
            return Ok(json!({"changed":true}));
        }
        return if activate {
            Ok(json!({"focused":true}))
        } else {
            Err("Edit the contact field with text".into())
        };
    }
    let selected_choice = match (action, input) {
        (Action::Select(kind, value), _) if activate => Some((*kind, value.clone())),
        (Action::Choice(kind), ControlInput::SetValue(value)) => Some((*kind, value.clone())),
        (Action::Choice(kind), ControlInput::Key(key))
            if !activate && !key.ctrl && !key.meta && !key.alt && !key.shift =>
        {
            let options = choices(*kind, a, &placed);
            let current = selected(state, *kind);
            let index = options.iter().position(|(v, _)| *v == current).unwrap_or(0);
            let next = match key.key.as_str() {
                "ArrowDown" => (index + 1).min(options.len().saturating_sub(1)),
                "ArrowUp" => index.saturating_sub(1),
                "Home" => 0,
                "End" => options.len().saturating_sub(1),
                _ => return Err("Unsupported choice key".into()),
            };
            Some((
                *kind,
                options.get(next).ok_or("No available choices")?.0.clone(),
            ))
        }
        _ => None,
    };
    if let Some((kind, value)) = selected_choice {
        if !choices(kind, a, &placed).iter().any(|(v, _)| *v == value) {
            return Err("Choose an available body instance or study".into());
        }
        match kind {
            Choice::Study => {
                state.study = value.parse().ok();
                state.invalidate_swept();
            }
            Choice::First | Choice::Second => {
                let (o, b) = value.split_once(':').ok_or("Choose a placed body")?;
                let key = Some((
                    o.parse().map_err(|_| "Invalid occurrence")?,
                    b.parse().map_err(|_| "Invalid body")?,
                ));
                if kind == Choice::First {
                    state.first = key;
                } else {
                    state.second = key;
                }
            }
        }
        state.choice = None;
        return Ok(json!({"changed":true}));
    }
    if !activate {
        return Err("Activate the inspection control".into());
    }
    let mut request = None;
    match action {
        Action::Choice(kind) => {
            state.choice = if state.choice == Some(*kind) {
                None
            } else {
                Some(*kind)
            }
        }
        Action::StopFirst => {
            state.stop_first = !state.stop_first;
            state.invalidate_swept();
        }
        Action::MeasurePair(pair) => {
            if [state.first, state.second] != pair.map(Some) || pair[0] == pair[1] {
                return Err("Choose two different visible bodies again".into());
            }
            return super::super::measure::inspect_body_pair(
                world, engine, bridge, owner, revision, *pair,
            );
        }
        Action::Check | Action::Swept | Action::Refine(_) => {
            let clearance = state.clearance(units)?;
            let query_owner = owner.clone();
            if matches!(action, Action::Check) {
                let args = json!({"occurrence_ids":[],"clearance_threshold_mm":clearance});
                annie_tutor::pins::invalidate(world, owner);
                state.invalidate_report();
                let generation = state.report_generation;
                return worker::enqueue_interference_review(
                    world,
                    owner.clone(),
                    revision,
                    args,
                    prepare_interference_report,
                    move |world, services, result| {
                        adopt_interference_report(
                            world,
                            services,
                            &query_owner,
                            revision,
                            generation,
                            result,
                        )
                    },
                );
            }
            if let Action::Refine(generation) = action {
                let hz = state
                    .missed_key(a)
                    .filter(|_| *generation == state.swept_generation)
                    .and_then(|key| key.finer)
                    .ok_or("Sweep again before checking a skipped key")?;
                state.sample_rate = hz.to_string();
            }
            let args = json!({"study_id":state.study.ok_or("Create a motion study first")?,"sample_rate_hz":state.sample_rate()?,"clearance_threshold_mm":clearance,"stop_at_first":state.stop_first});
            state.invalidate_swept();
            let generation = state.swept_generation;
            return worker::enqueue_swept_collision_review(
                world,
                owner.clone(),
                revision,
                args,
                prepare_swept_report,
                move |world, services, result| {
                    adopt_swept_report(world, services, &query_owner, revision, generation, result)
                },
            );
        }
        Action::CreateContact => {
            let ca = state.first.ok_or("Choose the first placed body")?;
            let cb = state.second.ok_or("Choose the second placed body")?;
            if ca == cb {
                return Err("Choose two different placed bodies".into());
            }
            request = Some((
                "assembly_create_contact_set",
                json!({"name":format!("Contact {}",a.next_contact_set_id),"occurrence_a":ca.0,"body_a":ca.1,"occurrence_b":cb.0,"body_b":cb.1,"clearance_mm":state.clearance(units)?,"stop_motion":true}),
            ));
        }
        Action::ApplyContact(id) | Action::Enabled(id) | Action::Stop(id) | Action::Delete(id) => {
            let mut contact = a
                .contact_sets
                .iter()
                .find(|c| c.id.0 == *id)
                .cloned()
                .ok_or("Contact no longer exists")?;
            if matches!(action, Action::Delete(_)) {
                request = Some(("assembly_delete_contact_set", json!({"contact_id":id})));
            } else {
                match action {
                    Action::Enabled(_) => contact.enabled = !contact.enabled,
                    Action::Stop(_) => contact.stop_motion = !contact.stop_motion,
                    Action::ApplyContact(_) => {
                        let draft = state.contacts.get(id).ok_or("Contact editor changed")?;
                        contact.name = draft.name.trim().into();
                        contact.clearance_mm = draft.clearance.evaluate(units, &[])?;
                        if contact.name.is_empty() || contact.clearance_mm < 0. {
                            return Err("Enter a name and a nonnegative contact clearance".into());
                        }
                    }
                    _ => unreachable!(),
                }
                request = Some((
                    "assembly_update_contact_set",
                    serde_json::to_value(contact).map_err(|e| e.to_string())?,
                ));
            }
        }
        Action::Field(_) | Action::Select(..) => unreachable!(),
    }
    if let Some((operation, args)) = request {
        mutation(world, engine, bridge, owner, revision, operation, args)
    } else {
        Ok(json!({"changed":true}))
    }
}

type PreparedInterferenceReport = (limo_cad_native_engine::FinishedInterferenceReview, Value);
fn prepare_interference_report(
    finished: limo_cad_native_engine::FinishedInterferenceReview,
) -> Result<PreparedInterferenceReport, String> {
    let value = serde_json::to_value(finished.report()).map_err(|error| error.to_string())?;
    Ok((finished, value))
}
fn adopt_interference_report(
    world: &mut World,
    services: &NativeServices,
    owner: &DocumentContext,
    revision: u64,
    generation: u64,
    result: Result<PreparedInterferenceReport, String>,
) -> Result<Value, String> {
    services
        .bridge
        .with_native_document_receipt(&services.engine, owner, |current| {
            if current != revision {
                return Err("The assembly changed during inspection; run the check again".into());
            }
            let browser = world
                .get_resource::<Browser>()
                .ok_or("Assembly inspector closed")?;
            if browser.owner.as_ref() != Some(owner)
                || browser.revision != revision
                || !browser.enabled
                || browser.tab != Tab::Inspect
                || browser.inspect.report_generation != generation
            {
                return Err("Assembly inspector changed".into());
            }
            let (finished, value) = match result {
                Ok(result) => result,
                Err(error) => {
                    world.resource_mut::<Browser>().inspect.error = Some(error.clone());
                    return Err(error);
                }
            };
            services.engine.validate_interference_review(&finished)?;
            let report = finished.into_report();
            if let Ok(limit) = browser.inspect.clearance(browser.units) {
                annie_tutor::pins::checked(
                    world,
                    workspace::DocumentReceipt {
                        owner: owner.clone(),
                        revision,
                    },
                    &report,
                    limit,
                );
            }
            world.resource_mut::<Browser>().inspect.report = Some(report);
            Ok(value)
        })
}

type PreparedSweptReport = (limo_cad_native_engine::FinishedSweptCollisionReview, Value);
fn prepare_swept_report(
    finished: limo_cad_native_engine::FinishedSweptCollisionReview,
) -> Result<PreparedSweptReport, String> {
    let value = serde_json::to_value(finished.report()).map_err(|error| error.to_string())?;
    Ok((finished, value))
}
fn adopt_swept_report(
    world: &mut World,
    services: &NativeServices,
    owner: &DocumentContext,
    revision: u64,
    generation: u64,
    result: Result<PreparedSweptReport, String>,
) -> Result<Value, String> {
    services
        .bridge
        .with_native_document_receipt(&services.engine, owner, |current| {
            if current != revision {
                return Err("The assembly changed during inspection; run the check again".into());
            }
            let browser = world
                .get_resource::<Browser>()
                .ok_or("Assembly inspector closed")?;
            if browser.owner.as_ref() != Some(owner)
                || browser.revision != revision
                || !browser.enabled
                || browser.tab != Tab::Inspect
                || browser.inspect.swept_generation != generation
            {
                return Err("Assembly inspector changed".into());
            }
            let (finished, value) = match result {
                Ok(result) => result,
                Err(error) => {
                    world.resource_mut::<Browser>().inspect.error = Some(error.clone());
                    return Err(error);
                }
            };
            services.engine.validate_swept_collision_review(&finished)?;
            world.resource_mut::<Browser>().inspect.swept = Some(finished.into_report());
            Ok(value)
        })
}
