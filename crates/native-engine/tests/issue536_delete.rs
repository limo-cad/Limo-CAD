#![cfg(feature = "native-occt")]
use limo_cad_native_engine::NativeEngineHost;
use serde_json::{json, Value};
fn ok(raw: String) -> Value {
    let v: Value = serde_json::from_str(&raw).unwrap();
    assert_eq!(v["ok"], true, "{v}");
    v["value"].clone()
}
fn model(h: &NativeEngineHost) -> Value {
    serde_json::from_str(&h.project_model_projection().unwrap()).unwrap()
}
fn rim(h: &NativeEngineHost, r: f64, y: f64) -> limo_cad_core::EdgeId {
    h.solid_scene_snapshot().bodies[0]
        .edges
        .iter()
        .find(|e| {
            e.circle
                .is_some_and(|c| (c.radius - r).abs() < 1e-6 && (c.center.y - y).abs() < 1e-6)
        })
        .unwrap_or_else(|| {
            panic!(
                "missing rim R{r}/Y{y}; circles {:?}",
                h.solid_scene_snapshot().bodies[0]
                    .edges
                    .iter()
                    .filter_map(|e| e.circle)
                    .collect::<Vec<_>>()
            )
        })
        .id
}
fn fixture() -> NativeEngineHost {
    fixture_with_support(false)
}
fn fixture_with_support(generated: bool) -> NativeEngineHost {
    fixture_with_prefix(generated, false, false)
}
fn fixture_with_prefix(generated: bool, extra_sketch: bool, extra_body: bool) -> NativeEngineHost {
    native_prefix_fixture(generated, extra_sketch, extra_body, false, false)
}
fn native_prefix_fixture(
    generated: bool,
    extra_sketch: bool,
    extra_body: bool,
    face_support: bool,
    kept_tool: bool,
) -> NativeEngineHost {
    let h = NativeEngineHost::new();
    ok(h.engine_call("begin_sketch", r#"{"type":"origin_plane","plane":"xy"}"#));
    ok(h.engine_call("set_grid_snap", r#"{"enabled":false}"#));
    let pts = [
        (10., 0.),
        (10., 30.),
        (15., 30.),
        (15., 3.),
        (22., 3.),
        (22., 0.),
    ];
    for i in 0..pts.len() {
        let a = pts[i];
        let b = pts[(i + 1) % pts.len()];
        ok(h.engine_call(
            "add_line",
            &json!({"from":{"x":a.0,"y":a.1},"to_raw":{"x":b.0,"y":b.1},"ctrl_held":true})
                .to_string(),
        ));
    }
    ok(h.engine_call("end_sketch", ""));
    ok(h.solid_revolve(&json!({"sketch_name":"Sketch1","profile_indices":[0],"axis_origin":{"x":0.,"y":0.},"axis_direction":{"x":0.,"y":1.},"angle_deg":360.,"flip":false,"operation":"new_body","target_body_ids":[]}).to_string()));
    rim(&h, 22., 0.);
    rim(&h, 22., 3.);
    if extra_sketch {
        ok(h.engine_call("begin_sketch", r#"{"type":"origin_plane","plane":"xy"}"#));
        ok(h.engine_call("set_grid_snap", r#"{"enabled":false}"#));
        ok(h.engine_call("add_circle_locked", &json!({"mode":"center_diameter","anchor":{"x":100.,"y":0.},"edge_hint":{"x":105.,"y":0.},"diameter_mm":10.,"ctrl_held":true}).to_string()));
        ok(h.engine_call("end_sketch", ""));
        if extra_body {
            ok(h.solid_extrude(&json!({"sketch_name":"Sketch2","profile_indices":[0],"extent":{"type":"distance","distance":10.},"taper_angle_deg":0.,"flip":false,"operation":"new_body","target_body_ids":[]}).to_string()));
        }
    }
    if kept_tool {
        // A real OCCT keep-tool operation puts both retained outputs in one
        // native dependency group, even though the source solids are disjoint.
        ok(h.solid_body_feature(
            &json!({"type":"combine","request":{
                "target_body_id":1,"tool_body_ids":[2],"operation":"join","keep_tools":true
            }})
            .to_string(),
        ));
        assert_eq!(h.solid_scene_snapshot().bodies.len(), 2);
    }
    if face_support {
        let scene = h.solid_scene_snapshot();
        let face = scene.bodies[0]
            .faces
            .iter()
            .find(|f| {
                f.plane
                    .is_some_and(|p| p.normal[1] < -0.9 && p.origin[1].abs() < 1e-6)
            })
            .unwrap();
        ok(h.engine_call(
            "begin_sketch",
            &json!({"type":"planar_face","face_id":face.id}).to_string(),
        ));
        ok(h.engine_call(
            "add_circle_locked",
            &json!({"mode":"center_diameter",
            "anchor":{"x":0.,"y":0.},"edge_hint":{"x":2.,"y":0.},
            "diameter_mm":4.,"ctrl_held":true})
            .to_string(),
        ));
        ok(h.engine_call("end_sketch", ""));
        ok(h.engine_call(
            "datum_plane_create",
            &json!({"name":"Retained offset","source":{
                "type":"offset","reference":{"type":"origin_plane","plane":"xy"},"distance":7.
            }})
            .to_string(),
        ));
    }
    let inner = rim(&h, 10., 30.);
    if generated {
        ok(h.solid_chamfer(
            &json!({"body_id":1,"edge_ids":[inner],"distance":1.,"tangent_chain":false})
                .to_string(),
        ));
    } else {
        ok(h.solid_fillet(
            &json!({"body_id":1,"edge_ids":[inner],"radius":1.,"tangent_chain":false}).to_string(),
        ));
    }
    let outer = if generated {
        rim(&h, 11., 30.)
    } else {
        rim(&h, 22., 3.)
    };
    let distance = if generated { 0.1 } else { 0.5 };
    ok(h.solid_chamfer(&json!({"body_id":1,"edge_ids":[outer],"distance":distance,"angle_deg":null,"tangent_chain":false}).to_string()));
    assert!(h.solid_scene_snapshot().errors.is_empty());
    h
}
/// On a kernel whose names survive edits a deletion that Open CASCADE has
/// to refuse goes through: the feature is gone, what is left still builds,
/// and the chamfer after it kept its edge.
fn deleted_by_name(h: &NativeEngineHost, reply: &Value, features_before: usize) {
    assert_eq!(reply["ok"], true, "{reply}");
    assert!(model(h)["fillets"].as_array().unwrap().is_empty());
    let document = h.document_snapshot();
    assert_eq!(document.features.len(), features_before - 1);
    assert!(document
        .features
        .iter()
        .all(|f| matches!(f.status, limo_cad_core::FeatureStatus::Ok)));
    assert!(h.solid_scene_snapshot().errors.is_empty());
}

fn correct(h: &NativeEngineHost) {
    assert!(h.solid_scene_snapshot().errors.is_empty());
    rim(h, 21.5, 3.); // chamfer terminates on the intended upper flange
    rim(h, 22., 0.); // bottom outer rim remains untouched
}
#[test]
fn production_delete_preserves_rim_and_cold_replay() {
    let h = fixture();
    let original = h.project_snapshot().unwrap();
    let id = model(&h)["fillets"][0]["feature_id"].clone();
    let old_key = model(&h)["chamfers"][0]["edge_keys"].clone();
    ok(h.solid_delete_feature(&json!({"feature_id":id}).to_string()));
    correct(&h);
    eprintln!("536 native delete: original chamfer keys {old_key}, rewritten keys {}; upper R21.5/Y3 and untouched bottom R22/Y0 verified", model(&h)["chamfers"][0]["edge_keys"]);
    let saved = h.project_snapshot().unwrap();
    assert!(model(&h)["fillets"].as_array().unwrap().is_empty());
    let cold = NativeEngineHost::new();
    // Exercise the actual .limo container codec, then reconstruct in a cold
    // host; no pointer, kernel cache or in-memory proof crosses this boundary.
    let archive = limo_cad_project_file::ProjectArchive::new(
        saved.model_json().to_owned(),
        limo_cad_project_file::SaveMetadata {
            application_version: "0.3.0-rc.3",
            saved_at: "2026-11-04T00:00:00Z",
        },
    )
    .unwrap();
    let bytes = archive.encode().unwrap();
    let reopened = limo_cad_project_file::ProjectArchive::decode(bytes)
        .unwrap()
        .snapshot()
        .unwrap();
    ok(cold.project_load_snapshot(&reopened));
    correct(&cold);
    eprintln!("536 cold .limo container decode/replay: intended upper chamfer and untouched bottom verified");
    // Snapshot history undo/redo, then repeat deletion from the restored input.
    ok(h.project_load_snapshot(&original));
    ok(h.solid_delete_feature(&json!({"feature_id":id}).to_string()));
    correct(&h);
    ok(h.project_load_snapshot(&saved));
    correct(&h);
    ok(h.solid_set_rollback(r#"{"rollback_index":2}"#));
    ok(h.solid_set_rollback(r#"{"rollback_index":3}"#));
    correct(&h);
}
#[test]
fn unsupported_inactive_history_rejects_atomically() {
    let h = fixture();
    let id = model(&h)["fillets"][0]["feature_id"].clone();
    ok(h.solid_set_rollback(r#"{"rollback_index":3}"#));
    let before = h.project_snapshot().unwrap();
    let scene = h.solid_scene_snapshot();
    let rev = h.geometry_revision();
    let features = h.document_snapshot().features.len();
    let v: Value =
        serde_json::from_str(&h.solid_delete_feature(&json!({"feature_id":id}).to_string()))
            .unwrap();
    if limo_cad_occt::limo_kernel_selected() {
        deleted_by_name(&h, &v, features);
        ok(h.solid_set_rollback(&json!({"rollback_index": features - 1}).to_string()));
        correct(&h);
        return;
    }
    assert_eq!(v["ok"], false, "{v}");
    assert_eq!(h.project_snapshot().unwrap(), before);
    assert!(std::sync::Arc::ptr_eq(&scene, &h.solid_scene_snapshot()));
    assert_eq!(rev, h.geometry_revision());
}

#[test]
fn inactive_generated_support_prevents_deletion_when_rolled_back() {
    if !limo_cad_occt::limo_kernel_selected() {
        return;
    }
    for rollback_index in [2, 3] {
        let h = fixture_with_support(true);
        ok(h.solid_set_rollback(&json!({"rollback_index": rollback_index}).to_string()));
        assert_inactive_generated_support_prevents_deletion(&h);
    }
}

#[test]
fn inactive_generated_support_prevents_deletion_when_suppressed() {
    if !limo_cad_occt::limo_kernel_selected() {
        return;
    }
    let h = fixture_with_support(true);
    suppress_last_feature(&h);
    assert_inactive_generated_support_prevents_deletion(&h);
}

#[test]
fn deleting_an_independent_finish_preserves_suppression() {
    if !limo_cad_occt::limo_kernel_selected() {
        return;
    }
    let h = fixture();
    suppress_last_feature(&h);
    let id = model(&h)["fillets"][0]["feature_id"].clone();
    let feature_count = h.document_snapshot().features.len();
    let reply: Value =
        serde_json::from_str(&h.solid_delete_feature(&json!({"feature_id":id}).to_string()))
            .unwrap();
    deleted_by_name(&h, &reply, feature_count);
    assert!(h.document_snapshot().features.last().unwrap().suppressed);
}

fn suppress_last_feature(h: &NativeEngineHost) {
    let mut inactive = model(h);
    inactive["document"]["history"]["features"]
        .as_array_mut()
        .unwrap()
        .last_mut()
        .unwrap()["suppressed"] = json!(true);
    let snapshot =
        limo_cad_project_file::ProjectSnapshot::new(inactive.to_string(), vec![]).unwrap();
    ok(h.project_load_snapshot(&snapshot));
}

fn assert_inactive_generated_support_prevents_deletion(h: &NativeEngineHost) {
    let id = model(h)["chamfers"][0]["feature_id"].clone();
    let before = h.project_snapshot().unwrap();
    let scene = h.solid_scene_snapshot();
    let revision = h.geometry_revision();
    let reply: Value =
        serde_json::from_str(&h.solid_delete_feature(&json!({"feature_id":id}).to_string()))
            .unwrap();
    assert_eq!(reply["ok"], false, "the deletion unexpectedly succeeded");
    assert!(
        reply["error"]
            .as_str()
            .is_some_and(|error| error.contains("survivor")),
        "{reply}"
    );
    assert_eq!(h.project_snapshot().unwrap(), before);
    assert!(std::sync::Arc::ptr_eq(&scene, &h.solid_scene_snapshot()));
    assert_eq!(h.geometry_revision(), revision);
}

#[test]
fn generated_support_rejects_and_retains_live_state() {
    let h = fixture_with_prefix(true, true, true);
    let id = model(&h)["chamfers"][0]["feature_id"].clone();
    let before = h.project_snapshot().unwrap();
    let scene = h.solid_scene_snapshot();
    let revision = h.geometry_revision();
    let reply: Value =
        serde_json::from_str(&h.solid_delete_feature(&json!({"feature_id":id}).to_string()))
            .unwrap();
    assert_eq!(reply["ok"], false, "{reply}");
    assert!(reply.to_string().contains("survivor"), "{reply}");
    assert_eq!(h.project_snapshot().unwrap(), before);
    assert!(std::sync::Arc::ptr_eq(&scene, &h.solid_scene_snapshot()));
    assert_eq!(revision, h.geometry_revision());
}

#[test]
fn opaque_domain_rejects_and_retains_snapshot() {
    use limo_cad_project_file::{ProjectSnapshot, SnapshotIntent};
    let h = fixture();
    let id = model(&h)["fillets"][0]["feature_id"].clone();
    let snapshot = ProjectSnapshot::new(
        h.project_model_projection().unwrap(),
        vec![SnapshotIntent {
            name: "intent/future.cbor".into(),
            payload: vec![0xf6],
        }],
    )
    .unwrap();
    ok(h.project_load_snapshot(&snapshot));
    let before = h.project_snapshot().unwrap();
    let scene = h.solid_scene_snapshot();
    let features = h.document_snapshot().features.len();
    let reply: Value =
        serde_json::from_str(&h.solid_delete_feature(&json!({"feature_id":id}).to_string()))
            .unwrap();
    if limo_cad_occt::limo_kernel_selected() {
        // Whatever a domain this host cannot read refers to, it refers to by
        // name, and the names of what is left have not moved. The intent is
        // kept as it was.
        deleted_by_name(&h, &reply, features);
        assert_eq!(h.project_snapshot().unwrap().intents(), before.intents());
        correct(&h);
        return;
    }
    assert_eq!(reply["ok"], false, "{reply}");
    assert_eq!(h.project_snapshot().unwrap(), before);
    assert!(std::sync::Arc::ptr_eq(&scene, &h.solid_scene_snapshot()));
}

#[test]
fn encoded_desktop_ipc_delete_uses_the_same_proof_transaction() {
    let h = fixture();
    let id = model(&h)["fillets"][0]["feature_id"].clone();
    ok(h.apply_encoded_mutate(
        "solid_prepare_delete_feature",
        &json!({"feature_id":id}).to_string(),
        true,
    ));
    correct(&h);
    let cold = NativeEngineHost::new();
    ok(cold.project_load_snapshot(&h.project_snapshot().unwrap()));
    correct(&cold);
}

#[test]
fn delete_preserves_pending_project_load() {
    let h = fixture();
    let id = model(&h)["fillets"][0]["feature_id"].clone();
    let before = h.project_snapshot().unwrap();
    let scene = h.solid_scene_snapshot();
    let revision = h.geometry_revision();
    let empty = NativeEngineHost::new();
    let pending = ok(h.engine_call(
        "project_prepare_load",
        &serde_json::to_string(&empty.project_model_projection().unwrap()).unwrap(),
    ));
    let reply: Value =
        serde_json::from_str(&h.solid_delete_feature(&json!({"feature_id":id}).to_string()))
            .unwrap();
    assert_eq!(reply["ok"], false, "deletion must not abandon Open");
    assert_eq!(h.project_snapshot().unwrap(), before);
    assert!(std::sync::Arc::ptr_eq(&scene, &h.solid_scene_snapshot()));
    assert_eq!(h.geometry_revision(), revision);
    ok(h.engine_call(
        "solid_commit",
        &json!({
            "transaction_id":pending["transaction_id"],
            "scene":{"bodies":[],"errors":[]}
        })
        .to_string(),
    ));
    assert!(h.document_snapshot().features.is_empty());
}

#[test]
fn delete_preserves_sketch_undo_and_adaptive_grid() {
    let h = fixture();
    let id = model(&h)["fillets"][0]["feature_id"].clone();
    ok(h.engine_call("set_grid_step", r#"{"step_mm":0.001}"#));
    assert_eq!(
        ok(h.engine_call("finished_sketches", ""))[0]["can_undo"],
        true
    );
    ok(h.solid_delete_feature(&json!({"feature_id":id}).to_string()));
    assert_eq!(
        ok(h.engine_call("finished_sketches", ""))[0]["can_undo"],
        true
    );
    let edited = ok(h.engine_call("edit_sketch", r#""Sketch1""#));
    let undone = ok(h.engine_call("undo", ""));
    assert_eq!(undone["sketch"]["can_redo"], true);
    assert_ne!(undone["sketch"]["entities"], edited["entities"]);
    let redone = ok(h.engine_call("redo", ""));
    assert_eq!(redone["sketch"]["can_undo"], true);
    assert_eq!(redone["sketch"]["entities"], edited["entities"]);
    ok(h.engine_call("set_grid_snap", r#"{"enabled":true}"#));
    let preview = ok(h.engine_call(
        "preview_segment",
        &json!({
            "from":{"x":20.,"y":20.},"to_raw":{"x":12.34515,"y":8.76585},"ctrl_held":true
        })
        .to_string(),
    ));
    assert!(
        (preview["snapped_to"]["x"].as_f64().unwrap() - 12.345).abs() < 1e-12,
        "{preview}"
    );
    assert!(
        (preview["snapped_to"]["y"].as_f64().unwrap() - 8.766).abs() < 1e-12,
        "{preview}"
    );
}

fn check_unchanged_prefix(extra_body: bool) {
    let h = fixture_with_prefix(false, true, extra_body);
    let before = model(&h);
    let other = h
        .solid_scene_snapshot()
        .bodies
        .iter()
        .find(|b| b.id.0 == 2)
        .cloned();
    let id = before["fillets"][0]["feature_id"].clone();
    ok(h.solid_delete_feature(&json!({"feature_id":id}).to_string()));
    correct(&h);
    let after = model(&h);
    assert_eq!(after["sketches"], before["sketches"]);
    assert_eq!(after["extrudes"], before["extrudes"]);
    assert_eq!(after["revolves"], before["revolves"]);
    assert_eq!(
        after["document"]["history"]["rollback_index"]
            .as_u64()
            .unwrap(),
        before["document"]["history"]["rollback_index"]
            .as_u64()
            .unwrap()
            - 1
    );
    assert_eq!(
        h.solid_scene_snapshot()
            .bodies
            .iter()
            .find(|b| b.id.0 == 2)
            .cloned(),
        other
    );
    let saved = h.project_snapshot().unwrap();
    let archive = limo_cad_project_file::ProjectArchive::new(
        saved.model_json().to_owned(),
        limo_cad_project_file::SaveMetadata {
            application_version: "0.3.0-rc.3",
            saved_at: "2026-11-04T00:00:00Z",
        },
    )
    .unwrap();
    let reopened = limo_cad_project_file::ProjectArchive::decode(archive.encode().unwrap())
        .unwrap()
        .snapshot()
        .unwrap();
    let cold = NativeEngineHost::new();
    ok(cold.project_load_snapshot(&reopened));
    correct(&cold);
    assert_eq!(
        cold.solid_scene_snapshot()
            .bodies
            .iter()
            .find(|b| b.id.0 == 2)
            .cloned(),
        other
    );
    eprintln!("536 unchanged prefix extra_body={extra_body}: upper R21.5/Y3, untouched bottom R22/Y0, sketches and retained body cold-replay verified");
}

#[test]
fn unchanged_prefix_with_unrelated_sketch_cold_replays() {
    check_unchanged_prefix(false);
}

#[test]
fn unchanged_prefix_with_unrelated_body_cold_replays() {
    check_unchanged_prefix(true);
}

#[test]
fn downstream_sketch_rejects_without_changing_live_prefix() {
    let h = fixture_with_prefix(false, true, true);
    ok(h.engine_call("begin_sketch", r#"{"type":"origin_plane","plane":"xz"}"#));
    ok(h.engine_call("end_sketch", ""));
    let before = h.project_snapshot().unwrap();
    let scene = h.solid_scene_snapshot();
    let revision = h.geometry_revision();
    let id = model(&h)["fillets"][0]["feature_id"].clone();
    let features = h.document_snapshot().features.len();
    let reply: Value =
        serde_json::from_str(&h.solid_delete_feature(&json!({"feature_id":id}).to_string()))
            .unwrap();
    if limo_cad_occt::limo_kernel_selected() {
        // The finish need not be second to last: features after the one
        // that follows it replay like any others.
        deleted_by_name(&h, &reply, features);
        correct(&h);
        return;
    }
    assert_eq!(reply["ok"], false, "{reply}");
    assert_eq!(h.project_snapshot().unwrap(), before);
    assert!(std::sync::Arc::ptr_eq(&scene, &h.solid_scene_snapshot()));
    assert_eq!(h.geometry_revision(), revision);
}

/// Three finishes on one body, and the first of them is deleted. Open
/// CASCADE's proof reaches the last two features of a history and no
/// further, so it refuses. By name the two chamfers that follow go back to
/// their own rims.
#[test]
fn first_of_three_finishes_is_deleted() {
    let h = fixture();
    let bottom = rim(&h, 22., 0.);
    ok(h.solid_chamfer(
        &json!({"body_id":1,"edge_ids":[bottom],"distance":0.5,"angle_deg":null,"tangent_chain":false})
            .to_string(),
    ));
    assert!(h.solid_scene_snapshot().errors.is_empty());
    let before = h.project_snapshot().unwrap();
    let features = h.document_snapshot().features.len();
    let id = model(&h)["fillets"][0]["feature_id"].clone();
    let reply: Value =
        serde_json::from_str(&h.solid_delete_feature(&json!({"feature_id":id}).to_string()))
            .unwrap();
    if !limo_cad_occt::limo_kernel_selected() {
        assert_eq!(reply["ok"], false, "{reply}");
        assert_eq!(h.project_snapshot().unwrap(), before);
        return;
    }
    deleted_by_name(&h, &reply, features);
    let cold = NativeEngineHost::new();
    ok(cold.project_load_snapshot(&h.project_snapshot().unwrap()));
    for host in [&h, &cold] {
        assert!(host.solid_scene_snapshot().errors.is_empty());
        rim(host, 10., 30.); // the rim the fillet rounded is sharp again
        rim(host, 21.5, 3.); // the first chamfer is on the upper flange
        rim(host, 21.5, 0.); // and the second on the bottom rim,
        rim(host, 22., 0.5); // both sides of it
    }
}

#[test]
fn connected_kept_tool_prefix_rejects_atomically() {
    let h = native_prefix_fixture(false, true, true, false, true);
    let before = h.project_snapshot().unwrap();
    let scene = h.solid_scene_snapshot();
    let revision = h.geometry_revision();
    let id = model(&h)["fillets"][0]["feature_id"].clone();
    let reply: Value =
        serde_json::from_str(&h.solid_delete_feature(&json!({"feature_id":id}).to_string()))
            .unwrap();
    if limo_cad_occt::limo_kernel_selected() {
        // Bodies of the Limo kernel share nothing, so a kept tool does not
        // tie the two outputs together: the delete goes through, and the
        // chamfer after it still ends on the upper flange.
        assert_eq!(reply["ok"], true, "{reply}");
        correct(&h);
        assert!(model(&h)["fillets"].as_array().unwrap().is_empty());
        assert_eq!(h.solid_scene_snapshot().bodies.len(), 2);
        return;
    }
    assert_eq!(reply["ok"], false, "{reply}");
    assert!(
        reply.to_string().contains("connected retained bodies"),
        "{reply}"
    );
    assert_eq!(h.project_snapshot().unwrap(), before);
    assert!(std::sync::Arc::ptr_eq(&scene, &h.solid_scene_snapshot()));
    assert_eq!(h.geometry_revision(), revision);
}

#[test]
fn face_supported_sketch_and_datum_prefix_survive_delete_and_cold_limo_replay() {
    let h = native_prefix_fixture(false, true, true, true, false);
    let before = model(&h);
    assert_eq!(before["sketches"].as_array().unwrap().len(), 3);
    assert_eq!(before["sketches"][2]["plane"]["type"], "planar_face");
    assert!(!before["sketches"][2]["basis"].is_null());
    assert!(!before["sketches"][2]["support_boundary"]
        .as_array()
        .unwrap()
        .is_empty());
    assert_eq!(before["datum_planes"].as_array().unwrap().len(), 1);
    assert_eq!(h.viewport_frame().document.datum_planes.len(), 1);
    let sketches = h.viewport_frame().document.finished_sketches.clone();
    let datums = h.viewport_frame().document.datum_planes.clone();
    let other = h
        .solid_scene_snapshot()
        .bodies
        .iter()
        .find(|b| b.id.0 == 2)
        .unwrap()
        .clone();
    let id = before["fillets"][0]["feature_id"].clone();
    ok(h.solid_delete_feature(&json!({"feature_id":id}).to_string()));
    let saved = h.project_snapshot().unwrap();
    let archive = limo_cad_project_file::ProjectArchive::new(
        saved.model_json().to_owned(),
        limo_cad_project_file::SaveMetadata {
            application_version: "0.3.0-rc.3",
            saved_at: "2026-11-04T00:00:00Z",
        },
    )
    .unwrap();
    let reopened = limo_cad_project_file::ProjectArchive::decode(archive.encode().unwrap())
        .unwrap()
        .snapshot()
        .unwrap();
    let cold = NativeEngineHost::new();
    ok(cold.project_load_snapshot(&reopened));
    for host in [&h, &cold] {
        correct(host);
        let after = model(host);
        for key in ["sketches", "datum_planes", "extrudes", "revolves"] {
            assert_eq!(after[key], before[key], "retained {key}");
        }
        assert_eq!(host.viewport_frame().document.datum_planes, datums);
        assert!(host
            .document_snapshot()
            .features
            .iter()
            .all(|f| matches!(f.status, limo_cad_core::FeatureStatus::Ok)));
        assert_eq!(
            host.solid_scene_snapshot()
                .bodies
                .iter()
                .find(|b| b.id.0 == 2),
            Some(&other)
        );
    }
    // Live session data includes undo state, which intentionally does not cross
    // the file boundary; authored support/basis/entities above must cross it.
    assert_eq!(h.viewport_frame().document.finished_sketches, sketches);
}
