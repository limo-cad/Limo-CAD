use super::*;
use crate::session_bridge::native_interface::tests::Fixture;

fn checked_plan() -> Study {
    Study {
        target: Target::One {
            diameter: 10.,
            path: Channel::Exit(8.),
        },
        fields: ["9.70", "0.20", "0"].map(str::to_owned),
        revealed: true,
        rule: Rule {
            open: true,
            fields: ["0.3", "0.5", "9.70"].map(str::to_owned),
            checked: true,
            hole: Some(HoleTrial {
                fields: ["10.10", "0.05"].map(str::to_owned),
                checked: true,
            }),
            ..default()
        },
        at_wall: false,
        fixed: false,
        bench: default(),
        post: default(),
        vertical_rim: None,
    }
}

#[test]
fn trial_tolerance_does_not_change_the_measured_gap_range() {
    let goal = hole_goal(&checked_plan(), BodyId(1)).unwrap();
    let result = goal.check(BodyId(1), 10., 10.10).unwrap();
    assert_eq!(result.before.map(number), ["0.1", "0.5"]);
    assert_eq!(result.after.map(number), ["0.35", "0.45"]);
}

#[test]
fn checked_rim_selects_the_first_of_two_equal_holes_on_the_picked_copy() {
    let _lock = crate::session_bridge::tests::TEST_LOCK.lock().unwrap();
    let fixture = Fixture::new();
    let owner = fixture.owner();
    let services = NativeServices {
        engine: fixture.engine.clone(),
        bridge: fixture.bridge.clone(),
    };
    let apply = |op: &str, args: Value| {
        fixture
            .bridge
            .apply_native_mutation(&fixture.engine, &owner, op, &args, || Ok(()))
            .unwrap();
    };
    apply("sketch_begin", json!({"type":"origin_plane","plane":"xy"}));
    apply(
        "sketch_add_rectangle",
        json!({"mode":"two_point","p1":{"x":0.,"y":0.},"p2":{"x":60.,"y":40.},"ctrl_held":true}),
    );
    apply("sketch_finish", json!({}));
    apply(
        "solid_extrude",
        json!({"sketch_name":"Sketch1","profile_indices":[0],"extent":{"type":"distance","distance":8.}}),
    );
    let [first, second] = [15.,45.].map(|x| {
        let scene = fixture.engine.solid_scene_snapshot();
        let body = &scene.bodies[0];
        let face = body.faces.iter().find(|face| face.plane.is_some_and(|plane| plane.normal[2] > 0.99 && plane.origin[2] > 7.99)).unwrap();
        let [u,v] = face.plane.unwrap().to_2d([x,20.,8.]);
        apply("solid_hole",json!({"body_id":body.id,"face_id":face.id,"position":{"x":u,"y":v},"diameter":10.,"extent":{"type":"through_all"},"flip":false}));
        fixture.engine.with_document(|doc| doc.features().features.last().unwrap().id.0)
    });
    let frame = fixture.engine.viewport_frame();
    let source = &frame.instance_body_poses[0];
    apply(
        "assembly_create_occurrence",
        json!({"component_id":source.component_id,"name":"Second plate","local_pose":{"translation":[100.,0.,0.],"rotation":[0.,0.,0.,1.]}}),
    );
    let frame = fixture.engine.viewport_frame();
    let copy = frame
        .instance_body_poses
        .iter()
        .find(|pose| pose.body_id == source.body_id && pose.occurrence_id != source.occurrence_id)
        .unwrap();
    let body = &frame.document.scene.bodies[0];
    let rim = body
        .edges
        .iter()
        .find(|edge| {
            edge.circle
                .is_some_and(|c| (c.center.x - 15.).abs() < 1e-6 && (c.center.z - 8.).abs() < 1e-6)
        })
        .unwrap();
    let receipt = fixture
        .bridge
        .native_document_receipt(&fixture.engine, &owner)
        .unwrap();
    let mut app = native_viewport::interface_scene_fixture();
    let world = app.world_mut();
    world.init_resource::<Assets<Image>>();
    world.init_resource::<ViewportUiAssets>();
    world.spawn(InterfaceCamera);
    refresh_native_model(&fixture.engine, world, true).unwrap();
    history::synchronize(world, &services, &owner, receipt.revision, 1200., 860.).unwrap();
    assert!(native_viewport::interface_view(world)
        .2
        .selected_occurrence_id
        .is_none());
    world.insert_resource(State {
        visible: true,
        owner: Some(owner.clone()),
        revision: receipt.revision,
        selections: vec![MeasurementSelection {
            body_id: body.id,
            occurrence_id: Some(copy.occurrence_id.0),
            target: MeasurementTarget::Edge { edge_id: rim.id },
        }],
        fit: Some(checked_plan()),
        ..default()
    });
    let trace = history::body_history(
        world,
        &fixture.engine,
        &fixture.bridge,
        receipt.clone(),
        body.id.0,
    )
    .unwrap();
    assert_eq!(trace["inspecting_feature"], first);
    assert!(hole_edit(world, &receipt, second).is_none());
    let pick = hole_edit(world, &receipt, first).unwrap();
    assert_eq!(pick.occurrence, Some(copy.occurrence_id.0));
    assert_eq!(pick.goal.unwrap().requested, 10.1);
    feature::reduce(
        &fixture.engine,
        &fixture.bridge,
        world,
        &owner,
        &feature::FeatureCommand::Open {
            kind: feature::SolidFormKind::Hole,
            feature_id: Some(first),
        },
        &ControlInput::Click,
        || Ok(()),
    )
    .unwrap();
    assert!(feature::panel(world).is_some());
}
