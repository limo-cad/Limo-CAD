//! Rehearse a history edit on a separate engine. Keep the input stage, live
//! model, selection and Undo stack untouched, even on a rejected rebuild.
use super::super::controller::worker;
use super::*;
use bevy::math::{DQuat, DVec3};
use limo_cad_occt::measurement::{MeasurementRequest, MeasurementSelection, MeasurementTarget};
use std::collections::BTreeMap;

pub(super) struct Trial {
    generation: u64,
    lines: Vec<String>,
}

impl Editor {
    pub(super) fn trial_lines(&self) -> Option<&[String]> {
        self.trial
            .as_ref()
            .filter(|t| t.generation == self.form.edit_generation())
            .map(|t| t.lines.as_slice())
    }
}

type Place = (u64, Option<u64>);
type Bounds = [DVec3; 2];

/// Use displayed positions, including rotated and repeated parts. A box is
/// approximate and cannot certify a fit, a hole, or the rest of a motion.
fn bounds(frame: &ViewportModel) -> Option<BTreeMap<Place, Bounds>> {
    let mut boxes = BTreeMap::new();
    for body in &frame.document.scene.bodies {
        if body.mesh.positions.is_empty() || !body.display_warnings.is_empty() {
            return None;
        }
        let mut add = |id, translation: [f64; 3], rotation: [f64; 4]| {
            let spin = DQuat::from_array(rotation).normalize();
            let offset = DVec3::from_array(translation);
            let mut lo = DVec3::splat(f64::INFINITY);
            let mut hi = -lo;
            for p in body.mesh.positions.as_chunks::<3>().0 {
                let p = spin * DVec3::from_array(p.map(f64::from)) + offset;
                if !p.is_finite() {
                    return None;
                }
                lo = lo.min(p);
                hi = hi.max(p);
            }
            boxes.insert((body.id.0, id), [lo, hi]);
            Some(())
        };
        let mut placed = false;
        for pose in frame
            .instance_body_poses
            .iter()
            .filter(|p| p.body_id == body.id)
        {
            placed = true;
            add(Some(pose.occurrence_id.0), pose.translation, pose.rotation)?;
        }
        if !placed {
            if let Some(pose) = frame.body_poses.iter().find(|p| p.body_id == body.id) {
                add(None, pose.translation, pose.rotation)?;
            } else {
                add(None, [0.; 3], [0., 0., 0., 1.])?;
            }
        }
    }
    Some(boxes)
}

fn mm(n: f64) -> String {
    if n.abs() < 0.0005 {
        return "0".into();
    }
    format!("{n:.3}")
        .trim_end_matches('0')
        .trim_end_matches('.')
        .to_owned()
}

// One body, one copy. Measure the solid itself to catch an internal
// detail even when all six outside limits stay the same.
fn volume(engine: &AppState, frame: &ViewportModel) -> Option<f64> {
    let [body] = frame.document.scene.bodies.as_slice() else {
        return None;
    };
    let occurrence_id = match frame.instance_body_poses.as_slice() {
        [p] if p.visible && p.body_id == body.id => Some(p.occurrence_id.0),
        [] => None,
        _ => return None,
    };
    let request = MeasurementRequest {
        selections: vec![MeasurementSelection {
            body_id: body.id,
            occurrence_id,
            target: MeasurementTarget::Body,
        }],
    };
    let v = engine
        .prepare_measurement_review(&request)
        .ok()?
        .inspect()
        .ok()?
        .report()
        .selections
        .first()?
        .volume?;
    (v.is_finite() && v > 0.).then_some(v)
}

fn compare(
    before: &ViewportModel,
    after: &ViewportModel,
    names: &HashMap<BodyId, String>,
) -> Vec<String> {
    let (Some(old), Some(new)) = (bounds(before), bounds(after)) else {
        return vec!["The display mesh is incomplete.".into()];
    };
    if old.keys().ne(new.keys()) {
        return vec![
            format!("Placements changed · {} → {}", old.len(), new.len()),
            "Check which bodies remain in Browser.".into(),
        ];
    }
    let mut lines = Vec::new();
    for (&(id, copy), a) in &old {
        let b = new[&(id, copy)];
        for (i, axis) in ["X", "Y", "Z"].into_iter().enumerate() {
            let range = |v: &Bounds| format!("{} to {}", mm(v[0][i]), mm(v[1][i]));
            if range(a) == range(&b) {
                continue;
            }
            let label = names
                .get(&BodyId(id))
                .cloned()
                .unwrap_or_else(|| format!("B{id}"));
            let label = match copy {
                Some(c) if old.keys().filter(|(b, _)| *b == id).nth(1).is_some() => {
                    format!("{label} · copy {c}")
                }
                _ => label,
            };
            lines.push(format!(
                "{label}   {axis}    {}  →  {}",
                range(a),
                range(&b)
            ));
        }
    }
    if lines.len() > 12 {
        let other = lines.len() - 12;
        lines.truncate(12);
        lines.push(format!(
            "Plus {other} changed ranges. Inspect the other parts too."
        ));
    }
    if lines.is_empty() {
        lines.push("Same rounded limits. Check inside for cuts.".into());
    }
    lines
}

