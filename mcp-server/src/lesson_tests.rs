use super::*;

#[test]
fn bracket_lessons_share_one_editable_build_and_localized_help() {
    let recipe = limo_cad_recipes::find("extrude-basics").unwrap();
    let mut server = CadServer::new().unwrap();
    let report = server
        .call_tool(
            "cad_interface",
            json!({"action":"script","recipe":recipe.id,"mode":"fast"}),
        )
        .unwrap();
    assert_eq!(
        report["summary"]["bodies"][0]["size"],
        json!([32., 40., 44.])
    );
    let lessons = &report["exports"]["lessons"];
    assert_eq!(lessons["sketch"].as_array().unwrap().len(), 5);
    assert_eq!(lessons["extrude"].as_array().unwrap().len(), 5);
    assert_eq!(lessons["cut"].as_array().unwrap().len(), 4);
    assert_eq!(lessons["cut_measured"].as_array().unwrap().len(), 4);
    assert_eq!(lessons["fillet"].as_array().unwrap().len(), 4);
    assert_eq!(
        report["exports"]["preview_frames"]
            .as_array()
            .unwrap()
            .len(),
        16
    );
    for index in 0..2 {
        assert_eq!(lessons["cut"][index], lessons["cut_measured"][index]);
    }
    let selected = lessons["fillet"][1]["edges"].as_array().unwrap();
    assert_eq!(selected.len(), 4);
    let fillet_stock = &lessons["fillet"][1]["scene"]["bodies"][0];
    assert!(selected.iter().all(|id| fillet_stock["edges"]
        .as_array()
        .unwrap()
        .iter()
        .any(|edge| edge["id"] == *id)));
    assert_ne!(lessons["fillet"][1]["scene"], lessons["fillet"][3]["scene"]);
    assert!(lessons["fillet"][3]["scene"]["bodies"][0]["faces"]
        .as_array()
        .unwrap()
        .iter()
        .any(|face| face["cylinder"]["radius"] == 3.));
    let blind = &lessons["cut_measured"][3]["scene"]["bodies"][0];
    assert!(
        blind["faces"].as_array().unwrap().iter().any(|face| {
            face["plane"]["origin"][0]
                .as_f64()
                .is_some_and(|x| (x - 4.).abs() < 1e-6)
                && face["plane"]["normal"][0]
                    .as_f64()
                    .is_some_and(|x| x.abs() > 0.999)
        }),
        "Blind cut must leave a planar floor halfway through the wall"
    );
    let blind_circles: Vec<_> = blind["edges"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|edge| {
            edge["circle"]["radius"]
                .as_f64()
                .is_some_and(|r| (r - 13.).abs() < 1e-6)
        })
        .map(|edge| edge["circle"]["center"]["x"].as_f64().unwrap())
        .collect();
    assert!(blind_circles.iter().any(|x| (*x - 4.).abs() < 1e-6));
    assert!(blind_circles.iter().any(|x| (*x - 8.).abs() < 1e-6));
    assert!(!blind_circles.iter().any(|x| x.abs() < 1e-6));
    assert_eq!(
        lessons["sketch"][4]["profile"],
        lessons["extrude"][0]["profile"]
    );
    let stock = &lessons["extrude"][4]["scene"]["bodies"][0];
    for axis in [0, 2] {
        assert!(
            stock["faces"].as_array().unwrap().iter().any(|face| {
                face["plane"]["normal"][axis]
                    .as_f64()
                    .is_some_and(|n| (n - 1.).abs() < 1e-6)
                    && face["plane"]["origin"][axis]
                        .as_f64()
                        .is_some_and(|p| (p - 8.).abs() < 1e-6)
            }),
            "The upright and base must both be 8 mm thick"
        );
    }
    let prepared = &lessons["cut"][0]["scene"]["bodies"][0];
    assert_eq!(stock["id"], prepared["id"]);
    assert_ne!(stock, prepared, "Cut starts after supporting setup");
    let cylinders = prepared["faces"].as_array().unwrap();
    for y in [8., 32.] {
        assert!(
            cylinders.iter().any(|face| {
                let cylinder = &face["cylinder"];
                cylinder["radius"] == 3.5
                    && cylinder["origin"]["x"] == 24.
                    && cylinder["origin"]["y"] == y
            }),
            "Both lower holes must exist before Cut at y={y}: {cylinders:?}"
        );
    }
    assert!(!cylinders
        .iter()
        .any(|face| face["cylinder"]["radius"] == 13.));
    assert!(cylinders
        .iter()
        .any(|face| face["cylinder"]["radius"] == 4.));
    assert_eq!(
        lessons["cut"][0]["profile"]["entities"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|entity| entity["kind"] == "circle")
            .count(),
        1
    );
    assert_ne!(lessons["cut"][0]["scene"], lessons["cut"][3]["scene"]);
    let body = &report["exports"]["final_scene"]["bodies"][0];
    assert!(body["faces"]
        .as_array()
        .unwrap()
        .iter()
        .any(|f| f["cylinder"]["radius"]
            .as_f64()
            .is_some_and(|r| (r - 13.).abs() < 1e-6)));
    let openings: Vec<_> = body["edges"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|e| {
            e["circle"]["closed"] == true
                && e["circle"]["radius"]
                    .as_f64()
                    .is_some_and(|r| (r - 13.).abs() < 1e-6)
        })
        .map(|e| e["circle"]["center"]["x"].as_f64().unwrap())
        .collect();
    assert!(openings.iter().any(|x| x.abs() < 1e-6));
    assert!(openings.iter().any(|x| (*x - 8.).abs() < 1e-6));
    let saved = report["exports"]["final_model"].clone();
    assert_eq!(
        saved["body_appearances"][0]["preset_id"],
        "material.aluminum-6061-t6"
    );
    let mut reopened = CadServer::new().unwrap();
    reopened
        .call_tool(
            "cad_load_project_model",
            json!({"model_json":saved.to_string()}),
        )
        .unwrap();
    let replay = preview_script(recipe.source).unwrap();
    assert_eq!(
        report["exports"]["final_model"],
        replay["exports"]["final_model"]
    );
    for id in lessons::ALL {
        for language in lessons::LOCALES {
            let help = help_page_localized(id.help(), language).unwrap();
            assert_eq!(help["title"], id.title(language));
            assert_eq!(help["body"], lessons::page(language, id).body);
            assert_eq!(help["demonstrations"], json!([id]));
        }
    }
}

