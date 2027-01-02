//! Bounded viewport findings derived from completed CAD records.
use super::Finding;
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, BTreeSet};

const BOX_WIDTH: &str = "box_width_driving_length";
const HOLE_LIGAMENT: &str = "hole_edge_ligament";
const TOLERANCE_MM: f64 = 1.0e-6;

pub struct Candidate(Finding, &'static str);

impl Candidate {
    pub fn id(&self) -> &'static str {
        self.1
    }

    pub fn into_finding(self) -> Finding {
        self.0
    }

    pub fn evidence(&self) -> Value {
        json!({
            "id": self.id(),
            "title": self.0.title,
            "observation": self.0.observation,
            "action": self.0.action,
            "body_id": self.0.body_id,
            "lesson": self.0.lesson
        })
    }

    pub fn select(self, report: &Value) -> Option<Finding> {
        (report["viewport_choice"].as_str() == Some(self.id())).then_some(self.0)
    }
}

pub fn for_model(model: &Map<String, Value>, practice: bool) -> Option<Candidate> {
    if let Some(failure) = operation_failure(model) {
        return Some(failure);
    }
    if practice {
        return rectangular_design(model, true);
    }
    rectangular_design(model, false).or_else(|| reference_dimensions(model))
}

fn rectangular_design(model: &Map<String, Value>, practice: bool) -> Option<Candidate> {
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
    if let Some(holes) = model.get("holes").and_then(Value::as_array) {
        if !holes.is_empty() {
            let [hole] = holes.as_slice() else {
                return None;
            };
            let plate = plate_hole(model, sketch, extrusion, hole, body_id)?;
            return if practice {
                Some(practice_feedback(plate))
            } else {
                plate_ligament(plate)
            };
        }
    }
    if practice {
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
    }, BOX_WIDTH))
}

fn reference_dimensions(model: &Map<String, Value>) -> Option<Candidate> {
    let history = &model.get("document")?["history"];
    let count = usize::try_from(history["rollback_index"].as_u64()?).ok()?;
    let active: BTreeSet<_> = history["features"]
        .as_array()?
        .get(..count)?
        .iter()
        .filter(|feature| feature["suppressed"] == false && feature["status"]["state"] == "ok")
        .filter_map(|feature| feature["id"].as_u64())
        .collect();
    let sketches: BTreeMap<_, _> = model
        .get("sketches")?
        .as_array()?
        .iter()
        .filter(|sketch| {
            sketch["feature_id"]
                .as_u64()
                .is_some_and(|id| active.contains(&id))
        })
        .filter_map(|sketch| Some((sketch["name"].as_str()?, &sketch["snapshot"])))
        .collect();
    let hidden = model.get("visibility")?["hidden_body_ids"].as_array()?;
    for extrusion in model.get("extrudes")?.as_array()? {
        let Some((snapshot, [body])) = extrusion["sketch_name"]
            .as_str()
            .and_then(|name| sketches.get(name))
            .zip(extrusion["new_body_ids"].as_array().map(Vec::as_slice))
        else {
            continue;
        };
        let Some(body_id) = body.as_u64().filter(|id| *id > 0) else {
            continue;
        };
        if !extrusion["feature_id"]
            .as_u64()
            .is_some_and(|id| active.contains(&id))
            || hidden.contains(body)
        {
            continue;
        }
        let Some((params, modes)) = snapshot["dim_params"]
            .as_object()
            .zip(snapshot["dim_modes"].as_object())
        else {
            continue;
        };
        if !params.is_empty()
            || modes.is_empty()
            || !modes
                .values()
                .all(|mode| mode.as_str() == Some("reference"))
        {
            continue;
        }
        let count = modes.len();
        let dimensions = if count == 1 {
            "one reference dimension"
        } else {
            "only reference dimensions"
        };
        return Some(Candidate(Finding {
            title: "Check which dimensions drive the part".into(),
            observation: format!("The source of extruded body {body_id} has {dimensions}. Reference dimensions report a measurement."),
            action: "Edit the source sketch and check which constraints should drive the intended size.".into(),
            body_id: Some(body_id),
            lesson: None,
        }, "extrusion_reference_dimensions"));
    }
    None
}