pub(super) fn begin(world: &mut World, editor: &mut Editor) -> Result<Value, String> {
    if editor.trial_lines().is_some() {
        editor.trial = None;
        return Ok(json!({"hidden":true}));
    }
    if let Some(placement) = editor.hole_placement {
        placement.validate(world, &editor.snapshot)?;
    }
    let stage = editor
        .stage
        .clone()
        .ok_or("Open a history step to try a rebuild")?;
    let before = editor
        .original_view
        .clone()
        .ok_or("Reopen the feature to compare it")?;
    let (op, args) = editor
        .form
        .trial_payload(&editor.snapshot.model(editor.form.parameter_sketch()))?;
    let names = before
        .document
        .scene
        .bodies
        .iter()
        .filter_map(|b| {
            let feature = editor
                .snapshot
                .document
                .features
                .iter()
                .find(|f| f.id == b.feature_id)?;
            let name = feature
                .name
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ");
            if name.is_empty() {
                return None;
            }
            Some((
                b.id,
                if name.chars().count() > 16 {
                    format!(
                        "{}… · B{}",
                        name.chars().take(13).collect::<String>(),
                        b.id.0
                    )
                } else {
                    format!("{name} · B{}", b.id.0)
                },
            ))
        })
        .collect();
    let generation = editor.form.edit_generation();
    let form_id = editor.id;
    let receipt = editor.snapshot.receipt.clone();
    worker::enqueue_document_io(
        world,
        "trial_feature_rebuild".into(),
        move |services, guard| {
            let original =
                with_receipt(&services.bridge, &services.engine, &receipt.owner, |now| {
                    if now != receipt {
                        return Err("The model changed. Reopen the feature.".into());
                    }
                    guard.validate()?;
                    Ok(volume(&services.engine, &before))
                })?;
            let value = match stage.rehearse(op, &args) {
                Ok((copy, solved, later)) => {
                    let after = model_snapshot(&copy);
                    let mut lines = vec![match later {
                        0 => "Trial only · Last active step".to_owned(),
                        1 => "Trial only · Includes one later step".to_owned(),
                        n => format!("Trial only · Includes {n} later steps"),
                    }];
                    if solved {
                        lines.push("Mesh limits (mm)   ·   Now → Trial".into());
                        lines.extend(compare(&before, &after, &names));
                        if let (Some(a), Some(b)) = (original, volume(&copy, &after)) {
                            lines.push(format!("Volume (mm³)   {} → {}", mm(a), mm(b)));
                        } else if after.document.scene.bodies.len() > 1 {
                            lines.push("Measure gaps after applying.".into());
                        }
                    } else {
                        lines.push("Solids rebuilt. Check the joint solution.".into());
                        lines.push("Check the mounting faces in Assembly.".into());
                    }
                    json!({"rebuilt":true,"solved":solved,"lines":lines})
                }
                Err(why) => {
                    json!({"rebuilt":false,"lines":["Trial stopped · Nothing applied",why,"Check the first failing step or try a smaller change."]})
                }
            };
            Ok(super::super::NativeMutationResult {
                context: receipt.owner,
                engine_revision: receipt.revision,
                value,
            })
        },
        move |world, services, outcome| {
            let result = outcome?;
            with_receipt(
                &services.bridge,
                &services.engine,
                &result.context,
                |current| {
                    let mut state = world.resource_mut::<NativeFeature>();
                    let Some(editor) = state.editor.as_mut().filter(|e| {
                        e.id == form_id
                            && e.snapshot.receipt == current
                            && current.revision == result.engine_revision
                            && e.form.edit_generation() == generation
                            && !e.form.is_busy()
                    }) else {
                        return Ok(json!({"retired":true}));
                    };
                    let lines = serde_json::from_value(result.value["lines"].clone())
                        .map_err(|e| e.to_string())?;
                    editor.trial = Some(Trial { generation, lines });
                    Ok(result.value)
                },
            )
        },
    )
}