#[test]
fn broken_component_profile_stops_before_rename_and_recovers_the_same_extrusion() {
    let recipe = limo_cad_recipes::find("component-edit-recovery").unwrap();
    let mut source: Value = serde_json::from_str(recipe.source).unwrap();
    let steps = source["steps"].as_array_mut().unwrap();
    let mut extrude =
        steps.iter().find(|s| s["id"] == "stock").unwrap()["call"]["arguments"].clone();
    let edit = steps.iter().position(|s| s["id"] == "edit").unwrap();
    let finish = steps
        .iter()
        .find(|s| s["id"] == "finish_edit")
        .unwrap()
        .clone();
    steps.truncate(edit + 1);
    steps.extend([
        json!({"call":{"group":"sketch/edit","operation":"sketch_delete_entities","arguments":{
            "entity_ids":[{"$select":{"from":{"$ref":"edit"},"path":"/entities",
                "where":{"/kind":"line"},"take":"first","pointer":"/id"}}]
        }}}),
        finish,
        json!({"call":{"group":"document/files","operation":"cad_set_document_name",
            "arguments":{"name":"Must not run"}}}),
    ]);
    source["checks"] = json!([]);
    source["exports"] = json!({});

    let mut server = CadServer::new().unwrap();
    let original = server.manager.document_dto().name;
    let error = server
        .call_tool(
            "cad_interface",
            json!({
                "action":"script","source":source.to_string(),"mode":"fast","validate":false
            }),
        )
        .unwrap_err();
    assert!(
        error.contains("finish_edit") && error.contains("profile"),
        "{error}"
    );
    assert_eq!(server.manager.document_dto().name, original);
    assert!(server.last_script_source.is_none());
    assert!(server
        .call_tool("sketch_active", json!({}))
        .unwrap()
        .is_null());
    let scene = server.call_tool("solid_scene", json!({})).unwrap();
    assert_eq!(scene["bodies"], json!([]));
    let feature = scene["errors"][0]["feature_id"].as_u64().unwrap();

    // The occurrence no longer has a solid to pick. Join the two loose ends
    // in definition coordinates, independent of which side was removed.
    let open = server
        .call_tool("sketch_edit", json!({"name":extrude["sketch_name"]}))
        .unwrap();
    let ends: Vec<_> = open["entities"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|e| e["kind"] == "line")
        .flat_map(|line| {
            [
                (&line["start_id"], &line["start"]),
                (&line["end_id"], &line["end"]),
            ]
        })
        .collect();
    let loose: Vec<_> = ends
        .iter()
        .filter(|(id, _)| ends.iter().filter(|(other, _)| id == other).count() == 1)
        .map(|(_, point)| *point)
        .collect();
    assert_eq!(loose.len(), 2, "{ends:?}");
    server
        .call_tool(
            "sketch_add_line",
            json!({"from":loose[0],"to_raw":loose[1],"ctrl_held":false}),
        )
        .unwrap();
    server.call_tool("sketch_finish", json!({})).unwrap();
    let catalog = server.call_tool("sketch_profiles", json!({})).unwrap();
    let profiles = catalog
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["sketch_name"] == extrude["sketch_name"])
        .unwrap()["profiles"]
        .as_array()
        .unwrap();
    assert_eq!(profiles.len(), 1, "{catalog}");
    extrude["profile_indices"] = json!([profiles[0]["index"]]);
    server
        .call_tool(
            "solid_edit_extrude",
            json!({"feature_id":feature,"extrude":extrude}),
        )
        .unwrap();
    let repaired = server.call_tool("solid_scene", json!({})).unwrap();
    assert_eq!(repaired["errors"], json!([]));
    assert_eq!(repaired["bodies"].as_array().unwrap().len(), 1);
    assert_eq!(repaired["bodies"][0]["feature_id"], feature);
    let solution = server.call_tool("assembly_solution", json!({})).unwrap();
    assert_eq!(solution["solved"], true);
    assert_eq!(solution["instance_body_poses"].as_array().unwrap().len(), 2);
}