/// Start with the first active failure in history. Later failures may be
/// downstream symptoms. Engine messages classify the failure for the card.
fn operation_failure(model: &Map<String, Value>) -> Option<Candidate> {
    let history = &model.get("document")?["history"];
    let features = history["features"].as_array()?;
    let active = usize::try_from(history["rollback_index"].as_u64()?).ok()?;
    let (index, feature) = features
        .get(..active)?
        .iter()
        .enumerate()
        .find(|(_, feature)| {
            feature["suppressed"] == false && feature["status"]["state"] == "error"
        })?;
    let step = index + 1;
    let name = feature["name"].as_str().filter(|name| {
        !name.is_empty()
            && name.chars().count() <= 32
            && name
                .chars()
                .all(|ch| ch.is_alphanumeric() || matches!(ch, ' ' | '-' | '_'))
    });
    let label = name.map_or_else(
        || format!("Step {step}"),
        |name| format!("Step {step} ({name})"),
    );
    let error = feature["status"]["message"].as_str().unwrap_or_default();

    let target_body_missing = error
        .strip_prefix("Broken history reference: target body ")
        .and_then(|detail| detail.strip_suffix(" is not available"))
        .is_some_and(|id| id.parse::<u64>().is_ok());
    let (observation, action) = if feature["kind"] == "hole"
        && (target_body_missing || error == "hole target body is missing")
    {
        (
            format!("{label} could not rebuild. Its hole target body is missing."),
            "In Design History, check which earlier feature creates the hole's target body.",
        )
    } else if error.starts_with("Broken reference:")
        || error.starts_with("Broken history reference:")
        || matches!(
            error,
            "referenced Extrude source face changed or no longer exists"
                | "referenced fillet edge no longer exists"
                | "referenced chamfer edge no longer exists"
                | "referenced Shell face no longer exists"
                | "referenced external-thread cylinder no longer exists"
        )
    {
        (
            format!("{label} could not rebuild because a reference is missing."),
            "Open that step in Design History. Check its sketch, face or edge against the preceding model.",
        )
    } else {
        (
            format!("{label} is the first active step with a rebuild error."),
            "Open that step in Design History. Check its inputs, then rebuild before editing later steps.",
        )
    };
    Some(Candidate(
        Finding {
            title: "Check the first rebuild error".into(),
            observation,
            action: action.into(),
            body_id: None,
            lesson: None,
        },
        "first_rebuild_error",
    ))
}

pub struct PlateHole {
    pub body_id: u64,
    pub diameter: f64,
    pub size: [f64; 3],
    pub center: [f64; 2],
}

/// Read the nominal dimensions of one checked straight rectangular plate and hole.
pub fn plate_through_hole(model: &Map<String, Value>) -> Option<PlateHole> {
    let [sketch] = model.get("sketches")?.as_array()?.as_slice() else {
        return None;
    };
    let [extrusion] = model.get("extrudes")?.as_array()?.as_slice() else {
        return None;
    };
    let [hole] = model.get("holes")?.as_array()?.as_slice() else {
        return None;
    };
    let [body] = extrusion["new_body_ids"].as_array()?.as_slice() else {
        return None;
    };
    if extrusion["operation"] != "new_body"
        || extrusion["profile_indices"] != json!([0])
        || !extrusion["source_face"].is_null()
        || extrusion["taper_angle_deg"].as_f64()? != 0.
        || sketch["plane"] != json!({"type":"origin_plane","plane":"xy"})
        || extrusion["sketch_name"] != sketch["name"]
    {
        return None;
    }
    plate_hole(model, sketch, extrusion, hole, body.as_u64()?)
}

