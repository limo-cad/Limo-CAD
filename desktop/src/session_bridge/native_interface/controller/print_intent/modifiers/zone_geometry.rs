//! Is the requested local zone entirely in air? Work in the source
//! body's coordinates. Moving a placed copy moves its modifier too.
use super::*;
use crate::session_bridge::native_interface::controller::passage;
use bevy::math::{DQuat, DVec3};
const EPS: f64 = 1e-6;

pub(in super::super) fn read(world: &World, state: &State) -> Option<String> {
    let draft = state.modifier_draft.as_ref()?;
    if !state.modifier_scope || state.document.is_none() {
        return None;
    }
    if !state.errors.is_empty() || state.error.is_some() {
        return Some("Fix the draft to check the zone.".into());
    }
    let Ok(zone) = draft.value(&state.draft, state.units) else {
        return Some("Check the zone size and position.".into());
    };
    if !zone.enabled {
        return Some("Zone off · No local override.".into());
    }
    if zone.body_id.0 != state.body {
        return None;
    }
    let scene = native_viewport::interface_geometry(world).scene;
    let part = scene.bodies.iter().find(|b| b.id == zone.body_id)?;
    if !scene.errors.is_empty() || !part.display_warnings.is_empty() {
        return Some("Fix model warnings to check the zone.".into());
    }
    Some(check(part, &zone).unwrap_or_else(|| "Check overlap in the slicer preview.".into()))
}

// Restrict the void proof to a simple through bore. A second internal
// shell or an island inside the hole would require a solid intersection.
fn check(body: &limo_cad_solid::BodyDto, zone: &PrintModifierDto) -> Option<String> {
    let forms = body.faces.iter().filter(|f| f.plane.is_some()).count();
    let plain = matches!((body.faces.len(), forms), (7, 6) | (4, 2));
    if !plain || body.faces.iter().any(|f| f.outer_shell != Some(true)) {
        return None;
    }
    let (entry, depth) = body.edges.iter().find_map(|e| {
        if let passage::Channel::Exit(depth) = passage::channel(body, e)? {
            Some((e, depth))
        } else {
            None
        }
    })?;
    let start = entry.circle?;
    let center = DVec3::new(start.center.x, start.center.y, start.center.z);
    let face = body
        .faces
        .iter()
        .find(|f| f.planar_inner_ring_edge_keys.contains(&entry.key))?;
    let axis = -DVec3::from_array(face.plane?.normal).try_normalize()?;
    let position = DVec3::from_array(zone.local_pose.translation_mm) - center;
    let turn = DQuat::from_array(zone.local_pose.rotation).normalize();
    let h = position.dot(axis);
    let radius = |p: DVec3| p.cross(axis).length();
    // Distance from the axis is convex. For a box at any orientation
    // a maximum occurs at a vertex. The center and vertices also give
    // witnesses inside the opening, without guessing the nearest point.
    let mut inside = radius(position);
    let (axial, farthest) = match zone.primitive {
        PrintModifierPrimitiveDto::Box { size_mm } => {
            let half = DVec3::from_array(size_mm) * 0.5;
            let mut reach = 0.0_f64;
            for i in 0..8 {
                let side = |mask| if i & mask != 0 { 1. } else { -1. };
                let v = turn * (half * DVec3::new(side(1), side(2), side(4)));
                let d = radius(position + v);
                inside = inside.min(d);
                reach = reach.max(d);
            }
            ((turn.inverse() * axis).abs().dot(half), reach)
        }
        PrintModifierPrimitiveDto::Cylinder {
            radius_mm,
            height_mm,
        } => {
            let tilt = (turn * DVec3::Z).cross(axis).length();
            if tilt * height_mm.max(radius_mm) > EPS * 0.1 {
                return None;
            }
            inside = (inside - radius_mm).max(0.);
            (height_mm * 0.5, radius(position) + radius_mm)
        }
    };
    if !farthest.is_finite()
        || !axial.is_finite()
        || !h.is_finite()
        || h - axial < EPS
        || h + axial > depth - EPS
    {
        return None;
    }
    let gap = start.radius - farthest;
    let n = measure::gate_number;
    if gap > EPS {
        Some(format!("In air · {} mm to wall. Move zone.", n(gap)))
    } else if gap.abs() <= EPS {
        Some("At bore wall · Check the slice.".into())
    } else if inside < start.radius - EPS {
        Some(format!("Crosses wall · {} mm past bore.", n(-gap)))
    } else {
        None
    }
}
