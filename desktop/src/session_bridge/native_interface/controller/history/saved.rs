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
