//! Is the picked circle an entrance? Use the same topological proof in
//! Measure and in the local tutor, independently of the display mesh.
use bevy::math::DVec3;
use limo_cad_solid::{BodyDto, EdgeDto, Point3Dto};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Channel {
    Floor(f64),
    Exit(f64),
}

// Follow exact edge incidence, not tessellation, a Hole request, the view
// direction, or a second circle found elsewhere in the body. The foot of a
// raised post also produces an inner wire. Its wall runs OUT of the face.
pub(super) fn channel(body: &BodyDto, rim: &EdgeDto) -> Option<Channel> {
    const EPS: f64 = 1e-6;
    let point = |p: &Point3Dto| DVec3::new(p.x, p.y, p.z);
    let start = rim.circle.as_ref()?;
    let exterior = |key: &String| {
        body.faces
            .iter()
            .find(|f| f.outer_shell == Some(true) && f.plane.is_some() && f.edge_keys.contains(key))
    };
    let entry = exterior(&rim.key)?;
    if !start.closed || !entry.planar_inner_ring_edge_keys.contains(&rim.key) {
        return None;
    }
    let inward = -DVec3::from_array(entry.plane?.normal).try_normalize()?;
    let wall = body.faces.iter().find(|f| {
        f.outer_shell == Some(true) && f.cylinder.is_some() && f.edge_keys.contains(&rim.key)
    })?;
    let cyl = wall.cylinder.as_ref()?;
    let [seam] = wall.linear_seam_edge_keys.as_slice() else {
        return None;
    };
    let parallel = |p: &Point3Dto| {
        point(p).cross(inward).length() <= EPS && (point(p).length() - 1.).abs() <= EPS
    };
    if wall.edge_keys.len() != 3
        || !wall.edge_keys.contains(seam)
        || seam == &rim.key
        || !parallel(&cyl.axis)
        || !parallel(&start.normal)
        || (cyl.radius - start.radius).abs() > EPS
        || (point(&start.center) - point(&cyl.origin))
            .cross(inward)
            .length()
            > EPS
    {
        return None;
    }
    let key = wall
        .edge_keys
        .iter()
        .find(|k| *k != &rim.key && *k != seam)?;
    let far = body.edges.iter().find(|e| &e.key == key)?.circle.as_ref()?;
    let travel = point(&far.center) - point(&start.center);
    let depth = travel.dot(inward);
    if !far.closed
        || !parallel(&far.normal)
        || (far.radius - start.radius).abs() > EPS
        || !travel.is_finite()
        || depth <= EPS
        || travel.cross(inward).length() > EPS
    {
        return None;
    }
    let end = exterior(key)?;
    let normal = DVec3::from_array(end.plane?.normal).try_normalize()?;
    if end.planar_inner_ring_edge_keys.contains(key) && normal.distance(inward) <= EPS {
        Some(Channel::Exit(depth))
    } else if end.edge_keys.len() == 1
        && end.planar_inner_ring_edge_keys.is_empty()
        && normal.distance(-inward) <= EPS
    {
        Some(Channel::Floor(depth))
    } else {
        None
    }
}
