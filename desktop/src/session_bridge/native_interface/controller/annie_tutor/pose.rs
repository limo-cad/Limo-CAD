//! Predict the print direction from the committed Move/Copy. Independently
//! check all six support planes and both ends against the installed B-rep.
use super::*;
use bevy::math::{DQuat, DVec3};
use limo_cad_solid::SolidSceneDto;

const EPS: f64 = 1e-6;
const OFFSET: DVec3 = DVec3::new(0., 8., 0.);
pub(super) const TEST_DIAMETER: f64 = 6.3;

#[derive(Debug, Copy, Clone, PartialEq)]
pub(super) struct Pose {
    turn: DQuat,
    pub(super) diameter: f64,
}

#[derive(Debug, Copy, Clone, PartialEq)]
pub(super) enum Position {
    Flat,
    Spin,
    Tilt,
    OtherEdge,
    LongEdge,
}

impl Pose {
    pub(super) fn read(model: &serde_json::Map<String, Value>, body: u64) -> Option<Self> {
        let steps = &model["document"]["history"]["features"];
        let [hole] = model.get("holes")?.as_array()?.as_slice() else {
            return None;
        };
        let [turn] = model.get("body_features")?.as_array()?.as_slice() else {
            return None;
        };
        let diameter = hole["diameter"].as_f64()?;
        if steps[2]["kind"] != "hole"
            || !steps[2]["id"].is_u64()
            || steps[2]["id"] != hole["feature_id"]
            || hole["body_id"] != body
            || hole["extent"]["type"] != "through_all"
            || hole["style"] != "simple"
            || !hole["thread"].is_null()
            || !(EPS..20.).contains(&diameter)
            || steps[3]["kind"] != "move_copy"
            || !steps[3]["id"].is_u64()
            || steps[3]["id"] != turn["feature_id"]
            || turn["type"] != "move_copy"
            || turn["copy"] != false
            || turn["body_ids"] != json!([body])
            || turn["result_body_ids"] != json!([body])
        {
            return None;
        }
        let vector = |v: &Value| {
            Some(DVec3::new(
                v["x"].as_f64()?,
                v["y"].as_f64()?,
                v["z"].as_f64()?,
            ))
        };
        let q = DQuat::from_array(serde_json::from_value(turn["rotation"].clone()).ok()?);
        ((q.length_squared() - 1.).abs() <= 1e-10
            && vector(&turn["pivot"])?.length() <= EPS
            && vector(&turn["translation"])?.distance(OFFSET) <= EPS)
            .then_some(Self { turn: q, diameter })
    }

    pub(super) fn angle(self) -> f64 {
        let axis = self.turn * DVec3::Z;
        axis.truncate().length().atan2(axis.z.abs()).to_degrees()
    }

    pub(super) fn position(self) -> Position {
        let x = self.turn * DVec3::X;
        let y = self.turn * DVec3::Y;
        let z = self.turn * DVec3::Z;
        if x.distance(DVec3::X) < 1e-9 && y.distance(DVec3::Y) < 1e-9 {
            Position::Flat
        } else if z.truncate().length() < 1e-9 {
            Position::Spin
        } else if z.z.abs() > 1e-9 {
            Position::Tilt
        } else if y.distance(DVec3::Z) < 1e-9 {
            // Any yaw on the same long edge is a fair experiment.
            Position::LongEdge
        } else {
            Position::OtherEdge
        }
    }

    pub(super) fn matches(self, scene: &SolidSceneDto, body: u64) -> bool {
        let [plate] = scene.bodies.as_slice() else {
            return false;
        };
        if !scene.errors.is_empty()
            || plate.id.0 != body
            || plate.faces.len() != 7
            || plate.edges.len() != 15
        {
            return false;
        }
        let axis = self.turn * DVec3::Z;
        let bottom = OFFSET + self.turn * DVec3::new(15., 10., 0.);
        let Some(wall) = plate.faces.iter().find(|face| {
            face.outer_shell == Some(true)
                && face.cylinder.as_ref().is_some_and(|c| {
                    let dir = DVec3::new(c.axis.x, c.axis.y, c.axis.z);
                    let origin = DVec3::new(c.origin.x, c.origin.y, c.origin.z);
                    (2. * c.radius - self.diameter).abs() <= EPS
                        && dir.cross(axis).length() <= EPS
                        && (dir.length() - 1.).abs() <= EPS
                        && (origin - bottom).cross(axis).length() <= EPS
                })
        }) else {
            return false;
        };
        for (i, (local, length)) in [(DVec3::X, 30.), (DVec3::Y, 20.), (DVec3::Z, 8.)]
            .into_iter()
            .enumerate()
        {
            let normal = self.turn * local;
            for (height, sign) in [(0., -1.), (length, 1.)] {
                let Some(face) = plate.faces.iter().find(|f| {
                    f.outer_shell == Some(true)
                        && f.plane.is_some_and(|p| {
                            DVec3::from_array(p.normal).distance(normal * sign) <= EPS
                                && ((DVec3::from_array(p.origin) - OFFSET).dot(normal) - height)
                                    .abs()
                                    <= EPS
                        })
                }) else {
                    return false;
                };
                let rings = &face.planar_inner_ring_edge_keys;
                if rings.len() != usize::from(i == 2) {
                    return false;
                }
                if i == 2
                    && !plate.edges.iter().any(|e| {
                        rings.contains(&e.key)
                            && wall.edge_keys.contains(&e.key)
                            && e.circle.as_ref().is_some_and(|c| {
                                let dir = DVec3::new(c.normal.x, c.normal.y, c.normal.z);
                                let center = DVec3::new(c.center.x, c.center.y, c.center.z);
                                c.closed
                                    && (2. * c.radius - self.diameter).abs() <= EPS
                                    && dir.cross(axis).length() <= EPS
                                    && (dir.length() - 1.).abs() <= EPS
                                    && center.distance(bottom + height * axis) <= EPS
                            })
                    })
                {
                    return false;
                }
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Position::*;
    #[test]
    fn annie_pose_distinguishes_the_bed_from_a_sideways_orbit() {
        use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI};
        let tip = DQuat::from_rotation_x(FRAC_PI_2);
        let yaw = DQuat::from_rotation_z(FRAC_PI_4);
        for (q, angle, position) in [
            (DQuat::IDENTITY, 0., Flat),
            (yaw, 0., Spin),
            (DQuat::from_rotation_x(PI), 0., Spin),
            (DQuat::from_rotation_x(FRAC_PI_4), 45., Tilt),
            (DQuat::from_rotation_y(-FRAC_PI_2), 90., OtherEdge),
            (tip.inverse(), 90., OtherEdge),
            (tip, 90., LongEdge),
            (yaw * tip, 90., LongEdge),
        ] {
            for turn in [q, -q] {
                let p = Pose {
                    turn,
                    diameter: TEST_DIAMETER,
                };
                assert!((p.angle() - angle).abs() < EPS);
                assert_eq!(p.position(), position);
            }
        }
    }
}
