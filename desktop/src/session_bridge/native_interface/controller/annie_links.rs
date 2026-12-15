//! Measured center spacing drives both designs. Bore and stock sizes are
//! proposals. Neither the two points nor these checks prove swept clearance.
use super::*;
use serde::Deserialize;
use std::sync::LazyLock;

#[derive(Deserialize)]
struct DraftText {
    name: String,
    observation: String,
    action: String,
}
#[derive(Deserialize)]
struct Book {
    plan: super::super::annie_tutor::Card,
    bar: DraftText,
    corner: DraftText,
}
static BOOK: LazyLock<Book> = LazyLock::new(|| {
    serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../assets/annie/learning/link-designs.json"
    )))
    .expect("link and bell crank")
});

#[derive(Clone, Copy, PartialEq)]
pub(in super::super) struct Plan {
    span: f64,
    bore: f64,
}

impl Plan {
    pub(in super::super) fn new(span: f64) -> Option<Self> {
        // The short arm needs room for two bores and the web between them.
        (4.0..=500.).contains(&span).then_some(Self {
            span,
            bore: if span >= 12. { 3. } else { 1. },
        })
    }

    fn fill(self, line: &str) -> String {
        use super::super::annie_tutor::mm;
        line.replace("{span}", &mm(self.span))
            .replace("{arm}", &mm(self.span / 2.))
            .replace("{bore}", &mm(self.bore))
    }
    pub(in super::super) fn question(self) -> super::super::annie::Finding {
        let c = &BOOK.plan;
        super::super::annie::Finding {
            title: c.title.clone(),
            observation: self.fill(&c.observation),
            action: self.fill(&c.action),
            lesson: None,
            body_id: None,
        }
    }

    fn build(self, corner: bool) -> Result<Arc<Idea>, String> {
        let width = 3. * self.bore;
        let depth = if self.bore == 1. { 1. } else { 2. };
        let length = self.span + width;
        let arm = if corner { self.span / 2. } else { 0. };
        let engine = plate_stock(length, width, depth)?;
        let pivot = width / 2.;
        let mut holes = vec![[pivot, pivot], [pivot + self.span, pivot]];
        if corner {
            let stock = engine.solid_scene_snapshot().bodies[0].id;
            call(
                &engine,
                "sketch_begin",
                json!({"name":"Short arm","plane":{"type":"origin_plane","plane":"xy"}}),
            )?;
            call(
                &engine,
                "sketch_add_rectangle_locked",
                json!({
                    "mode":"two_point","anchor":{"x":0,"y":0},
                    "corner_hint":{"x":width,"y":width+arm},
                    "width_text":annie_tutor::mm(width),"height_text":annie_tutor::mm(width+arm),
                    "ctrl_held":false
                }),
            )?;
            call(&engine, "sketch_finish", json!({}))?;
            call(
                &engine,
                "solid_extrude",
                json!({
                    "sketch_name":"Short arm","profile_indices":[0],"operation":"join",
                    "extent":{"type":"distance","distance":depth},"flip":false,
                    "taper_angle_deg":0,"target_body_ids":[stock]
                }),
            )?;
            holes.push([pivot, pivot + arm]);
        }
        for &[x, y] in &holes {
            drill(&engine, x, y, self.bore)?;
        }
        let scene = engine.solid_scene_snapshot();
        let [body] = scene.bodies.as_slice() else {
            return Err("Check the joined stock".into());
        };
        let area = width * (length + arm)
            - holes.len() as f64 * std::f64::consts::PI * (self.bore / 2.).powi(2);
        if !scene.errors.is_empty()
            || !body.display_warnings.is_empty()
            || !plate_extents(body, [length, width + arm, depth])
            || !verified(body, &holes, depth, self.bore, area)
        {
            return Err("Check outline and through holes".into());
        }
        let text = if corner { &BOOK.corner } else { &BOOK.bar };
        finish(
            engine,
            &text.name,
            self.fill(&text.observation),
            &text.action,
        )
        .map(Arc::new)
    }
    pub(super) fn studies(self) -> Result<Vec<Arc<Idea>>, &'static str> {
        let bar = self
            .build(false)
            .map_err(|_| "I couldn’t verify both holes in the straight link.")?;
        let crank = self
            .build(true)
            .map_err(|_| "I couldn’t verify the elbow and all three holes.")?;
        Ok(vec![bar, crank])
    }
}

// Check both mouths against the proposed positions, including the perpendicular
// offset. A plausible outer box can also contain a missing arm or a blind hole.
fn verified(
    body: &limo_cad_solid::BodyDto,
    holes: &[[f64; 2]],
    depth: f64,
    bore: f64,
    area: f64,
) -> bool {
    let rims: Vec<_> = body
        .edges
        .iter()
        .filter_map(|e| e.circle)
        .filter(|c| c.closed)
        .collect();
    rims.len() == 2 * holes.len()
        && [(0., -1.), (depth, 1.)].into_iter().all(|(z, sign)| {
            let face_area: f64 = body
                .faces
                .iter()
                .filter_map(|f| {
                    let p = f.plane?;
                    ((p.normal[2] - sign).abs() < 1e-9 && (p.origin[2] - z).abs() < 1e-6)
                        .then_some(f.signature.as_ref()?.area)
                })
                .sum();
            (face_area - area).abs() < 2e-5
                && holes.iter().all(|&[x, y]| {
                    rims.iter().any(|c| {
                        (c.radius - bore / 2.).abs() < 1e-6
                            && (c.center.x - x).abs() < 1e-6
                            && (c.center.y - y).abs() < 1e-6
                            && (c.center.z - z).abs() < 1e-6
                            && c.normal.z.abs() > 0.999999
                    })
                })
        })
}
