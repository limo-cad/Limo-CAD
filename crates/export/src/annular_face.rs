//! Small, origin-centred annular end faces in our own standard 3MF exports.
//! Check the file that the caller can hand to a slicer, independently of
//! display tessellation. An unfamiliar layout supplies no evidence.
use std::{
    collections::BTreeMap,
    io::{Cursor, Read},
};

type Point = [f64; 2];
type Edge = (usize, usize);

fn key(a: usize, b: usize) -> Edge {
    (a.min(b), a.max(b))
}

fn distance([x, y]: Point, [ax, ay]: Point, [bx, by]: Point) -> f64 {
    let dx = bx - ax;
    let dy = by - ay;
    let t = (((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy)).clamp(0., 1.);
    (ax + t * dx - x).hypot(ay + t * dy - y)
}

/// Minimum distance between the two polygon boundaries on the top face.
/// Only for a freshly generated, single, unplaced standard part in mm.
/// Missing geometry, different placement or unexpected contours return None.
pub fn exported_annular_wall(package: &[u8], z: f64, bore: f64, outside: f64) -> Option<f64> {
    if !(0. < bore && bore < outside && outside.is_finite() && z.is_finite())
        || package.len() > 1 << 20
    {
        return None;
    }
    let mut zip = zip::ZipArchive::new(Cursor::new(package)).ok()?;
    let file = zip.by_name("3D/3dmodel.model").ok()?;
    let mut xml = String::new();
    if file.take(1 << 20).read_to_string(&mut xml).ok()? >= 1 << 20 {
        return None;
    }
    let doc = roxmltree::Document::parse(&xml).ok()?;
    let one = |tag: &str| {
        let mut nodes = doc.descendants().filter(|n| n.has_tag_name(tag));
        let first = nodes.next()?;
        nodes.next().is_none().then_some(first)
    };
    let item = one("item")?;
    let component = one("component")?;
    let mesh = one("mesh")?;
    if doc.root_element().attribute("unit")? != "millimeter"
        || [item, component]
            .iter()
            .any(|n| n.attribute("transform") != Some("1 0 0 0 1 0 0 0 1 0 0 0"))
        || item.attribute("objectid")? != component.parent()?.parent()?.attribute("id")?
        || component.attribute("objectid")? != mesh.parent()?.attribute("id")?
    {
        return None;
    }
    let mut points = Vec::new();
    let mut top = Vec::new();
    for n in mesh.descendants().filter(|n| n.has_tag_name("vertex")) {
        let [x, y, h] = ["x", "y", "z"].map(|k| n.attribute(k)?.parse::<f64>().ok());
        let (x, y, h) = (x?, y?, h?);
        if ![x, y, h].iter().all(|v| v.is_finite()) || h > z + 1e-6 || points.len() >= 4096 {
            return None;
        }
        points.push([x, y]);
        top.push((h - z).abs() < 1e-6);
    }
    let mut counts = BTreeMap::new();
    for tri in mesh.descendants().filter(|n| n.has_tag_name("triangle")) {
        let [a, b, c] = ["v1", "v2", "v3"].map(|k| tri.attribute(k)?.parse::<usize>().ok());
        let (a, b, c) = (a?, b?, c?);
        if *top.get(a)? && *top.get(b)? && *top.get(c)? {
            for edge in [key(a, b), key(b, c), key(c, a)] {
                *counts.entry(edge).or_insert(0usize) += 1;
            }
        }
    }
    if counts.values().any(|&n| n > 2) {
        return None;
    }
    counts.retain(|_, count| *count == 1);
    // Match real boundary edges in angular order. A cap, missing chord,
    // unjoined seam or third contour must not turn into a made-up ring.
    let mut ring = |d: f64| {
        let mut ids: Vec<_> = (0..points.len())
            .filter(|&i| {
                let [x, y] = points[i];
                top[i] && (2. * x.hypot(y) - d).abs() < 1e-5
            })
            .collect();
        if !(8..=512).contains(&ids.len()) {
            return None;
        }
        let angle = |i: usize| points[i][1].atan2(points[i][0]);
        ids.sort_by(|&a, &b| angle(a).total_cmp(&angle(b)));
        let mut polygon = Vec::new();
        for (&a, &b) in ids.iter().zip(ids.iter().cycle().skip(1)) {
            counts.remove(&key(a, b))?;
            let ([x, y], [s, t]) = (points[a], points[b]);
            if x * t - y * s <= 0. || x * s + y * t <= 0. {
                return None;
            }
            polygon.push((points[a], points[b]));
        }
        Some(polygon)
    };
    let inside = ring(bore)?;
    let outer = ring(outside)?;
    if !counts.is_empty()
        || outer
            .iter()
            .any(|&(a, b)| distance([0., 0.], a, b) <= bore / 2.)
    {
        return None;
    }
    // The rings are strictly nested. A nearest pair has at least one
    // endpoint. Comparing all pairs allows different facet counts and phases.
    let mut width = f64::INFINITY;
    for &(a, b) in &inside {
        for &(c, d) in &outer {
            width = width
                .min(distance(a, c, d))
                .min(distance(b, c, d))
                .min(distance(c, a, b))
                .min(distance(d, a, b));
        }
    }
    width.is_finite().then_some(width)
}
