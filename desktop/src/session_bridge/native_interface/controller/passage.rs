//! Is the picked circle an entrance? Use the same topological proof in
//! Measure and in the local tutor, independently of the display mesh.
use bevy::math::DVec3;
use limo_cad_occt::measurement::{MeasurementSelection, MeasurementTarget};
use limo_cad_solid::{BodyDto, EdgeDto, Point3Dto};

/// Position of a rim along the saved drilling direction, in part coordinates.
/// Cross products distinguish same-size neighbours and a tilted cutting axis.
pub(super) fn along_bore(
    rim: [f64; 3],
    normal: [f64; 3],
    center: [f64; 3],
    direction: [f64; 3],
) -> Option<f64> {
    let axis = DVec3::from_array(direction).try_normalize()?;
    let offset = DVec3::from_array(rim) - DVec3::from_array(center);
    let travel = offset.dot(axis);
    (offset.cross(axis).length() <= 1e-6
        && DVec3::from_array(normal)
            .try_normalize()?
            .cross(axis)
            .length()
            <= 1e-6
        && travel >= -1e-6)
        .then_some(travel)
}

// The other edge must share the entrance plane, including its occurrence.
// Only then does the center-minus-radius calculation hold.
pub(super) fn strip(
    scene: &limo_cad_solid::SolidSceneDto,
    picks: &[MeasurementSelection],
) -> Option<(usize, f64)> {
    let [a, b] = picks else { return None };
    if !scene.errors.is_empty() || a.body_id != b.body_id || a.occurrence_id != b.occurrence_id {
        return None;
    }
    let body = scene.bodies.iter().find(|body| body.id == a.body_id)?;
    let edge = |pick: &MeasurementSelection| {
        let id = match pick.target {
            MeasurementTarget::Edge { edge_id }
            | MeasurementTarget::Center { edge_id }
            | MeasurementTarget::Vertex { edge_id, .. } => edge_id,
            _ => return None,
        };
        body.edges.iter().find(|edge| edge.id == id)
    };
    let (a, b) = (edge(a)?, edge(b)?);
    let (slot, rim, side) = match (a.circle, b.circle) {
        (Some(_), None) => (0, a, b),
        (None, Some(_)) => (1, b, a),
        _ => return None,
    };
    if !matches!(picks[1 - slot].target, MeasurementTarget::Edge { .. }) {
        return None;
    }
    let radius = rim.circle?.radius;
    if !radius.is_finite()
        || radius <= 0.
        || !body.faces.iter().any(|face| {
            face.outer_shell == Some(true)
                && face.plane.is_some()
                && face.planar_inner_ring_edge_keys.contains(&rim.key)
                && face.edge_keys.contains(&side.key)
        })
    {
        return None;
    }
    channel(body, rim)?;
    Some((slot, radius))
}

/// A two-diameter solid with a flat step and closed ends. Derive lengths
/// from the finished part, including when a join starts inside the head.
#[derive(Clone, Copy)]
pub(super) struct Shoulder {
    pub(super) stem: f64,
    pub(super) head: f64,
    seat: DVec3,
    axis: DVec3,
    narrow: DVec3,
    wide: DVec3,
}

