//! Bounded viewport findings derived from completed CAD records.
use super::input::Design;
use limo_cad_session_publication::annie::Finding;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};

const ID: &str = "box_width_driving_length";
const TOLERANCE_MM: f64 = 1.0e-6;

pub(super) struct Candidate(Finding);

impl Candidate {
    pub(super) fn id(&self) -> &'static str {
        ID
    }

    pub(super) fn evidence(&self) -> Value {
        json!({
            "id": self.id(),
            "title": self.0.title,
            "observation": self.0.observation,
            "action": self.0.action,
            "body_id": self.0.body_id,
            "lesson": self.0.lesson
        })
    }

    pub(super) fn select(self, report: &Value) -> Option<Finding> {
        (report["viewport_choice"].as_str() == Some(ID)).then_some(self.0)
    }
}

/// Recognize only a four-sided, axis-aligned source profile whose persisted
/// constraints account for orientation and an anchor. An unsupported record
/// leaves Annie quiet, rather than inferring missing dimensions.
pub(super) fn for_design(design: &Design) -> Option<Candidate> {
    let model = design.model.as_deref()?;
    let [extrusion] = model.get("extrudes")?.as_array()?.as_slice() else {
        return None;
    };
    if extrusion["operation"] != "new_body"
        || extrusion["profile_indices"] != json!([0])
        || !extrusion["source_face"].is_null()
        || extrusion["taper_angle_deg"].as_f64() != Some(0.0)
    {
        return None;
    }
    let [body_id] = extrusion["new_body_ids"].as_array()?.as_slice() else {
        return None;
    };
    let body_id = body_id.as_u64().filter(|id| *id > 0)?;
    let sketch_name = extrusion["sketch_name"].as_str()?;
    let [sketch] = model.get("sketches")?.as_array()?.as_slice() else {
        return None;
    };
    if sketch["name"] != sketch_name
        || sketch["plane"] != json!({"type": "origin_plane", "plane": "xy"})
    {
        return None;
    }
    let snapshot = &sketch["snapshot"];
    let (width, side) = unmeasured_rectangle(snapshot)?;
    Some(Candidate(Finding {
        title: "Give the box a driving width".into(),
        observation: format!(
            "The {} × {} mm rectangle is anchored at the origin. Both side lengths are free to change.",
            millimeters(width), millimeters(side)
        ),
        action: "Add a driving width, then change it and measure the adjacent side to see whether it follows.".into(),
        body_id: Some(body_id),
        lesson: Some("box-width".into()),
    }))
}

fn millimeters(length: f64) -> String {
    let precision = if length < 0.001 { 6 } else { 3 };
    format!("{length:.precision$}")
        .trim_end_matches('0')
        .trim_end_matches('.')
        .to_owned()
}

fn unmeasured_rectangle(snapshot: &Value) -> Option<(f64, f64)> {
    let entities = snapshot["entities"].as_array()?;
    let constraints = snapshot["constraints"].as_array()?;
    if entities.len() != 8 || constraints.len() != 5 {
        return None;
    }

    let mut points = BTreeMap::new();
    let mut lines = BTreeMap::new();
    let mut ids = BTreeSet::new();
    for entry in entities {
        let (id, entity) = pair(entry)?;
        if !ids.insert(id) {
            return None;
        }
        match entity["type"].as_str()? {
            "point" => {
                points.insert(
                    id,
                    (
                        entity["position"]["x"].as_f64()?,
                        entity["position"]["y"].as_f64()?,
                    ),
                );
            }
            "line" => {
                lines.insert(id, (entity["start"].as_u64()?, entity["end"].as_u64()?));
            }
            _ => return None,
        }
    }
    if points.len() != 4 || lines.len() != 4 {
        return None;
    }

    let mut degrees = BTreeMap::new();
    let mut sides = BTreeMap::new();
    let mut unique_edges = BTreeSet::new();
    let mut width: f64 = 0.0;
    let mut height: f64 = 0.0;
    for (id, (start, end)) in lines {
        let (sx, sy) = points.get(&start)?;
        let (ex, ey) = points.get(&end)?;
        let dx = (sx - ex).abs();
        let dy = (sy - ey).abs();
        let direction = match (dx > TOLERANCE_MM, dy > TOLERANCE_MM) {
            (true, false) => {
                width = width.max(dx);
                "horizontal"
            }
            (false, true) => {
                height = height.max(dy);
                "vertical"
            }
            _ => return None,
        };
        if !unique_edges.insert((start.min(end), start.max(end))) {
            return None;
        }
        sides.insert(id, direction);
        *degrees.entry(start).or_insert(0) += 1;
        *degrees.entry(end).or_insert(0) += 1;
    }
    if width <= TOLERANCE_MM
        || height <= TOLERANCE_MM
        || degrees.len() != 4
        || degrees.values().any(|degree| *degree != 2)
    {
        return None;
    }

    let mut anchored = false;
    for entry in constraints {
        let (_, constraint) = pair(entry)?;
        let entity = constraint["entity"].as_u64()?;
        match constraint["type"].as_str()? {
            "origin_coincident" if !anchored => {
                let (x, y) = points.get(&entity)?;
                anchored = x.abs() <= TOLERANCE_MM && y.abs() <= TOLERANCE_MM;
            }
            direction if sides.remove(&entity) == Some(direction) => {}
            _ => return None,
        }
    }
    (anchored && sides.is_empty()).then_some((width, height))
}

fn pair(entry: &Value) -> Option<(u64, &Value)> {
    let [id, value] = entry.as_array()?.as_slice() else {
        return None;
    };
    Some((id.as_u64()?, value))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rectangle_finding_quiets_after_an_authored_length_and_rejects_unknown_choices() {
        let mut snapshot = json!({
            "entities": [
                [1, {"type":"point", "position":{"x":0.0,"y":0.0}}],
                [2, {"type":"point", "position":{"x":20.0,"y":0.0}}],
                [3, {"type":"point", "position":{"x":20.0,"y":30.0}}],
                [4, {"type":"point", "position":{"x":0.0,"y":30.0}}],
                [5, {"type":"line","start":1,"end":2}],
                [6, {"type":"line","start":2,"end":3}],
                [7, {"type":"line","start":3,"end":4}],
                [8, {"type":"line","start":4,"end":1}]
            ],
            "constraints": [
                [1, {"type":"horizontal","entity":5}],
                [2, {"type":"vertical","entity":6}],
                [3, {"type":"horizontal","entity":7}],
                [4, {"type":"vertical","entity":8}],
                [5, {"type":"origin_coincident","entity":1}]
            ]
        });
        assert_eq!(unmeasured_rectangle(&snapshot), Some((20.0, 30.0)));
        snapshot["constraints"].as_array_mut().unwrap().push(json!([
            6, {"type":"distance","from":5,"to":null,"value":20.0}
        ]));
        assert_eq!(unmeasured_rectangle(&snapshot), None);

        let sample = || {
            Candidate(Finding {
                title: "Check the box width".into(),
                observation: "Annie observed an authored rectangle".into(),
                action: "Measure the adjacent side".into(),
                body_id: Some(1),
                lesson: Some("box-width".into()),
            })
        };
        assert!(sample()
            .select(&json!({"viewport_choice": "outside-the-allowlist"}))
            .is_none());
        assert!(sample()
            .select(&json!({"viewport_choice": ID, "unsafe_text":"not used"}))
            .is_some_and(|finding| finding.body_id == Some(1)
                && finding.action == "Measure the adjacent side"));
    }
}
