//! Read both signed, projected components from the same resolved anchors as the sheet.
//! The reverse direction is a local comparison. It cannot edit a dimension.
use super::super::*;
use super::{
    panel::button,
    runtime::{Command, Editor},
};

use limo_cad_sketch::DrawingAnnotationDto;

// A 2-place drawing can hide the small difference that decides an edge
// allowance. Keep six places here independently of the printed precision.
pub(super) fn number(value: f64) -> String {
    if value.abs() >= 10000. || (value != 0. && value.abs() < 0.000001) {
        return format!("{value:.5e}");
    }
    format!("{value:.6}")
        .trim_end_matches('0')
        .trim_end_matches('.')
        .to_owned()
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Reading {
    sheet: u64,
    annotation: u64,
    pub ends: [bool; 2],
    pub delta: [f64; 2],
    pub scale: f64,
    pub reversed: bool,
}
impl Reading {
    pub(super) fn target_hint(&self) -> &'static str {
        if self.ends[1] {
            "The arrow points to a circle center. Use Read points to check the zero."
        } else {
            "The arrow points to an endpoint. For a hole location, check for a center square."
        }
    }
    pub(crate) fn kind(&self, i: usize) -> &'static str {
        if self.ends[i] {
            "circle center"
        } else {
            "endpoint"
        }
    }
    pub(crate) fn pair(self) -> String {
        format!("X {}   Y {}", number(self.delta[0]), number(self.delta[1]))
    }
}
impl Editor {
    pub(super) fn ordinate(&self, state: &Workbench) -> Option<Reading> {
        let stamp = self.stamp.as_ref()?;
        // The paper key tracks geometry. A dimension edit advances only
        // the document receipt, which also identifies its current owner.
        let (_, sheet, _) = state.paper_key.as_ref()?;
        let (receipt, document) = state.paper_document.as_ref()?;
        if stamp.revision != receipt.revision
            || stamp.owner != receipt.owner
            || document.active_sheet_id != Some(stamp.sheet_id)
            || stamp.sheet_id != sheet.id
            || self.dirty()
            || self.drag.is_some()
            || self.tool.is_some()
        {
            return None;
        }
        let id = self.selected?;
        let DrawingAnnotationDto::OrdinateDimension {
            view_id,
            origin,
            target,
            ..
        } = sheet.annotations.iter().find(|a| a.id() == id)?
        else {
            return None;
        };
        let view = sheet.views.iter().find(|v| v.id == *view_id)?;
        let [a, b] = drawing_paper::annotation_marks(state)
            .iter()
            .find(|mark| mark.id == id)?
            .ordinate_points?;
        let g = limo_cad_occt::drawing_presentation::geometry::ordinate(a, b, 0., view.scale)?;
        let mut ends = [origin.circle_center, target.circle_center];
        let mut delta = [g.x_value, g.y_value];
        let reversed = self.reading_points && self.reversed;
        if reversed {
            ends.reverse();
            delta = delta.map(|v| -v);
        }
        Some(Reading {
            sheet: sheet.id,
            annotation: id,
            ends,
            delta: delta.map(|v| if v.abs() < 1e-10 { 0. } else { v }),
            scale: view.scale,
            reversed,
        })
    }
}

pub(crate) fn question(world: &World, owner: &DocumentContext, revision: u64) -> Option<Reading> {
    let e = world.get_resource::<Editor>()?;
    let stamp = e.stamp.as_ref()?;
    if stamp.owner != *owner || stamp.revision != revision || workspace(world) != Workspace::Drawing
    {
        return None;
    }
    e.ordinate(world.get_resource::<Workbench>()?)
}

pub(super) fn read_panel(
    world: &mut World,
    camera: Entity,
    e: &mut Editor,
    width: f32,
    bottom: f32,
    r: &Reading,
) -> Result<(), String> {
    let half = (width - 26.) / 2.;
    e.widgets.text(
        world,
        camera,
        "annotation-title",
        rect(12., 117., width - 24., 25.),
        if r.reversed {
            "Reversed · trial only"
        } else {
            "Ordinate · both axes"
        },
        14.,
        45,
    );
    button(
        (world, camera, e),
        "annotation-points",
        "Back to label",
        Command::ReadPoints,
        rect(10., 148., half, 28.),
        false,
    )?;
    let flip = button(
        (world, camera, e),
        "ordinate-swap",
        if r.reversed {
            "Restore zero"
        } else {
            "Swap zero"
        },
        Command::ReversePoints,
        rect(16. + half, 148., half, 28.),
        false,
    )?;
    interface_shell::primary_button(world, flip);
    for (i, label) in ["Zero", "Point"].into_iter().enumerate() {
        e.widgets.text(
            world,
            camera,
            &format!("ordinate-role-{i}"),
            rect(12., 186. + i as f32 * 21., width - 24., 21.),
            &format!("{label}   ·   {}", r.kind(i)),
            13.,
            45,
        );
    }
    e.widgets.text(
        world,
        camera,
        "ordinate-units",
        rect(12., 236., width - 24., 22.),
        "View axes   ·   mm, up to 6 places",
        12.,
        45,
    );
    for (i, axis) in ["X", "Y"].into_iter().enumerate() {
        let v = r.delta[i];
        let direction = match (i, v > 0., v < 0.) {
            (0, true, _) => "right",
            (0, _, true) => "left",
            (_, true, _) => "up",
            (_, _, true) => "down",
            _ => "aligned",
        };
        let text = format!("{axis}   {}   ·   {direction}", number(v));
        e.widgets.text(
            world,
            camera,
            &format!("ordinate-axis-{i}"),
            rect(12., 258. + i as f32 * 26., width - 24., 26.),
            &text,
            if text.len() > 23 { 12. } else { 16. },
            45,
        );
    }
    if bottom >= 347. {
        e.widgets.text(
            world,
            camera,
            "ordinate-scale",
            rect(12., 318., width - 24., 24.),
            &format!("Paper scale   ·   {}×", number(r.scale)),
            12.,
            45,
        );
    }
    if bottom >= 391. {
        let hint = if r.reversed {
            "Only the readout changed. The arrow and the PDF still use the original zero."
        } else {
            "What if you start at the arrow and walk back? Try Swap zero. The sheet stays as it is."
        };
        e.widgets.text(
            world,
            camera,
            "ordinate-tip",
            rect(12., 345., width - 24., bottom - 346.),
            hint,
            11.,
            45,
        );
    }
    Ok(())
}
