//! One local exchange in memory. Only an exact file match can supply a
//! reference. An import into another tab never consults a live source model.
use super::*;
use bevy::math::DVec3;
use limo_cad_core::EdgeId;
use limo_cad_solid::Point3Dto;

/// Point samples are in the exported file's axes, independent of the current
/// camera, named-view offsets, and the lifetime of the source tab.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in super::super) enum Sample {
    Ends([DVec3; 2]),
    Rim {
        centre: DVec3,
        diameter: f64,
        normal: DVec3,
    },
    Other,
}

impl Sample {
    fn of_edge(edge: &limo_cad_solid::EdgeDto) -> Self {
        let p = |v: &Point3Dto| DVec3::new(v.x, v.y, v.z);
        if let Some(c) = edge.circle.as_ref().filter(|c| c.closed) {
            return Self::Rim {
                centre: p(&c.center),
                diameter: 2. * c.radius,
                normal: p(&c.normal).normalize_or_zero(),
            };
        }
        if let (Some(a), Some(b)) = (edge.points.first(), edge.points.last()) {
            let ends = [p(a), p(b)];
            if ends[0].distance(ends[1]) > 0.0005 {
                return Self::Ends(ends);
            }
        }
        Self::Other
    }
    fn same(self, other: Self) -> bool {
        let near = |a: DVec3, b: DVec3| a.distance(b) <= 0.001;
        match (self, other) {
            (Self::Ends([a, b]), Self::Ends([c, d])) => {
                near(a, c) && near(b, d) || near(a, d) && near(b, c)
            }
            (
                Self::Rim {
                    centre: a,
                    diameter: d,
                    normal: u,
                },
                Self::Rim {
                    centre: b,
                    diameter: e,
                    normal: v,
                },
            ) => near(a, b) && (d - e).abs() <= 0.001 && u.dot(v).abs() >= 1. - 1e-8,
            _ => false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(in super::super) struct Reading {
    pub index: usize,
    pub count: usize,
    pub sample: Sample,
    pub sent: bool,
    pub unique: bool,
    pub trace: Option<section_review::Trace>,
    pub wall: Option<passage::Channel>,
}

#[derive(Resource)]
struct Outgoing {
    digest: String,
    samples: Arc<[Sample]>,
}
pub(in super::super) fn sent(world: &mut World, digest: String, samples: Vec<Sample>) {
    world.insert_resource(Outgoing {
        digest,
        samples: samples.into(),
    });
}

pub(super) struct Report {
    pub(super) key: Key,
    samples: Arc<[Sample]>,
    sent: bool,
    pub(super) index: usize,
    pub(super) text: String,
    pub(super) edge: Option<EdgeId>,
    trace: Option<section_review::Trace>,
    wall: Option<passage::Channel>,
    pub(super) show_wall: bool,
}

pub(in super::super) fn start(
    world: &mut World,
    owner: &DocumentContext,
    revision: u64,
    body: u64,
    digest: Option<&str>,
) {
    let reference = world
        .get_resource::<Outgoing>()
        .filter(|r| Some(r.digest.as_str()) == digest);
    let samples = if let Some(reference) = reference {
        reference.samples.clone()
    } else {
        let mut longest = None;
        let mut length = 0.;
        let mut rims = Vec::new();
        if let Some(part) = native_viewport::interface_geometry(world)
            .scene
            .bodies
            .iter()
            .find(|b| b.id.0 == body)
        {
            for edge in &part.edges {
                let sample = Sample::of_edge(edge);
                match sample {
                    Sample::Ends([a, b]) if a.distance(b) > length => {
                        longest = Some(sample);
                        length = a.distance(b);
                    }
                    Sample::Rim { .. } => rims.push(sample),
                    _ => {}
                }
            }
        }
        if let Some(edge) = longest {
            rims.insert(0, edge);
        }
        if rims.is_empty() {
            rims.push(Sample::Other);
        }
        rims.into()
    };
    let mut report = Report {
        key: Key {
            owner: owner.clone(),
            revision,
            body,
        },
        samples,
        sent: reference.is_some(),
        index: 0,
        text: String::new(),
        edge: None,
        trace: None,
        wall: None,
        show_wall: false,
    };
    report.read(world, 0);
    world.init_resource::<State>();
    world.resource_mut::<State>().incoming = Some(report);
}

pub(in super::super) fn showing(world: &World) -> bool {
    world
        .get_resource::<State>()
        .is_some_and(|s| s.visible && s.incoming.is_some())
}

pub(in super::super) fn checking(world: &World, owner: &DocumentContext, revision: u64) -> bool {
    world
        .get_resource::<State>()
        .and_then(|s| s.incoming.as_ref())
        .is_some_and(|r| r.key.owner == *owner && r.key.revision == revision)
}

fn xyz(p: DVec3) -> String {
    let [x, y, z] = p.to_array().map(|n| {
        let n = if n.abs() < 0.0005 { 0. } else { n };
        format!("{n:.3}")
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_owned()
    });
    format!("({x}, {y}, {z})")
}

pub(in super::super) fn question(
    world: &World,
    owner: &DocumentContext,
    revision: u64,
) -> Option<Reading> {
    let state = world.get_resource::<State>()?;
    let r = state.incoming.as_ref()?;
    (state.visible
        && selected(world) == Some(r.key.body)
        && r.key.owner == *owner
        && r.key.revision == revision
        && native_viewport::annie_review_visible(world, &owner.document_id, Some(r.key.body)))
    .then_some(Reading {
        index: r.index,
        count: r.samples.len(),
        sample: *r.samples.get(r.index)?,
        sent: r.sent,
        unique: r.edge.is_some(),
        trace: r.trace,
        wall: r.wall.filter(|_| r.show_wall),
    })
}

impl Report {
    pub(super) fn read(&mut self, world: &World, i: usize) {
        self.edge = None;
        self.trace = None;
        self.wall = None;
        self.show_wall = false;
        self.text =
            "One Browser row can hold several pieces. Check a known span against the drawing."
                .to_owned();
        let Some(body) = native_viewport::interface_geometry(world)
            .scene
            .bodies
            .iter()
            .find(|b| b.id.0 == self.key.body)
        else {
            return;
        };
        if self.samples.is_empty() {
            return;
        }
        self.index = i % self.samples.len();
        let sample = self.samples[self.index];
        let source = if self.sent {
            "Last export"
        } else {
            "This file"
        };
        let title = format!(
            "{source}   ·   sample {} / {}",
            self.index + 1,
            self.samples.len()
        );
        let detail = match sample {
            Sample::Ends([a, b]) => format!("Edge ends   ·   XYZ in mm\n{}\n{}", xyz(a), xyz(b)),
            Sample::Rim {
                centre, diameter, ..
            } => format!(
                "Closed rim   ·   Ø {diameter:.3} mm\nCentre XYZ in mm\n{}",
                xyz(centre)
            ),
            Sample::Other => return,
        };
        let mut hits = body
            .edges
            .iter()
            .filter(|e| sample.same(Sample::of_edge(e)));
        let status = match (hits.next(), hits.next()) {
            (Some(e), None) => {
                self.edge = Some(e.id);
                self.wall = passage::channel(body, e);
                if !self.sent {
                    "No matching export here."
                } else if matches!(sample, Sample::Rim { .. }) {
                    "Centre and Ø within 0.001 mm."
                } else {
                    "Both ends match within 0.001 mm."
                }
            }
            (Some(_), Some(_)) => "Several edges fit this sample.",
            _ => "No match. Check for split edges.",
        };
        let hint = if !self.sent {
            "Check against the drawing."
        } else if matches!(sample, Sample::Rim { .. }) {
            "Check depth in a section."
        } else {
            "One row can hold several pieces."
        };
        self.text = format!("{title}\n{status}\n\n{detail}\n{hint}");
    }
}

/// Use the centre and plane of the actual returned edge. A match with an
/// earlier export is optional. Never cut at the rounded display coordinates.
pub(in super::super) fn rim(
    world: &World,
    owner: &DocumentContext,
    revision: u64,
    generation: u64,
    index: usize,
) -> Option<(DVec3, DVec3)> {
    let s = world.get_resource::<State>()?;
    let r = s.incoming.as_ref()?;
    if s.generation != generation || r.index != index || !question(world, owner, revision)?.unique {
        return None;
    }
    let edge_id = r.edge?;
    let snapshot = native_viewport::interface_geometry(world);
    let edge = snapshot
        .scene
        .bodies
        .iter()
        .find(|b| b.id.0 == r.key.body)?
        .edges
        .iter()
        .find(|e| e.id == edge_id)?;
    let sample = Sample::of_edge(edge);
    let Sample::Rim { centre, normal, .. } = sample else {
        return None;
    };
    (normal.length_squared() > 0. && centre.is_finite() && r.samples.get(index)?.same(sample))
        .then_some((centre, normal))
}

pub(in super::super) fn remember(
    world: &mut World,
    owner: &DocumentContext,
    revision: u64,
    body: u64,
    index: usize,
    trace: section_review::Trace,
) {
    let Some(mut s) = world.get_resource_mut::<State>() else {
        return;
    };
    if let Some(r) = s.incoming.as_mut().filter(|r| {
        r.key.owner == *owner
            && r.key.revision == revision
            && r.key.body == body
            && r.index == index
    }) {
        r.trace = Some(trace);
    }
}

pub(super) fn paint(
    world: &mut World,
    camera: Entity,
    state: &mut State,
    width: f32,
    height: f32,
) -> Result<(), String> {
    let Some(r) = state.incoming.as_ref() else {
        return Ok(());
    };
    let theme = crate::native_viewport::ui::theme(world);
    let w = (width * 0.45).min(240.);
    let y = 120_f32.min(height * 0.3);
    let h = (height - y - 48.).clamp(246., 318.);
    workbench::card(
        (&mut state.widgets, world, camera),
        "step-return",
        rect(0., y, w, h),
        theme.panel.with_alpha(1.),
        4.,
        45,
    );
    state.widgets.text(
        world,
        camera,
        "step-return-title",
        rect(12., y + 10., w - 65., 21.),
        "Check imported STEP",
        15.,
        47,
    );
    let detail = if r.trace.is_some() || r.show_wall {
        let mut parts = vec![r.text.lines().take(6).collect::<Vec<_>>().join("\n")];
        if r.show_wall {
            parts.push(match r.wall {
                Some(passage::Channel::Floor(d)) => format!("Floor at {d:.3} mm from rim"),
                Some(passage::Channel::Exit(d)) => format!("Exit at {d:.3} mm from rim"),
                None => "Wall unclear. Try Section.".into(),
            });
        }
        if let Some(trace) = r.trace {
            parts.push(trace.label());
        }
        Some(parts.join("\n"))
    } else {
        None
    };
    state.widgets.text(
        world,
        camera,
        "step-return-facts",
        rect(12., y + 41., w - 24., h - 146.),
        detail.as_deref().unwrap_or(&r.text),
        12.,
        47,
    );
    let mut help = InterfaceControl::button("body/appearance", "Import STEP help");
    help.disabled = worker::busy(world);
    state.widgets.button(
        world,
        camera,
        "received-help",
        help,
        Some("Help"),
        NativeCommand::File(files::FileCommand::ScriptPreview(
            files::TutorPreviewAction::step_help(),
        )),
        rect(w - 56., y + 5., 48., 27.),
        None,
        47,
    )?;
    let many = r.samples.len() > 1;
    let rim = matches!(r.samples.get(r.index), Some(Sample::Rim { .. }));
    let busy = worker::busy(world);
    let half = (w - 26.) / 2.;
    let wall = rim && r.edge.is_some();
    if wall {
        let mut label = InterfaceControl::button("body/appearance", "Trace wall from this rim");
        label.disabled = busy;
        label.selected = Some(r.show_wall);
        state.widgets.button(
            world,
            camera,
            "step-wall",
            label,
            Some(if r.show_wall {
                "Hide depth"
            } else {
                "Trace wall"
            }),
            NativeCommand::BodyAppearance(state.generation, Command::TraceStepWall(r.index)),
            rect(
                if many { w - 10. - half } else { 10. },
                y + h - 103.,
                if many { half } else { w - 20. },
                29.,
            ),
            None,
            47,
        )?;
    }
    if rim {
        let mut cut =
            InterfaceControl::button("body/appearance", "Section through imported rim centre");
        cut.disabled = busy || r.edge.is_none();
        state.widgets.button(
            world,
            camera,
            "step-section",
            cut,
            Some("Section"),
            NativeCommand::SectionReview(
                state.generation,
                section_review::Command::OpenRim(r.index),
            ),
            rect(w - 10. - half, y + h - 70., half, 29.),
            None,
            47,
        )?;
    }
    for (key, label, caption, command, offset, disabled) in [
        (
            "sample",
            "Next STEP sample",
            "Next sample",
            Command::NextStepSample,
            103.,
            !many,
        ),
        (
            "edge",
            if rim {
                "Measure imported rim"
            } else {
                "Measure imported edge"
            },
            if rim { "Measure rim" } else { "Measure edge" },
            Command::MeasureStepSample,
            70.,
            r.edge.is_none(),
        ),
        (
            "return",
            "Close STEP check and show appearance",
            "Body appearance",
            Command::Return,
            37.,
            false,
        ),
    ] {
        if disabled && key == "sample" {
            continue;
        }
        let mut button = InterfaceControl::button("body/appearance", label);
        button.disabled = busy || disabled;
        state.widgets.button(
            world,
            camera,
            key,
            button,
            Some(caption),
            NativeCommand::BodyAppearance(state.generation, command),
            rect(
                10.,
                y + h - offset,
                if (rim && key == "edge") || (wall && key == "sample") {
                    half
                } else {
                    w - 20.
                },
                29.,
            ),
            None,
            47,
        )?;
    }
    Ok(())
}
