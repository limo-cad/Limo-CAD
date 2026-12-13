//! Verify the files a family would actually give the slicer. Nominal B-rep
//! dimensions alone cannot detect a wrong tab, a unit mismatch or lost holes.
use std::{
    collections::BTreeMap,
    io::{Cursor, Read},
};

type Point = [f64; 3];

struct Mesh {
    vertices: Vec<Point>,
    edges: BTreeMap<(usize, usize), (usize, usize)>,
}

impl Mesh {
    fn read(name: &str, bytes: &[u8], size: Point, holes: i64) -> Self {
        let mut package = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
        let mut xml = String::new();
        package
            .by_name("3D/3dmodel.model")
            .unwrap()
            .read_to_string(&mut xml)
            .unwrap();
        let document = roxmltree::Document::parse(&xml).unwrap();
        assert_eq!(
            document.root_element().attribute("unit"),
            Some("millimeter")
        );
        let mut items = document.descendants().filter(|n| n.has_tag_name("item"));
        let item = items.next().unwrap();
        assert!(items.next().is_none());
        let objects: Vec<_> = document
            .descendants()
            .filter(|n| n.has_tag_name("object"))
            .collect();
        assert_eq!(objects.len(), 2);
        let resolve = |node: roxmltree::Node<'_, '_>| {
            assert_eq!(node.attribute("transform"), Some("1 0 0 0 1 0 0 0 1 0 0 0"));
            *objects
                .iter()
                .find(|part| part.attribute("id") == node.attribute("objectid"))
                .unwrap()
        };
        let build = resolve(item);
        let mut components = build.descendants().filter(|n| n.has_tag_name("component"));
        let part = resolve(components.next().unwrap());
        assert!(components.next().is_none());
        let vertices: Vec<Point> = part
            .descendants()
            .filter(|n| n.has_tag_name("vertex"))
            .map(|n| ["x", "y", "z"].map(|k| n.attribute(k).unwrap().parse().unwrap()))
            .collect();
        for (i, target) in size.into_iter().enumerate() {
            let lo = vertices.iter().map(|v| v[i]).reduce(f64::min).unwrap();
            let hi = vertices.iter().map(|v| v[i]).reduce(f64::max).unwrap();
            assert!(
                (hi - lo - target).abs() < 1e-4,
                "{name} axis {i} has span {}",
                hi - lo
            );
            if i == 2 {
                assert!(lo.abs() < 1e-6, "Base off bed in {name}");
            }
        }
        let mut edges = BTreeMap::new();
        let mut triangles = 0i64;
        let mut volume = 0.;
        for n in part.descendants().filter(|n| n.has_tag_name("triangle")) {
            let tri = ["v1", "v2", "v3"].map(|k| n.attribute(k).unwrap().parse::<usize>().unwrap());
            let [a, b, c] = tri.map(|i| vertices[i]);
            volume += (0..3)
                .map(|i| {
                    let j = (i + 1) % 3;
                    let k = (i + 2) % 3;
                    a[i] * (b[j] * c[k] - b[k] * c[j])
                })
                .sum::<f64>()
                / 6.;
            triangles += 1;
            for i in 0..3 {
                let (u, v) = (tri[i], tri[(i + 1) % 3]);
                assert_ne!(u, v);
                let pair = edges.entry((u.min(v), u.max(v))).or_insert((0, 0));
                if u < v {
                    pair.0 += 1;
                } else {
                    pair.1 += 1;
                }
            }
        }
        assert!(volume > 0.);
        assert!(
            edges.values().all(|&pair| pair == (1, 1)),
            "Unpaired edge on {name}"
        );
        assert_eq!(
            vertices.len() as i64 - edges.len() as i64 + triangles,
            2 - 2 * holes
        );
        eprintln!("{name} in mm, {triangles} triangles, {volume:.3} cubic mm");
        Self { vertices, edges }
    }

    // For this straight-sided polygonal bore, the shortest center-to-wall
    // distance is to an edge, not to a corner of the exported polygon.
    fn inscribed_diameter(&self, x: f64, y: f64, nominal: f64) -> f64 {
        let top = self.vertices.iter().map(|p| p[2]).reduce(f64::max).unwrap();
        let bottom_d = self.opening_at(x, y, 0., nominal);
        let top_d = self.opening_at(x, y, top, nominal);
        assert!(
            (top_d - bottom_d).abs() < 1e-4,
            "different ends on a straight bore"
        );
        top_d.min(bottom_d)
    }

    fn opening_at(&self, x: f64, y: f64, z: f64, nominal: f64) -> f64 {
        let mut chords = Vec::new();
        for &(u, v) in self.edges.keys() {
            let [ax, ay, az] = self.vertices[u];
            let [bx, by, bz] = self.vertices[v];
            if (az - z).abs() > 1e-6 || (bz - z).abs() > 1e-6 {
                continue;
            }
            if [(ax - x).hypot(ay - y), (bx - x).hypot(by - y)]
                .iter()
                .all(|r| (2. * r - nominal).abs() < 1e-4)
            {
                let dx = bx - ax;
                let dy = by - ay;
                let t = (((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy)).clamp(0., 1.);
                chords.push(2. * (ax + t * dx - x).hypot(ay + t * dy - y));
            }
        }
        assert!(chords.len() >= 24);
        let d = chords.into_iter().reduce(f64::min).unwrap();
        eprintln!("Z {z} mm. Nominal {nominal} mm, inscribed {d:.4} mm");
        assert!(d < nominal && d > nominal - 0.05);
        d
    }
}

#[test]
fn annie_cart_files_hold_the_promised_openings_at_print_scale() {
    macro_rules! part {
        ($name:literal,$size:expr,$holes:literal) => {
            Mesh::read(
                $name,
                include_bytes!(concat!("../../../examples/annie/print/", $name, ".3mf")),
                $size,
                $holes,
            )
        };
    }
    let pin = part!("FitPin", [24., 24., 23.], 0);
    let shaft = pin
        .vertices
        .iter()
        .filter(|p| p[2] > 3.0001)
        .map(|p| 2. * p[0].hypot(p[1]))
        .reduce(f64::max)
        .unwrap();
    assert!((shaft - 6.).abs() < 1e-4);
    let plate = part!("FitCoupon", [30., 20., 8.], 1);
    let larger = part!("CartWheel", [12.3, 12.3, 4.], 1);
    let smaller = part!("LowWheel", [12., 12., 4.], 1);
    let ladder = part!("FitLadder", [48., 18., 4.], 3);
    assert!(plate.inscribed_diameter(15., 10., 6.3) > shaft);
    assert!(larger.inscribed_diameter(0., 0., 6.3) > shaft);
    assert!(smaller.inscribed_diameter(0., 0., 6.) < shaft);
    for (x, d) in [(8., 6.), (24., 6.3), (40., 6.6)] {
        let gap = ladder.inscribed_diameter(x, 9., d) - shaft;
        assert_eq!(gap > 0., d > 6.);
    }
}
