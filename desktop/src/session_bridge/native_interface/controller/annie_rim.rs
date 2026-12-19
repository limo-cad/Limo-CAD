pub(super) use super::super::super::passage::Rim;
use super::{card, mm, Response};

impl Rim {
    pub(super) fn width(self) -> Response {
        card(
            if self.offset <= 1e-6 {
                "rim_width"
            } else {
                "rim_offset"
            },
            Some(self.body),
            &[
                ("{outer}", mm(2. * self.outer)),
                ("{hole}", mm(2. * self.inner)),
                ("{offset}", mm(self.offset)),
                ("{min}", mm(self.minimum())),
                ("{max}", mm(self.opposite())),
            ],
        )
    }

    pub(super) fn try_hole(self, diameter: Option<f64>) -> Response {
        let current = 2. * self.inner;
        let proposed = diameter.unwrap_or(current + 1.);
        let width = self.outer - self.offset - proposed / 2.;
        let key = if width < -1e-6 {
            "rim_break"
        } else if width <= 1e-6 {
            "rim_touch"
        } else if (proposed - current).abs() <= 1e-6 {
            "rim_same"
        } else if proposed > current {
            "rim_thinner"
        } else {
            "rim_thicker"
        };
        card(
            key,
            Some(self.body),
            &[
                ("{new}", mm(proposed)),
                ("{now}", mm(current)),
                ("{min}", mm(width.abs())),
                ("{change}", mm((proposed - current).abs() / 2.)),
            ],
        )
    }
}
