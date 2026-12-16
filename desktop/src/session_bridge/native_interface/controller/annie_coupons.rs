//! A pin question or a checked hole range. Both drafts have the same three
//! through bores, so changing the layout doesn't change the fit trial.
use super::*;
use serde::Deserialize;
use std::sync::LazyLock;

#[derive(Deserialize)]
struct Layout {
    name: String,
    observation: String,
    action: String,
}

#[derive(Deserialize)]
struct Layouts {
    row: Layout,
    triangle: Layout,
}

static COPY: LazyLock<Layouts> = LazyLock::new(|| {
    serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../assets/annie/learning/coupon-layouts.json"
    )))
    .expect("coupon layouts")
});

#[derive(Clone, Copy, PartialEq)]
pub(in super::super) struct Plan([f64; 3]);

impl Plan {
    pub(in super::super) fn new(pin: f64) -> Option<Self> {
        (2.0..=20.0)
            .contains(&pin)
            .then_some(Self([pin, pin + 0.3, pin + 0.6]))
    }

    pub(in super::super) fn from_range(range: super::super::measure::FitRange) -> Option<Self> {
        let holes = [range.tight[0], range.nominal_hole, range.loose[0]];
        let [small, center, large] = holes;
        // Use the existing coupon envelope. Do not offer three apparently
        // identical sizes or silently round a checked limit for the brief.
        (small >= 2.
            && large <= 20.6
            && small < center
            && center < large
            && holes.iter().all(|&d| {
                super::super::measure::gate_number(d)
                    .parse::<f64>()
                    .is_ok_and(|shown| (d - shown).abs() <= 8. * f64::EPSILON * d)
            }))
        .then_some(Self(holes))
    }
    pub(in super::super) fn dimensions(self) -> [(&'static str, String); 5] {
        use super::super::measure::gate_number as mm;
        let [pin, middle, large] = self.bores();
        let pitch = self.pitch();
        [
            ("{pin}", mm(pin)),
            ("{middle}", mm(middle)),
            ("{large}", mm(large)),
            ("{pitch}", mm(pitch)),
            ("{square}", mm(2. * pitch)),
        ]
    }

    fn bores(self) -> [f64; 3] {
        self.0
    }

    // Half a pitch to the outside leaves at least 2 mm at the biggest hole.
    fn pitch(self) -> f64 {
        self.bores()[2] + 4.
    }

    fn build(self, triangle: bool) -> Result<Arc<Idea>, String> {
        const DEPTH: f64 = 4.;
        let p = self.pitch();
        let (copy, w, h, last) = if triangle {
            (&COPY.triangle, 2. * p, 2. * p, [p, 1.5 * p])
        } else {
            (&COPY.row, 3. * p, p, [2.5 * p, 0.5 * p])
        };
        let points = [[0.5 * p, 0.5 * p], [1.5 * p, 0.5 * p], last];
        let engine = plate_stock(w, h, DEPTH)?;
        for ([x, y], d) in points.into_iter().zip(self.bores()) {
            drill(&engine, x, y, d)?;
        }
        let scene = engine.solid_scene_snapshot();
        let [body] = scene.bodies.as_slice() else {
            return Err("Expected one coupon".into());
        };
        if !scene.errors.is_empty()
            || !body.display_warnings.is_empty()
            || !plate_extents(body, [w, h, DEPTH])
            || body.faces.iter().filter(|f| f.cylinder.is_some()).count() != 3
            || !points
                .into_iter()
                .zip(self.bores())
                .all(|(xy, d)| order::span_at(body, d, 0., DEPTH, xy))
        {
            return Err("Check the three openings".into());
        }
        let mut evidence = copy.observation.clone();
        for (key, value) in self.dimensions() {
            evidence = evidence.replace(key, &value);
        }
        evidence = evidence.replace("{long}", &super::super::measure::gate_number(w));
        finish(engine, &copy.name, evidence, &copy.action).map(Arc::new)
    }

    pub(super) fn studies(self) -> Result<Vec<Arc<Idea>>, &'static str> {
        [false, true]
            .into_iter()
            .map(|triangle| {
                self.build(triangle)
                    .map_err(|_| "I couldn’t verify both plate sizes and all three through holes.")
            })
            .collect()
    }
}
