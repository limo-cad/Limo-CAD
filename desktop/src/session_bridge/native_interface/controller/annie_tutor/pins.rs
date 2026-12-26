//! A pin width and even a clear space at the first pin say nothing about
//! a second pin. Accept only a completed, exact inspection of this pose.
use super::*;
use limo_cad_sketch::InterferenceReportDto;
use limo_cad_solid::SolidSceneDto;

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

// Reject additional features or occurrences, hidden parts, moved instances
// and unfinished history before using the installed boundary representation.
pub(super) fn depth(model: &serde_json::Map<String, Value>) -> Option<f64> {
    let h = &model.get("document")?["history"];
    let steps = h["features"].as_array()?;
    let sketches = model.get("sketches")?.as_array()?;
    let extrudes = model.get("extrudes")?.as_array()?;
    let assembly = model.get("assembly")?;
    let instances = assembly["component_structure"]["occurrences"].as_array()?;
    if steps.len() != 6
        || h["rollback_index"] != 6
        || sketches.len() != 3
        || extrudes.len() != 3
        || instances.len() != 3
        || !assembly["joints"].as_array()?.is_empty()
        || !model.get("visibility")?["hidden_body_ids"]
            .as_array()?
            .is_empty()
        || steps
            .iter()
            .any(|s| s["status"]["state"] != "ok" || s["suppressed"] != false)
    {
        return None;
    }
    for (i, extrude) in extrudes.iter().enumerate() {
        let start = &steps[i * 2];
        let end = &steps[i * 2 + 1];
        let sketch = &sketches[i];
        let id = i as u64 + 1;
        let instance = instances.iter().find(|o| o["id"] == id)?;
        if start["kind"] != "sketch"
            || start["id"].as_u64()? != sketch["feature_id"].as_u64()?
            || end["kind"] != "extrude"
            || end["id"].as_u64()? != extrude["feature_id"].as_u64()?
            || sketch["name"].as_str()? != extrude["sketch_name"].as_str()?
            || sketch["plane"] != json!({"type":"origin_plane","plane":"xy"})
            || extrude["operation"] != "new_body"
            || extrude["profile_indices"] != json!([0])
            || extrude["new_body_ids"] != json!([id])
            || extrude["flip"] != false
            || extrude["taper_angle_deg"] != 0.
            || extrude["extent"]["type"] != "distance"
            || (i != 0 && extrude["extent"]["distance"] != 4.)
            || instance["visible"] != true
            || instance["component_id"] != id
            || !instance["parent_occurrence_id"].is_null()
            || instance["local_pose"]["translation"] != json!([0., 0., 0.])
            || instance["local_pose"]["rotation"] != json!([0., 0., 0., 1.])
        {
            return None;
        }
    }
    let d = extrudes[0]["extent"]["distance"].as_f64()?;
    (d > 0. && steps[1]["name"] == "Extrude1").then_some(d)
}

pub(super) fn matches(scene: &SolidSceneDto, depth: f64) -> bool {
    if !scene.errors.is_empty() || scene.bodies.len() != 3 {
        return false;
    }
    for (id, top, r, centers) in [
        (1, depth, 3.15, &[(12., 10.), (36.4, 9.5), (36.4, 10.5)][..]),
        (2, 4., 3., &[(12., 10.)]),
        (3, 4., 3., &[(36., 10.)]),
    ] {
        let Some(b) = scene.bodies.iter().find(|b| b.id.0 == id) else {
            return false;
        };
        if b.faces.iter().filter(|f| f.cylinder.is_some()).count() != centers.len()
            || b.faces.len() != if id == 1 { 11 } else { 3 }
            || ![(0., -1.), (top, 1.)].iter().all(|&(z, n)| {
                b.faces.iter().any(|f| {
                    f.plane
                        .is_some_and(|p| near(p.origin[2], z) && near(p.normal[2], n))
                })
            })
            || !centers.iter().all(|&(x, y)| {
                b.faces.iter().any(|f| {
                    f.cylinder.as_ref().is_some_and(|c| {
                        near(c.axis.z.abs(), 1.)
                            && near(c.radius, r)
                            && near(c.origin.x, x)
                            && near(c.origin.y, y)
                    })
                })
            })
        {
            return false;
        }
        if id == 1
            && ![(0, 0., -1.), (0, 48., 1.), (1, 0., -1.), (1, 20., 1.)]
                .iter()
                .all(|&(axis, value, normal)| {
                    b.faces.iter().any(|f| {
                        f.plane.is_some_and(|p| {
                            near(p.origin[axis], value) && near(p.normal[axis], normal)
                        })
                    })
                })
        {
            return false;
        }
    }
    true
}

#[derive(Clone, Copy, Debug)]
pub(in super::super) struct Reading {
    depth: f64,
    gap: f64,
    volume: f64,
    limit: f64,
    flagged: bool,
}
impl Reading {
    fn from_report(report: &InterferenceReportDto, limit: f64, depth: f64) -> Option<Self> {
        let pair = |id| {
            report.pairs.iter().find(|p| {
                p.body_a.0 == 1
                    && p.occurrence_a.0 == 1
                    && p.body_b.0 == id
                    && p.occurrence_b.0 == id
            })
        };
        let left = pair(2)?;
        let right = pair(3)?;
        (report.exact
            && !left.interfering
            && near(left.minimum_clearance_mm, 0.15)
            && near(left.overlap_volume_mm3, 0.)
            && right.interfering
            && right.overlap_volume_mm3 > 0.
            && right.overlap_volume_mm3.is_finite()
            && near(right.minimum_clearance_mm, 0.)
            && limit >= 0.
            && limit.is_finite())
        .then_some(Self {
            depth,
            gap: left.minimum_clearance_mm,
            volume: right.overlap_volume_mm3,
            limit,
            flagged: left.below_clearance,
        })
    }
}

