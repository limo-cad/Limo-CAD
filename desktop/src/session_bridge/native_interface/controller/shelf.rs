//! Lining up the back of a rectangular board fixes the depth direction.
//! This checks a static envelope in mm. The door must close without contact.
//! The book and optional cabinet width limits allow a flush edge.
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
