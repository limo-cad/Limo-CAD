//! Two B2b proposals for incompatible book and closed-door limits.
//! Build separate stock for each cupboard, or keep one shelf and add a
//! removable edge. The second proposal needs a retention design.
use super::*;
use crate::session_bridge::native_interface::controller::shelf::PLANS;
use serde::Deserialize;
use std::sync::LazyLock;

#[derive(Deserialize)]
struct Note {
    name: String,
    evidence: String,
    check: String,
}

#[derive(Deserialize)]
struct Notes {
    pair: Note,
    edge: Note,
}

static NOTES: LazyLock<Notes> = LazyLock::new(|| {
    serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../assets/annie/learning/shelf-drafts.json"
    )))
    .expect("shelf proposals")
});

#[derive(Clone, Copy, PartialEq)]
pub(in super::super) struct Plan {
    width: f64,
    thickness: f64,
    small: f64,
    large: f64,
    ledge: f64,
}

impl Plan {
    pub(in super::super) fn new(width: f64, thickness: f64) -> Option<Self> {
        let [a, b] = &PLANS.cupboards;
        let (atlas, pocket) = if a.book > b.book { (a, b) } else { (b, a) };
        let small = (pocket.book + pocket.door) / 2.;
        let large = (atlas.book + atlas.door) / 2.;
        let ledge = small - pocket.book;
        ((1.0..=999.).contains(&width)
            && (0.1..=999.).contains(&thickness)
            && atlas.book >= pocket.door
            && large > small
            && ledge > 0.
            && large < atlas.door
            && small < 30.
            && pocket.book > 0.)
            .then_some(Self {
                width,
                thickness,
                small,
                large,
                ledge,
            })
    }

    fn add_stock(
        self,
        engine: &AppState,
        name: &str,
        y: f64,
        depth: f64,
        height: f64,
        join: bool,
    ) -> Result<(), String> {
        let targets = if join {
            let solid = engine.solid_scene_snapshot();
            json!([solid.bodies.first().ok_or("Missing shelf")?.id])
        } else {
            json!([])
        };
        call(
            engine,
            "sketch_begin",
            json!({"name":name,"plane":{"type":"origin_plane","plane":"xy"}}),
        )?;
        call(
            engine,
            "sketch_add_rectangle_locked",
            json!({"mode":"two_point", "anchor":{"x":0,"y":y},
                "corner_hint":{"x":self.width,"y":y+depth},
                "width_text":measure::gate_number(self.width), "height_text":measure::gate_number(depth),"ctrl_held":false}),
        )?;
        call(engine, "sketch_finish", json!({}))?;
        call(
            engine,
            "solid_extrude",
            json!({"sketch_name":name,"profile_indices":[0],
            "operation":if join {"join"} else {"new_body"},
            "extent":{"type":"distance","distance":height},"flip":join,"taper_angle_deg":0.,
            "target_body_ids":targets}),
        )?;
        Ok(())
    }
}
// Inspect planar ends and the actual support areas, including the tongue.
// A mesh bounding box alone cannot tell a flat board from the stepped one.
fn plane(
    body: &limo_cad_solid::BodyDto,
    axis: usize,
    normal: f64,
    position: f64,
    area: f64,
) -> bool {
    // OCCT can leave separate coplanar faces across the join.
    let found: f64 = body
        .faces
        .iter()
        .filter(|f| {
            f.plane.is_some_and(|p| {
                (p.normal[axis] - normal).abs() < 1e-9 && (p.origin[axis] - position).abs() < 1e-6
            })
        })
        .filter_map(|f| f.signature.as_ref())
        .filter(|s| s.wire_count == 1)
        .map(|s| s.area)
        .sum();
    found > 0. && (found - area).abs() < 1e-5
}

impl Plan {
    fn build(self, lip: bool) -> Result<Arc<Idea>, String> {
        let h = if lip {
            self.thickness / 2.
        } else {
            self.thickness
        };
        let base = if lip {
            self.small - self.ledge
        } else {
            self.small
        };
        let loose = if lip { self.large - base } else { self.large };
        let w = self.width;
        let engine = plate_stock(w, base, h)?;
        if lip {
            self.add_stock(&engine, "Lower support", 0., self.small, h, true)?;
        }
        self.add_stock(
            &engine,
            if lip { "Lift-off edge" } else { "Atlas shelf" },
            30.,
            loose,
            h,
            false,
        )?;
        let scene = engine.solid_scene_snapshot();
        let [first, second] = scene.bodies.as_slice() else {
            return Err("Expected two shelf parts".into());
        };
        let (main, spare) = if plane(first, 1, -1., 30., w * h) {
            (second, first)
        } else {
            (first, second)
        };
        let ok = scene.errors.is_empty()
            && scene.bodies.iter().all(|b| b.display_warnings.is_empty())
            && spare.faces.len() == 6
            && plane(spare, 1, -1., 30., w * h)
            && plane(spare, 1, 1., 30. + loose, w * h)
            && plane(spare, 0, -1., 0., loose * h)
            && plane(spare, 0, 1., w, loose * h)
            && plane(spare, 2, -1., 0., w * loose)
            && plane(spare, 2, 1., h, w * loose)
            && plane(main, 2, 1., h, w * base)
            && if lip {
                plane(main, 0, -1., 0., (self.small + base) * h)
                    && plane(main, 0, 1., w, (self.small + base) * h)
                    && plane(main, 2, -1., -h, w * self.small)
                    && plane(main, 2, 1., 0., w * self.ledge)
                    && plane(main, 1, 1., self.small, w * h)
                    && plane(main, 1, 1., base, w * h)
                    && plane(main, 1, -1., 0., 2. * w * h)
            } else {
                plate_extents(main, [w, base, h])
            };
        if !ok {
            return Err("The shelf faces did not match the layout".into());
        }
        let note = if lip { &NOTES.edge } else { &NOTES.pair };
        let evidence = note
            .evidence
            .replace("{width}", &measure::gate_number(w))
            .replace("{h}", &measure::gate_number(h))
            .replace("{small}", &measure::gate_number(self.small))
            .replace("{large}", &measure::gate_number(self.large))
            .replace("{base}", &measure::gate_number(base))
            .replace("{loose}", &measure::gate_number(loose))
            .replace("{ledge}", &measure::gate_number(self.ledge));
        finish_solids(engine, &note.name, evidence, &note.check, 2).map(Arc::new)
    }
    pub(super) fn studies(self) -> Result<Vec<Arc<Idea>>, &'static str> {
        Ok(vec![
            self.build(false)
                .map_err(|_| "I couldn’t verify both shelf sizes.")?,
            self.build(true)
                .map_err(|_| "I couldn’t verify the ledge and separate edge.")?,
        ])
    }
}
