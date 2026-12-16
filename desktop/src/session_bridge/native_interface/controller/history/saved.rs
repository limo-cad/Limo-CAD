//! Compare one editable input against the disk copy or the start of a trial.
//! Only an explicit comparison reads the changed settings in a trial.
use super::*;
use limo_cad_sketch::HistorySetting as Input;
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
    if world
        .get_resource::<Trial>()
        .is_some_and(|t| t.0.owner != receipt.owner)
    {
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
struct Inputs(Vec<(limo_cad_core::FeatureId, FeatureKind, Option<Input>)>);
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
                .map(|f| (f.id, f.kind, links.settings.get(&f.id).copied()))
                .collect(),
        )
    }

    fn compare(&self, now: Self, trial: bool) -> Option<Difference> {
        // Feature ids by themselves cannot establish that two histories agree.
        for (&(id, kind, a), (other, other_kind, b)) in self.0.iter().zip(now.0) {
            if id != other || kind != other_kind {
                break;
            }
            let (Some(a), Some(b)) = (a, b) else { continue };
            if let Some((field, before, after)) = different(a, b) {
                return Some(Difference {
                    feature: id.0,
                    field: field.into(),
                    before,
                    after,
                    trial,
                });
            }
        }
        None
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
    world
        .get_resource::<Trial>()
        .is_some_and(|t| t.0.owner == *owner && t.0.revision != revision)
}

pub(super) fn trial_change(
    world: &World,
    receipt: &DocumentReceipt,
    tree: &FeatureTree,
    links: &limo_cad_sketch::HistoryLinks,
) -> Result<Difference, String> {
    let start = world
        .get_resource::<Trial>()
        .filter(|t| t.0.owner == receipt.owner)
        .ok_or("Make a new trial from the tab you want to compare.")?;
    start.1.compare(Inputs::from_tree(tree,links),true).ok_or_else(||"No changed setting found in matching steps. Check the completed steps and measure the part.".into())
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
