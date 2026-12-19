//! Review the same assembled copies that will enter the exact AP242 writer.
//! The empty view name keeps live eye toggles but drops exploded offsets.
use super::*;
use bevy::math::{DQuat, DVec3};
use limo_cad_solid::{BodyDto, Point3Dto, SolidSceneDto};

pub(in super::super) const EMPTY: &str = "No visible copies for STEP. Cancel, show the body in the Browser, then show the copy and its parents in Assembly. Try the export again.";

#[derive(Clone, Debug, PartialEq)]
struct Order {
    placed: Vec<StepOccurrencePlacementDto>,
    hidden: usize,
}

use body_appearance::received::Sample;
type Landmark = (String, Vec<Sample>);

#[derive(Clone, Debug)]
pub(in super::super) struct Review {
    order: Arc<Order>,
    checks: Arc<[Landmark]>,
    index: usize,
}

fn resolve(engine: &AppState, intent: &ExportIntent) -> Result<Order, String> {
    let assembly: limo_cad_sketch::AssemblyDocumentDto = serde_json::from_value(
        parse_engine_envelope(engine.engine_call("assembly_document", ""))?,
    )
    .map_err(|e| e.to_string())?;
    let solution: limo_cad_sketch::AssemblySolutionDto = serde_json::from_value(
        parse_engine_envelope(engine.engine_call("named_view_solution", r#"{"name":""}"#))?,
    )
    .map_err(|e| e.to_string())?;
    if !solution.solved {
        return Err("Resolve assembly errors before exporting STEP".into());
    }
    let matching = solution.instance_body_poses.iter().filter(|p| {
        intent.body_ids.contains(&p.body_id)
            && intent
                .occurrence_id
                .is_none_or(|id| p.occurrence_id.0 == id)
    });
    let hidden = matching.clone().filter(|p| !p.visible).count();
    let placed = matching
        .filter(|p| p.visible)
        .map(|p| StepOccurrencePlacementDto {
            occurrence_id: p.occurrence_id.0,
            component_id: p.component_id.0,
            body_id: p.body_id,
            name: assembly
                .component_structure
                .occurrences
                .iter()
                .find(|o| o.id == p.occurrence_id)
                .map(|o| o.name.clone())
                .unwrap_or_else(|| format!("Occurrence {}", p.occurrence_id.0)),
            translation: p.translation,
            rotation: p.rotation,
        })
        .collect();
    Ok(Order { placed, hidden })
}

impl Review {
    pub(super) fn new(
        engine: &AppState,
        intent: &ExportIntent,
        scene: &SolidSceneDto,
    ) -> Result<Self, String> {
        let order = Arc::new(resolve(engine, intent)?);
        let checks = order
            .placed
            .iter()
            .map(|p| {
                let body = scene
                    .bodies
                    .iter()
                    .find(|b| b.id == p.body_id)
                    .ok_or("Refresh the model before exporting STEP.")?;
                Ok::<_, String>(landmarks(body, p))
            })
            .collect::<Result<_, _>>()?;
        Ok(Self {
            order,
            checks,
            index: 0,
        })
    }

    pub(super) fn samples(&self) -> Vec<Sample> {
        self.checks
            .iter()
            .flat_map(|(_, samples)| samples.iter().copied())
            .collect()
    }
    pub(in super::super) fn len(&self) -> usize {
        self.order.placed.len()
    }
    pub(in super::super) fn advance(&mut self) {
        if self.len() > 1 {
            self.index = (self.index + 1) % self.len();
        }
    }
    pub(in super::super) fn summary(&self, intent: &ExportIntent) -> String {
        let scope = if intent.occurrence_id.is_some() {
            "Picked copy"
        } else if intent.selected {
            "Selected bodies"
        } else {
            "All bodies"
        };
        let n = self.len();
        let noun = if n == 1 { "copy" } else { "copies" };
        format!(
            "{scope}   ·   {n} {noun}   ·   {} hidden",
            self.order.hidden
        )
    }
    pub(in super::super) fn current(&self) -> Option<(&StepOccurrencePlacementDto, &str, usize)> {
        Some((
            self.order.placed.get(self.index)?,
            &self.checks.get(self.index)?.0,
            self.index + 1,
        ))
    }
}

// An empty placement list means "use the unplaced sources" to the low-level
// writer. Native assembly export must never give that meaning to an empty pick.
pub(super) fn verified<'a>(
    engine: &AppState,
    intent: &'a ExportIntent,
) -> Result<&'a [StepOccurrencePlacementDto], String> {
    let review = intent
        .step
        .as_ref()
        .ok_or("Review the STEP copies first.")?;
    if review.len() == 0 {
        return Err(EMPTY.into());
    }
    if *review.order != resolve(engine, intent)? {
        return Err("STEP copies changed. Cancel and review the export again.".into());
    }
    Ok(&review.order.placed)
}

fn number(n: f64) -> String {
    let n = if n.abs() < 0.0005 { 0. } else { n };
    format!("{n:.3}")
        .trim_end_matches('0')
        .trim_end_matches('.')
        .to_owned()
}

fn xyz(p: DVec3) -> String {
    format!("({}, {}, {})", number(p.x), number(p.y), number(p.z))
}

fn landmarks(body: &BodyDto, copy: &StepOccurrencePlacementDto) -> Landmark {
    let q = DQuat::from_array(copy.rotation).normalize();
    let t = DVec3::from_array(copy.translation);
    let place = |p: &Point3Dto| t + q * DVec3::new(p.x, p.y, p.z);
    let mut lines = Vec::new();
    let mut samples = Vec::new();
    // Endpoints are useful even for a curved edge. Their separation is a chord.
    if let Some((a, b, d)) = body
        .edges
        .iter()
        .filter_map(|e| {
            let a = place(e.points.first()?);
            let b = place(e.points.last()?);
            let d = a.distance(b);
            (d > 0.0005).then_some((a, b, d))
        })
        .max_by(|a, b| a.2.total_cmp(&b.2))
    {
        samples.push(Sample::Ends([a, b]));
        lines.push(format!(
            "Edge ends   {}   to   {}\nPoint distance   {} mm",
            xyz(a),
            xyz(b),
            number(d)
        ));
    }
    // Opposite entrances may have the same diameter and different floors.
    // Keep both in the order. A circular floor itself is not an entrance.
    let entrances = body
        .faces
        .iter()
        .filter(|face| face.plane.is_some() && face.outer_shell == Some(true))
        .flat_map(|face| face.planar_inner_ring_edge_keys.iter())
        .collect::<std::collections::HashSet<_>>();
    let rims = body
        .edges
        .iter()
        .filter_map(|e| e.circle.as_ref().filter(|c| c.closed).map(|c| (&e.key, c)));
    let mut named = false;
    let has_entrances = rims.clone().any(|(key, _)| entrances.contains(key));
    for (key, rim) in rims {
        if has_entrances && !entrances.contains(key) {
            continue;
        }
        samples.push(Sample::Rim {
            centre: place(&rim.center),
            diameter: 2. * rim.radius,
            normal: q * DVec3::new(rim.normal.x, rim.normal.y, rim.normal.z).normalize_or_zero(),
        });
        if !named {
            lines.push(format!(
                "Rim   Ø {} mm   ·   centre {}",
                number(2. * rim.radius),
                xyz(place(&rim.center))
            ));
            named = true;
        }
        if !has_entrances {
            break;
        }
    }
    if lines.is_empty() {
        samples.push(Sample::Other);
        lines.push(format!(
            "Source origin maps to {}.\nCheck a known span after import.",
            xyz(t)
        ));
    }
    (lines.join("\n"), samples)
}
