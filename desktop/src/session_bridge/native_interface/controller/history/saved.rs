//! Compare one editable input against the disk copy or the start of a trial.
//! Only an explicit comparison reads the changed settings in a trial.
use super::*;
use limo_cad_sketch::{HistorySetting as Input, ParamKind, Parameter};
use limo_cad_solid::{ExtrudeExtent, HoleExtent};

#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub(crate) struct Difference {
    pub feature: u64,
    pub field: String,
    #[serde(rename = "disk")]
    pub before: String,
    #[serde(rename = "work")]
    pub after: String,
    #[serde(skip)]
    pub trial: bool,
}

#[derive(Resource)]
struct Review(DocumentReceipt, Difference);

pub(in super::super) fn remember(world: &mut World, opened: &NativeMutationResult) {
    if let Ok(diff) = serde_json::from_value::<Difference>(opened.value["difference"].clone()) {
        world.insert_resource(Review(
            DocumentReceipt {
                owner: opened.context.clone(),
                revision: opened.engine_revision,
            },
            diff,
        ));
    }
}

pub(in super::super) fn reading<'a>(
    world: &'a World,
    owner: &DocumentContext,
    revision: u64,
) -> Option<&'a Difference> {
    let Review(receipt, difference) = world.get_resource::<Review>()?;
    (receipt.owner == *owner && receipt.revision == revision).then_some(difference)
}

pub(super) fn refresh(world: &mut World, receipt: &DocumentReceipt) {
    if world.get_resource::<Trial>().is_some_and(|t| {
        t.0.owner.document_id != receipt.owner.document_id
            || t.0.owner.window_id != receipt.owner.window_id
    }) {
        world.remove_resource::<Trial>();
    }
    if world
        .get_resource::<Review>()
        .is_some_and(|r| r.0 != *receipt)
    {
        world.remove_resource::<Review>();
    }
}

// Keep just the active inputs while the learner is working in Trial. No
// second CAD document, undo stack, file path or view is retained here.
struct Step {
    id: limo_cad_core::FeatureId,
    kind: FeatureKind,
    setting: Option<Input>,
    dimensions: std::collections::BTreeMap<limo_cad_sketch::ConstraintId, Parameter>,
}
struct Inputs(Vec<Step>);
impl Inputs {
    fn read(engine: &AppState) -> Self {
        let links = engine.history_links();
        engine.with_document(|doc| Self::from_tree(doc.features(), &links))
    }

    fn from_tree(tree: &FeatureTree, links: &limo_cad_sketch::HistoryLinks) -> Self {
        Self(
            tree.features
                .iter()
                .take(tree.rollback_index)
                .filter(|f| !f.suppressed && f.status == limo_cad_core::FeatureStatus::Ok)
                .map(|f| Step {
                    id: f.id,
                    kind: f.kind,
                    setting: links.settings.get(&f.id).copied(),
                    dimensions: links.drivers.get(&f.id).cloned().unwrap_or_default(),
                })
                .collect(),
        )
    }

    fn compare(&self, now: Self, trial: bool) -> Option<Difference> {
        for (start, step) in self.0.iter().zip(now.0) {
            if start.id != step.id || start.kind != step.kind {
                break;
            }
            let (Some(a), Some(b)) = (start.setting, step.setting) else {
                continue;
            };
            let input = if step.kind == FeatureKind::Sketch {
                start.dimensions.iter().find_map(|(id, p)| {
                    let q = step.dimensions.get(id)?;
                    // A dependent value can change without anyone editing its
                    // rule. Follow the actual driver, even if it sorts later.
                    if p.id != q.id
                        || p.name != q.name
                        || p.kind != q.kind
                        || (p.expression == q.expression
                            && (p.expression.is_some() || p.value == q.value))
                    {
                        return None;
                    }
                    let label = if p.name.chars().count() <= 12 {
                        p.name.clone()
                    } else {
                        format!("Size #{}", id.0)
                    };
                    Some((label, setting(p), setting(q)))
                })
            } else {
                different(a, b).map(|(field, before, after)| (field.into(), before, after))
            };
            if let Some((field, before, after)) = input {
                return Some(Difference {
                    feature: step.id.0,
                    field,
                    before,
                    after,
                    trial,
                });
            }
        }
        None
    }
}

