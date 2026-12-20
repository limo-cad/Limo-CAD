use super::tests::{cutting, document, tool};
use super::*;
use crate::{
    post_setup, simulate_gcode, simulate_setup, CamGcodeDialectDto, CamGcodeSimulationRequestDto,
    CamMachineAssignmentDto, CamPocketIslandDto, CamPostRequestDto, CamSimulationRequestDto,
    CamToolKind,
};

fn rect(x: f64, y: f64, xmax: f64, ymax: f64) -> Vec<Point2Dto> {
    [(x, y), (xmax, y), (xmax, ymax), (x, ymax)]
        .map(|(x, y)| Point2Dto::new(x, y))
        .to_vec()
}

fn job(outline: Vec<Point2Dto>, islands: Vec<Vec<Point2Dto>>) -> CamDocumentDto {
    let op = CamOperationDto::Plunge2d {
        id: 1,
        name: "Plunge".into(),
        enabled: true,
        tool_id: 1,
        outline,
        chain_ref: None,
        islands: islands
            .into_iter()
            .map(|outline| CamPocketIslandDto {
                outline,
                chain_ref: None,
            })
            .collect(),
        top_z: 0.,
        bottom_z: -5.,
        step_down: 2.,
        step_over: 3.,
        radial_stock_to_leave: 0.5,
        axial_stock_to_leave: 0.25,
        clearance_z: 10.,
        retract_z: 5.,
        feed_height_z: 1.,
        cutting: cutting(),
    };
    document(vec![op], vec![tool(1, CamToolKind::FlatEndMill, 6.)])
}

fn strokes(doc: &CamDocumentDto) -> Vec<Point3Dto> {
    let program = plan_setup(doc, 1).unwrap();
    let mut previous = None::<Point3Dto>;
    let mut cuts = Vec::new();
    for cmd in &program.commands {
        match cmd {
            CamCommandDto::Linear { to, feed } => {
                let from = previous.unwrap();
                assert_eq!((from.x, from.y, from.z), (to.x, to.y, 1.));
                assert_eq!(*feed, cutting().feed_z);
                assert!(to.z < from.z);
                cuts.push(*to);
            }
            CamCommandDto::Rapid { to } => {
                if let Some(from) = previous {
                    if from.x != to.x || from.y != to.y {
                        assert_eq!((from.z, to.z), (10., 10.));
                    }
                    if to.z < from.z {
                        assert!(to.z >= 1.);
                    }
                }
            }
            CamCommandDto::Circular { .. } => panic!("unexpected lateral cut"),
            _ => continue,
        }
        previous = cmd.endpoint();
    }
    assert_eq!(previous.unwrap().z, 10.);
    assert!(!cuts.is_empty());
    cuts
}

#[test]
fn rectangle_has_axial_layers_full_retracts_and_overlapping_floor_coverage() {
    let doc = job(rect(0., 0., 40., 30.), vec![]);
    let cuts = strokes(&doc);
    let count = 12 * 9;
    assert_eq!(cuts.len(), count * 3);
    for (layer, z) in cuts.chunks_exact(count).zip([-2., -4., -4.75]) {
        assert!(layer.iter().all(|p| p.z == z));
        assert_eq!(layer[0], Point3Dto::new(3.5, 3.5, z));
        assert_eq!(layer[11].x, 36.5);
        assert_eq!(layer[12].x, 36.5);
        assert_eq!(layer[count - 1].y, 26.5);
        for x in 7..=73 {
            for y in 7..=53 {
                assert!(layer
                    .iter()
                    .any(|p| (p.x - x as f64 * 0.5).hypot(p.y - y as f64 * 0.5) <= 3.));
            }
        }
    }
    let restored: CamDocumentDto =
        serde_json::from_slice(&serde_json::to_vec(&doc).unwrap()).unwrap();
    assert_eq!(doc, restored);
    assert_eq!(strokes(&restored), cuts);
}

#[test]
fn concave_pocket_keeps_the_entire_disk_clear_of_notches_and_islands_in_either_winding() {
    let mut outer = [
        (0., 0.),
        (40., 0.),
        (40., 16.),
        (28., 16.),
        (28., 30.),
        (0., 30.),
    ]
    .map(|(x, y)| Point2Dto::new(x, y))
    .to_vec();
    let mut island = rect(10., 10., 16., 17.);
    let cuts = strokes(&job(outer.clone(), vec![island.clone()]));
    let separation = |p: &Point3Dto| {
        (10. - p.x)
            .max(p.x - 16.)
            .max(0.)
            .hypot((10. - p.y).max(p.y - 17.).max(0.))
    };
    for p in &cuts {
        assert!((3.5..=36.5).contains(&p.x) && (3.5..=26.5).contains(&p.y));
        assert!(
            separation(p) >= 3.5 - EPSILON,
            "{p:?} inside island allowance"
        );
        assert!((28. - p.x).max(0.).hypot((16. - p.y).max(0.)) >= 3.5 - EPSILON);
    }
    assert!(cuts.iter().any(|p| p.x > 35.));
    assert!(cuts.iter().any(|p| p.y > 26.));
    assert!(cuts.iter().any(|p| (separation(p) - 3.5).abs() < EPSILON));
    island.reverse();
    outer.reverse();
    outer.push(outer[0]);
    assert_eq!(cuts, strokes(&job(outer, vec![island])));
}

