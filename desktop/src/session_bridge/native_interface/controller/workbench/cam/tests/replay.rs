use super::*;

fn result(value: String) -> Value {
    parse_engine_envelope(value).unwrap()
}
fn call(engine: &AppState, operation: &str, payload: Value) -> Value {
    result(engine.engine_call(operation, &payload.to_string()))
}
fn differences(a: &Value, b: &Value, path: &str, out: &mut Vec<String>) {
    if a == b || out.len() >= 20 {
        return;
    }
    match (a, b) {
        (Value::Object(a), Value::Object(b)) => {
            for key in a.keys().chain(b.keys()) {
                differences(
                    a.get(key).unwrap_or(&Value::Null),
                    b.get(key).unwrap_or(&Value::Null),
                    &format!("{path}/{key}"),
                    out,
                );
            }
        }
        (Value::Array(a), Value::Array(b)) if a.len() == b.len() => {
            for (index, (a, b)) in a.iter().zip(b).enumerate() {
                differences(a, b, &format!("{path}/{index}"), out);
            }
        }
        _ => out.push(format!("{path}: {a} -> {b}")),
    }
}

#[test]
fn native_cam_cylindrical_model_generation_survives_project_replay() {
    let source = AppState::new();
    call(
        &source,
        "begin_sketch",
        json!({"type":"origin_plane","plane":"xy"}),
    );
    call(
        &source,
        "add_rectangle",
        json!({"mode":"two_point","p1":{"x":0.,"y":0.},"p2":{"x":40.,"y":30.},"ctrl_held":true}),
    );
    result(source.engine_call("end_sketch", ""));
    result(source.solid_extrude(&json!({"sketch_name":"Sketch1","profile_indices":[0],"operation":"new_body","extent":{"type":"distance","distance":8.},"taper_angle_deg":0.,"flip":false,"target_body_ids":[]}).to_string()));
    let body = source.viewport_snapshot().2.bodies[0].id;
    call(
        &source,
        "begin_sketch",
        json!({"type":"origin_plane","plane":"xy"}),
    );
    call(
        &source,
        "add_circle",
        json!({"mode":"center_diameter","p1":{"x":20.,"y":15.},"p2":{"x":26.,"y":15.},"ctrl_held":true}),
    );
    result(source.engine_call("end_sketch", ""));
    result(source.solid_extrude(&json!({"sketch_name":"Sketch2","profile_indices":[0],"operation":"cut","extent":{"type":"distance","distance":8.},"taper_angle_deg":0.,"flip":false,"target_body_ids":[body]}).to_string()));
    let initial = result(source.engine_call("project_export_model", ""));
    let loaded = AppState::new();
    result(loaded.project_load(&initial.to_string()));
    let mut cam = job();
    cam.setups[0].body_ids = vec![body];
    cam.setups[0].wcs.origin = limo_cad_cam::Point3Dto::new(-2., -2., 9.);
    cam.setups[0].stock = serde_json::from_value(
        json!({"min":{"x":0.,"y":0.,"z":-11.},"max":{"x":44.,"y":34.,"z":0.}}),
    )
    .unwrap();
    cam.tools[0].diameter = 4.;
    let scene = source.viewport_snapshot().2;
    let edge = scene.bodies[0]
        .edges
        .iter()
        .find(|edge| edge.circle.is_none() && edge.points.iter().all(|p| (p.z - 8.).abs() < 1e-6))
        .unwrap();
    let chain = limo_cad_sketch::resolve_edge_chain(
        &scene,
        &[],
        &limo_cad_sketch::EdgeChainRequest {
            source: limo_cad_sketch::ChainSource::Model,
            body_ids: vec![body],
            normal: Some([0., 0., 1.]),
            keys: vec![format!("edge:{}:{}", body.0, edge.key)],
            mode: limo_cad_sketch::ChainMode::Closed,
            reversed: false,
        },
    )
    .unwrap();
    cam.setups[0].operations[0] = serde_json::from_value(json!({
        "kind":"contour2d","id":7,"name":"Native contour2d geometry","enabled":true,"tool_id":5,
        "path":chain.points.iter().map(|p|json!({"x":p[0]+2.,"y":p[1]+2.})).collect::<Vec<_>>(),
        "closed":chain.closed,"top_z":0.,"bottom_z":-3.,"step_down":2.,"compensation":"outside",
        "lead_in":3.,"lead_out":3.,"clearance_z":10.,"retract_z":5.,"feed_height_z":5.,
        "chain_ref":{"source":"model","keys":chain.keys,"reversed":false},
        "cutting":{"spindle_rpm":6000,"feed_xy":600.,"feed_z":150.,"coolant":"off"}
    }))
    .unwrap();
    cam.height_expressions.clear();
    let mut failures = vec![];
    for (name, live) in [("fresh native", &source), ("already replayed", &loaded)] {
        call(
            live,
            "cam_set_document",
            serde_json::to_value(&cam).unwrap(),
        );
        call(live, "cam_regenerate_operation", json!(7));
        let before = result(live.engine_call("cam_toolpath_statuses", ""));
        assert_eq!(before[0]["state"], "current", "{before}");
        let model = result(live.engine_call("project_export_model", ""));
        let replay = AppState::new();
        result(replay.project_load(&model.to_string()));
        let after = result(replay.engine_call("cam_toolpath_statuses", ""));
        let mut changes = vec![];
        differences(
            &serde_json::to_value(live.viewport_snapshot().2).unwrap(),
            &serde_json::to_value(replay.viewport_snapshot().2).unwrap(),
            "scene",
            &mut changes,
        );
        differences(
            &result(live.engine_call("finished_sketches", "")),
            &result(replay.engine_call("finished_sketches", "")),
            "sketches",
            &mut changes,
        );
        if after[0]["state"] != "current" {
            failures.push(format!("{name}: {after}\nReplay differences: {changes:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Run under LIMO_CAD_KERNEL=limo to exercise named B-rep edges. The same
/// workflow also has to accept the other backend's numbered edges.
#[test]
fn native_cam_plunge_milling_rebuilds_both_loops_and_posts_after_reopen() {
    let host = AppState::new();
    // Machine the underside, so the test covers setup-space projection too.
    for (index, (x0, y0, x1, y1, depth, op)) in [
        (0., 0., 30., 20., 10., "new_body"),
        (2., 2., 28., 18., 6., "cut"),
        (14., 9., 16., 9., 10., "join"),
    ]
    .into_iter()
    .enumerate()
    {
        call(
            &host,
            "begin_sketch",
            json!({"type":"origin_plane","plane":"xy"}),
        );
        call(&host, "set_grid_snap", json!({"enabled":false}));
        let (command, mode) = if index == 2 {
            ("add_circle", "center_diameter")
        } else {
            ("add_rectangle", "two_point")
        };
        call(
            &host,
            command,
            json!({"mode":mode,"p1":{"x":x0,"y":y0},"p2":{"x":x1,"y":y1},"ctrl_held":true}),
        );
        result(host.engine_call("end_sketch", ""));
        let targets = if index == 0 { vec![] } else { vec![1] };
        result(
            host.solid_extrude(
                &json!({
                    "sketch_name":format!("Sketch{}",index+1),"profile_indices":[0],
                    "operation":op,"extent":{"type":"distance","distance":depth},
                    "taper_angle_deg":0.,"flip":false,"target_body_ids":targets
                })
                .to_string(),
            ),
        );
    }
    let scene = host.viewport_snapshot().2;
    assert!(scene.errors.is_empty(), "{:?}", scene.errors);
    let body = &scene.bodies[0];
    let mut cam = job();
    cam.setups[0].body_ids = vec![body.id];
    cam.setups[0].operations.clear();
    cam.height_expressions.clear();
    cam.setups[0].stock.min.z = -10.;
    cam.setups[0].wcs.origin.y = 20.;
    cam.setups[0].wcs.y_axis = [0., -1., 0.];
    cam.setups[0].wcs.z_axis = [0., 0., -1.];
    cam.tools[0].diameter = 3.;
    cam.tools[0].name = "3 mm flat end mill".into();
    let mut draft = creation::draft(
        Tab::Toolpaths,
        &cam,
        creation::Context::new(&scene, &cam).unwrap(),
    );
    set(&mut draft, "/native/create/kind", "plunge2d");
    set(&mut draft, "/native/create/setup_id", "3");
    set(&mut draft, "/tool_id", "5");
    creation::seed_choices(&mut draft, &cam).unwrap();
    for index in 0..=1 {
        let edge = body
            .edges
            .iter()
            .find(|e| {
                e.points.iter().all(|p| p.z.abs() < 1e-6)
                    && if index == 0 {
                        e.points.iter().all(|p| (p.x - 2.).abs() < 1e-6)
                    } else {
                        e.circle.is_some_and(|c| c.closed)
                    }
            })
            .unwrap();
        if limo_cad_occt::limo_kernel_selected() {
            assert!(!edge
                .key
                .strip_prefix("edge:")
                .is_some_and(|s| s.parse::<u64>().is_ok()));
        }
        if index == 1 {
            geometry::edit(&mut draft, &cam, "/native/geometry/chain_count", "2");
        }
        let prefix = format!("/native/geometry/chains/{index}");
        geometry::edit(&mut draft, &cam, &format!("{prefix}/source"), "model");
        geometry::edit(&mut draft, &cam, &format!("{prefix}/mode"), "closed");
        geometry::edit(
            &mut draft,
            &cam,
            &format!("{prefix}/keys/0"),
            &format!("edge:{}:{}", body.id.0, edge.key),
        );
    }
    set(&mut draft, "/native/heights/bottom/offset", "4");
    set(&mut draft, "/step_down", "3");
    set(&mut draft, "/radial_stock_to_leave", "0.25");
    set(&mut draft, "/axial_stock_to_leave", "0.25");
    let (mut cam, selection) = creation::create(&draft, &cam).unwrap();
    assert_eq!(selection, Selection::Operation(8));
    let CamOperationDto::Plunge2d {
        outline, islands, ..
    } = &mut cam.setups[0].operations[0]
    else {
        unreachable!()
    };
    assert_eq!(islands.len(), 1);
    let rim = outline.clone();
    let island = islands[0].outline.clone();
    for (a, b) in island.iter().zip(island.iter().cycle().skip(1)) {
        let clearance = ((a.x + b.x) * 0.5 - 14.).hypot((a.y + b.y) * 0.5 - 11.);
        assert!((clearance - 2.).abs() < 1e-6, "{clearance}");
    }
    // Force the two independent references to replace stale baked points.
    outline[0].x += 0.1;
    islands[0].outline[0].x += 0.1;
    call(&host, "cam_set_document", json!(cam));
    let generated = call(&host, "cam_regenerate_operation", json!(8));
    let op = &generated["setups"][0]["operations"][0];
    assert_eq!(op["outline"], json!(rim));
    assert_eq!(op["islands"][0]["outline"], json!(island));
    assert_eq!(op["bottom_z"], -6.);
    let plan = call(&host, "cam_plan", json!(3));
    assert!(plan["commands"]
        .as_array()
        .unwrap()
        .iter()
        .any(|c| c["kind"] == "linear" && c["to"]["z"] == -5.75));
    let project = result(host.engine_call("project_export_model", ""));
    let replay = AppState::new();
    result(replay.project_load(&project.to_string()));
    assert_eq!(
        result(replay.engine_call("cam_toolpath_statuses", ""))[0]["state"],
        "current"
    );
    assert_eq!(call(&replay, "cam_plan", json!(3)), plan);
    let posted = call(&replay, "cam_post", json!({"setup_id":3}));
    assert!(!posted["nc"].as_str().unwrap().is_empty());

    let mut broken = generated;
    broken["setups"][0]["operations"][0]["islands"][0]["chain_ref"]["keys"][0] =
        json!("edge:1:missing");
    call(&replay, "cam_set_document", broken);
    let before = result(replay.engine_call("cam_document", ""));
    let err = parse_engine_envelope(replay.engine_call("cam_regenerate_setup", "3")).unwrap_err();
    assert!(err.contains("island 1"), "{err}");
    assert_eq!(result(replay.engine_call("cam_document", "")), before);
    assert!(parse_engine_envelope(replay.engine_call("cam_post", r#"{"setup_id":3}"#)).is_err());
}