fn setting(p: &Parameter) -> String {
    if let Some(expr) = &p.expression {
        return format!("= {expr}");
    }
    match p.kind {
        ParamKind::Angle => format!("{}°", p.value),
        ParamKind::Length => format!("{} mm", p.value),
    }
}

pub(in super::super) fn compare(disk: &AppState, work: &AppState) -> Option<Difference> {
    Inputs::read(disk).compare(Inputs::read(work), false)
}

#[derive(Resource)]
struct Trial(DocumentReceipt, Inputs);

pub(in super::super) fn start_trial(
    world: &mut World,
    services: &NativeServices,
    opened: &NativeMutationResult,
) {
    let receipt = DocumentReceipt {
        owner: opened.context.clone(),
        revision: opened.engine_revision,
    };
    // A successful tab change is independent of this optional comparison.
    // Refuse a late reading if another change won the race.
    if let Ok(Some(inputs)) =
        services
            .bridge
            .with_native_document_receipt(&services.engine, &receipt.owner, |revision| {
                Ok((revision == receipt.revision).then(|| Inputs::read(&services.engine)))
            })
    {
        world.insert_resource(Trial(receipt, inputs));
    }
}

pub(super) fn can_compare(world: &World, owner: &DocumentContext, revision: u64) -> bool {
    world.get_resource::<Trial>().is_some_and(|t| {
        (t.0.revision != revision || t.0.owner != *owner)
            && files::same_trial(world, &t.0.owner, owner)
    })
}

pub(super) fn trial_change(
    world: &World,
    receipt: &DocumentReceipt,
    tree: &FeatureTree,
    links: &limo_cad_sketch::HistoryLinks,
) -> Result<Difference, String> {
    let start = world
        .get_resource::<Trial>()
        .filter(|t| files::same_trial(world, &t.0.owner, &receipt.owner))
        .ok_or("Make a new trial from the tab you want to compare.")?;
    start.1.compare(Inputs::from_tree(tree, links), true).ok_or_else(|| {
        "No changed input found in matching steps. Check the sketch rules and measure the finished part.".into()
    })
}

pub(super) fn show_trial(world: &mut World, receipt: DocumentReceipt, difference: Difference) {
    world.insert_resource(Review(receipt, difference));
}

fn different(a: Input, b: Input) -> Option<(&'static str, String, String)> {
    let length =
        |field, x: f64, y: f64| (x != y).then(|| (field, format!("{x} mm"), format!("{y} mm")));
    match (a, b) {
        (
            Input::Hole {
                diameter: x,
                extent: e,
                ..
            },
            Input::Hole {
                diameter: y,
                extent: f,
                ..
            },
        ) => {
            let end = |v| match v {
                HoleExtent::ThroughAll => "Through all".into(),
                HoleExtent::Distance { depth } => format!("{depth} mm"),
            };
            length("Diameter", x, y)
                .or_else(|| (end(e) != end(f)).then(|| ("Depth", end(e), end(f))))
        }
        (
            Input::Extrude {
                extent: ExtrudeExtent::Distance { distance: x },
                ..
            },
            Input::Extrude {
                extent: ExtrudeExtent::Distance { distance: y },
                ..
            },
        ) => length("Extrude", x, y),
        (Input::OffsetPlane { distance: x, .. }, Input::OffsetPlane { distance: y, .. }) => {
            length("Offset", x, y)
        }
        (Input::Fillet { radius: x }, Input::Fillet { radius: y }) => length("Radius", x, y),
        (Input::Chamfer { distance: x }, Input::Chamfer { distance: y }) => length("Chamfer", x, y),
        (Input::Revolve { degrees: x }, Input::Revolve { degrees: y }) if x != y => {
            Some(("Angle", format!("{x}°"), format!("{y}°")))
        }
        _ => None,
    }
}
