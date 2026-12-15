//! A solid-volume comparison. Never infer a density from color, family or infill.
use super::*;
use crate::session_bridge::native_interface::workspace::DocumentReceipt;
use limo_cad_core::{MaterialDetails, PhysicalDimension};
use limo_cad_occt::measurement::{MeasurementRequest, MeasurementTarget};

struct Reference {
    local: bool,
    label: String,
    context: String,
    source: String,
    attribution: String,
    kg_m3: f64,
    origin: String,
}

impl Reference {
    fn grams(&self, volume_mm3: f64) -> f64 {
        solid_grams(volume_mm3, self.kg_m3)
    }
}

fn solid_grams(volume_mm3: f64, kg_m3: f64) -> f64 {
    volume_mm3 * 1e-6 * kg_m3
}

fn difference(grams: f64, limit: f64) -> String {
    if !grams.is_finite() || grams <= 0. {
        return "out of range".to_owned();
    }
    let d = grams - limit;
    if d.abs() <= f64::EPSILON * 4. * grams.max(limit) {
        return "at limit".to_owned();
    }
    let side = if d > 0. { "over" } else { "under" };
    let size = if d.abs() < 0.00001 {
        "<0.00001".to_owned()
    } else if d.abs() < 0.1 {
        format!("{:.5}", d.abs())
    } else {
        quantity(d.abs())
    };
    format!("{size} g {side}")
}

// Capture only the numbers in a revealed comparison on this exact revision.
// Choosing a source here never assigns a material to the body.
#[derive(Clone, Copy)]
pub(crate) struct TrialLimit {
    body: BodyId,
    densities: [f64; 2],
    grams: f64,
}