impl Shoulder {
    pub(super) fn read(
        scene: &limo_cad_solid::SolidSceneDto,
        pick: &MeasurementSelection,
    ) -> Option<Self> {
        const EPS: f64 = 1e-6;
        if !scene.errors.is_empty() {
            return None;
        }
        let body = scene.bodies.iter().find(|b| b.id == pick.body_id)?;
        if body.faces.len() != 5
            || !body.display_warnings.is_empty()
            || body.faces.iter().any(|f| f.outer_shell != Some(true))
        {
            return None;
        }
        let selected = match pick.target {
            MeasurementTarget::Face { face_id } => body.faces.iter().any(|f| f.id == face_id),
            MeasurementTarget::Edge { edge_id } => body
                .edges
                .iter()
                .any(|e| e.id == edge_id && e.circle.is_some_and(|c| c.closed)),
            _ => false,
        };
        if !selected {
            return None;
        }
        let seat = body
            .faces
            .iter()
            .find(|f| f.plane.is_some() && f.edge_keys.len() == 2)?;
        let axis = DVec3::from_array(seat.plane?.normal).try_normalize()?;
        let [inner] = seat.planar_inner_ring_edge_keys.as_slice() else {
            return None;
        };
        if !seat.edge_keys.contains(inner) {
            return None;
        }
        let outer = seat.edge_keys.iter().find(|k| *k != inner)?;
        let point = |p: Point3Dto| DVec3::new(p.x, p.y, p.z);
        let circle = |key: &str| {
            let c = body.edges.iter().find(|e| e.key == key)?.circle?;
            (c.closed
                && c.radius > EPS
                && c.radius.is_finite()
                && point(c.normal).try_normalize()?.cross(axis).length() <= EPS)
                .then_some(c)
        };
        let small = circle(inner)?;
        let large = circle(outer)?;
        let center = point(small.center);
        if large.radius - small.radius <= EPS || center.distance(point(large.center)) > EPS {
            return None;
        }
        // The inner edge must lead out of the seat towards a *cap*.
        // A counterbore leads into the material and must not qualify.
        let length = |key: &String, radius: f64, direction: DVec3| {
            let wall = body
                .faces
                .iter()
                .find(|f| f.cylinder.is_some() && f.edge_keys.contains(key))?;
            let cyl = wall.cylinder.as_ref()?;
            let [seam] = wall.linear_seam_edge_keys.as_slice() else {
                return None;
            };
            if wall.edge_keys.len() != 3
                || !wall.edge_keys.contains(seam)
                || seam == key
                || (cyl.radius - radius).abs() > EPS
                || point(cyl.axis).try_normalize()?.cross(axis).length() > EPS
                || (point(cyl.origin) - center).cross(axis).length() > EPS
            {
                return None;
            }
            let end = wall.edge_keys.iter().find(|k| *k != key && *k != seam)?;
            let cap = body
                .faces
                .iter()
                .find(|f| f.edge_keys.as_slice() == std::slice::from_ref(end))?;
            let normal = DVec3::from_array(cap.plane?.normal).try_normalize()?;
            let rim = circle(end)?;
            let delta = point(rim.center) - center;
            let distance = delta.dot(direction);
            ((rim.radius - radius).abs() <= EPS
                && normal.distance(direction) <= EPS
                && distance > EPS
                && delta.cross(axis).length() <= EPS)
                .then_some(distance)
        };
        let radial = axis.any_orthonormal_vector();
        Some(Self {
            stem: length(inner, small.radius, axis)?,
            head: length(outer, large.radius, -axis)?,
            seat: center,
            axis,
            narrow: radial * small.radius,
            wide: radial * large.radius,
        })
    }

    pub(super) fn stem_diameter(self) -> f64 {
        self.narrow.length() * 2.
    }

    pub(super) fn spans(self) -> [[DVec3; 2]; 3] {
        let tip = self.seat + self.axis * self.stem;
        let back = self.seat - self.axis * self.head;
        [
            [self.seat + self.narrow, tip + self.narrow],
            [back + self.wide, self.seat + self.wide],
            [back, tip],
        ]
    }
}

