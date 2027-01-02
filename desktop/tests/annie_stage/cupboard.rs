use super::*;

// B2b changes only the two sketch drivers. Test the door independently on
// another body, and save the printing pieces before adding the second body.
fn cabinet_extrusion(t: &mut Trial, name: &str, sections: &[[f64; 4]], height: f64) {
    t.tool(
        "sketch_begin",
        json!({"name":name,"plane":{"type":"origin_plane","plane":"xy"}}),
    );
    t.tool("sketch_set_grid_snap", json!({"enabled":false}));
    for &[x, y, u, v] in sections {
        t.tool(
            "sketch_add_rectangle",
            json!({"mode":"two_point","p1":{"x":x,"y":y},"p2":{"x":u,"y":v},"ctrl_held":true}),
        );
    }
    t.tool("sketch_finish", json!({}));
    t.tool("solid_extrude",json!({"sketch_name":name,"profile_indices":[0],"operation":"new_body","extent":{"type":"distance","distance":height},"taper_angle_deg":0,"flip":false,"target_body_ids":[]}));
    t.tool("solid_recompute", json!({}));
    t.tool("cad_refresh", json!({}));
}

fn inspect_cabinet(t: &mut Trial, size: [f64; 3], depth: f64) {
    let model = t.model();
    let b = t.tool("cad_compare_solids", json!({}));
    assert_eq!(b["error_count"], 0);
    assert_eq!(b["body_count"], 2);
    let same = |a: f64, b: f64| (a - b).abs() < 1e-6;
    for (i, min, max) in [
        (0, [0., 0., 0.], size),
        (1, [0., depth, 0.], [30., depth + 4., 12.]),
    ] {
        let b = &b["bodies"][i];
        for k in 0..3 {
            assert!(same(b["bbox_min"][k].as_f64().unwrap(), min[k]), "{b}");
            assert!(same(b["bbox_max"][k].as_f64().unwrap(), max[k]), "{b}");
        }
    }
    let inspect = |t: &mut Trial, limit: f64| {
        t.tool(
            "assembly_interference_check",
            json!({"clearance_threshold_mm":limit}),
        )
    };
    let mut r = inspect(t, 2.);
    if depth - size[1] > 2. {
        assert_eq!(r["exact"], true);
        assert_eq!(r["pairs"], json!([]));
        eprintln!("The 2 mm threshold does not report this pair. Repeat at 4 mm.");
        r = inspect(t, 4.);
    }
    assert_eq!(r["exact"], true);
    assert_eq!(r["pairs"].as_array().unwrap().len(), 1);
    let p = &r["pairs"][0];
    let gap = p["minimum_clearance_mm"].as_f64().unwrap();
    let overlap = p["overlap_volume_mm3"].as_f64().unwrap();
    eprintln!("Shelf {size:?} door at {depth}, actual gap {gap} mm and overlap {overlap} mm3");
    assert_eq!(p["interfering"], size[1] > depth);
    assert!(same(gap, (depth - size[1]).max(0.)));
    assert!(same(overlap, (size[1] - depth).max(0.) * size[0] * size[2]));
    assert_eq!(model, t.model());
}

#[test]
#[ignore = "edits private copies of a shelf, tests them against the door and exports separate print pieces"]
fn annie_door_order() {
    for (label, side, n, depth) in [
        ("A", false, 27, 26.),
        ("B", true, 27, 26.),
        ("C", false, 29, 26.),
        ("D", true, 27, 28.),
    ] {
        private_run("independent-square", |t| {
            let size = if side {
                [25., n as f64, 10.]
            } else {
                [n as f64, 25., 10.]
            };
            t.click(&["Turn Annie on"]);
            t.resize(false, side, n, size);
            t.click(&["Body1", "Body 1"]);
            t.click(&["Ask Annie about this design locally"]);
            check_local(t, "whole solid");
            t.click(&["Measure pick"]);
            pause(500);
            t.click(&["Close Measure"]);
            pause(320);
            t.click(&["Ask Annie about this design locally"]);
            t.click(&["Last measure"]);
            check_local(t, &format!("{} × {} × 10 mm", size[0], size[1]));
            t.capture(&format!("shelf-{label}"));
            t.click(&["Close answer"]);
            if label == "A" {
                t.export("Shelf");
                t.save("Shelf");
            }
            cabinet_extrusion(t, "Closed door", &[[0., depth, 30., depth + 4.]], 12.);
            inspect_cabinet(t, size, depth);
            t.save(&format!("Cupboard{label}"));
        });
    }
}

#[test]
#[ignore = "builds a separate gauge for the shelf in a private new tab"]
fn annie_door_gauge() {
    private_run("independent-square", |t| {
        t.ui("file", json!({"command":"new"}));
        t.attach_published(false);
        cabinet_extrusion(
            t,
            "Door frame",
            &[[0., 0., 39., 34.], [4., 4., 35., 30.]],
            4.,
        );
        let body = t.scene();
        assert_eq!(body["faces"].as_array().unwrap().len(), 10);
        let b = t.tool("cad_compare_solids", json!({}));
        assert_eq!(b["body_count"], 1);
        assert_eq!(b["error_count"], 0);
        t.save("Frame");
        t.export("Frame");
    });
}

// Reopen the published files independently. Restoring the intended front
// and depth must remove the collision without moving the door.
#[test]
#[ignore = "checks the published cupboard files and repairs private copies"]
fn annie_reopen_cupboards() {
    for (name, size, depth) in [
        ("A", [27., 25., 10.], 26.),
        ("B", [25., 27., 10.], 26.),
        ("C", [29., 25., 10.], 26.),
        ("D", [25., 27., 10.], 28.),
    ] {
        private_run(&format!("cupboard/Cupboard{name}"), |t| {
            inspect_cabinet(t, size, depth);
            if name == "A" {
                return;
            }
            let sketch = t.tool("sketch_edit", json!({"name":"Box stock"}));
            for (i, dimension) in [27, 25].into_iter().enumerate() {
                if size[i] != f64::from(dimension) {
                    let constraint = &sketch["dimensions"][i];
                    assert_eq!(constraint["mode"], "driving");
                    t.tool("sketch_edit_dimension",json!({"constraint_id":constraint["constraint_id"],"text":dimension.to_string()}));
                }
            }
            t.tool("sketch_finish", json!({}));
            t.tool("solid_recompute", json!({}));
            t.tool("cad_refresh", json!({}));
            inspect_cabinet(t, [27., 25., 10.], depth);
            t.save(&format!("Revised{name}"));
        });
    }
    for (name, count) in [("Frame", 10), ("Shelf", 6)] {
        private_run(&format!("cupboard/{name}"), |t| {
            let body = t.scene();
            assert_eq!(body["faces"].as_array().unwrap().len(), count);
            t.export(name);
        });
    }
}
