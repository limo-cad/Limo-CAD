//! Lining up the back of a rectangular board fixes the depth direction.
//! This checks a static envelope in mm. The door must close without contact.
//! The book and optional cabinet width limits allow a flush edge.

// These orders keep the back fixed. Only explicit workshop questions
// select them. A machining pocket or an arbitrary file name is no cue.
#[derive(Debug, PartialEq, serde::Deserialize)]
pub(super) struct Cupboard {
    pub name: String,
    pub book: f64,
    pub door: f64,
}

#[derive(serde::Deserialize)]
pub(super) struct Plans {
    pub widths: [f64; 3],
    pub cupboards: [Cupboard; 2],
    pub ask: Vec<String>,
    pub both: Vec<String>,
}

pub(super) static PLANS: std::sync::LazyLock<Plans> = std::sync::LazyLock::new(|| {
    serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../assets/annie/learning/shelf-orders.json"
    )))
    .expect("workshop shelf orders")
});

pub(super) fn marked(spans: [f64; 2]) -> Option<[f64; 2]> {
    let marks = spans.map(|n| (n * 100.).round() / 100.);
    spans
        .iter()
        .zip(marks)
        .all(|(n, mark)| (0.01..=999.).contains(&mark) && (mark - n).abs() < 1e-9)
        .then_some(marks)
}

impl Cupboard {
    pub fn allowances(&self, depth: f64) -> [f64; 2] {
        [depth - self.book, self.door - depth]
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Order {
    pub book: f64,
    pub door: f64,
    pub width: Option<f64>,
}
#[derive(Clone, Copy)]
pub(super) enum Fit {
    Short(f64),
    Touch,
    Past(f64),
    Wide(f64),
    Flush,
    Clear(f64),
}
impl Order {
    pub(super) fn test(self, depth: f64, across: f64) -> Fit {
        const EPS: f64 = 1e-7;
        let extra = depth - self.book;
        let gap = self.door - depth;
        if extra < -EPS {
            Fit::Short(-extra)
        } else if gap < -EPS {
            Fit::Past(-gap)
        } else if gap.abs() <= EPS {
            Fit::Touch
        } else if let Some(w) = self.width.filter(|w| across > *w + EPS) {
            Fit::Wide(across - w)
        } else if self.width.is_some_and(|w| (across - w).abs() <= EPS) {
            Fit::Flush
        } else {
            Fit::Clear(gap)
        }
    }
}