/// Recover nominal geometry only from the supported and completed feature chain.
fn plate_hole(
    model: &Map<String, Value>,
    sketch: &Value,
    extrusion: &Value,
    hole: &Value,
    body_id: u64,
) -> Option<PlateHole> {
    let history = &model.get("document")?["history"];
    let [stock_sketch, stock_extrude, stock_hole] = history["features"].as_array()?.as_slice()
    else {
        return None;
    };
    if history["rollback_index"] != 3
        || ![
            (stock_sketch, sketch, "sketch"),
            (stock_extrude, extrusion, "extrude"),
            (stock_hole, hole, "hole"),
        ]
        .into_iter()
        .all(|(feature, definition, kind)| {
            feature["kind"] == kind
                && feature["id"].as_u64().is_some()
                && feature["id"] == definition["feature_id"]
                && feature["suppressed"] == false
                && feature["status"]["state"] == "ok"
        })
        || ![
            "revolves",
            "sweeps",
            "lofts",
            "ribs",
            "fillets",
            "chamfers",
            "body_features",
        ]
        .into_iter()
        .all(|key| {
            model
                .get(key)
                .and_then(Value::as_array)
                .is_some_and(Vec::is_empty)
        })
        || !plain_visible_body(model, body_id)
        || extrusion["extent"]["type"] != "distance"
        || extrusion["merge_profiles"] != false
        || extrusion["flip"] != false
        || hole["body_id"].as_u64() != Some(body_id)
        || hole["style"] != "simple"
        || hole["extent"]["type"] != "through_all"
        || hole["flip"] != false
        || !hole["thread"].is_null()
        || !hole["position_reference"].is_null()
    {
        return None;
    }

    let depth = extrusion["extent"]["distance"].as_f64()?;
    if depth <= TOLERANCE_MM {
        return None;
    }
    let position = match hole["positions"].as_array()?.as_slice() {
        [] => &hole["position"],
        [single] if single["position_reference"].is_null() => &single["position"],
        _ => return None,
    };
    let basis = &hole["face_basis"];
    let [ox, oy, oz] = vector3(&basis["origin"])?;
    let [ux, uy, uz] = vector3(&basis["u"])?;
    let [vx, vy, vz] = vector3(&basis["v"])?;
    let [nx, ny, nz] = vector3(&basis["normal"])?;
    let near_zero = |value: f64| value.abs() <= TOLERANCE_MM;
    if ![
        uz,
        vz,
        nx,
        ny,
        nz.abs() - 1.0,
        ux.hypot(uy) - 1.0,
        vx.hypot(vy) - 1.0,
        ux * vx + uy * vy,
    ]
    .into_iter()
    .all(near_zero)
        || !((nz > 0.0 && near_zero(oz - depth)) || (nz < 0.0 && near_zero(oz)))
    {
        return None;
    }
    let px = position["x"].as_f64()?;
    let py = position["y"].as_f64()?;
    let x = ox + ux * px + vx * py;
    let y = oy + uy * px + vy * py;
    let (bounds, _) = rectangle(&sketch["snapshot"])?;
    let [xmin, ymin, xmax, ymax] = bounds;
    let plate = PlateHole {
        body_id,
        diameter: hole["diameter"].as_f64()?,
        size: [xmax - xmin, ymax - ymin, depth],
        center: [x - xmin, y - ymin],
    };
    (plate.diameter > 2.0 * TOLERANCE_MM
        && plate
            .center
            .into_iter()
            .zip(plate.size)
            .all(|(center, extent)| center > 0.0 && center < extent))
    .then_some(plate)
}

fn plate_ligament(plate: PlateHole) -> Option<Candidate> {
    let [x, y] = plate.center;
    let [width, length, _] = plate.size;
    let (center_to_edge, edge) = [(x, "−X"), (width - x, "+X"), (y, "−Y"), (length - y, "+Y")]
        .into_iter()
        .min_by(|a, b| a.0.total_cmp(&b.0))?;
    let diameter = plate.diameter;
    let radius = diameter / 2.0;
    let ligament = center_to_edge - radius;
    // A clearly interior bore needs no unsolicited card. This limits review
    // frequency and says nothing about the required ligament for a real part.
    if ligament > radius {
        return None;
    }
    let diameter = millimeters(diameter);
    let observation = if ligament < -TOLERANCE_MM {
        format!(
            "The Ø{diameter} mm hole crosses the {edge} plate edge by {} mm nominally.",
            millimeters(-ligament)
        )
    } else if ligament <= TOLERANCE_MM {
        format!("The Ø{diameter} mm hole nominally touches the {edge} plate edge.")
    } else {
        format!(
            "The Ø{diameter} mm hole leaves {} mm of material to the {edge} plate edge (nominal).",
            millimeters(ligament)
        )
    };
    Some(Candidate(Finding {
        title: "Check the hole-to-edge ligament".into(),
        observation,
        action: "Compare the remaining material with your requirement before changing the hole size or center.".into(),
        body_id: Some(plate.body_id),
        lesson: Some("hole-edge-clearance".into()),
    }, HOLE_LIGAMENT))
}