#[test]
fn component_recovery_lesson_replays_previews_and_reopens_editable_shared_geometry() {
    let recipe = limo_cad_recipes::find("component-edit-recovery").unwrap();
    let mut first = CadServer::new().unwrap();
    let result = first.call_tool(
        "cad_interface",
        json!({"action":"script","recipe":recipe.id,"mode":"fast"}),
    );
    let report = result.unwrap_or_else(|error| {
        panic!(
            "{error}; assembly={:?}; solution={:?}",
            first.call_tool("assembly_document", json!({})),
            first.call_tool("assembly_solution", json!({}))
        )
    });
    assert_eq!(report["checks_completed"], 9);
    assert_eq!(
        report["summary"]["bodies"][0]["size"],
        json!([30., 10., 3.])
    );
    let frames = report["exports"]["preview_frames"].as_array().unwrap();
    assert_eq!(frames.len(), 2);
    assert_ne!(frames[0]["scene"], frames[1]["scene"]);
    assert!(frames
        .iter()
        .all(|frame| frame["caption"].as_str().unwrap().len() > 10));
    let second = preview_script(recipe.source).unwrap();
    for name in [
        "final_scene",
        "final_sketches",
        "final_solution",
        "preview_frames",
    ] {
        assert_eq!(report["exports"][name], second["exports"][name], "{name}");
    }
    let saved = first.call_tool("cad_project_model", json!({})).unwrap();
    let mut reopened = CadServer::new().unwrap();
    reopened
        .call_tool("cad_load_project_model", json!({"model_json":saved}))
        .unwrap();
    let occurrence = report["exports"]["edited_occurrence"].clone();
    let sketch = reopened
        .call_tool(
            "sketch_edit",
            json!({"name":"Shared footprint","occurrence_id":occurrence}),
        )
        .unwrap();
    assert_eq!(sketch["edit_occurrence_id"], occurrence);
    assert!(sketch["dimensions"]
        .as_array()
        .unwrap()
        .iter()
        .any(|dimension| dimension["value"] == 30.));
    let help = first
        .call_tool(
            "cad_help",
            json!({"action":"get","id":"concepts.component-edit-recovery"}),
        )
        .unwrap();
    assert!(help["related_recipes"]
        .as_array()
        .unwrap()
        .contains(&json!(recipe.id)));
}
