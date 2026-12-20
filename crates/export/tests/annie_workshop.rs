//! Verify the files a family would actually give the slicer. Nominal B-rep
//! dimensions alone cannot detect a wrong tab, a unit mismatch or lost holes.
use std::{
    collections::BTreeMap,
    io::{Cursor, Read},
};

type Point = [f64; 3];

struct Mesh {
    volume: f64,
    bed_area: f64,
    vertices: Vec<Point>,
    edges: BTreeMap<(usize, usize), (usize, usize)>,
}

type Chord = ([f64; 2], [f64; 2]);

fn distance([x, y]: [f64; 2], ([ax, ay], [bx, by]): Chord) -> f64 {
    let dx = bx - ax;
    let dy = by - ay;
    let t = (((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy)).clamp(0., 1.);
    (ax + t * dx - x).hypot(ay + t * dy - y)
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
        let mut bed_area = 0.;
        for n in part.descendants().filter(|n| n.has_tag_name("triangle")) {
            let tri = ["v1", "v2", "v3"].map(|k| n.attribute(k).unwrap().parse::<usize>().unwrap());
            let [a, b, c] = tri.map(|i| vertices[i]);
            if [a, b, c].iter().all(|v| v[2].abs() < 1e-6) {
                // Sum triangles on the bed only. An opening removes material
                // where its perimeter crosses the bottom support plane.
                bed_area +=
                    ((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])).abs() / 2.;
            }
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
        Self {
            vertices,
            edges,
            volume,
            bed_area,
        }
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

    fn ring(&self, x: f64, y: f64, z: f64, nominal: f64) -> Vec<Chord> {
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
                chords.push(([ax, ay], [bx, by]));
            }
        }
        assert!(chords.len() >= 24);
        chords
    }

    fn opening_at(&self, x: f64, y: f64, z: f64, nominal: f64) -> f64 {
        let d = self
            .ring(x, y, z, nominal)
            .into_iter()
            .map(|edge| 2. * distance([x, y], edge))
            .reduce(f64::min)
            .unwrap();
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

#[test]
fn annie_custom_wheels_keep_the_guide_length_and_save_less_than_half() {
    macro_rules! wheel {
        ($name:literal, $outside:expr, $width:expr, $bore:expr) => {{
            let mesh = Mesh::read(
                $name,
                include_bytes!(concat!(
                    "../../../examples/annie/wheel-orders/",
                    $name,
                    ".3mf"
                )),
                [$outside, $outside, $width],
                1,
            );
            let opening = mesh.inscribed_diameter(0., 0., $bore);
            (mesh, opening)
        }};
    }
    let (full, opening) = wheel!("FullTread", 18., 5., 6.3);
    let (hub, guide) = wheel!("GuideHub", 18., 5., 6.3);
    assert!((opening - guide).abs() < 1e-4 && guide > 6.);
    // Both ends of the smaller cylinder must survive tessellation. In
    // particular, a hole and bounding box alone do not prove a step exists.
    for z in [2.5, 5.] {
        hub.opening_at(0., 0., z, 12.3);
    }
    let end_wall = |hub: &Mesh, diameter: f64| {
        // On the flat end of the hub these disjoint contours are nested.
        // Check vertex-to-segment distances in both directions, so no assumption
        // about alignment or matching numbers of polygon sides is needed.
        let outer = hub.ring(0., 0., 5., diameter);
        let inner = hub.ring(0., 0., 5., 6.3);
        let mut wall = f64::INFINITY;
        for &a in &inner {
            for &b in &outer {
                for d in [
                    distance(a.0, b),
                    distance(a.1, b),
                    distance(b.0, a),
                    distance(b.1, a),
                ] {
                    wall = wall.min(d);
                }
            }
        }
        eprintln!("End wall between polygon boundaries {wall:.6} mm");

        wall
    };
    let wall = end_wall(&hub, 12.3);
    assert!((2.98..3.).contains(&wall));
    let saving = 1. - hub.volume / full.volume;
    let predicted = 0.5 * (18_f64.powi(2) - 12.3_f64.powi(2)) / (18_f64.powi(2) - 6.3_f64.powi(2));
    assert!((saving - predicted).abs() < 0.002);
    let (margin, adjusted_bore) = wheel!("MarginHub", 18., 5., 6.3);
    assert!((opening - adjusted_bore).abs() < 1e-4);
    margin.opening_at(0., 0., 2.5, 12.5);
    let revised = end_wall(&margin, 12.5);
    assert!((3.08..3.1).contains(&revised));
    assert!(hub.volume < margin.volume && margin.volume < full.volume);
    let (_, larger) = wheel!("RaiseLimit", 13.3, 4., 6.3);
    let (_, smaller) = wheel!("ChangeAxle", 13., 4., 6.);
    assert!(larger > 6. && smaller < 6.);
}

#[test]
fn the_native_wall_reading_belongs_to_the_exported_pair_of_rings() {
    use limo_cad_export::exported_annular_wall as wall;
    let hub = include_bytes!("../../../examples/annie/wheel-orders/GuideHub.3mf");
    let revised = include_bytes!("../../../examples/annie/wheel-orders/MarginHub.3mf");
    let full = include_bytes!("../../../examples/annie/wheel-orders/FullTread.3mf");
    assert!((wall(hub, 5., 6.3, 12.3).unwrap() - 2.988584).abs() < 1e-6);
    assert!((wall(revised, 5., 6.3, 12.5).unwrap() - 3.088204).abs() < 1e-6);
    assert_eq!(wall(hub, 5., 6.3, 12.5), None);
    assert_eq!(wall(hub, 2.5, 6.3, 18.), None);
    assert_eq!(wall(full, 5., 6.3, 12.3), None);
    assert_eq!(wall(&hub[..100], 5., 6.3, 12.3), None);
}

#[test]
fn annie_same_tunnel_gets_a_roof_on_its_long_edge() {
    let flat = Mesh::read(
        "Flat",
        include_bytes!("../../../examples/annie/orientation/Flat.3mf"),
        [30., 20., 8.],
        1,
    );
    let mut side = Mesh::read(
        "Side",
        include_bytes!("../../../examples/annie/orientation/Side.3mf"),
        [30., 8., 20.],
        1,
    );
    eprintln!(
        "Bed area in square mm. Flat {:.3}, side {:.3}",
        flat.bed_area, side.bed_area
    );
    assert!((flat.bed_area - flat.volume / 8.).abs() < 1e-4);
    assert!((side.bed_area - 30. * 8.).abs() < 1e-4);
    assert!((flat.volume - side.volume).abs() < 0.01);

    // Compare the actual end polygons in the same local coordinates.
    // Undo only the rotation about X and the 8 mm offset in the side file.
    let a = flat.inscribed_diameter(15., 18., 6.3);
    for point in &mut side.vertices {
        let [x, y, z] = *point;
        *point = [x, z, 8. - y];
    }
    let b = side.inscribed_diameter(15., 10., 6.3);
    assert!((a - b).abs() < 1e-4 && a > 6.);
    // A horizontal line in the XZ projection cuts the two sides of
    // the opening. Measure free span, not an actual slicer toolpath.
    for end in [0., 8.] {
        let section = side.ring(15., 10., end, 6.3);
        let span = |z: f64| {
            let mut cuts = section.iter().filter_map(|&([x0, z0], [x1, z1])| {
                if (z0 <= z && z < z1) || (z1 <= z && z < z0) {
                    Some(x0 + (x1 - x0) * (z - z0) / (z1 - z0))
                } else {
                    None
                }
            });
            let width = match (cuts.next(), cuts.next()) {
                (None, None) => 0.,
                (Some(x), Some(y)) => (y - x).abs(),
                _ => panic!("open section at z = {z}"),
            };
            assert!(cuts.next().is_none());
            width
        };
        let widths = [10., 12., 13., 13.2].map(span);
        eprintln!("Side, end {end}. Empty spans at z = 10, 12, 13, 13.2 mm: {widths:.4?}");
        assert!((6.24..=6.301).contains(&widths[0]));
        assert!((4.7..4.95).contains(&widths[1]));
        assert!((1.7..2.).contains(&widths[2]));
        assert_eq!(widths[3], 0.);
    }
}

#[test]
fn a_quarter_turn_changes_which_shelf_edge_must_clear_the_frame() {
    let shelf = Mesh::read(
        "Shelf",
        include_bytes!("../../../examples/annie/cupboard/Shelf.3mf"),
        [27., 25., 10.],
        0,
    );
    let frame = Mesh::read(
        "Frame",
        include_bytes!("../../../examples/annie/cupboard/Frame.3mf"),
        [39., 34., 4.],
        1,
    );
    assert!((shelf.volume - 6750.).abs() < 1e-4);
    assert!((frame.volume - 2080.).abs() < 1e-4);
    assert!((frame.bed_area - 520.).abs() < 1e-4);
    // Read both rectangle loops at the bed and the top. A misplaced or
    // tapered aperture could preserve the bounding box and the hole count.
    let span = |mesh: &Mesh, i: usize| {
        let mut xx: Vec<f64> = mesh.vertices.iter().map(|v| v[i]).collect();
        xx.sort_by(f64::total_cmp);
        xx.dedup_by(|x, y| (*x - *y).abs() < 1e-5);
        xx
    };
    let mut room = [0.; 2];
    for (i, inner) in [31., 26.].into_iter().enumerate() {
        let edges = span(&frame, i);
        assert_eq!(edges.len(), 4);
        assert!((edges[1] - edges[0] - 4.).abs() < 1e-5);
        assert!((edges[3] - edges[2] - 4.).abs() < 1e-5);
        room[i] = edges[2] - edges[1];
        assert!((room[i] - inner).abs() < 1e-5);
    }
    for z in [0., 4.] {
        let x = span(&frame, 0);
        let y = span(&frame, 1);
        for [i, j] in [[1, 1], [2, 1], [2, 2], [1, 2]] {
            assert!(frame.vertices.iter().any(|p| (p[0] - x[i]).abs() < 1e-5
                && (p[1] - y[j]).abs() < 1e-5
                && (p[2] - z).abs() < 1e-5));
        }
    }
    let [width, depth] = [0, 1].map(|i| {
        let sides = span(&shelf, i);
        assert_eq!(sides.len(), 2);
        sides[1] - sides[0]
    });
    assert!(room[0] > width && room[0] > depth);
    assert!((room[1] - depth - 1.).abs() < 1e-5);
    assert!((room[1] - width + 1.).abs() < 1e-5);
}
