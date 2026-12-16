//! One input worth checking when an on-disk copy opens. Compare the two
//! engines before adoption, without exporting the project or its attachments.
use super::*;
use limo_cad_sketch::HistorySetting as Input;
use limo_cad_solid::{ExtrudeExtent, HoleExtent};

#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub(crate) struct Difference {
    pub feature: u64,
    pub field: String,
    pub disk: String,
    pub work: String,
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
        .get_resource::<Review>()
        .is_some_and(|r| r.0 != *receipt)
    {
        world.remove_resource::<Review>();
    }
}

pub(in super::super) fn compare(disk: &AppState, work: &AppState) -> Option<Difference> {
    use limo_cad_core::FeatureStatus;
    let active = |engine: &AppState| {
        engine.with_document(|doc| {
            let history = doc.features();
            history
                .features
                .iter()
                .take(history.rollback_index)
                .filter(|f| !f.suppressed && f.status == FeatureStatus::Ok)
                .map(|f| (f.id, f.kind))
                .collect::<Vec<_>>()
        })
    };
    let before = disk.history_links();
    let after = work.history_links();
    let original = active(disk);
    let current = active(work);
    // Even a matching id can belong to another design on disk. Only
    // compare matching steps and call these settings, never measured sizes.
    for ((id, kind), (other, other_kind)) in original.into_iter().zip(current) {
        if id != other || kind != other_kind {
            break;
        }
        let (Some(&a), Some(&b)) = (before.settings.get(&id), after.settings.get(&id)) else {
            continue;
        };
        if let Some((field, disk, work)) = different(a, b) {
            return Some(Difference {
                feature: id.0,
                field: field.into(),
                disk,
                work,
            });
        }
    }
    None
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