fn practice_feedback(plate: PlateHole) -> Candidate {
    let [x, y] = plate.center;
    let near = |actual: f64, target: f64| (actual - target).abs() <= 0.001;
    let ligament = x - plate.diameter / 2.0;
    let (title, observation, action) =
        if !plate
            .size
            .into_iter()
            .zip([60.0, 40.0, 6.0])
            .all(|(size, target)| near(size, target))
            || !near(y, 20.0)
        {
            (
                "Keep the practice setup",
                "The exercise uses a 60 × 40 × 6 mm plate and a center 20 mm along Y.".into(),
                "Restore the plate and Y position. Vary only the hole center along X.",
            )
        } else if !near(plate.diameter, 10.0) {
            ("Hold the bore diameter fixed",
             format!("The bore is Ø{} mm. This exercise uses Ø10 mm.", millimeters(plate.diameter)),
             "Set the bore to Ø10 mm. Then change only its X center to leave 3 mm at the −X edge.")
        } else if near(ligament, 3.0) {
            (
                "Practice check passed",
                "The Ø10 mm hole leaves 3 mm to the −X edge.".into(),
                "Explain why moving the center changed the ligament by the same distance.",
            )
        } else {
            let observation = if ligament < -TOLERANCE_MM {
                format!(
                    "The hole crosses the −X edge by {} mm. Aim for 3 mm of material.",
                    millimeters(-ligament)
                )
            } else if ligament <= TOLERANCE_MM {
                "The hole touches the −X edge. Aim for 3 mm of material.".into()
            } else {
                format!(
                    "The hole leaves {} mm at the −X edge. Aim for 3 mm.",
                    millimeters(ligament)
                )
            };
            let action = if ligament < 3.0 {
                "Keep Ø10 mm. Move the center farther from that edge and check again."
            } else {
                "Keep Ø10 mm. Move the center closer to that edge and check again."
            };
            ("Try another center position", observation, action)
        };
    Candidate(
        Finding {
            title: title.into(),
            observation,
            action: action.into(),
            body_id: Some(plate.body_id),
            lesson: None,
        },
        "hole_edge_practice",
    )
}

fn plain_visible_body(model: &Map<String, Value>, body_id: u64) -> bool {
    let Some(hidden) = model
        .get("visibility")
        .and_then(|v| v["hidden_body_ids"].as_array())
    else {
        return false;
    };
    let Some(assembly) = model.get("assembly") else {
        return false;
    };
    let structure = &assembly["component_structure"];
    let Some([occurrence]) = structure["occurrences"].as_array().map(Vec::as_slice) else {
        return false;
    };
    let Some([definition]) = structure["definitions"].as_array().map(Vec::as_slice) else {
        return false;
    };
    !hidden.contains(&json!(body_id))
        && assembly["joints"].as_array().is_some_and(Vec::is_empty)
        && occurrence["visible"] == true
        && occurrence["parent_occurrence_id"].is_null()
        && occurrence["component_id"].as_u64().is_some()
        && occurrence["component_id"] == definition["id"]
        && identity_pose(&occurrence["local_pose"])
        && identity_pose(&definition["local_coordinate_system"])
        && definition["body_ids"] == json!([body_id])
}

fn identity_pose(pose: &Value) -> bool {
    let Some([x, y, z, w]) = pose["rotation"].as_array().map(Vec::as_slice) else {
        return false;
    };
    vector3(&pose["translation"]) == Some([0.0; 3])
        && [x, y, z]
            .into_iter()
            .all(|value| value.as_f64() == Some(0.0))
        && w.as_f64().is_some_and(|value| value.abs() == 1.0)
}

fn vector3(value: &Value) -> Option<[f64; 3]> {
    let [x, y, z] = value.as_array()?.as_slice() else {
        return None;
    };
    Some([x.as_f64()?, y.as_f64()?, z.as_f64()?])
}

fn millimeters(length: f64) -> String {
    let precision = if length < 0.001 { 6 } else { 3 };
    format!("{length:.precision$}")
        .trim_end_matches('0')
        .trim_end_matches('.')
        .to_owned()
}

/// Return the two free lengths only for an origin-anchored rectangle
/// with just horizontal and vertical guides and no size constraints.
pub fn unmeasured_rectangle(snapshot: &Value) -> Option<(f64, f64)> {
    let constraints = snapshot["constraints"].as_array()?;
    if constraints.len() != 5 {
        return None;
    }
    let (bounds, (points, mut sides)) = rectangle(snapshot)?;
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
    let [xmin, ymin, xmax, ymax] = bounds;
    (anchored && sides.is_empty()).then_some((xmax - xmin, ymax - ymin))
}

/// Recognize one closed, axis-aligned rectangle in a published sketch.
pub fn rectangular_profile_bounds(snapshot: &Value) -> Option<[f64; 4]> {
    rectangle(snapshot).map(|(bounds, _)| bounds)
}

