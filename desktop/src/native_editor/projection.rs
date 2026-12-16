//! Owner/revision-scoped selection of associative sketch references. Geometry
//! and history belong to the shared engine; this picker stores only choices.
use super::*;
use crate::native_viewport::localization;
use crate::session_bridge::native_interface::controller::chrome::{rect, Widgets};
use limo_cad_sketch::projection::SketchCurveRef;
use serde::Deserialize;

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Command {
    Open,
    Close,
    Fold {
        generation: u64,
        folded: bool,
    },
    Tab {
        generation: u64,
        existing: bool,
    },
    Page {
        generation: u64,
        start: usize,
    },
    Select {
        generation: u64,
        source: SketchCurveRef,
    },
    Confirm {
        generation: u64,
        source: Option<SketchCurveRef>,
    },
    Review {
        generation: u64,
        id: u32,
    },
    TrySlide {
        generation: u64,
        id: u32,
        quarter: Option<u8>,
    },
    Remove {
        generation: u64,
        id: u32,
    },
}

#[derive(Clone, Deserialize)]
struct Source {
    source: SketchCurveRef,
    sketch: String,
    kind: String,
    entity: u64,
}

#[derive(Clone, Deserialize)]
struct Reference {
    id: u32,
    source: SketchCurveRef,
    error: Option<String>,
    constrained: bool,
    sketch: Option<String>,
    constraint_count: usize,
    first_use: Option<Usage>,
}

#[derive(Clone, Deserialize)]
struct Usage {
    relation: String,
    entity: u64,
    position: Option<[f64; 2]>,
    end_distances_mm: Option<[f64; 2]>,
    aligned_with_fixed: Option<Alignment>,
}

