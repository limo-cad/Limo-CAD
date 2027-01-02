//! A spacing check cannot decide which side of Front should hold Top.
//! Compare the orthographic directions, never a user-editable view name.
use super::{title_block, Size, EDGE_MM, GAP_MM};
use limo_cad_sketch::{DrawingProjectionMethod, DrawingSheetDto, DrawingViewKind};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Order {
    pub third: bool,
    pub top: [f64; 2],
    pub front: [f64; 2],
    pub offer: bool,
    pub preview: bool,
    pub mixed_scale: bool,
    pub(super) boxes: [Option<Size>; 2],
    pub free_pair: bool,
}

impl Order {
    pub fn stacked(self) -> bool {
        (self.top[0] - self.front[0]).abs() < 1e-6
    }

    pub fn reversed(self) -> bool {
        self.stacked()
            && self.top[1] != self.front[1]
            && (self.top[1] < self.front[1]) != self.third
    }

    pub(super) fn fits(self, paper: [f64; 2]) -> bool {
        let [Some(a), Some(b)] = self.boxes else {
            return false;
        };
        let clear = |a: Size, (centre, span): ([f64; 2], [f64; 2])| {
            (0..2).any(|i| (a.centre[i] - centre[i]).abs() >= GAP_MM + (a.span[i] + span[i]) * 0.5)
        };
        [a, b].into_iter().all(|size| {
            (0..2).all(|i| {
                let radius = EDGE_MM + size.span[i] * 0.5;
                (radius..=paper[i] - radius).contains(&size.centre[i])
            }) && clear(size, title_block(paper))
        }) && clear(a, (b.centre, b.span))
    }

    pub fn hint(self) -> &'static str {
        if self.top[1] == self.front[1] && self.stacked() {
            return "The centers coincide. Separate the views before checking their order.";
        }
        match (self.third, self.stacked(), self.reversed()) {
            (true, false, _) => "Third angle puts Top above Front. The centers are out of line.",
            (false, false, _) => "First angle puts Top below Front. The centers are out of line.",
            (true, true, true) => "Top is below Front. Third angle puts Top above it.",
            (false, true, true) => "Top is above Front. First angle puts Top below it.",
            (_, _, _) if self.mixed_scale => {
                "The order matches. The scales differ. Check the labels before tracing."
            }
            _ => "The order matches. Check dimensions and captions in the PDF.",
        }
    }

    pub(super) fn read(sheet: &DrawingSheetDto, index: usize) -> Option<Self> {
        let selected = sheet.views.get(index)?;
        let one = |kind| {
            let mut candidates = sheet.views.iter().filter(|v| {
                v.kind == kind
                    && v.derivation.is_none()
                    && v.scope == selected.scope
                    && v.body_ids == selected.body_ids
                    && v.occurrence_ids == selected.occurrence_ids
            });
            let v = candidates.next()?;
            candidates.next().is_none().then_some(v)
        };
        let front = one(DrawingViewKind::Front)?;
        let top = one(DrawingViewKind::Top)?;
        if (front.id != selected.id && top.id != selected.id)
            || front.direction != [0., -1., 0.]
            || front.up != [0., 0., 1.]
            || top.direction != [0., 0., 1.]
            || top.up != [0., 1., 0.]
        {
            return None;
        }
        Some(Self {
            third: sheet.projection_method == DrawingProjectionMethod::ThirdAngle,
            top: top.position,
            front: front.position,
            mixed_scale: top.scale != front.scale,
            free_pair: sheet.views.len() == 2
                && top.parent_view_id.is_none()
                && front.parent_view_id.is_none(),
            preview: false,
            offer: false,
            boxes: [None; 2],
        })
    }
}

pub(in super::super) fn swap(sheet: &mut DrawingSheetDto, index: usize) -> Result<(), String> {
    let pair = Order::read(sheet, index)
        .filter(|p| p.free_pair && p.reversed())
        .ok_or("Review the two free views again")?;
    for view in &mut sheet.views {
        view.position[1] = if view.kind == DrawingViewKind::Top {
            pair.front[1]
        } else {
            pair.top[1]
        };
    }
    Ok(())
}