#[test]
fn slanted_walls_keep_radial_stock_and_exact_fit_slot_is_a_single_column() {
    let triangle = vec![
        Point2Dto::new(0., 0.),
        Point2Dto::new(40., 0.),
        Point2Dto::new(0., 30.),
    ];
    let cuts = strokes(&job(triangle, vec![]));
    assert!(cuts
        .iter()
        .all(|p| p.x >= 3.5 && p.y >= 3.5 && (120. - 3. * p.x - 4. * p.y) / 5. >= 3.5 - EPSILON));
    let slot = strokes(&job(rect(0., 0., 7., 30.), vec![]));
    assert_eq!(slot.len(), 27);
    assert!(slot.iter().all(|p| p.x == 3.5));
}

#[test]
fn tight_round_pocket_has_a_center_row_even_if_both_extreme_rows_are_blocked() {
    let circle = (0..72)
        .map(|i| {
            let angle = std::f64::consts::TAU * i as f64 / 72.;
            Point2Dto::new(20. + 3.55 * angle.cos(), 15. + 3.55 * angle.sin())
        })
        .collect();
    let cuts = strokes(&job(circle, vec![]));
    assert!(cuts.iter().all(|p| (p.x - 20.).hypot(p.y - 15.) < 0.051));
}

#[test]
fn rejects_collapsed_crossing_touching_nested_and_unreachable_geometry() {
    let outer = rect(0., 0., 40., 30.);
    for islands in [
        vec![rect(5., 5., 12., 14.), rect(8., 6., 10., 9.)],
        vec![rect(5., 5., 12., 14.), rect(10., 10., 20., 15.)],
        vec![rect(0., 5., 10., 10.)],
        vec![rect(2., 2., 38., 28.)],
    ] {
        assert!(plan_setup(&job(outer.clone(), islands), 1).is_err());
    }
    let mut folded = outer.clone();
    folded.insert(2, Point2Dto::new(10., 0.));
    let crossing = [(0., 0.), (30., 20.), (0., 20.), (20., 0.)]
        .map(|(x, y)| Point2Dto::new(x, y))
        .to_vec();
    for points in [folded, crossing, rect(0., 0., 6.99, 30.)] {
        assert!(plan_setup(&job(points, vec![]), 1).is_err());
    }
    assert!(plan_setup(
        &job(rect(0., 0., 20., 15.), vec![rect(25., 5., 30., 10.)]),
        1
    )
    .is_err());
}

#[test]
fn enforces_tool_land_flute_engagement_incoming_stock_and_generation_limits() {
    let base = job(rect(0., 0., 40., 30.), vec![]);
    let reject = |doc: &CamDocumentDto, msg: &str| {
        let error = plan_setup(doc, 1).unwrap_err().to_string();
        assert!(error.contains(msg), "{error}");
    };
    let mut doc = base.clone();
    doc.tools[0].center_cutting = false;
    reject(&doc, "center-cutting");
    doc.tools[0].center_cutting = true;
    doc.tools[0].kind = CamToolKind::BallEndMill;
    reject(&doc, "center-cutting");
    doc.tools[0].kind = CamToolKind::BullNoseEndMill;
    doc.tools[0].corner_radius = Some(1.);
    reject(&doc, "flat cutting width");
    doc.tools[0].corner_radius = Some(0.5);
    assert!(plan_setup(&doc, 1).is_ok());
    doc.tools[0].flute_length = 4.7;
    reject(&doc, "flute length");
    doc.tools[0].maximum_axial_depth = Some(1.);
    reject(&doc, "maximum axial depth");
    for (key, value, msg) in [
        ("step_over", 0.00001, "station limit"),
        ("step_down", 0.001, "command planning limit"),
        ("step_over", 0., "positive stepover"),
        ("axial_stock_to_leave", 5., "floor"),
        ("radial_stock_to_leave", -0.1, "stock allowances"),
    ] {
        let mut doc = base.clone();
        let mut v = serde_json::to_value(&doc.setups[0].operations[0]).unwrap();
        v[key] = serde_json::json!(value);
        doc.setups[0].operations[0] = serde_json::from_value(v).unwrap();
        reject(&doc, msg);
    }
    let mut low = base;
    if let CamOperationDto::Plunge2d {
        top_z,
        feed_height_z,
        ..
    } = &mut low.setups[0].operations[0]
    {
        *top_z = -2.;
        *feed_height_z = -1.;
    }
    reject(&low, "incoming stock");
}

#[test]
fn posted_plunges_replay_the_planned_stock_removal() {
    let mut doc = job(rect(0., 0., 37., 28.), vec![rect(12.5, 10., 24.5, 18.)]);
    // The NC interpreter needs an explicit tool change to replay the job.
    doc.post_defaults.dialect = crate::PostDialect::LinuxCnc;
    doc.setups[0].machine = Some(CamMachineAssignmentDto::three_axis(
        doc.post_defaults.clone(),
    ));
    let posted = post_setup(
        &doc,
        &CamPostRequestDto {
            setup_id: 1,
            post: None,
            program_name: None,
        },
    )
    .unwrap();
    let sim: CamSimulationRequestDto =
        serde_json::from_value(serde_json::json!({"setup_id":1, "voxel_size":0.5})).unwrap();
    let cam = simulate_setup(&doc, &sim).unwrap();
    let nc = simulate_gcode(
        &doc,
        &CamGcodeSimulationRequestDto {
            setup_id: 1,
            source: posted.nc,
            file_name: Some("plunge.nc".into()),
            dialect: CamGcodeDialectDto::Auto,
            voxel_size: sim.voxel_size,
            max_voxels: None,
            stock_mesh: None,
            target: None,
            completed_steps: None,
        },
    )
    .unwrap();
    assert!(cam.collisions.is_empty() && nc.collisions.is_empty());
    assert!(cam.removed_volume_mm3 > 2500.);
    assert_eq!(cam.remaining_voxels, nc.remaining_voxels);
}
