//! Two bench samples dimensioned by the measured rise and run. The seats
//! are proposed stock sizes. A two-face reading cannot certify support.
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
    fixed: DraftText,
    loose: DraftText,
}
static BOOK: LazyLock<Book> = LazyLock::new(|| {
    serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../assets/annie/learning/cover-choices.json"
    )))
    .expect("cover choices")
});

#[derive(Clone, Copy, PartialEq)]
pub(in super::super) struct Plan {
    across: f64,
    rise: f64,
}

impl Plan {
    pub(in super::super) fn new(pair: super::super::measure::PlanePair) -> Option<Self> {
        let across = pair.across();
        (pair.same_facing
            && pair.diagonal()
            && (0.001..=999.).contains(&pair.spacing)
            && (0.001..=991.).contains(&across))
        .then_some(Self {
            across,
            rise: pair.spacing,
        })
    }
    fn length(self) -> f64 {
        self.across + 8.
    }
    fn fill(self, line: &str) -> String {
        use super::super::annie_tutor::mm;
        line.replace("{rise}", &mm(self.rise))
            .replace("{across}", &mm(self.across))
            .replace("{length}", &mm(self.length()))
    }
    pub(in super::super) fn question(self) -> super::super::annie::Finding {
        let c = &BOOK.plan;
        super::super::annie::Finding {
            title: c.title.clone(),
            observation: self.fill(&c.observation),
            action: c.action.clone(),
            lesson: None,
            body_id: None,
        }
    }
    fn build(self, integral: bool) -> Result<Arc<Idea>, String> {
        let engine = plate_stock(self.length(), 8., 2.)?;
        let (name, y, op, targets, copy) = if integral {
            let plate = engine
                .solid_scene_snapshot()
                .bodies
                .first()
                .ok_or("Missing strip")?
                .id;
            ("Fixed lip", 0., "join", json!([plate]), &BOOK.fixed)
        } else {
            // A new sketch snaps its first point. Start on the 10 mm grid,
            // with 2 mm of daylight between the separate parts.
            ("Loose spacer", 10., "new_body", json!([]), &BOOK.loose)
        };
        call(
            &engine,
            "sketch_begin",
            json!({"name":name,"plane":{"type":"origin_plane","plane":"xy"}}),
        )?;
        call(
            &engine,
            "sketch_add_rectangle_locked",
            json!({"mode":"two_point","anchor":{"x":0,"y":y},
            "corner_hint":{"x":4.,"y":y+8.},"width_text":"4","height_text":"8","ctrl_held":false}),
        )?;
        call(&engine, "sketch_finish", json!({}))?;
        call(
            &engine,
            "solid_extrude",
            json!({"sketch_name":name,"profile_indices":[0],"operation":op,
            "extent":{"type":"distance","distance":self.rise},"flip":integral,"taper_angle_deg":0,"target_body_ids":targets}),
        )?;
        let scene = engine.solid_scene_snapshot();
        let correct = match (integral, scene.bodies.as_slice()) {
            (true, [one]) => {
                plate_extents(one, [self.length(), 8., 2.])
                    && flat(one, 2., 1., self.length() * 8.)
                    && flat(one, 0., -1., (self.length() - 4.) * 8.)
                    && flat(one, -self.rise, -1., 32.)
            }
            (false, [a, b]) => {
                let (bar, block) = if plate_extents(a, [self.length(), 8., 2.]) {
                    (a, b)
                } else {
                    (b, a)
                };
                plate_extents(bar, [self.length(), 8., 2.])
                    && flat(bar, 0., -1., self.length() * 8.)
                    && flat(block, 0., -1., 32.)
                    && flat(block, self.rise, 1., 32.)
                    && [
                        (0usize, -1_f64, 0_f64),
                        (0, 1., 4.),
                        (1, -1., 10.),
                        (1, 1., 18.),
                    ]
                    .into_iter()
                    .all(|(axis, sign, pos)| {
                        block.faces.iter().filter_map(|f| f.plane).any(|p| {
                            (p.normal[axis] - sign).abs() < 1e-9
                                && (p.origin[axis] - pos).abs() < 1e-6
                        })
                    })
            }
            _ => false,
        };
        if !correct
            || !scene.errors.is_empty()
            || scene.bodies.iter().any(|b| !b.display_warnings.is_empty())
        {
            return Err("Cover seats did not rebuild as planned".into());
        }
        finish_solids(
            engine,
            &copy.name,
            self.fill(&copy.observation),
            &copy.action,
            if integral { 1 } else { 2 },
        )
        .map(Arc::new)
    }
    pub(super) fn studies(self) -> Result<Vec<Arc<Idea>>, &'static str> {
        let lip = self
            .build(true)
            .map_err(|_| "I couldn’t verify the fixed lip. Check the rise between the two pads.")?;
        let spacer = self.build(false).map_err(|_| {
            "I couldn’t verify a separate spacer. Check its height and the gap beside the strip."
        })?;
        Ok(vec![lip, spacer])
    }
}

fn flat(body: &limo_cad_solid::BodyDto, z: f64, sign: f64, area: f64) -> bool {
    body.faces.iter().any(|f| {
        f.plane
            .is_some_and(|p| (p.normal[2] - sign).abs() < 1e-9 && (p.origin[2] - z).abs() < 1e-6)
            && f.signature
                .as_ref()
                .is_some_and(|s| s.wire_count == 1 && (s.area - area).abs() < 1e-5)
    })
}