#[derive(Default, Clone, Copy)]
pub(in super::super) struct Study {
    first: Option<f64>,
    current: Option<Reading>,
}
impl Study {
    pub(in super::super) fn fill(self, finding: &mut annie::Finding) {
        if let Some(r) = self.current {
            finding.observation = finding
                .observation
                .replace("{volume}", &format!("{:.3}", r.volume))
                .replace("{gap}", &assessment::mm(r.gap))
                .replace("{limit}", &assessment::mm(r.limit));
            if let Some(first) = self.first {
                finding.observation = finding
                    .observation
                    .replace("{first}", &format!("{first:.3}"));
            }
        }
    }
    pub(in super::super) fn answer(self, query: Query) -> Option<annie::Finding> {
        let r = self.current?;
        let key = match query {
            Query::Size(questions::Size::Lid, thickness) => {
                // Only the length shared with the upright 4 mm pins contributes.
                let guess = r.volume / r.depth * thickness.min(4.);
                let mut forecast = questions::pin_card(if thickness > 4. {
                    "pins_taller"
                } else {
                    "pins_guess"
                });
                forecast.title = forecast.title.replace("{lid}", &assessment::mm(thickness));
                forecast.observation = forecast
                    .observation
                    .replace("{guess}", &format!("{guess:.4}"));
                return Some(forecast);
            }
            Query::Lesson("pins_warning") if r.flagged => "pins_limit",
            Query::Lesson("pins_warning") => "pins_ok",
            Query::Lesson("pins_overlap") => "pins_hit",
            Query::Lesson("pins_thin") if self.first.is_some() && r.volume < self.first? => {
                "pins_compare"
            }
            _ => return None,
        };
        let mut answer = questions::pin_card(key);
        self.fill(&mut answer);
        Some(answer)
    }
    pub(super) fn keep_first(&mut self) -> Result<(), String> {
        self.first = Some(self.current.ok_or("Inspect the 4 mm lid again")?.volume);
        Ok(())
    }
}

pub(in super::super) fn current(world: &World, receipt: &DocumentReceipt) -> Option<Study> {
    let l = world.get_resource::<Lesson>()?;
    (l.activity.pins() && l.evidence.as_ref() == Some(receipt)).then_some(l.pins)
}
pub(in super::super) fn invalidate(world: &mut World, owner: &DocumentContext) {
    let Some(mut l) = world.get_resource_mut::<Lesson>() else {
        return;
    };
    if l.document == owner.document_id && l.activity.pins() && l.pins.current.take().is_some() {
        l.evidence = None;
        l.phase = if l.pins.first.is_some() {
            Phase::ReadPins
        } else {
            Phase::Edit
        };
    }
}

// Called only after the inspector has accepted the worker result for this
// document, revision, tab and generation. Showing the tool cannot earn credit.
pub(in super::super) fn checked(
    world: &mut World,
    receipt: DocumentReceipt,
    report: &InterferenceReportDto,
    limit: f64,
) {
    let Some((activity, phase)) = active(world, &receipt.owner) else {
        return;
    };
    if !activity.pins()
        || !annie_cloud::enabled(world)
        || !annie_live::installed(world, &receipt)
        || native_viewport::interface_transient(world)
        || annie::has_rejection(world, &receipt.owner, receipt.revision)
    {
        return;
    }
    let scene = native_viewport::interface_geometry(world).scene.as_ref();
    let (depth, next) = match phase {
        Phase::Edit => (4., Phase::Observed),
        Phase::ReadPins if matches(scene, 4.) => (4., Phase::ReadPins),
        Phase::ReadPins => (2., Phase::PinsChecked),
        _ => return,
    };
    let Some(reading) = Reading::from_report(report, limit, depth) else {
        return;
    };
    if !matches(scene, depth) {
        return;
    }
    let mut l = world.resource_mut::<Lesson>();
    if next == Phase::PinsChecked
        && !l
            .pins
            .first
            .is_some_and(|first| near(first, 2. * reading.volume))
    {
        return;
    }
    l.pins.current = Some(reading);
    l.phase = next;
    l.evidence = Some(receipt);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn annie_two_pin_practice_needs_the_original_placements_and_complete_chain() {
        let saved = limo_cad_project_file::ProjectArchive::decode(
            include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../examples/annie/two-pins/LidC.limo"
            ))
            .to_vec(),
        )
        .unwrap();
        let original: Value = serde_json::from_str(saved.model_json()).unwrap();
        assert_eq!(depth(original.as_object().unwrap()), Some(4.));
        for (path, value) in [
            ("/document/history/rollback_index", json!(5)),
            ("/document/history/features/1/suppressed", json!(true)),
            ("/extrudes/2/extent/distance", json!(2.)),
            ("/visibility/hidden_body_ids", json!([3])),
            (
                "/assembly/component_structure/occurrences/2/local_pose/translation/0",
                json!(0.4),
            ),
            (
                "/assembly/component_structure/occurrences/2/visible",
                json!(false),
            ),
        ] {
            let mut copy = original.clone();
            *copy.pointer_mut(path).unwrap() = value;
            assert_eq!(depth(copy.as_object().unwrap()), None, "{path}");
        }
    }
}