pub(crate) fn trial_limit(world: &World, receipt: &DocumentReceipt) -> Option<TrialLimit> {
    let state = world.get_resource::<State>()?;
    let key = state.key.as_ref()?;
    let comparison = state.comparison.as_ref()?;
    if !state.visible
        || key.owner != receipt.owner
        || key.revision != receipt.revision
        || selected(world) != Some(key.body)
        || native_viewport::interface_view(world)
            .2
            .selected_occurrence_id
            != comparison.occurrence
    {
        return None;
    }
    comparison.limit_for_edit(BodyId(key.body))
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct MassReading {
    pub limit: f64,
    estimates: [f64; 2],
}

impl MassReading {
    pub(crate) fn margins(self) -> [String; 2] {
        self.estimates.map(|value| difference(value, self.limit))
    }
}

impl TrialLimit {
    pub(crate) fn compare(
        self,
        current: BodyId,
        trial: BodyId,
        before: f64,
        after: f64,
    ) -> (Vec<String>, Option<MassReading>) {
        if current != self.body || trial != self.body {
            return (vec!["Body changed. Compare mass again.".into()], None);
        }
        let estimates = self.densities.map(|density| solid_grams(after, density));
        if !estimates.iter().all(|mass| mass.is_finite() && *mass > 0.) {
            return (
                vec!["Trial mass out of range. Check the density.".into()],
                None,
            );
        }
        let reading = MassReading {
            limit: self.grams,
            estimates,
        };
        let grams = |n: f64| {
            if (0.01..1000.).contains(&n) {
                format!("{n:.3}")
            } else {
                quantity(n)
            }
        };
        let mut lines = vec![format!("Solid · {} g max. Weigh a real print.", self.grams)];
        for ((name, density), to) in ["A", "B"].into_iter().zip(self.densities).zip(estimates) {
            let from = solid_grams(before, density);
            lines.push(format!(
                "{name} · {density} kg/m³   {} → {} g",
                grams(from),
                grams(to)
            ));
            lines.push(format!(
                "{} → {}",
                difference(from, self.grams),
                difference(to, self.grams)
            ));
        }
        (lines, Some(reading))
    }
}

pub(super) struct Comparison {
    pub occurrence: Option<u64>,
    references: Vec<Reference>,
    pair: [usize; 2],
    volume: Option<Result<f64, String>>,
    shown: bool,
    limit: String,
}

fn references(draft: &Draft) -> Vec<Reference> {
    let mut list: Vec<Reference> = Vec::new();
    let mut add = |material: &MaterialDetails, name: &str, local: bool| {
        for property in material.properties.iter().filter(|p| p.name == "Density") {
            let Ok(kg_m3) = material
                .select_property(
                    "Density",
                    Some(&property.context),
                    Some(&property.source_id),
                )
                .and_then(|p| p.value_si(PhysicalDimension::Density))
            else {
                continue;
            };
            if !kg_m3.is_finite()
                || kg_m3 <= 0.
                || list.iter().any(|r| {
                    r.context == property.context
                        && r.source == property.source_id
                        && r.kg_m3 == kg_m3
                })
            {
                continue;
            }
            let Some((index, source)) = material
                .sources
                .iter()
                .enumerate()
                .find(|(_, s)| s.id == property.source_id)
            else {
                continue;
            };
            let label = if local {
                format!(
                    "Draft {} · {}",
                    name.chars().take(18).collect::<String>(),
                    index + 1
                )
            } else {
                name.to_owned()
            };
            let origin = source
                .repository
                .trim_end_matches('/')
                .rsplit('/')
                .next()
                .unwrap_or_default()
                .trim_end_matches(".git");
            list.push(Reference {
                local,
                label,
                origin: origin.to_owned(),
                context: property.context.clone(),
                source: property.source_id.clone(),
                attribution: format!(
                    "{}\n{}\n{}\n{}\nSHA256 {}\n{} · {}\n{}",
                    material.warnings.join("\n"),
                    source.repository,
                    source.path,
                    source.revision,
                    source.sha256,
                    source.author,
                    source.license,
                    source.reference
                ),
                kg_m3,
            });
        }
    };
    if let Some(material) = &draft.value.material {
        add(material, &draft.value.material_name, true);
    }
    for preset in limo_cad_export::material_catalog() {
        if let Some(material) = &preset.material {
            add(material, &preset.material_name, false);
        }
    }
    list
}

pub(super) fn start(world: &mut World, key: Key, generation: u64) -> Result<Value, String> {
    let occurrence = native_viewport::interface_view(world)
        .2
        .selected_occurrence_id;
    let draft = world
        .resource::<State>()
        .draft
        .as_ref()
        .ok_or("Select one solid first")?;
    let references = references(draft);
    if references.len() < 2 {
        return Err("Two sourced densities are required".into());
    }
    // A saved snapshot can contain both an engineering reference and a
    // printing profile. Put both on screen rather than merging the records.
    let second = if references[1].local {
        1
    } else {
        references
            .iter()
            .position(|r| r.context == "Engineering reference: Aluminum 6061-T6")
            .filter(|i| *i != 0)
            .unwrap_or(1)
    };
    // Browser selects the body definition. Like Measure, resolve an
    // unambiguous visible instance for the kernel while retaining the raw
    // selection above as the guard against a later change of pick.
    let view = native_viewport::interface_view(world).2;
    let selections = measure::initial(view, native_viewport::interface_geometry(world).scene);
    let [pick] = selections.as_slice() else {
        return Err("Pick one visible solid in Browser".into());
    };
    if pick.body_id != BodyId(key.body)
        || pick.target != MeasurementTarget::Body
        || !native_viewport::interface_visible_occurrences(world, key.body)
            .contains(&pick.occurrence_id)
    {
        return Err("Pick a single visible occurrence of this body".into());
    }
    let request = MeasurementRequest { selections };
    let pending = worker::enqueue_measurement_review(
        world,
        key.owner.clone(),
        key.revision,
        request,
        move |world, services, result| {
            let current = world.resource::<State>();
            if current.generation != generation
                || !current.visible
                || current.key.as_ref() != Some(&key)
                || selected(world) != Some(key.body)
                || native_viewport::interface_view(world)
                    .2
                    .selected_occurrence_id
                    != occurrence
                || current.comparison.is_none()
            {
                return Ok(json!({"retired":true}));
            }
            let volume = result.and_then(|finished| {
                services.bridge.with_native_document_receipt(
                    &services.engine,
                    &key.owner,
                    |revision| {
                        if revision != key.revision {
                            return Err("The body changed".into());
                        }
                        services.engine.validate_measurement_review(&finished)
                    },
                )?;
                finished
                    .into_report()
                    .selections
                    .first()
                    .and_then(|s| s.volume)
                    .filter(|v| v.is_finite() && *v > 0.)
                    .ok_or_else(|| "No closed solid volume".into())
            });
            let result = volume
                .as_ref()
                .map(|_| json!({"read_only":true,"measured":true}))
                .map_err(Clone::clone);
            if let Some(comparison) = world.resource_mut::<State>().comparison.as_mut() {
                comparison.volume = Some(volume);
            }
            result
        },
    )?;
    world.resource_mut::<State>().comparison = Some(Comparison {
        occurrence,
        references,
        pair: [0, second],
        volume: None,
        shown: false,
        limit: String::new(),
    });
    Ok(pending)
}

impl Comparison {
    pub(super) fn limit_for_edit(&self, body: BodyId) -> Option<TrialLimit> {
        if !self.shown || !matches!(self.volume, Some(Ok(_))) {
            return None;
        }
        Some(TrialLimit {
            body,
            densities: self.pair.map(|i| self.references[i].kg_m3),
            grams: self.limit_grams().ok()??,
        })
    }

    fn limit_grams(&self) -> Result<Option<f64>, &'static str> {
        let input = self.limit.trim();
        if input.is_empty() {
            return Ok(None);
        }
        input
            .parse::<f64>()
            .ok()
            .filter(|g| g.is_finite() && *g > 0.)
            .map(Some)
            .ok_or("Enter positive grams, e.g. 0.43, or clear the limit.")
    }

    // Decide on the source numbers before formatting either estimate. A wheel
    // displayed as 0.43 g can be above a 0.43 g ceiling.
    fn decision(&self) -> String {
        let max = match self.limit_grams() {
            Err(message) => return message.to_owned(),
            Ok(value) => value,
        };
        let [a, b] = self.pair.map(|i| &self.references[i]);
        if !self.shown {
            return if max.is_some() {
                "Which would meet the limit? Predict first."
            } else {
                "Same shape. Which would feel heavier?"
            }
            .into();
        }
        if let (Some(limit), Some(Ok(volume))) = (max, &self.volume) {
            let margin = |entry: &Reference| difference(entry.grams(*volume), limit);
            return format!("A {}    B {}", margin(a), margin(b));
        }
        if a.kg_m3 == b.kg_m3 {
            "Equal density and volume give equal mass."
        } else if a.kg_m3 > b.kg_m3 {
            "A is denser. More grams in the same space."
        } else {
            "B is denser. More grams in the same space."
        }
        .into()
    }

    fn detail(&self, entry: &Reference) -> String {
        let mut detail = format!(
            "{}   {} kg/m³",
            entry.origin.chars().take(15).collect::<String>(),
            entry.kg_m3
        );
        if let (true, Some(Ok(volume))) = (self.shown, &self.volume) {
            let grams = entry.grams(*volume);
            if grams.is_finite() && grams > 0. {
                detail.push_str(&format!("      ≈ {} g", quantity(grams)));
            } else {
                detail.push_str("   Out of range");
            }
        }
        detail
    }

    pub(super) fn record(&self, index: usize) -> Option<String> {
        let entry = &self.references[*self.pair.get(index)?];
        let density = entry.kg_m3;
        let mut text = format!("{}\n{}\n{density} kg/m³\n", entry.label, entry.context);
        if let Some(Ok(volume)) = self.volume {
            text.push_str(&format!("{volume:.5} mm³ × {density} ÷ 1,000,000"));
            if self.shown {
                let mass = entry.grams(volume);
                if mass.is_finite() && mass > 0. {
                    text.push_str(&format!(
                        "\n≈ {} g",
                        if (0.00001..1e6).contains(&mass) {
                            format!("{mass:.6}")
                        } else {
                            quantity(mass)
                        }
                    ));
                }
            } else {
                text.push_str(" gives grams.");
            }
        }
        text.push_str("\nA solid estimate. Check the density of your stock.\n");
        text.push_str(entry.attribution.trim());
        Some(text)
    }

    pub(super) fn caption(&self) -> String {
        let mut summary = match &self.volume {
            Some(Ok(v)) => format!("Solid volume {} mm³.", quantity(*v)),
            Some(Err(reason)) => reason.clone(),
            None => "Reading the solid.".into(),
        };
        for (letter, i) in ["A", "B"].into_iter().zip(self.pair) {
            let r = &self.references[i];
            summary.push_str(&format!(
                "\n{letter} {}. {}. {}. {}",
                r.label,
                r.context,
                self.detail(r),
                r.source
            ));
        }
        summary.push_str(&format!("\n{}", self.decision()));
        summary
    }

    fn options(&self) -> Vec<ChoiceOption> {
        self.references
            .iter()
            .enumerate()
            .map(|(index, r)| ChoiceOption {
                value: index.to_string(),
                label: format!("{} · {} · {} kg/m³", r.label, r.origin, r.kg_m3),
                disabled: false,
            })
            .collect()
    }

    pub(super) fn change(
        &mut self,
        command: &Command,
        input: &ControlInput,
    ) -> Result<Value, String> {
        match command {
            Command::Limit => {
                if let ControlInput::SetValue(value) = input {
                    self.limit.clone_from(value);
                    self.shown = false;
                } else if matches!(input,ControlInput::Key(k) if k==&KeyChord::plain("Enter"))
                    && matches!(self.volume, Some(Ok(_)))
                    && self.limit_grams().is_ok()
                {
                    self.shown = true;
                }
            }
            Command::Reference(index) if *index < 2 => {
                let slot = self.pair[*index];
                let next = workbench::cam::choose(&self.options(), &slot.to_string(), input)
                    .map_err(|_| "Choose a density with the arrow keys")?;
                self.pair[*index] = next.parse().map_err(|_| "Unknown density source")?;
                self.shown = false;
            }
            Command::Reveal
                if super::super::super::is_activation(input)
                    && matches!(self.volume, Some(Ok(_)))
                    && self.limit_grams().is_ok() =>
            {
                self.shown = !self.shown;
            }
            _ => return Err("Return to appearance to edit this body".into()),
        }
        Ok(json!({"handled":true,"read_only":true}))
    }
}