// Material across this planar face. No mesh estimates or claim about another depth.
#[derive(Clone, Copy)]
pub(super) struct Rim {
    pub(super) body: u64,
    pub(super) outer: f64,
    pub(super) inner: f64,
    pub(super) offset: f64,
    pub(super) disk_depth: Option<f64>,
    pub(super) bore_edge: limo_cad_core::EdgeId,
    outside: DVec3,
    bore: DVec3,
    axis: DVec3,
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
        let end = channel(body, bore)?;
        let inner = bore.circle.as_ref()?;
        let outside = face.edge_keys.iter().find(|other| *other != key)?;
        let outer = edge(outside)?.circle.as_ref().filter(|c| c.closed)?;
        let point = |p: &Point3Dto| DVec3::new(p.x, p.y, p.z);
        let offset = point(&outer.center).distance(point(&inner.center));
        // A local face measurement can stand on its own. Deriving a cam
        // also needs a through passage and a straight cylindrical outside.
        let disk_depth = match end {
            Channel::Exit(d)
                if body.faces.len() == 4
                    && body.faces.iter().any(|f| {
                        f.outer_shell == Some(true)
                            && f.edge_keys.contains(outside)
                            && f.cylinder.as_ref().is_some_and(|wall| {
                                (wall.radius - outer.radius).abs() < 1e-6
                                    && point(&wall.axis).cross(point(&outer.normal)).length() < 1e-6
                            })
                    }) =>
            {
                Some(d)
            }
            _ => None,
        };
        let outside = point(&outer.center);
        let bore_edge = bore.id;
        let bore = point(&inner.center);
        let axis = if offset > 1e-6 {
            (bore - outside) / offset
        } else {
            point(&outer.normal)
                .try_normalize()?
                .any_orthonormal_vector()
        };
        let rim = Self {
            bore_edge,
            disk_depth,
            outside,
            bore,
            axis,
            body: body.id.0,
            outer: outer.radius,
            inner: inner.radius,
            offset,
        };
        let width = rim.minimum();
        (width.is_finite() && width > 1e-6 && rim.inner > 1e-6).then_some(rim)
    }

    pub(super) fn minimum(self) -> f64 {
        self.outer - self.inner - self.offset
    }
    pub(super) fn opposite(self) -> f64 {
        self.outer - self.inner + self.offset
    }
    pub(super) fn spans(self) -> [[DVec3; 2]; 3] {
        let side = |d: DVec3| [self.bore + d * self.inner, self.outside + d * self.outer];
        [side(self.axis), side(-self.axis), [self.outside, self.bore]]
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Channel {
    Floor(f64),
    Exit(f64),
}

/// A single straight bore seen from either open end. Do not identify a path
/// by a feature name, the requested extent or the apparent gap in the mesh.
pub(in super::super) struct Bore {
    pub(in super::super) diameter: f64,
    pub(in super::super) depth: f64,
    pub(in super::super) through: bool,
}

pub(in super::super) fn single_bore(scene: &limo_cad_solid::SolidSceneDto) -> Option<Bore> {
    let [body] = scene.bodies.as_slice() else {
        return None;
    };
    if !scene.errors.is_empty()
        || !body.display_warnings.is_empty()
        || body.faces.iter().filter(|f| f.cylinder.is_some()).count() != 1
    {
        return None;
    }
    body.edges.iter().find_map(|edge| {
        let diameter = 2. * edge.circle?.radius;
        let (through, depth) = match channel(body, edge)? {
            Channel::Floor(n) => (false, n),
            Channel::Exit(n) => (true, n),
        };
        (diameter.is_finite() && diameter > 0.).then_some(Bore {
            diameter,
            depth,
            through,
        })
    })
}

/// Compare actual through openings in one source part. Only report a
/// translation when one complete pair of rims changed and the other
/// pairs still coincide. Rebuilt edge IDs need not survive the edit.
pub(in super::super) fn moved_bore(
    before: &limo_cad_solid::SolidSceneDto,
    after: &limo_cad_solid::SolidSceneDto,
) -> Option<(char, f64, f64, f64)> {
    const EPS: f64 = 1e-6;
    let [a] = before.bodies.as_slice() else {
        return None;
    };
    let [b] = after.bodies.as_slice() else {
        return None;
    };
    if a.id != b.id || !before.errors.is_empty() || !after.errors.is_empty() {
        return None;
    }
    let changed = |body: &BodyDto, other: &BodyDto| {
        // Keep the optional comparison bounded on dense patterns.
        if !body.display_warnings.is_empty() || body.edges.len() > 1024 || other.edges.len() > 1024
        {
            return None;
        }
        let mut ends = Vec::new();
        for edge in &body.edges {
            let Some(c) = edge.circle.filter(|c| c.closed) else {
                continue;
            };
            let center = |p: Point3Dto| DVec3::new(p.x, p.y, p.z);
            let origin = center(c.center);
            if other.edges.iter().filter_map(|e| e.circle).any(|d| {
                d.closed
                    && (c.radius - d.radius).abs() < EPS
                    && origin.distance(center(d.center)) < EPS
            }) {
                continue;
            }
            if ends.len() == 2 || !matches!(channel(body, edge), Some(Channel::Exit(_))) {
                return None;
            }
            ends.push((origin, &edge.key, c.radius));
        }
        let [(p, k, r), (q, l, _)] = ends.as_slice() else {
            return None;
        };
        body.faces
            .iter()
            .any(|face| {
                face.cylinder.is_some() && face.edge_keys.contains(k) && face.edge_keys.contains(l)
            })
            .then_some((*p, *q, 2. * r))
    };
    let (p, q, diameter) = changed(a, b)?;
    let (r, s, size) = changed(b, a)?;
    if (size - diameter).abs() > EPS {
        return None;
    }
    let delta = ((r + s) - (p + q)) * 0.5;
    let i = (0..3).find(|&j| delta[j].abs() >= EPS)?;
    if (p[i] - q[i]).abs() > EPS || (r[i] - s[i]).abs() > EPS {
        return None;
    }
    let mut slide = DVec3::ZERO;
    slide[i] = delta[i];
    let fits = |a: DVec3, b: DVec3| (a + slide).distance(b) < EPS;
    ((fits(p, r) && fits(q, s)) || (fits(p, s) && fits(q, r))).then_some((
        ['X', 'Y', 'Z'][i],
        p[i],
        r[i],
        diameter,
    ))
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