/// Verify the two width experiments from the actual line directions, relation
/// endpoints and dimension modes. Matching extents alone do not prove intent.
/// This intentionally accepts only the two teaching profiles, not arbitrary
/// constraint systems that might also produce a square.
pub fn workshop_width_profile(snapshot: &Value, linked: bool) -> Option<[f64; 4]> {
    let (bounds, (points, sides)) = rectangle(snapshot)?;
    let [x0, y0, x1, y1] = bounds;
    let modes = snapshot["dim_modes"].as_object()?;
    let mut anchors = 0;
    let mut guides = BTreeSet::new();
    let mut equality = 0;
    let mut driven = BTreeSet::new();
    let mut ids = BTreeSet::new();
    for row in snapshot["constraints"].as_array()? {
        let (id, c) = pair(row)?;
        if !ids.insert(id) {
            return None;
        }
        match c["type"].as_str()? {
            "origin_coincident" => {
                let &(x, y) = points.get(&c["entity"].as_u64()?)?;
                if x.abs() > TOLERANCE_MM || y.abs() > TOLERANCE_MM {
                    return None;
                }
                anchors += 1;
            }
            kind @ ("horizontal" | "vertical") => {
                let line = c["entity"].as_u64()?;
                if *sides.get(&line)? != kind || !guides.insert(line) {
                    return None;
                }
            }
            "equal" if linked => {
                let a = sides.get(&c["a"].as_u64()?)?;
                let b = sides.get(&c["b"].as_u64()?)?;
                if a == b || ((x1 - x0) - (y1 - y0)).abs() > TOLERANCE_MM {
                    return None;
                }
                equality += 1;
            }
            "distance" if c["to"].is_null() => {
                let direction = *sides.get(&c["from"].as_u64()?)?;
                let span = if direction == "horizontal" {
                    x1 - x0
                } else {
                    y1 - y0
                };
                if modes.get(&id.to_string())? != "driving"
                    || (span - c["value"].as_f64()?).abs() > TOLERANCE_MM
                    || !driven.insert(direction)
                {
                    return None;
                }
            }
            _ => return None,
        }
    }
    (anchors == 1
        && guides.len() == 4
        && equality == usize::from(linked)
        && driven.contains("horizontal")
        && driven.contains("vertical") != linked)
        .then_some(bounds)
}

type PointMap = BTreeMap<u64, (f64, f64)>;
type SideMap = BTreeMap<u64, &'static str>;

fn rectangle(snapshot: &Value) -> Option<([f64; 4], (PointMap, SideMap))> {
    let entities = snapshot["entities"].as_array()?;
    if entities.len() != 8 {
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
            "line" if entity["construction"] != true => {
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
    for (id, (start, end)) in lines {
        let (sx, sy) = points.get(&start)?;
        let (ex, ey) = points.get(&end)?;
        let dx = (sx - ex).abs();
        let dy = (sy - ey).abs();
        let direction = match (dx > TOLERANCE_MM, dy > TOLERANCE_MM) {
            (true, false) => "horizontal",
            (false, true) => "vertical",
            _ => return None,
        };
        if !unique_edges.insert((start.min(end), start.max(end))) {
            return None;
        }
        sides.insert(id, direction);
        *degrees.entry(start).or_insert(0) += 1;
        *degrees.entry(end).or_insert(0) += 1;
    }
    if degrees.len() != 4
        || degrees.values().any(|degree| *degree != 2)
        || sides.values().filter(|side| **side == "horizontal").count() != 2
    {
        return None;
    }
    let bounds = points.values().fold(
        [
            f64::INFINITY,
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::NEG_INFINITY,
        ],
        |[xmin, ymin, xmax, ymax], &(x, y)| [xmin.min(x), ymin.min(y), xmax.max(x), ymax.max(y)],
    );
    let [xmin, ymin, xmax, ymax] = bounds;
    // All four distinct corners must be present. A cycle alone also admits
    // degenerate paths through coincident points or near-collinear segments.
    let mut corners = BTreeSet::new();
    for &(x, y) in points.values() {
        let ix = if (x - xmin).abs() <= TOLERANCE_MM {
            0
        } else if (x - xmax).abs() <= TOLERANCE_MM {
            1
        } else {
            return None;
        };
        let iy = if (y - ymin).abs() <= TOLERANCE_MM {
            0
        } else if (y - ymax).abs() <= TOLERANCE_MM {
            1
        } else {
            return None;
        };
        corners.insert((ix, iy));
    }
    (corners.len() == 4).then_some((bounds, (points, sides)))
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
            Candidate(
                Finding {
                    title: "Check the box width".into(),
                    observation: "Annie observed an authored rectangle".into(),
                    action: "Measure the adjacent side".into(),
                    body_id: Some(1),
                    lesson: Some("box-width".into()),
                },
                BOX_WIDTH,
            )
        };
        assert!(sample()
            .select(&json!({"viewport_choice": "outside-the-allowlist"}))
            .is_none());
        assert!(sample()
            .select(&json!({"viewport_choice": BOX_WIDTH, "unsafe_text":"not used"}))
            .is_some_and(|finding| finding.body_id == Some(1)
                && finding.action == "Measure the adjacent side"));
    }
}