fn quantity(value: f64) -> String {
    if value == 0. {
        return "0".into();
    }
    if !(0.01..1e6).contains(&value) {
        format!("{value:.2e}")
    } else {
        format!("{value:.2}")
    }
}

pub(super) fn paint(
    world: &mut World,
    camera: Entity,
    state: &mut State,
    [x, y, w, h]: [f32; 4],
) -> Result<(), String> {
    let comparison = state.comparison.as_ref().unwrap();
    let widgets = &mut state.widgets;
    let ready = matches!(comparison.volume, Some(Ok(_))) && comparison.limit_grams().is_ok();
    let button = |world: &mut World,
                  widgets: &mut Widgets,
                  label: &str,
                  caption: &str,
                  command: Command,
                  bounds: Node|
     -> Result<(), String> {
        let mut control = InterfaceControl::button("body/appearance", label);
        control.disabled = worker::busy(world) || (command == Command::Reveal && !ready);
        if let Command::Reference(index) = command {
            control.role = "combobox".into();
            control.owned_keys = [
                "ArrowUp",
                "ArrowDown",
                "ArrowLeft",
                "ArrowRight",
                "Home",
                "End",
            ]
            .map(KeyChord::plain)
            .into();
            control.field = ControlField::Choice {
                value: comparison.pair[index].to_string(),
                options: comparison.options(),
            };
        }
        let mut bounds = bounds;
        bounds.border = UiRect::all(px(1.));
        bounds.border_radius = BorderRadius::all(px(4.));
        widgets.button(
            world,
            camera,
            label,
            control,
            Some(caption),
            NativeCommand::BodyAppearance(state.generation, command),
            bounds,
            None,
            47,
        )?;
        Ok(())
    };
    let row = |top, height| rect(x + 12., y + top, w - 24., height);
    let volume = match &comparison.volume {
        None => "Reading the solid…".into(),
        Some(Err(_)) => "No volume. Go back and pick a solid.".into(),
        Some(Ok(v)) => format!("Solid volume  {} mm³", quantity(*v)),
    };
    widgets.text(
        world,
        camera,
        "mass-volume",
        row(35., 17.),
        &volume,
        11.,
        47,
    );
    for (i, slot) in comparison.pair.iter().enumerate() {
        let entry = &comparison.references[*slot];
        let top = 55. + i as f32 * 48.;
        let (letter, label) = if i == 0 {
            ("A", "First density source")
        } else {
            ("B", "Second density source")
        };
        button(
            world,
            widgets,
            label,
            &format!("{letter}   {}", entry.label),
            Command::Reference(i),
            rect(x + 12., y + top, w - 76., 26.),
        )?;
        button(
            world,
            widgets,
            &format!("Inspect density {letter}"),
            "Data",
            Command::Read(i),
            rect(x + w - 60., y + top, 48., 26.),
        )?;
        let detail = comparison.detail(entry);
        widgets.text(
            world,
            camera,
            &format!("density-{i}"),
            row(top + 27., 18.),
            &detail,
            12.,
            47,
        );
    }
    widgets.text(
        world,
        camera,
        "limit-caption",
        rect(x + 12., y + 159., 102., 18.),
        "Limit (g) · optional",
        10.5,
        47,
    );
    let mut limit = InterfaceControl::button("body/appearance", "Mass limit in grams");
    limit.disabled = worker::busy(world);
    limit.owned_keys = vec![KeyChord::plain("Enter"), KeyChord::plain("Escape")];
    limit.field = ControlField::Text {
        value: comparison.limit.clone(),
        read_only: false,
        selection: None,
    };
    let mut bounds = rect(x + 116., y + 153., w - 128., 26.);
    bounds.border = UiRect::all(px(1.));
    bounds.border_radius = BorderRadius::all(px(4.));
    widgets.button(
        world,
        camera,
        "mass-limit",
        limit,
        None,
        NativeCommand::BodyAppearance(state.generation, Command::Limit),
        bounds,
        None,
        47,
    )?;
    widgets.text(
        world,
        camera,
        "mass-reason",
        row(183., 27.),
        &comparison.decision(),
        10.5,
        47,
    );
    widgets.text(
        world,
        camera,
        "mass-scope",
        row(212., 30.),
        if comparison.shown && !comparison.limit.trim().is_empty() {
            "History → edit a step → Try rebuild. Solid mass only."
        } else {
            "Solid only. Use arrows on A or B. Walls and infill change a print."
        },
        10.,
        47,
    );
    let with_limit = comparison.shown && matches!(comparison.limit_grams(), Ok(Some(_)));
    let back_width = if with_limit {
        (w - 32.) * 0.25
    } else {
        (w - 28.) / 2.
    };
    let mut next = x + 16. + back_width;
    let show = if comparison.shown {
        "Hide masses"
    } else {
        "Show masses"
    };
    button(
        world,
        widgets,
        "Back to appearance",
        "Back",
        Command::Return,
        rect(x + 12., y + h - 36., back_width, 27.),
    )?;
    if with_limit {
        let trace_width = (w - 32.) * 0.33;
        button(
            world,
            widgets,
            "Explore an edit in Design History",
            "History",
            Command::History,
            rect(next, y + h - 36., trace_width, 27.),
        )?;
        next += trace_width + 4.;
    }
    button(
        world,
        widgets,
        show,
        show,
        Command::Reveal,
        rect(next, y + h - 36., x + w - 12. - next, 27.),
    )
}
