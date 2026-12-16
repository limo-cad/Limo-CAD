//! One local exchange in memory. Only an exact file match can supply a
//! reference. An import into another tab never consults a live source model.
use super::*;
use bevy::math::DVec3;
use limo_cad_core::EdgeId;
use limo_cad_solid::Point3Dto;

type Ends = [DVec3; 2];
#[derive(Resource)]
struct Outgoing {
    digest: String,
    pairs: Arc<[Option<Ends>]>,
}
pub(in super::super) fn sent(world: &mut World, digest: String, pairs: Vec<Option<Ends>>) {
    world.insert_resource(Outgoing {
        digest,
        pairs: pairs.into(),
    });
}

pub(super) struct Report {
    pub(super) key: Key,
    pairs: Option<Arc<[Option<Ends>]>>,
    pub(super) index: usize,
    pub(super) text: String,
    pub(super) edge: Option<EdgeId>,
}

pub(in super::super) fn start(
    world: &mut World,
    owner: &DocumentContext,
    revision: u64,
    body: u64,
    digest: Option<&str>,
) {
    let pairs = world
        .get_resource::<Outgoing>()
        .filter(|r| Some(r.digest.as_str()) == digest)
        .map(|r| r.pairs.clone());
    let mut report = Report {
        key: Key {
            owner: owner.clone(),
            revision,
            body,
        },
        pairs,
        index: 0,
        text: String::new(),
        edge: None,
    };
    report.read(world, 0);
    world.init_resource::<State>();
    world.resource_mut::<State>().incoming = Some(report);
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

impl Report {
    pub(super) fn read(&mut self, world: &World, i: usize) {
        self.edge = None;
        let body_id = self.key.body;
        self.text=format!("One Browser row, B{body_id}.\nIt can hold several pieces.\n\nCheck a known span and a hole or corner against the drawing.");
        let Some(body) = native_viewport::interface_geometry(world)
            .scene
            .bodies
            .iter()
            .find(|b| b.id.0 == body_id)
        else {
            return;
        };
        let edges = body.edges.iter().filter_map(|edge| {
            let p = |v: &Point3Dto| DVec3::new(v.x, v.y, v.z);
            let a = p(edge.points.first()?);
            let b = p(edge.points.last()?);
            (a.distance(b) > 0.0005).then_some((edge.id, a, b))
        });
        let Some(pairs) = &self.pairs else {
            if let Some((id, a, b)) =
                edges.max_by(|(_, a, b), (_, c, d)| a.distance(*b).total_cmp(&c.distance(*d)))
            {
                self.text=format!("B{body_id} can hold several pieces.\nNo matching export here.\n\nTry these edge ends in mm\n{}\n{}\nCheck against the drawing.",xyz(a),xyz(b));
                self.edge = Some(id);
            }
            return;
        };
        if pairs.is_empty() {
            return;
        }
        self.index = i % pairs.len();
        let title = format!(
            "Last export   ·   sample {} / {}",
            self.index + 1,
            pairs.len()
        );
        let Some([a, b]) = pairs[self.index] else {
            self.text=format!("{title}\n\nNo distinct edge ends for this copy. Measure a known rim or span instead.");
            return;
        };
        let near = |v: DVec3, w: DVec3| v.distance(w) <= 0.001;
        let mut matches =
            edges.filter(|&(_, c, d)| near(a, c) && near(b, d) || near(b, c) && near(a, d));
        let status = match (matches.next(), matches.next()) {
            (Some((id, _, _)), None) => {
                self.edge = Some(id);
                "Both ends match within 0.001 mm."
            }
            (Some(_), Some(_)) => "Several edges fit these points.",
            _ => "No single edge matched.\nCheck for a split or moved edge.",
        };
        self.text = format!(
            "{title}\n{status}\n\nSent XYZ in mm\n{}\n{}\nOne row can hold several pieces.",
            xyz(a),
            xyz(b)
        );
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
    state.widgets.text(
        world,
        camera,
        "step-return-facts",
        rect(12., y + 41., w - 24., h - 146.),
        &r.text,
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
    let many = r.pairs.as_ref().is_some_and(|v| v.len() > 1);
    let busy = worker::busy(world);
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
            "Measure imported edge",
            "Measure edge",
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
            rect(10., y + h - offset, w - 20., 29.),
            None,
            47,
        )?;
    }
    Ok(())
}
