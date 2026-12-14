//! Width on the selected planar face only. No mesh estimates and no claim
//! about the stock at another depth, strength, or finished print.
use super::{card, channel, mm, MeasurementTarget, Response};
use bevy::math::DVec3;
use limo_cad_solid::{BodyDto, Point3Dto};

#[derive(Clone, Copy)]
pub(super) struct Rim {
    body: u64,
    outer: f64,
    inner: f64,
    offset: f64,
}

impl Rim {
    pub(super) fn read(body: &BodyDto, target: &MeasurementTarget) -> Option<Self> {
        // The selected edge must actually bound this face. A second
        // coaxial circle on the other end of a shaft tells us nothing.
        let mut faces = body.faces.iter().filter(|face| {
            face.outer_shell == Some(true)
                && face.plane.is_some()
                && face.edge_keys.len() == 2
                && match target {
                    MeasurementTarget::Face { face_id } => face.id == *face_id,
                    MeasurementTarget::Edge { edge_id } => body
                        .edges
                        .iter()
                        .any(|edge| edge.id == *edge_id && face.edge_keys.contains(&edge.key)),
                    _ => false,
                }
        });
        let face = faces.next()?;
        if faces.next().is_some() {
            return None;
        }
        let [key] = face.planar_inner_ring_edge_keys.as_slice() else {
            return None;
        };
        if !face.edge_keys.contains(key) {
            return None;
        }
        let edge = |k: &String| body.edges.iter().find(|e| &e.key == k);
        let bore = edge(key)?;
        channel(body, bore)?;
        let inner = bore.circle.as_ref()?;
        let outside = face.edge_keys.iter().find(|other| *other != key)?;
        let outer = edge(outside)?.circle.as_ref().filter(|c| c.closed)?;
        let point = |p: &Point3Dto| DVec3::new(p.x, p.y, p.z);
        let offset = point(&outer.center).distance(point(&inner.center));
        let rim = Self {
            body: body.id.0,
            outer: outer.radius,
            inner: inner.radius,
            offset,
        };
        let width = rim.outer - rim.inner - rim.offset;
        (width.is_finite() && width > 1e-6 && rim.inner > 1e-6).then_some(rim)
    }

    pub(super) fn width(self) -> Response {
        let gap = self.outer - self.inner;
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
                ("{min}", mm(gap - self.offset)),
                ("{max}", mm(gap + self.offset)),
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