impl Reference {
    fn can_slide_test(&self) -> bool {
        self.error.is_none()
            && self
                .first_use
                .as_ref()
                .is_some_and(|usage| usage.end_distances_mm.is_some())
    }
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
pub(crate) struct Slide {
    pub quarter: u8,
    pub target: [f64; 2],
    pub ends: [f64; 2],
    pub reached: bool,
    pub already: bool,
    pub others: usize,
    pub grid: Option<[f64; 2]>,
}

#[derive(Clone, Deserialize)]
struct Alignment {
    point: u64,
    coordinate: String,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct LinkQuestion {
    generation: u64,
    pub id: u32,
    pub count: usize,
    pub reading: LinkReading,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum LinkReading {
    Unavailable,
    Profile,
    Dimension,
    Contact {
        point: u64,
        midpoint: bool,
        ends: Option<[f64; 2]>,
        fixed: Option<(u64, bool)>,
        trial: Option<Slide>,
    },
}

pub(crate) fn question(
    world: &World,
    owner: &DocumentContext,
    revision: u64,
) -> Option<LinkQuestion> {
    let editor = world.get_resource::<Editor>()?;
    let stamp = editor.stamp.as_ref()?;
    if &stamp.owner != owner || stamp.revision != revision || stamp.sketch.is_none() {
        return None;
    }
    let picker = editor.projection.as_ref()?;
    let item = picker.reviewed()?;
    let reading = match &item.first_use {
        _ if item.error.is_some() => LinkReading::Unavailable,
        Some(usage) if matches!(usage.relation.as_str(), "on_edge" | "midpoint") => {
            LinkReading::Contact {
                point: usage.entity,
                midpoint: usage.relation == "midpoint",
                ends: usage.end_distances_mm,
                trial: picker.trial,
                fixed: usage
                    .aligned_with_fixed
                    .as_ref()
                    .map(|a| (a.point, a.coordinate == "y")),
            }
        }
        Some(_) => LinkReading::Dimension,
        None => LinkReading::Profile,
    };
    Some(LinkQuestion {
        generation: picker.generation,
        id: item.id,
        count: item.constraint_count,
        reading,
    })
}

pub(super) struct Picker {
    generation: u64,
    sources: Vec<Source>,
    references: Vec<Reference>,
    folded: bool,
    existing: bool,
    start: usize,
    selected: Option<SketchCurveRef>,
    line: Option<(SketchPoint, SketchPoint)>,
    trying: bool,
    trial: Option<Slide>,
}

impl Picker {
    fn reviewed(&self) -> Option<&Reference> {
        let selected = self.selected.filter(|_| self.existing)?;
        self.references.iter().find(|r| r.source == selected)
    }
    fn reset_choice(&mut self) {
        self.selected = None;
        self.line = None;
        self.trying = false;
        self.trial = None;
    }
}

fn query(engine: &AppState, method: &str) -> Result<Value, String> {
    crate::session_bridge::parse_engine_envelope(engine.engine_call(method, ""))
}

pub(super) fn execute(
    world: &mut World,
    engine: &AppState,
    bridge: &SessionBridgeState,
    owner: &DocumentContext,
    editor: &mut Editor,
    command: Command,
    validate: impl FnOnce() -> Result<(), String>,
) -> Result<Value, String> {
    let expected = editor
        .stamp
        .as_ref()
        .filter(|stamp| stamp.sketch.is_some())
        .ok_or("Start or edit a sketch before projecting curves")?
        .clone();
    bridge.with_native_document_receipt(engine, owner, |revision| {
        validate()?;
        if revision != expected.revision {
            return Err("The sketch changed; reopen Project".into());
        }
        Ok(())
    })?;
    if command == Command::Close {
        clear_preview(world, engine, bridge, owner)?;
        editor.projection = None;
        return Ok(json!({"closed":true}));
    }
    if command == Command::Open {
        let (sources, references) =
            bridge.with_native_document_receipt(engine, owner, |revision| {
                if revision != expected.revision {
                    return Err("The sketch changed; reopen Project".into());
                }
                let sources = query(engine, "sketch_projection_sources")?;
                let references = query(engine, "sketch_projections")?;
                Ok((
                    serde_json::from_value::<Vec<Source>>(sources["sources"].clone())
                        .map_err(|e| e.to_string())?,
                    serde_json::from_value::<Vec<Reference>>(references["projections"].clone())
                        .map_err(|e| e.to_string())?,
                ))
            })?;
        editor.form_serial = editor
            .form_serial
            .checked_add(1)
            .ok_or("Editor generation exhausted")?;
        editor.draft.select(None);
        editor.interaction = Default::default();
        editor.error.clear();
        editor.press = None;
        clear_preview(world, engine, bridge, owner)?;
        editor.projection = Some(Picker {
            generation: editor.form_serial,
            sources,
            references,
            folded: false,
            existing: false,
            start: 0,
            selected: None,
            line: None,
            trying: false,
            trial: None,
        });
        return Ok(json!({"projection_picker":true}));
    }
    let picker = editor
        .projection
        .as_mut()
        .ok_or("Reopen Project to select a source")?;
    let generation = match command {
        Command::Fold { generation, .. }
        | Command::Tab { generation, .. }
        | Command::Page { generation, .. }
        | Command::Select { generation, .. }
        | Command::Confirm { generation, .. }
        | Command::TrySlide { generation, .. }
        | Command::Review { generation, .. }
        | Command::Remove { generation, .. } => generation,
        _ => unreachable!(),
    };
    if picker.generation != generation {
        return Err("The projection picker changed; reopen it".into());
    }
    match command {
        Command::Fold { folded, .. } => picker.folded = folded,
        _ if picker.folded => return Err("Return to the Project list first".into()),
        Command::Tab { existing, .. } => {
            clear_preview(world, engine, bridge, owner)?;
            picker.existing = existing;
            picker.start = 0;
            picker.reset_choice();
        }
        Command::Page { start, .. } => {
            let count = if picker.existing {
                picker.references.len()
            } else {
                picker.sources.len()
            };
            if start >= count && start != 0 {
                return Err("Projection page no longer exists".into());
            }
            picker.start = start;
            picker.reset_choice();
            clear_preview(world, engine, bridge, owner)?;
        }
        Command::Select { source, .. } => {
            if picker.existing
                || !picker.sources.iter().any(|item| item.source == source)
                || picker
                    .references
                    .iter()
                    .any(|reference| reference.source == source)
            {
                return Err("Projection source is no longer available".into());
            }
            picker.reset_choice();
            clear_preview(world, engine, bridge, owner)?;
            let (preview, line) = bridge
                .with_native_document_receipt(engine, owner, |revision| {
                    if revision != expected.revision {
                        return Err("The sketch changed; reopen Project".into());
                    }
                    let value = crate::session_bridge::parse_engine_envelope(engine.engine_call(
                        "sketch_projection_preview",
                        &serde_json::to_string(&source).map_err(|error| error.to_string())?,
                    ))?;
                    let edge: limo_cad_sketch::ProjectedEdgeDto =
                        serde_json::from_value(value).map_err(|error| error.to_string())?;
                    let preview = preview_layer(
                        expected.basis.ok_or("Projection target has no plane")?,
                        &edge,
                    )?;
                    Ok((preview, edge.straight_line()))
                })
                .map_err(|_| localization::translate(world, "projection.unavailable").to_owned())?;
            bridge.with_native_document_receipt(engine, owner, |revision| {
                if revision != expected.revision {
                    return Err("The sketch changed; reopen Project".into());
                }
                native_viewport::apply_interface_preview(world, &owner.document_id, preview)
            })?;
            picker.selected = Some(source);
            if picker
                .sources
                .iter()
                .any(|s| s.source == source && s.kind == "line")
            {
                picker.line = line;
            }
        }
        Command::Confirm { source, .. } => {
            if source != picker.selected {
                return Err("The projection selection changed; confirm the current preview".into());
            }
            let source = picker
                .selected
                .filter(|_| !picker.existing)
                .ok_or("Select a source to preview first")?;
            return queue_mutation(
                world,
                expected,
                "sketch_project",
                json!({"sources":[source]}),
                Completion::Projection,
            );
        }
        Command::Review { id, .. } | Command::TrySlide { id, .. } => {
            let reference = picker
                .references
                .iter()
                .find(|r| picker.existing && r.id == id)
                .ok_or("Choose a current projection under References")?;
            let trying = matches!(command, Command::TrySlide { .. });
            if trying && (!reference.can_slide_test() || picker.selected != Some(reference.source))
            {
                return Err("Review the point on a straight edge first".into());
            }
            let trial = bridge.with_native_document_receipt(engine, owner, |revision| {
                if revision != expected.revision {
                    return Err("The sketch changed; reopen Project".into());
                }
                let trial = if let Command::TrySlide {
                    quarter: Some(q), ..
                } = command
                {
                    if !picker.trying {
                        return Err("Open the slide preview first".into());
                    }
                    let value = crate::session_bridge::parse_engine_envelope(
                        engine.engine_call("sketch_projection_slide", &json!([id, q]).to_string()),
                    )?;
                    Some(serde_json::from_value::<Slide>(value).map_err(|e| e.to_string())?)
                } else {
                    None
                };
                let mut preview = ViewportPreview::default();
                if let (Some(basis), Some(position)) = (
                    expected.basis,
                    reference.first_use.as_ref().and_then(|u| u.position),
                ) {
                    let center = basis.to_3d(position).map(|v| v as f32);
                    let (_, camera, _, size) = native_viewport::interface_view(world);
                    let distance =
                        Vec3::from_array(camera.position).distance(Vec3::from_array(center));
                    let radius =
                        (distance * (camera.vertical_fov_degrees.to_radians() * 0.5).tan() * 16.
                            / size[1].max(1.))
                        .max(0.01);
                    let mut mark = |point: [f32; 3], hollow| {
                        if point.iter().all(|v| v.is_finite()) && radius.is_finite() {
                            preview.points.push(native_viewport::ViewportPointLayer {
                                color: [1.; 4],
                                color_role: if hollow {
                                    native_viewport::ViewportColorRole::SketchPreview
                                } else {
                                    native_viewport::ViewportColorRole::SketchDimension
                                },
                                radius: if hollow { radius } else { radius * 0.63 },
                                hollow,
                                positions: point.to_vec().into(),
                            });
                        }
                    };
                    mark(center, true);
                    if let Some(t) = trial {
                        mark(basis.to_3d(t.target).map(|v| v as f32), false);
                    }
                }
                native_viewport::apply_interface_preview(world, &owner.document_id, preview)?;
                Ok(trial)
            })?;
            picker.selected = Some(reference.source);
            picker.trying = trying;
            picker.trial = trial;
        }
        Command::Remove { id, .. } => {
            if picker
                .reviewed()
                .is_none_or(|r| r.id != id || r.constrained)
            {
                return Err("Review the selected projection and its constraints first".into());
            }
            return queue_mutation(
                world,
                expected,
                "sketch_projection_remove",
                json!({"id":id}),
                Completion::Projection,
            );
        }
        _ => unreachable!(),
    }
    Ok(json!({"projection_picker":true}))
}

pub(crate) fn reading(value: f64) -> String {
    let text = if value != 0. && !(0.001..1e5).contains(&value.abs()) {
        format!("{value:.3e}")
    } else {
        crate::session_bridge::native_interface::feature::trial_number(value)
    };
    if text
        .parse::<f64>()
        .is_ok_and(|visible| (visible - value).abs() > 8. * f64::EPSILON * value.abs().max(1.))
    {
        format!("≈{text}")
    } else {
        text
    }
}

fn preview_layer(
    basis: PlaneBasis,
    edge: &limo_cad_sketch::ProjectedEdgeDto,
) -> Result<ViewportPreview, String> {
    if !(2..=1000).contains(&edge.points.len()) {
        return Err("Projection preview exceeds its geometry budget".into());
    }
    let segments: Vec<_> = edge
        .points
        .windows(2)
        .flat_map(|pair| pair.iter())
        .flat_map(|point| basis.to_3d([point.x, point.y]).map(|value| value as f32))
        .collect();
    if segments.iter().any(|value| !value.is_finite()) {
        return Err("Projection preview is outside the renderer range".into());
    }
    Ok(ViewportPreview {
        lines: vec![native_viewport::ViewportLineLayer {
            segments: segments.into(),
            width: 3.,
            color: [1.; 4],
            color_role: native_viewport::ViewportColorRole::SketchPreview,
            ..default()
        }],
        ..default()
    })
}

#[derive(Resource, Default)]
struct Panel {
    widgets: Widgets,
}

pub(super) fn synchronize(
    world: &mut World,
    camera: Entity,
    editor: &Editor,
    canvas: InterfaceRect,
) -> Result<(), String> {
    let mut panel = world.remove_resource::<Panel>().unwrap_or_default();
    panel.widgets.begin();
    let result = (|| {
        let Some(picker) = editor.projection.as_ref() else {
            return Ok(());
        };
        let locale = localization::locale(world);
        let tr = |key| crate::app_preferences::locale::translate(locale, key).to_owned();
        let title = tr("projection.title");
        let reviewed = picker.reviewed();
        let n = reading;
        let instruction = if let Some(item) = reviewed {
            let note = tr(if item.constrained {
                "projection.constrained"
            } else if item
                .error
                .as_deref()
                .is_some_and(|message| message.ends_with("MissingSource"))
            {
                "projection.lost"
            } else if item.error.is_some() {
                "projection.unavailable"
            } else {
                "projection.linked"
            });
            let source = item
                .sketch
                .as_deref()
                .filter(|s| !s.trim().is_empty())
                .map(|s| {
                    let mut name = s.split_whitespace().collect::<Vec<_>>().join(" ");
                    if let Some((end, _)) = name.char_indices().nth(18) {
                        name.truncate(end);
                        name.push('…');
                    }
                    name
                })
                .unwrap_or_else(|| tr("projection.source"));
            let origin = format!(
                "{source} · {}:{}",
                item.source.feature.0, item.source.entity.0
            );
            if let Some(usage) = &item.first_use {
                let kind = tr(match usage.relation.as_str() {
                    "midpoint" => "projection.midpoint",
                    "on_edge" => "projection.onEdge",
                    "distance" => "projection.distance",
                    "angle" => "projection.angle",
                    _ => "projection.relation",
                });
                let xy = usage
                    .position
                    .map(|[x, y]| format!(" · ({}, {}) mm", n(x), n(y)))
                    .unwrap_or_default();
                let reason = if item.error.is_some() {
                    tr("projection.brokenInUse")
                } else if let Some(a) = &usage.aligned_with_fixed {
                    tr("projection.held")
                        .replace("{point}", &a.point.to_string())
                        .replace("{axis}", &a.coordinate.to_ascii_uppercase())
                } else {
                    tr("projection.inUse")
                };
                let reason = reason.replace("{count}", &item.constraint_count.to_string());
                let ends = usage
                    .end_distances_mm
                    .map(|[a, b]| {
                        format!("\n{} · {} mm / {} mm", tr("projection.ends"), n(a), n(b))
                    })
                    .unwrap_or_default();
                format!("{origin}\n{kind} #{}{xy}{ends}\n{reason}", usage.entity)
            } else {
                format!("{origin}\n{note}")
            }
        } else if picker.existing {
            tr("projection.reviewHint")
        } else if let Some((a, b)) = picker.line {
            let length = (b - a).length();
            let ends = format!("({}, {}) → ({}, {})", n(a.x), n(a.y), n(b.x), n(b.y));
            format!(
                "{} · {} mm\n{ends}\n{}",
                tr("projection.sketchXY"),
                n(length),
                tr("projection.checkEnds")
            )
        } else {
            tr("projection.instruction")
        };
        let add = tr("projection.add");
        let references = tr("projection.references");
        let close = tr("projection.close");
        let confirm = tr("projection.confirm");
        let previous = tr("projection.previous");
        let next = tr("projection.next");
        let empty = tr(if picker.existing {
            "projection.noReferences"
        } else {
            "projection.noSources"
        });
        let missing = tr("projection.missing");
        let review = tr("projection.review");
        let remove = tr("projection.remove");
        let kinds = [
            ("line", tr("projection.line")),
            ("arc", tr("projection.arc")),
            ("circle", tr("projection.circle")),
            ("spline", tr("projection.spline")),
        ];
        let width = (canvas.width as f32 - 8.).clamp(220., 320.);
        let height = if picker.folded {
            38.
        } else {
            (canvas.height as f32 - 8.).clamp(236., 372.)
        };
        let help = tr("projection.help");
        let fold = tr(if picker.folded && picker.trying {
            "projection.slide"
        } else if picker.folded {
            "projection.back"
        } else {
            "projection.peek"
        });
        let left = (canvas.x + canvas.width) as f32 - width - 4.;
        let top = canvas.y as f32 + 4.;
        let theme = crate::native_viewport::ui::theme(world);
        panel.widgets.panel(
            world,
            camera,
            "body",
            rect(left, top, width, height),
            theme.panel.with_alpha(1.),
            40,
        );
        let generation = picker.generation;
        panel.widgets.button(
            world,
            camera,
            "fold",
            InterfaceControl::button("sketch/projection", &fold),
            None,
            NativeCommand::Sketch(EditorCommand::Projection(Command::Fold {
                generation,
                folded: !picker.folded,
            })),
            rect(left + width * 0.48, top + 5., width * 0.52 - 8., 26.),
            None,
            41,
        )?;
        if picker.folded {
            panel.widgets.button(
                world,
                camera,
                "close",
                InterfaceControl::button("sketch/projection", &close),
                None,
                NativeCommand::Sketch(EditorCommand::Projection(Command::Close)),
                rect(left + 8., top + 5., width * 0.48 - 12., 26.),
                None,
                41,
            )?;
            return Ok(());
        }
        let guide = match reviewed {
            Some(r) if r.constrained && r.error.is_none() => {
                if r.first_use
                    .as_ref()
                    .is_some_and(|usage| usage.aligned_with_fixed.is_some())
                {
                    "fixed_partner"
                } else {
                    "projection_use"
                }
            }
            _ => "history_projection",
        };
        panel.widgets.button(
            world,
            camera,
            "projection-help",
            InterfaceControl::button("sketch/projection", &help),
            Some("?"),
            crate::session_bridge::native_interface::controller::files::edit_help(guide),
            rect(left + width * 0.48 - 32., top + 5., 28., 26.),
            None,
            41,
        )?;
        panel.widgets.text(
            world,
            camera,
            "title",
            rect(left + 8., top + 6., width * 0.48 - 40., 24.),
            &title,
            13.,
            41,
        );
        panel.widgets.text(
            world,
            camera,
            "instruction",
            rect(left + 10., top + 32., width - 20., 64.),
            &instruction,
            11.,
            41,
        );
        if let Some(item) = reviewed.filter(|_| picker.trying) {
            let span = (width - 16.) / 3.;
            for quarter in 1..=3_u8 {
                let label =
                    tr("projection.tryAt").replace("{percent}", &(quarter * 25).to_string());
                let mut control = InterfaceControl::button("sketch/projection", &label);
                control.selected = Some(picker.trial.is_some_and(|t| t.quarter == quarter));
                panel.widgets.button(
                    world,
                    camera,
                    &format!("slide-{quarter}"),
                    control,
                    Some(&format!("{}%", quarter * 25)),
                    NativeCommand::Sketch(EditorCommand::Projection(Command::TrySlide {
                        generation,
                        id: item.id,
                        quarter: Some(quarter),
                    })),
                    rect(
                        left + 10. + f32::from(quarter - 1) * span,
                        top + 98.,
                        span - 4.,
                        26.,
                    ),
                    None,
                    41,
                )?;
            }
            let result = if let Some(t) = picker.trial {
                let status = tr(if !t.reached {
                    "projection.blocked"
                } else if t.already {
                    "projection.already"
                } else {
                    "projection.reached"
                })
                .replace("{count}", &t.others.to_string());
                let [x, y] = t.target;
                let [a, b] = t.ends;
                let snap = t
                    .grid
                    .map(|[gx, gy]| {
                        format!("\n{} · ({}, {}) mm", tr("projection.snap"), n(gx), n(gy))
                    })
                    .unwrap_or_default();
                format!(
                    "{status}\n{} · ({}, {}) mm\n{} · {} mm / {} mm{snap}\n{}",
                    tr("projection.target"),
                    n(x),
                    n(y),
                    tr("projection.ends"),
                    n(a),
                    n(b),
                    tr("projection.unchanged")
                )
            } else {
                tr("projection.predict")
            };
            panel.widgets.text(
                world,
                camera,
                "trial-result",
                rect(left + 10., top + 130., width - 20., height - 168.),
                &result,
                11.,
                41,
            );
        } else {
            for (key, label, existing, x) in [
                ("add", &add, false, left + 10.),
                ("references", &references, true, left + width / 2.),
            ] {
                let mut control = InterfaceControl::button("sketch/projection", label);
                control.selected = Some(picker.existing == existing);
                panel.widgets.button(
                    world,
                    camera,
                    key,
                    control,
                    None,
                    NativeCommand::Sketch(EditorCommand::Projection(Command::Tab {
                        generation,
                        existing,
                    })),
                    rect(x, top + 98., width / 2. - 12., 26.),
                    None,
                    41,
                )?;
            }
            let count = if picker.existing {
                picker.references.len()
            } else {
                picker.sources.len()
            };
            let per_page = ((height - 204.) / 28.).floor().max(1.) as usize;
            if count == 0 {
                panel.widgets.text(
                    world,
                    camera,
                    "empty",
                    rect(left + 10., top + 128., width - 20., height - 204.),
                    &empty,
                    11.,
                    41,
                );
            }
            for (row, index) in (picker.start..count).take(per_page).enumerate() {
                let (caption, command, disabled) = if picker.existing {
                    let item = &picker.references[index];
                    let caption = if item
                        .error
                        .as_deref()
                        .is_some_and(|e| e.ends_with("MissingSource"))
                    {
                        format!("{review} {} · {missing}", item.id)
                    } else {
                        format!(
                            "{review} {} · {}:{}",
                            item.id, item.source.feature.0, item.source.entity.0
                        )
                    };
                    (
                        caption,
                        Command::Review {
                            generation,
                            id: item.id,
                        },
                        false,
                    )
                } else {
                    let item = &picker.sources[index];
                    let kind = kinds
                        .iter()
                        .find(|(kind, _)| *kind == item.kind)
                        .map_or(item.kind.as_str(), |(_, label)| label.as_str());
                    (
                        format!(
                            "{}:{} · {kind} · {}",
                            item.source.feature.0, item.entity, item.sketch
                        ),
                        Command::Select {
                            generation,
                            source: item.source,
                        },
                        picker
                            .references
                            .iter()
                            .any(|reference| reference.source == item.source),
                    )
                };
                let mut control = InterfaceControl::button("sketch/projection", &caption);
                control.selected = match &command {
                    Command::Select { source, .. } => Some(picker.selected == Some(*source)),
                    Command::Review { id, .. } => Some(reviewed.is_some_and(|r| r.id == *id)),
                    _ => None,
                };
                control.disabled = disabled;
                panel.widgets.button(
                    world,
                    camera,
                    &format!("row-{row}"),
                    control,
                    None,
                    NativeCommand::Sketch(EditorCommand::Projection(command)),
                    rect(left + 10., top + 128. + row as f32 * 28., width - 20., 26.),
                    None,
                    41,
                )?;
            }
            for (key, label, start, disabled, x) in [
                (
                    "previous",
                    previous,
                    picker.start.saturating_sub(per_page),
                    picker.start == 0,
                    left + 10.,
                ),
                (
                    "next",
                    next,
                    picker.start + per_page,
                    picker.start + per_page >= count,
                    left + width / 2.,
                ),
            ] {
                let mut control = InterfaceControl::button("sketch/projection", &label);
                control.disabled = disabled;
                panel.widgets.button(
                    world,
                    camera,
                    key,
                    control,
                    None,
                    NativeCommand::Sketch(EditorCommand::Projection(Command::Page {
                        generation,
                        start,
                    })),
                    rect(x, top + height - 66., width / 2. - 12., 26.),
                    None,
                    41,
                )?;
            }
        }
        let (label, action, disabled) = if let Some(item) = reviewed.filter(|r| r.can_slide_test())
        {
            if picker.trying {
                (
                    tr("projection.back"),
                    Command::Review {
                        generation,
                        id: item.id,
                    },
                    false,
                )
            } else {
                (
                    tr("projection.slide"),
                    Command::TrySlide {
                        generation,
                        id: item.id,
                        quarter: None,
                    },
                    false,
                )
            }
        } else if let Some(item) = reviewed {
            (
                format!("{remove} {}", item.id),
                Command::Remove {
                    generation,
                    id: item.id,
                },
                item.constrained,
            )
        } else {
            (
                confirm,
                Command::Confirm {
                    generation,
                    source: picker.selected,
                },
                picker.existing || picker.selected.is_none(),
            )
        };
        let mut control = InterfaceControl::button("sketch/projection", &label);
        control.disabled = disabled;
        panel.widgets.button(
            world,
            camera,
            "confirm",
            control,
            None,
            NativeCommand::Sketch(EditorCommand::Projection(action)),
            rect(left + 10., top + height - 34., width / 2. - 12., 26.),
            None,
            41,
        )?;
        panel.widgets.button(
            world,
            camera,
            "close",
            InterfaceControl::button("sketch/projection", &close),
            None,
            NativeCommand::Sketch(EditorCommand::Projection(Command::Close)),
            rect(left + width / 2., top + height - 34., width / 2. - 10., 26.),
            None,
            41,
        )?;
        Ok(())
    })();
    panel.widgets.finish(world);
    world.insert_resource(panel);
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app_preferences::Locale;
    use limo_cad_core::FeatureId;
    use limo_cad_sketch::EntityId;

    fn editor() -> Editor {
        Editor {
            stamp: Some(Stamp {
                owner: DocumentContext {
                    window_id: "projection-test".into(),
                    document_id: "owned-scratch".into(),
                    epoch: 1,
                },
                revision: 7,
                sketch: Some("Sketch2".into()),
                basis: None,
            }),
            projection: Some(Picker {
                generation: 3,
                sources: (1..=30)
                    .map(|id| Source {
                        source: SketchCurveRef {
                            feature: FeatureId(1),
                            entity: EntityId(id),
                        },
                        sketch: "Sketch1".into(),
                        kind: "line".into(),
                        entity: id,
                    })
                    .collect(),
                references: vec![],
                folded: false,
                existing: false,
                start: 0,
                selected: None,
                line: None,
                trying: false,
                trial: None,
            }),
            ..Default::default()
        }
    }

    #[test]
    fn projection_picker_retires_on_every_owner_revision_or_sketch_change() {
        for change in 0..4 {
            let mut editor = editor();
            let mut stamp = editor.stamp.clone().unwrap();
            match change {
                0 => stamp.owner.epoch += 1,
                1 => stamp.owner.document_id = "other".into(),
                2 => stamp.revision += 1,
                _ => stamp.sketch = Some("Sketch3".into()),
            }
            assert!(synchronize_stamp(&mut editor, stamp));
            assert!(editor.projection.is_none());
        }
        let mut editor = editor();
        let stamp = editor.stamp.clone().unwrap();
        assert!(!synchronize_stamp(&mut editor, stamp));
        assert!(editor.projection.is_some());
    }

    #[test]
    fn projection_picker_rebinds_paged_rows_and_retires_all_controls() {
        let mut world = World::new();
        world.init_resource::<ViewportUiAssets>();
        let camera = world.spawn_empty().id();
        let mut editor = editor();
        let canvas = InterfaceRect {
            x: 64.,
            y: 120.,
            width: 800.,
            height: 500.,
        };
        synchronize(&mut world, camera, &editor, canvas).unwrap();
        let row = world.resource::<Panel>().widgets.entity("row-0").unwrap();
        let first = world.get::<InterfaceControl>(row).unwrap().binding;
        editor.projection.as_mut().unwrap().start = 7;
        synchronize(&mut world, camera, &editor, canvas).unwrap();
        assert_eq!(world.resource::<Panel>().widgets.entity("row-0"), Some(row));
        let control = world.get::<InterfaceControl>(row).unwrap();
        assert_ne!(control.binding, first);
        assert!(control.label.starts_with("1:8 ·"));
        editor.projection = None;
        synchronize(&mut world, camera, &editor, canvas).unwrap();
        assert_eq!(world.query::<&InterfaceControl>().iter(&world).count(), 0);
    }

    #[test]
    fn projection_confirmation_requires_a_selected_candidate() {
        let mut world = World::new();
        world.init_resource::<ViewportUiAssets>();
        let camera = world.spawn_empty().id();
        let mut editor = editor();
        let canvas = InterfaceRect {
            x: 64.,
            y: 120.,
            width: 800.,
            height: 500.,
        };
        for (selected, existing, disabled) in [
            (false, false, true),
            (true, false, false),
            (true, true, true),
        ] {
            let picker = editor.projection.as_mut().unwrap();
            picker.selected = selected.then_some(picker.sources[0].source);
            picker.existing = existing;
            synchronize(&mut world, camera, &editor, canvas).unwrap();
            let confirm = world.resource::<Panel>().widgets.entity("confirm").unwrap();
            assert_eq!(
                world.get::<InterfaceControl>(confirm).unwrap().disabled,
                disabled
            );
        }
    }

    #[test]
    fn projection_source_change_retires_the_previous_confirmation_binding() {
        let mut world = World::new();
        world.init_resource::<ViewportUiAssets>();
        let camera = world.spawn_empty().id();
        let mut editor = editor();
        let canvas = InterfaceRect {
            x: 64.,
            y: 120.,
            width: 800.,
            height: 500.,
        };
        let mut previous = None;
        for index in [0, 1] {
            let picker = editor.projection.as_mut().unwrap();
            picker.selected = Some(picker.sources[index].source);
            synchronize(&mut world, camera, &editor, canvas).unwrap();
            let confirm = world.resource::<Panel>().widgets.entity("confirm").unwrap();
            let binding = world.get::<InterfaceControl>(confirm).unwrap().binding;
            if let Some(previous) = previous {
                assert_ne!(binding, previous);
            }
            previous = Some(binding);
        }
    }

    #[test]
    fn projection_preview_is_a_bounded_target_plane_overlay() {
        let basis = PlaneBasis {
            origin: [10., 20., 30.],
            u: [1., 0., 0.],
            v: [0., 1., 0.],
            normal: [0., 0., 1.],
        };
        let mut edge = limo_cad_sketch::ProjectedEdgeDto {
            origin: Default::default(),
            id: 1,
            edge_id: limo_cad_core::EdgeId(1),
            points: vec![SketchPoint::new(0., 0.), SketchPoint::new(2., 3.)],
            circle: None,
        };
        let preview = preview_layer(basis, &edge).unwrap();
        assert_eq!(
            preview.lines[0].segments.as_slice(),
            &[10., 20., 30., 12., 23., 30.]
        );
        edge.points[1].x = f64::MAX;
        assert!(preview_layer(basis, &edge).is_err());
        edge.points = vec![SketchPoint::ZERO; 1001];
        assert!(preview_layer(basis, &edge).is_err());
    }

    #[test]
    fn projection_controls_fit_minimum_scaled_canvas_in_four_locales() {
        let pixels = |value| match value {
            Val::Px(value) => value,
            _ => panic!("Expected pixels"),
        };
        for locale in [Locale::En, Locale::Es, Locale::De, Locale::ZhCn] {
            for scale in [1., 1.75] {
                let mut world = World::new();
                world.init_resource::<ViewportUiAssets>();
                localization::set_locale(&mut world, locale);
                let camera = world.spawn_empty().id();
                let editor = editor();
                let canvas = InterfaceRect {
                    x: 64.,
                    y: 120.,
                    width: 1200. / scale - 76.,
                    height: 760. / scale - 168.,
                };
                synchronize(&mut world, camera, &editor, canvas).unwrap();
                for (control, node) in world.query::<(&InterfaceControl, &Node)>().iter(&world) {
                    assert!(
                        pixels(node.left) >= canvas.x as f32 && pixels(node.top) >= canvas.y as f32,
                        "{}",
                        control.label
                    );
                    assert!(
                        pixels(node.left) + pixels(node.width) <= (canvas.x + canvas.width) as f32,
                        "{}",
                        control.label
                    );
                    assert!(
                        pixels(node.top) + pixels(node.height) <= (canvas.y + canvas.height) as f32,
                        "{}",
                        control.label
                    );
                    assert!(!control.label.starts_with("projection."));
                }
            }
        }
    }
}
