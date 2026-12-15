//! Local Windows acceptance test. Run explicitly with native computer control.
//! Never attach to a session outside this run's private directory.
#![cfg(all(windows, feature = "native-computer-control"))]
use serde_json::{json, Value};
use std::{
    fs,
    io::{BufRead, BufReader, Write},
    path::PathBuf,
    process::{Child, Command, Stdio},
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

#[path = "annie_stage/cupboard.rs"]
mod cupboard;

struct Trial {
    app: Child,
    replies: mpsc::Receiver<String>,
    directory: PathBuf,
    session: String,
    next: u64,
}

impl Drop for Trial {
    fn drop(&mut self) {
        // Only our new process, with a private session and a copy of the part.
        if let Ok(None) = self.app.try_wait() {
            let _ = self.app.kill();
            let _ = self.app.wait();
        }
    }
}

fn pause(ms: u64) {
    thread::sleep(Duration::from_millis(ms));
}
impl Trial {
    fn request(&mut self, method: &str, params: Value) -> Value {
        self.next += 1;
        let id = self.next;
        let stdin = self.app.stdin.as_mut().unwrap();
        writeln!(
            stdin,
            "{}",
            json!({"jsonrpc":"2.0","id":id,"method":method,"params":params})
        )
        .unwrap();
        loop {
            let line = self
                .replies
                .recv_timeout(Duration::from_secs(35))
                .expect("desktop stopped responding");
            let msg: Value = serde_json::from_str(&line).unwrap();
            if msg["id"] == id {
                assert!(msg.get("error").is_none(), "{}", msg["error"]);
                return msg["result"].clone();
            }
        }
    }
    fn tool(&mut self, name: &str, args: Value) -> Value {
        let deadline = Instant::now() + Duration::from_secs(10);
        let response = loop {
            let r = self.request("tools/call", json!({"name":name,"arguments":args}));
            if r["isError"] != true || Instant::now() >= deadline {
                break r;
            }
            let msg = r["content"][0]["text"].as_str().unwrap_or_default();
            let e = serde_json::from_str::<Value>(msg).unwrap_or_default();
            // Only a refused admission explicitly blocks commands before dispatch.
            // An uncertain result from a mutation must never be replayed.
            let blocked = e["code"] == "attachment_unavailable"
                && e["model_commands_blocked"] == true
                && e["session_id"] == self.session;
            let read_busy = matches!(name, "cad_refresh" | "cad_compare_solids" | "solid_scene")
                && msg.contains("publication changed");
            if !blocked && !read_busy {
                break r;
            }
            pause(150);
            self.request("tools/call", json!({"name":"cad_refresh","arguments":{}}));
        };
        assert_ne!(
            response["isError"], true,
            "{}",
            response["content"][0]["text"]
        );
        response
            .get("structuredContent")
            .cloned()
            .unwrap_or_else(|| {
                serde_json::from_str(response["content"][0]["text"].as_str().unwrap()).unwrap()
            })
    }
    fn ui(&mut self, action: &str, mut args: Value) -> Value {
        args["action"] = json!(action);
        args["session_id"] = json!(self.session);
        let deadline = Instant::now() + Duration::from_secs(20);
        let r = loop {
            let r = self.tool("cad_interface", args.clone());
            if action == "inspect"
                && r["error"]
                    .as_str()
                    .is_some_and(|e| e.contains("modeling operation is still running"))
                && Instant::now() < deadline
            {
                pause(100);
                continue;
            }
            break r;
        };
        assert_eq!(r["status"], "applied", "{} {}", action, r["error"]);
        r
    }
    fn attach_new(&mut self) {
        self.attach_published(true)
    }
    fn attach_published(&mut self, require_solid: bool) {
        let deadline = Instant::now() + Duration::from_secs(40);
        while Instant::now() < deadline {
            pause(200);
            let sessions = self.tool("cad_list_sessions", json!({}));
            if let Some(active) = sessions["windows"][0]["active_session_id"].as_str() {
                let path = self
                    .directory
                    .join("sessions")
                    .join(active)
                    .join("model.json");
                if active != self.session
                    && path.is_file()
                    && path
                        .canonicalize()
                        .unwrap()
                        .starts_with(self.directory.join("sessions").canonicalize().unwrap())
                    && fs::read(&path)
                        .ok()
                        .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
                        .is_some_and(|doc| {
                            doc["extrudes"][0].is_object()
                                || (!require_solid
                                    && doc["extrudes"].as_array().is_some_and(Vec::is_empty))
                        })
                {
                    let result = self.request(
                        "tools/call",
                        json!({"name":"cad_attach","arguments":{"session_id":active}}),
                    );
                    if result["isError"] != true {
                        self.session = active.into();
                        return;
                    }
                }
            }
        }
        panic!("No new private session was published");
    }
    fn model(&self) -> Value {
        serde_json::from_slice(
            &fs::read(
                self.directory
                    .join("sessions")
                    .join(&self.session)
                    .join("model.json"),
            )
            .unwrap(),
        )
        .unwrap()
    }
    fn await_step(&mut self, lesson_id: &str, step: &str) {
        for _ in 0..90 {
            let r = self.ui("inspect", json!({}));
            let l = &r["state"]["annie"]["workbench"]["lesson"];
            if l["id"] == lesson_id && l["visible_step"] == step {
                return;
            }
            pause(150);
        }
        self.capture("unexpected-step");
        panic!(
            "Missing {lesson_id} {step} {:?}",
            self.ui("inspect", json!({}))["state"]["annie"]["workbench"]["lesson"]
        );
    }
    fn open_feature(&mut self, name: &str) {
        let feature = self
            .control(&[name], None)
            .expect("Find feature in Design History");
        // Opening a history editor can move rollback before the next frame.
        // Never repeat a possibly applied click. Require the same tab and
        // verify the editor's input field before sending a value.
        let r = self.tool(
            "cad_interface",
            json!({"action":"double_click","session_id":self.session,"target":feature}),
        );
        if r["status"] != "applied" {
            assert_eq!(r["render_status"], "owner_changed", "{r}");
            assert_eq!(r["operation_status"], "applied");
            assert_eq!(r["active_session_id"], self.session);
        }
        pause(350);
    }
    fn depth(&mut self, d: f64) {
        self.depth_on(d, [30., 20.]);
    }
    fn depth_on(&mut self, d: f64, [w, h]: [f64; 2]) {
        self.set_depth(d);
        let b = self.tool("cad_compare_solids", json!({}));
        assert_eq!(b["bodies"][0]["bbox_max"], json!([w, h, d]));
    }
    fn set_depth(&mut self, d: f64) {
        self.edit_depth(d);
        self.scene();
    }
    fn edit_depth(&mut self, d: f64) {
        self.open_feature("Extrude1");
        let input = self
            .control(&["Distance (mm)", "Side 1 distance"], Some("textbox"))
            .expect("Extrude distance");
        self.ui("set_value", json!({"target":input,"value":d.to_string()}));
        self.click(&["Apply Extrude", "Apply"]);
        for _ in 0..60 {
            if self.model()["extrudes"][0]["extent"]["distance"] == d {
                break;
            }
            pause(100);
        }
        assert_eq!(self.model()["extrudes"][0]["extent"]["distance"], d);
    }
    fn next_lesson(&mut self, id: &str) {
        self.click(&["Next lesson"]);
        self.click(&["Run in new design"]);
        self.attach_new();
        self.await_step(id, "predict");
    }
    fn save(&mut self, name: &str) {
        self.ui(
            "file",
            json!({"command":"save","path":self.directory.join(format!("{name}.limo"))}),
        );
    }
    fn scene(&mut self) -> Value {
        self.tool("cad_refresh", json!({}));
        let s = self.tool("solid_scene", json!({}));
        assert_eq!(s["errors"], json!([]));
        assert_eq!(s["bodies"].as_array().unwrap().len(), 1);
        s["bodies"][0].clone()
    }
    fn reject(&mut self) {
        let body = self.scene();
        let before = self.model();
        let revision = self.ui("inspect", json!({}))["state"]["annie"]["revision"].clone();
        assert!(revision.is_number());
        for id in [999999, 999998] {
            let r=self.request("tools/call",json!({"name":"solid_hole","arguments":{
                "body_id":body["id"],"face_id":id,"position":{"x":0,"y":0},"diameter":5,"extent":{"type":"through_all"},"style":"simple"
            }}));
            assert_eq!(r["isError"], true);
            for _ in 0..60 {
                let state = self.ui("inspect", json!({}));
                let a = &state["state"]["annie"];
                if a["rejection_event"]["missing_face"] == id {
                    assert_eq!(a["revision"], revision);
                    assert!(a["workbench"]["lesson"]["visible_step"].is_null());
                    break;
                }
                pause(100);
            }
            self.capture(&format!("missing-{id}"));
            let shown = self.ui("inspect", json!({}));
            let note = shown["ui"]["surfaces"]
                .as_array()
                .unwrap()
                .iter()
                .find(|s| s["name"] == "annie/review")
                .unwrap();
            let text = note["text"].as_str().unwrap();
            assert!(
                text.contains(&format!("face {id}")) && text.contains("Pick it again"),
                "{text}"
            );
            assert!(!self.controls().iter().any(|label| label == "Coach reply"));
            assert_eq!(
                self.ui("inspect", json!({}))["state"]["annie"]["rejection_event"]["missing_face"],
                id
            );
            assert_eq!(self.model(), before);
        }
        self.click(&["Back to lesson"]);
        self.await_step("B3", "predict");
    }
    fn control(&mut self, labels: &[&str], role: Option<&str>) -> Option<Value> {
        let s = self.ui("inspect", json!({}));
        s["ui"]["surfaces"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|s| s["controls"].as_array().into_iter().flatten())
            .find(|c| {
                c["disabled"] != true
                    && role.is_none_or(|r| c["role"] == r)
                    && labels.contains(&c["label"].as_str().unwrap_or(""))
            })
            .map(|c| c["id"].clone())
    }
    fn mount(&mut self, u: f64, diameter: f64, change_diameter: bool) {
        self.open_feature("Hole1");
        let (labels, value) = if change_diameter {
            (["Diameter", "Diameter (mm)"], diameter)
        } else {
            (["Position U", "Position U (mm)"], u)
        };
        for _ in 0..3 {
            if self.control(&labels, Some("textbox")).is_some() {
                break;
            }
            self.click(&["Scroll feature down"]);
        }
        let field = self
            .control(&labels, Some("textbox"))
            .unwrap_or_else(|| panic!("Expected {labels:?}, found {:?}", self.controls()));
        self.ui(
            "set_value",
            json!({"target":field,"value":value.to_string()}),
        );
        if !change_diameter && u == -22. {
            self.capture("ruler");
        }
        self.click(&["Apply Hole", "Apply"]);
        let x = 30. + u;
        let body = self.scene();
        assert!(body["faces"].as_array().unwrap().iter().any(|f| {
            let c = &f["cylinder"];
            c["radius"]
                .as_f64()
                .is_some_and(|r| (2. * r - diameter).abs() < 1e-6)
                && (c["origin"]["x"].as_f64().unwrap() - x).abs() < 1e-6
                && (c["origin"]["y"].as_f64().unwrap() - 20.).abs() < 1e-6
        }));
        let check = self.tool("cad_compare_solids", json!({}));
        assert_eq!(check["error_count"], 0);
        assert_eq!(check["body_count"], 1);
        assert_eq!(check["bodies"][0]["bbox_min"], json!([0., 0., 0.]));
        assert_eq!(check["bodies"][0]["bbox_max"], json!([60., 40., 6.]));
        eprintln!(
            "Mount U {u}, X {x}, diameter {diameter}, left strip {}",
            x - diameter / 2.
        );
    }
    fn bore(&mut self, d: f64) {
        self.open_feature("Hole1");
        let labels = ["Diameter", "Diameter (mm)"];
        for _ in 0..8 {
            if self.control(&labels, Some("textbox")).is_some() {
                break;
            }
            self.click(&["Scroll feature down"]);
            pause(220);
        }
        let field = self
            .control(&labels, Some("textbox"))
            .expect("Find diameter in the Hole editor");
        self.ui("set_value", json!({"target":field,"value":d.to_string()}));
        self.click(&["Apply Hole", "Apply"]);
        for _ in 0..60 {
            if self.model()["holes"][0]["diameter"] == d {
                break;
            }
            pause(100);
        }
        assert_eq!(self.model()["holes"][0]["diameter"], d);
        let body = self.scene();
        assert!(body["faces"].as_array().unwrap().iter().any(|f| {
            let c = &f["cylinder"];
            c["radius"]
                .as_f64()
                .is_some_and(|r| (2. * r - d).abs() < 1e-6)
                && (c["origin"]["x"].as_f64().unwrap() - 15.).abs() < 1e-6
                && (c["origin"]["y"].as_f64().unwrap() - 10.).abs() < 1e-6
        }));
        let group = self.tool("cad_compare_solids", json!({}));
        assert_eq!(group["bodies"][0]["bbox_max"], json!([30., 20., 8.]));
        eprintln!("Verified Ø{d} centered on the original 30 × 20 × 8 solid");
    }
    fn await_idea(&mut self, prefix: &str) -> String {
        let label = format!("Open Annie idea: {prefix}.");
        let now = Instant::now();
        loop {
            if let Some(idea) = self.controls().into_iter().find(|v| v.starts_with(&label)) {
                return idea;
            }
            if now.elapsed() >= Duration::from_secs(20) {
                self.capture("missing-proposal");
                panic!("Expected {label}. Got {:?}", self.controls());
            }
            pause(150);
        }
    }
    fn proposal(&mut self, prefix: &str, file: &str, size: [f64; 3], diameters: [f64; 2]) {
        let idea = self.await_idea(prefix);
        if file == "GuideHub" {
            assert!(idea.contains("2.989 mm in 3MF"), "{idea}");
        }
        if file == "MarginHub" {
            assert!(idea.contains("3.088 mm in 3MF"), "{idea}");
        }
        self.click(&[&idea]);
        self.attach_new();
        self.capture(file);
        let body = self.scene();
        for d in diameters {
            assert!(body["faces"].as_array().unwrap().iter().any(|f| {
                let c = &f["cylinder"];
                c["radius"]
                    .as_f64()
                    .is_some_and(|r| (2. * r - d).abs() < 1e-6)
                    && c["origin"]["x"]
                        .as_f64()
                        .unwrap()
                        .hypot(c["origin"]["y"].as_f64().unwrap())
                        < 1e-6
            }));
        }
        let solids = self.tool("cad_compare_solids", json!({}));
        let b = &solids["bodies"][0];
        for (i, target) in size.into_iter().enumerate() {
            let span = b["bbox_max"][i].as_f64().unwrap() - b["bbox_min"][i].as_f64().unwrap();
            assert!((span - target).abs() < 1e-5, "{span} expected {target}");
        }
        eprintln!("Validated {file} {size:?} and {diameters:?}");
        fs::write(
            self.directory.join(format!("{file}.json")),
            serde_json::to_vec_pretty(&solids).unwrap(),
        )
        .unwrap();
        self.save(file);
        self.export(file);
    }
    fn export(&mut self, file: &str) {
        use base64::{engine::general_purpose::STANDARD, Engine as _};
        let result = self.tool("solid_export_3mf", json!({"slicer_target":"standard"}));
        let bytes = STANDARD
            .decode(result["bytes_base64"].as_str().unwrap())
            .unwrap();
        assert!(bytes.starts_with(b"PK") && bytes.len() > 512);
        fs::write(self.directory.join(format!("{file}.3mf")), bytes).unwrap();
    }
    fn resize(&mut self, linked: bool, side: bool, n: u64, expected: [f64; 3]) {
        let sketch = self.tool("sketch_edit", json!({"name":"Box stock"}));
        let active = self.ui("inspect", json!({}));
        let facts = &active["state"]["annie"]["workbench"]["active_sketch"];
        assert_eq!(
            facts["relations"]
                .as_array()
                .unwrap()
                .iter()
                .any(|c| c["type"] == "equal"),
            linked
        );
        let dimension = &sketch["dimensions"][usize::from(side)];
        assert_eq!(dimension["mode"], "driving");
        self.tool(
            "sketch_edit_dimension",
            json!({"constraint_id":dimension["constraint_id"],"text":n.to_string()}),
        );
        self.tool("sketch_finish", json!({}));
        self.tool("solid_recompute", json!({}));
        let check = self.tool("cad_compare_solids", json!({}));
        assert_eq!(check["body_count"], 1);
        assert_eq!(check["error_count"], 0);
        for (index, n) in expected.iter().enumerate() {
            assert!((check["bodies"][0]["bbox_max"][index].as_f64().unwrap() - n).abs() < 1e-5);
            assert!(
                check["bodies"][0]["bbox_min"][index]
                    .as_f64()
                    .unwrap()
                    .abs()
                    < 1e-5
            );
        }
        eprintln!("Verified {expected:?} in completed solids");
    }
    // Keep the reply visible so the caller can test either returning or
    // invalidating it by editing the design under discussion.
    fn typed(&mut self, name: &str, question: &str, expected: &str, enter: bool) {
        let before = self.ui("inspect", json!({}))["state"]["annie"].clone();
        let initial = self.model();
        self.click(&["Questions"]);
        self.click(&["Type a question"]);
        assert!(self.control(&["Stop voice"], None).is_none());
        // Do not inspect a second time between obtaining a control and using it.
        let field = self
            .control(&["Your question"], Some("textbox"))
            .expect("typed question");
        self.ui("set_value", json!({"target":field,"value":question}));
        if enter {
            self.capture("typing");
            // Committing the text publishes a new value stamp.
            let field = self.control(&["Your question"], Some("textbox")).unwrap();
            self.ui("key", json!({"target":field,"key":"Enter"}));
        } else {
            self.click(&["Ask locally"]);
        }
        self.capture(name);
        let state = self.ui("inspect", json!({}));
        let current = &state["state"]["annie"];
        assert_eq!(current["revision"], before["revision"]);
        let lesson = &current["workbench"]["lesson"];
        assert_eq!(lesson["question"], "reply", "{lesson}");
        for k in [
            "phase",
            "first_prediction_correct",
            "first_reading_correct",
            "first_transfer_correct",
            "muted",
        ] {
            assert_eq!(lesson[k], before["workbench"]["lesson"][k], "{k}");
        }
        assert!(lesson["visible_step"].is_null());
        assert!(!current.to_string().contains(question));
        assert_eq!(self.model(), initial);
        let note = state["ui"]["surfaces"]
            .as_array()
            .unwrap()
            .iter()
            .find(|s| s["name"] == "annie/review")
            .unwrap();
        assert!(note["text"].as_str().unwrap().contains(expected), "{note}");
        if matches!(name, "thickness-12" | "lid-pin" | "open-swap") {
            let end = if name == "open-swap" {
                "7 mm thick"
            } else {
                "12 mm plate has a solid top"
            };
            assert!(note["text"].as_str().unwrap().contains(end), "{note}");
            assert!(current["workbench"]["last_measurement"].is_null());
        }
        assert!(!self.controls().contains(&"Next lesson".into()));
        if lesson["muted"] == true {
            assert!(self.control(&["Stop voice"], None).is_none());
        }
        eprintln!(
            "Local question {name} verified at revision {}",
            current["revision"]
        );
    }
    fn ask(&mut self, button: &str, topic: &str, contains: &str, phase: &str) {
        self.click(&[button]);
        self.capture(topic);
        let state = self.ui("inspect", json!({}));
        let lesson = &state["state"]["annie"]["workbench"]["lesson"];
        assert_eq!(lesson["phase"], phase);
        assert!(lesson["visible_step"].is_null(), "{lesson}");
        assert_eq!(
            lesson["question"],
            if topic == "width" { "part" } else { topic }
        );
        assert_eq!(lesson["muted"], true);
        let note = state["ui"]["surfaces"]
            .as_array()
            .unwrap()
            .iter()
            .find(|s| s["name"] == "annie/review")
            .unwrap();
        assert!(note["text"].as_str().unwrap().contains(contains), "{note}");
        assert!(!note["controls"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| matches!(
                c["label"].as_str(),
                Some("Alike" | "Different" | "Next lesson")
            )));
    }
    fn controls(&mut self) -> Vec<String> {
        let state = self.ui("inspect", json!({}));
        state["ui"]["surfaces"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|s| s["controls"].as_array().into_iter().flatten())
            .filter(|b| b["disabled"] != true)
            .filter_map(|b| b["label"].as_str().map(str::to_owned))
            .collect()
    }
    fn sheet(&mut self, title: &str, name: &str) {
        for _ in 0..8 {
            let shown = self.controls();
            if shown.iter().any(|s| s == title) {
                break;
            }
            if shown.iter().any(|s| s == "Later") {
                self.click(&["Later"]);
            }
            pause(200);
        }
        self.click(&[title]);
        for _ in 0..100 {
            let shown = self.controls();
            if shown.iter().any(|s| s == "Print sheet") {
                self.capture(name);
                return;
            }
            pause(100);
        }
        self.capture("unavailable");
        panic!("The page did not prepare for the print dialog");
    }
    fn click(&mut self, labels: &[&str]) {
        eprintln!("Choosing {labels:?}");
        for _ in 0..65 {
            let s = self.ui("inspect", json!({}));
            let mut surfaces: Vec<_> = s["ui"]["surfaces"].as_array().unwrap().iter().collect();
            surfaces.sort_by_key(|s| s["name"] != "annie/review");
            for surface in surfaces {
                if let Some(button) = surface["controls"].as_array().and_then(|c| {
                    c.iter().find(|b| {
                        b["disabled"] != true && labels.contains(&b["label"].as_str().unwrap_or(""))
                    })
                }) {
                    let r = self.tool(
                        "cad_interface",
                        json!({"action":"click","session_id":self.session,"target":button["id"]}),
                    );
                    // Retry discovery only. Once submitted, a click might have
                    // changed the model even if its presentation failed.
                    assert_eq!(r["status"], "applied", "Click {labels:?}: {}", r["error"]);
                    return;
                }
            }
            pause(170);
        }
        self.capture("missing-control");
        panic!("Control never appeared {labels:?} {:?}", self.controls());
    }
    fn capture(&mut self, name: &str) {
        pause(1170);
        let path = self.directory.join(format!("{name}.png"));
        let r = self.ui("capture", json!({"path":path}));
        assert_eq!(r["value"]["source"], "bevy_window");
        let s = self.ui("inspect", json!({}));
        let phase = &s["state"]["annie"]["workbench"]["lesson"]["phase"];
        let expected = match name {
            "speaking" | "question" => "predict",
            "curious" => "retry_prediction",
            "inspect" => "edit",
            "transfer" => "observed",
            "encourage" => "complete",
            "explain" => "explain",
            _ => return,
        };
        assert_eq!(phase, expected, "{name}");
        eprintln!("{name} {phase}");
    }
}

#[test]
#[ignore = "opens a private Windows CAD window for visual review"]
fn annie_performance() {
    private_run("axle", course);
    private_run("pin-fit-ladder", ladder);
    private_run("deep-pin-fit-ladder", |t| check_ladder(t, 8.));
    private_run("slider-stop", motion);
}

fn rim_report(t: &mut Trial, radius: f64, trace: Option<&str>) {
    for _ in 0..80 {
        let state = t.ui("inspect", json!({}));
        let m = &state["state"]["annie"]["workbench"]["measure"];
        if let Some(actual) = m["report"]["selections"][0]["radius"].as_f64() {
            assert!((actual - radius).abs() < 1e-6, "{m}");
            assert_eq!(m["targets"][0]["target"]["kind"], "edge");
            assert_eq!(m["rim_trace"], json!(trace));
            return;
        }
        pause(100);
    }
    t.capture("missing-report");
    panic!("Missing circular measurement");
}

// Changing the stock is a different error from changing the diameter.
// Test the passage itself, including the section above the saved start.
fn check_changed_stock(t: &mut Trial) {
    t.await_step("C1", "inspect");
    t.click(&["Measure rim"]);
    rim_report(t, 3.15, None);
    t.click(&["Close Measure"]);
    t.await_step("C1", "reading");
    for (depth, title, expected) in [
        (9., "lid over the hole", "top is solid"),
        (7., "passage is open", "7 mm thick"),
        (12., "lid over the hole", "3.15 mm is the radius"),
    ] {
        t.depth(depth);
        t.await_step("C1", "repair");
        let r = t.ui("inspect", json!({}));
        assert!(r["state"]["annie"]["workbench"]["last_measurement"].is_null());
        assert!(r["ui"]["surfaces"].as_array().unwrap().iter().any(|s|s["name"]=="annie/review" && s["text"].as_str().unwrap().contains(title)),"{depth} mm");
        assert!(t.control(&["Measure rim"], None).is_none());
        assert!(t.control(&["6.3 mm"], None).is_none());
        let before = t.model();
        let plate = t.scene();
        assert_eq!(before["holes"][0]["extent"]["type"], "through_all");
        assert_eq!(before["holes"][0]["diameter"], 6.3);
        if depth > 8. {
            for (height, count) in [(7.5, 2), (8.5, 1)] {
                let section = t.tool(
                    "solid_section_review",
                    json!({"body_id":plate["id"],"plane":"xy","offset_mm":height,"probe_mm":10.}),
                );
                let spans = section["probe_spans"].as_array().unwrap();
                assert_eq!(spans.len(), count);
                if count == 1 {
                    assert_eq!(spans[0]["length_mm"], 30.);
                } else {
                    assert!(
                        spans[0]["end_mm"].as_f64().unwrap() < 15.
                            && spans[1]["start_mm"].as_f64().unwrap() > 15.
                    );
                }
            }
        }
        if depth == 9. {
            for name in ["lid-bottom", "lid-top"] {
                t.click(&["Show me"]);
                t.capture(name);
                t.await_step("C1", "repair");
                assert_eq!(before, t.model());
            }
        }
        let ask = if depth == 12. {
            "Is my radius 3.15 mm?"
        } else {
            "Where did my hole go?"
        };
        t.typed(&format!("thickness-{depth}"), ask, expected, false);
        t.click(&["Back to task"]);
        if depth == 12. {
            t.typed("lid-pin", "Would a 6.1 mm pin fit?", "0.2 mm across", false);
            t.click(&["Back to task"]);
        } else if depth == 7. {
            t.typed(
                "open-swap",
                "Is 6.3 mm the radius?",
                "belongs to the diameter",
                false,
            );
            t.click(&["Back to task"]);
        }
        t.await_step("C1", "repair");
        eprintln!("Reviewed {depth} mm stock, {title}");
    }
    t.depth(8.);
    t.await_step("C1", "inspect");
}

fn read_bore(t: &mut Trial, id: &str, challenge: bool) {
    let (radius, right, wrong, gesture, question, expected) = if id == "C1" {
        (
            3.15,
            "6.3 mm",
            "3.15 mm",
            "two fingers",
            "Is 3.15 mm the diameter?",
            "belongs to the radius",
        )
    } else {
        (
            4.15,
            "4.15 mm",
            "8.3 mm",
            "end of a string",
            "Is 8.3 mm the radius?",
            "belongs to the diameter",
        )
    };
    t.await_step(id, "inspect");
    let model = t.model();
    if challenge {
        t.click(&["Show me"]);
        rim_report(t, radius, Some("radius"));
        t.capture(&format!("{id}-radius"));
        t.click(&["Trace diameter"]);
        rim_report(t, radius, Some("diameter"));
        t.capture(&format!("{id}-diameter"));
        t.click(&["Trace radius"]);
        rim_report(t, radius, Some("radius"));
        t.click(&["Close Measure"]);
        t.await_step(id, "inspect");
        let state = t.ui("inspect", json!({}));
        assert_eq!(
            state["state"]["annie"]["workbench"]["last_measurement"]["from_show_me"],
            true
        );
        assert_eq!(model, t.model());
    }
    t.click(&["Measure rim"]);
    rim_report(t, radius, None);
    if challenge {
        t.capture(&format!("{id}-measured"));
    }
    t.click(&["Close Measure"]);
    t.await_step(id, "reading");
    let live = t.ui("inspect", json!({}));
    assert!(live["state"]["annie"]["workbench"]["last_measurement"]
        .get("from_show_me")
        .is_none());
    if challenge {
        t.click(&[wrong]);
        t.await_step(id, "reading");
        t.capture(&format!("{id}-retry"));
        t.typed(&format!("{id}-gesture"), "Why was I wrong?", gesture, false);
        t.click(&["Back to task"]);
        if id == "C1" {
            t.typed("circumference", "Why is Length so big?", "19.792 mm", false);
        } else {
            t.typed(
                "halves",
                "Can I use two radii?",
                "pin radius of 4 mm",
                false,
            );
        }
        t.click(&["Back to task"]);
        t.typed(&format!("{id}-readback"), question, expected, false);
        t.click(&["Back to task"]);
    }
    t.click(&[right]);
    t.await_step(id, "transfer");
    assert_eq!(model, t.model());
    let state = t.ui("inspect", json!({}));
    let lesson = &state["state"]["annie"]["workbench"]["lesson"];
    if challenge {
        assert_eq!(lesson["first_reading_correct"], false);
    } else {
        assert!(lesson["first_reading_correct"].is_boolean());
    }
    eprintln!(
        "Verified {id} radius {radius}, first reading {}, challenge {challenge}",
        lesson["first_reading_correct"]
    );
}

fn private_run(name: &str, exercise: impl FnOnce(&mut Trial)) {
    private_display(name, "dark", 1., exercise);
}

fn private_display(name: &str, theme: &str, scale: f64, exercise: impl FnOnce(&mut Trial)) {
    let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_owned();
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let label = name.rsplit('/').next().unwrap();
    let directory = repo
        .join("target/annie-learning")
        .join(format!("stage-{stamp}-{}-{label}", std::process::id()));
    eprintln!("{}", directory.display());
    fs::create_dir_all(directory.parent().unwrap()).unwrap();
    fs::create_dir(&directory).unwrap();
    for sub in ["config", "sessions"] {
        fs::create_dir(directory.join(sub)).unwrap();
    }
    fs::write(
        directory.join("config/app-preferences.json"),
        serde_json::to_vec(
            &json!({"schema_version":1,"theme":theme,"locale":"en","ui_scale":scale,"annie":false}),
        )
        .unwrap(),
    )
    .unwrap();
    let sample = repo.join("examples/annie").join(format!("{name}.limo"));
    let data = fs::read(&sample).unwrap();
    let fixture = directory.join("Practice.limo");
    fs::write(&fixture, &data).unwrap();
    let mut app = Command::new(env!("CARGO_BIN_EXE_limo-cad"))
        .arg(&fixture)
        .env("LIMO_CAD_CONFIG_DIR", directory.join("config"))
        .env("LIMO_CAD_SESSION_DIR", directory.join("sessions"))
        .env("LIMO_CAD_ANNIE_PREVIEW", "0")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(fs::File::create(directory.join("stderr.log")).unwrap())
        .spawn()
        .unwrap();
    let stdout = app.stdout.take().unwrap();
    let (tx, replies) = mpsc::channel();
    thread::spawn(move || {
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            if tx.send(line).is_err() {
                break;
            }
        }
    });
    let mut t = Trial {
        app,
        directory,
        replies,
        session: String::new(),
        next: 0,
    };
    t.request("initialize",json!({"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"annie-stage","version":"1"}}));
    writeln!(
        t.app.stdin.as_mut().unwrap(),
        "{}",
        json!({"jsonrpc":"2.0","method":"notifications/initialized"})
    )
    .unwrap();
    t.attach_new();
    assert!(t.ui("inspect", json!({}))["state"]["annie"].is_null());
    exercise(&mut t);
    assert_eq!(fs::read(&fixture).unwrap(), data);
    assert_eq!(fs::read(&sample).unwrap(), data);
    t.ui("window", json!({"mode":"close"}));
    t.app.stdin.take();
    let closing = Instant::now();
    for _ in 0..125 {
        if let Some(status) = t.app.try_wait().unwrap() {
            assert!(status.success());
            eprintln!("Closed after {:?}", closing.elapsed());
            return;
        }
        pause(200);
    }
    panic!("Exit timed out");
}

fn course(t: &mut Trial) {
    t.click(&["Turn Annie on"]);
    t.capture("dock");
    let axle = t.model();
    t.click(&["Help"]);
    t.click(&["Annie’s workshop"]);
    t.capture("contents");
    assert!(t.controls().iter().any(|s| s == "Save workbook PDF"));
    assert!(t.controls().iter().any(|s| s == "Save 3D kit"));
    t.sheet("A1 · Who sent the tall one?", "worksheet");
    t.click(&["Contents"]);
    t.sheet("P1 · Moving pieces", "cutouts");
    assert!(!t.controls().iter().any(|s| s == "Open CAD job"));
    t.click(&["Contents"]);
    for _ in 0..8 {
        if !t.controls().iter().any(|s| s == "Earlier") {
            break;
        }
        t.click(&["Earlier"]);
        pause(180);
    }
    t.sheet("A1 · Who sent the tall one?", "return-sheet");
    assert_eq!(t.model(), axle);
    t.click(&["Open CAD job"]);
    t.click(&["Run in new design"]);
    t.attach_new();
    t.capture("speaking");
    // A single still can land on a pause. Preserve a small sample of actual
    // window frames for comparison with the same prompt after mute.
    for i in 0..8 {
        pause(115);
        let path = t.directory.join(format!("voice-{i}.png"));
        let frame = t.ui("capture", json!({"path":path}));
        assert_eq!(frame["value"]["source"], "bevy_window");
    }
    let initial = t.model();
    assert_eq!(initial["extrudes"][0]["extent"]["distance"], 8.0);
    t.typed(
        "answer-aloud",
        "What is CAD?",
        "computer-aided design",
        false,
    );
    if t.control(&["Stop voice"], None).is_some() {
        t.click(&["Stop voice"]);
        assert!(t.control(&["Read aloud"], None).is_some());
    }
    t.click(&["Back to task"]);
    t.click(&["Mute lesson"]);
    t.capture("question");
    t.ask("Questions", "menu", "keep your place", "predict");
    t.ask("My part", "part", "8 mm tall", "predict");
    t.click(&["Questions"]);
    t.ask(
        "Why did people invent CAD?",
        "wonder",
        "On paper",
        "predict",
    );
    t.click(&["Back to task"]);
    assert!(
        t.ui("inspect", json!({}))["state"]["annie"]["workbench"]["lesson"]
            ["first_prediction_correct"]
            .is_null()
    );
    t.click(&["Different"]);
    t.capture("curious");
    t.typed(
        "why-again",
        "Why was I wrong?",
        "real difference in height",
        true,
    );
    t.click(&["Back to task"]);
    t.click(&["Questions"]);
    t.ask("Try by hand", "hands", "hand flat", "retry_prediction");
    t.click(&["Back to task"]);
    assert_eq!(
        t.ui("inspect", json!({}))["state"]["annie"]["workbench"]["lesson"]
            ["first_prediction_correct"],
        false
    );
    t.click(&["Alike"]);
    t.capture("inspect");
    t.click(&["Top", "Top view"]);
    t.capture("transfer");
    t.click(&["Questions"]);
    t.ask("Harder case", "challenge", "second row", "observed");
    t.ask("Compare ideas", "compare", "extra depth", "observed");
    t.click(&["Back to task"]);
    t.click(&["Front"]);
    t.capture("encourage");
    t.click(&["Why?"]);
    t.capture("explain");
    t.click(&["Back"]);
    t.click(&["Turn Annie off"]);
    t.capture("off");
    assert!(t.ui("inspect", json!({}))["state"]["annie"].is_null());
    assert_eq!(t.model(), initial);
    t.ui(
        "file",
        json!({"command":"save","path":t.directory.join("Result.limo")}),
    );
    t.click(&["Turn Annie on"]);
    t.click(&["Help"]);
    t.click(&["Annie’s workshop"]);
    t.sheet("A2 · Can the parcel get through?", "parcel");
    t.click(&["Open CAD job"]);
    t.click(&["Run in new design"]);
    t.attach_new();
    t.await_step("A2", "predict");
    let parcel = t.model();
    t.click(&["Sketch"]);
    t.click(&["Body"]);
    t.await_step("A2", "practice");
    // All these selections light up Body1 and share the same revision.
    let mut revision = None;
    for (pick, point, expected) in [
        ("face", [15., 10., 8.], "paper would cover"),
        ("edge", [15., 0., 8.], "string along"),
    ] {
        t.ui("viewport", json!({"gesture":"click","world":point}));
        t.await_step("A2", "practice");
        let annie = t.ui("inspect", json!({}))["state"]["annie"].clone();
        let bench = &annie["workbench"];
        assert_eq!(bench["lesson"]["phase"], pick);
        assert_eq!(bench["selected_bodies"].as_array().unwrap().len(), 1);
        assert_eq!(
            bench["selected_faces"].as_array().unwrap().len(),
            usize::from(pick == "face")
        );
        assert_eq!(
            bench["selected_edges"].as_array().unwrap().len(),
            usize::from(pick == "edge")
        );
        assert!(bench["last_measurement"].is_null());
        assert_eq!(
            *revision.get_or_insert(annie["revision"].as_u64().unwrap()),
            annie["revision"].as_u64().unwrap()
        );
        t.capture(&format!("parcel-{pick}"));
        t.typed(&format!("ask-{pick}"), "What did I pick?", expected, false);
        t.click(&["Back to task"]);
    }
    t.ui("viewport", json!({"gesture":"click","world":[-3.,10.,8.]}));
    t.await_step("A2", "practice");
    t.click(&["Body1", "Body 1"]);
    t.await_step("A2", "inspect");
    t.typed("ask-whole", "What did I pick?", "entire body", false);
    t.click(&["Back to task"]);
    t.await_step("A2", "inspect");
    assert_eq!(
        revision,
        t.ui("inspect", json!({}))["state"]["annie"]["revision"].as_u64()
    );
    t.click(&["Inspect"]);
    t.capture("measure");
    let measured = t.ui("inspect", json!({}))["state"]["annie"].clone();
    assert!(measured["workbench"]["measure"]["report"].is_object());
    t.click(&["Close Measure"]);
    t.await_step("A2", "transfer");
    let closed = t.ui("inspect", json!({}))["state"]["annie"].clone();
    assert_eq!(measured["revision"], closed["revision"]);
    assert_eq!(
        closed["workbench"]["last_measurement"],
        measured["workbench"]["measure"]
    );
    assert_eq!(t.model(), parcel);
    t.click(&["21 by 9 mm"]);
    t.await_step("A2", "complete");
    t.save("Parcel");
    t.next_lesson("B1");
    assert!(
        t.ui("inspect", json!({}))["state"]["annie"]["workbench"]["last_measurement"].is_null()
    );
    t.click(&["Double all"]);
    t.click(&["Pull higher"]);
    t.await_step("B1", "practice");
    t.depth(12.);
    t.await_step("B1", "adjust");
    t.typed(
        "stack-what-if",
        "What if I extrude to 13 mm?",
        "12 mm tall",
        false,
    );
    t.click(&["Back to task"]);
    t.depth(16.);
    t.await_step("B1", "transfer");
    t.click(&["Extrude"]);
    t.await_step("B1", "complete");
    t.save("Tower");
    t.next_lesson("B2");
    t.click(&["Stays put"]);
    t.click(&["Grows"]);
    t.await_step("B2", "practice");
    t.resize(true, false, 26, [26., 26., 10.]);
    t.await_step("B2", "adjust");
    t.click(&["Questions"]);
    t.ask("My part", "width", "26 mm", "edit");
    t.click(&["Back to task"]);
    t.typed(
        "lid-what-if",
        "What if I change the width to 29 mm?",
        "neighboring side to 29 mm",
        false,
    );
    t.resize(true, false, 29, [29., 29., 10.]);
    t.await_step("B2", "adjust");
    t.resize(true, false, 27, [27., 27., 10.]);
    t.await_step("B2", "transfer");
    t.capture("equal-sides");
    t.click(&["Need a test"]);
    t.await_step("B2", "complete");
    t.ui(
        "file",
        json!({"command":"save","path":t.directory.join("Lid.limo")}),
    );
    t.click(&["Next lesson"]);
    t.click(&["Run in new design"]);
    t.attach_new();
    t.await_step("B2b", "predict");
    t.click(&["25 mm"]);
    t.await_step("B2b", "practice");
    t.resize(false, true, 27, [25., 27., 10.]);
    t.await_step("B2b", "repair");
    t.capture("door-blocked");
    t.resize(false, true, 25, [25., 25., 10.]);
    t.await_step("B2b", "practice");
    t.typed(
        "shelf-what-if",
        "What if I change the width to 29 mm?",
        "stay 25 mm",
        false,
    );
    t.resize(false, false, 29, [29., 25., 10.]);
    t.await_step("B2b", "adjust");
    t.resize(false, false, 27, [27., 25., 10.]);
    t.await_step("B2b", "transfer");
    t.click(&["No"]);
    t.await_step("B2b", "complete");
    t.capture("shelf");
    t.ui(
        "file",
        json!({"command":"save","path":t.directory.join("Shelf.limo")}),
    );
    t.next_lesson("B3");
    t.reject();
    t.click(&["Depth"]);
    t.click(&["Diameter"]);
    t.await_step("B3", "practice");
    t.bore(5.);
    t.await_step("B3", "adjust");
    t.bore(6.);
    t.await_step("B3", "transfer");
    t.click(&["1 mm"]);
    t.await_step("B3", "complete");
    t.save("Drawing");
    t.next_lesson("B4");
    t.click(&["Shrink hole"]);
    t.click(&["Move hole"]);
    t.await_step("B4", "practice");
    // The right rim by the wrong edit must not earn a pass.
    t.mount(-24., 6., true);
    t.await_step("B4", "repair");
    t.capture("wrong-mount");
    assert!(t.ui("inspect", json!({}))["ui"]["surfaces"]
        .to_string()
        .contains("3 mm at the left by using a 6 mm opening"));
    t.mount(-24., 10., true);
    t.await_step("B4", "practice");
    t.mount(-23., 10., false);
    t.await_step("B4", "adjust");
    t.typed(
        "mount-what-if",
        "What if the center is 9 mm from the left?",
        "U would read -21 mm",
        false,
    );
    t.click(&["Back to task"]);
    // The worksheet says at least 3. Check the learner's alternative
    // against the actual cylindrical face before testing the boundary.
    t.mount(-21., 10., false);
    t.await_step("B4", "transfer");
    t.capture("four-mm");
    assert!(t.ui("inspect", json!({}))["ui"]["surfaces"]
        .to_string()
        .contains("You left 4 mm."));
    t.mount(-22., 10., false);
    t.await_step("B4", "transfer");
    t.capture("fixed-pin");
    assert!(t.ui("inspect", json!({}))["ui"]["surfaces"]
        .to_string()
        .contains("You left 3 mm."));
    t.click(&["Move hole"]);
    t.click(&["Extend left"]);
    t.await_step("B4", "complete");
    t.capture("mount");
    t.typed(
        "mount-load",
        "Will the rim be strong enough?",
        "how hard it’s pulled",
        false,
    );
    t.click(&["Ask another"]);
    t.click(&["Back to task"]);
    t.await_step("B4", "complete");
    t.save("Mount");
    t.next_lesson("B5");
    history_lesson(t);
    t.next_lesson("C1");
    t.click(&["Yes"]);
    t.click(&["No"]);
    t.await_step("C1", "practice");
    t.bore(6.15);
    t.await_step("C1", "adjust");
    t.click(&["Turn Annie creative mode on"]);
    let pending = t.ui("inspect", json!({}));
    assert!(pending["ui"]["surfaces"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|s| s["controls"].as_array().into_iter().flatten())
        .any(|c| c["label"] == "Finish the lesson to see ideas" && c["disabled"] == true));
    t.capture("half");
    t.typed("radius-before", "What is a radius?", "3.075 mm", false);
    t.click(&["Back to task"]);
    t.typed(
        "ask-units",
        "Will a 6.1 cm pin fit?",
        "one new size in mm",
        false,
    );
    t.click(&["Back to task"]);
    t.typed(
        "pin-before",
        "Would a 6.1 mm pin fit?",
        "0.025 mm per side",
        false,
    );
    t.bore(6.3);
    read_bore(t, "C1", true);
    t.typed(
        "pin-after",
        "Would a 6.1 mm pin fit?",
        "0.1 mm per side",
        false,
    );
    t.click(&["Back to task"]);
    t.click(&["Pin A did it"]);
    t.typed("partners", "Why was that wrong?", "swapped both", false);
    t.click(&["Back to task"]);
    t.click(&["Can’t tell"]);
    t.await_step("C1", "complete");
    t.bore(6.6);
    t.await_step("C1", "adjust");
    assert!(!t
        .controls()
        .iter()
        .any(|c| c.starts_with("Open Annie idea:")));
    t.capture("revised");
    t.bore(6.3);
    check_changed_stock(t);
    read_bore(t, "C1", false);
    assert_eq!(
        t.ui("inspect", json!({}))["state"]["annie"]["workbench"]["lesson"]
            ["first_reading_correct"],
        false
    );
    t.click(&["Can’t tell"]);
    t.await_step("C1", "complete");
    t.save("FitCoupon");
    t.export("FitCoupon");
    let source = t.session.clone();
    let coupon = t.model();
    let saved = fs::read(t.directory.join("FitCoupon.limo")).unwrap();
    for (title, file, size, diameters) in [
        ("Keep the axle", "CartWheel", [12.3, 12.3, 4.], [12.3, 6.3]),
        ("Handled test pin", "FitPin", [24., 24., 23.], [24., 6.]),
        ("Keep the cart low", "LowWheel", [12., 12., 4.], [12., 6.]),
    ] {
        t.proposal(title, file, size, diameters);
        for _ in 0..4 {
            let tabs = ["FitCoupon", "FitCoupon.limo", "Give a printed pin room"];
            if t.control(&tabs, None).is_some() {
                t.click(&tabs);
            } else {
                t.click(&["Previous document"]);
            }
            t.attach_new();
            if t.session == source {
                break;
            }
        }
        assert_eq!(t.session, source);
        assert_eq!(t.model(), coupon);
        assert_eq!(fs::read(t.directory.join("FitCoupon.limo")).unwrap(), saved);
    }
    t.click(&["Turn Annie creative mode off"]);
    t.next_lesson("C2");
    t.click(&["No change"]);
    t.await_step("C2", "practice");
    t.bore(8.6);
    t.await_step("C2", "adjust");
    t.bore(8.3);
    read_bore(t, "C2", true);
    t.click(&["10.2 mm"]);
    t.await_step("C2", "complete");
    t.capture("axle-order");
    t.save("NewAxle");
    t.next_lesson("C3");
    fit_lesson(t);
    t.next_lesson("C3b");
    check_pose(t, 8., 6.3);
    t.save("NextBlock");
}
#[test]
#[ignore = "launches isolated Windows CAD and exercises the print orientation lesson"]
fn annie_print_pose() {
    private_run("axle", |t| {
        t.click(&["Turn Annie on"]);
        t.click(&["Help"]);
        t.click(&["Annie’s workshop"]);
        t.sheet("C3b · Which way is the tunnel?", "pose-sheet");
        t.click(&["Open CAD job"]);
        t.click(&["Run in new design"]);
        t.attach_new();
        t.await_step("C3b", "predict");
        t.click(&["Mute lesson"]);
        pose_lesson(t);
    });
}

fn check_pose(t: &mut Trial, height: f64, diameter: f64) {
    let body = t.scene();
    let rings: Vec<_> = body["edges"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|e| e.get("circle").filter(|c| !c.is_null()))
        .collect();
    assert_eq!(rings.len(), 2);
    let axis = if height == 8. { "z" } else { "y" };
    for ring in &rings {
        assert_eq!(ring["closed"], true);
        assert!((ring["radius"].as_f64().unwrap() * 2. - diameter).abs() < 1e-6);
        assert!((ring["normal"][axis].as_f64().unwrap().abs() - 1.).abs() < 1e-6);
        if height == 20. {
            assert!((ring["center"]["z"].as_f64().unwrap() - 10.).abs() < 1e-6);
        }
    }
    let dimensions = t.tool("cad_compare_solids", json!({}));
    let b = &dimensions["bodies"][0];
    let mut size = [0.; 3];
    for (i, d) in size.iter_mut().enumerate() {
        *d = b["bbox_max"][i].as_f64().unwrap() - b["bbox_min"][i].as_f64().unwrap();
    }
    assert!(b["bbox_min"][2].as_f64().unwrap().abs() < 1e-6);
    for (got, want) in size.into_iter().zip([30., 28. - height, height]) {
        assert!((got - want).abs() < 1e-6, "{size:?}");
    }
    eprintln!("Through Ø{diameter} on {axis}, size {size:?}, bed z=0");
}

fn turn_block(t: &mut Trial, x: &str, z: &str, step: &str) {
    t.open_feature("MoveCopy1");
    for (label, value) in [("Rotation Z", z), ("Rotation X", x)] {
        let id = t
            .control(&[label], Some("textbox"))
            .expect("rotation input");
        t.ui("set_value", json!({"target":id,"value":value}));
    }
    t.click(&["Apply Move/Copy"]);
    t.await_step("C3b", step);
}

fn pose_lesson(t: &mut Trial) {
    let source = t.session.clone();
    check_pose(t, 8., 6.3);
    t.save("Flat");
    t.export("Flat");
    let bytes = fs::read(t.directory.join("Flat.limo")).unwrap();
    let before = t.model();
    t.capture("pose-predict");
    t.click(&["Show me"]);
    t.click(&["Run in new design"]);
    t.attach_new();
    for _ in 0..160 {
        if t.model()["document"]["history"]["rollback_index"] == 4 {
            break;
        }
        pause(120);
    }
    pause(2500);
    check_pose(t, 20., 8.3);
    t.capture("pose-demo");
    t.save("Demo83");
    t.click(&["Previous document"]);
    t.attach_new();
    t.await_step("C3b", "predict");
    assert_eq!(source, t.session);
    assert_eq!(before, t.model());
    t.click(&["Straight up"]);
    t.capture("pose-retry");
    t.click(&["Sideways"]);
    t.await_step("C3b", "practice");
    t.click(&["Front"]);
    t.await_step("C3b", "practice");
    t.typed(
        "camera-only",
        "Did I turn the block?",
        "one is 8 mm up",
        false,
    );
    t.click(&["Back to task"]);
    t.typed(
        "pose-what-if",
        "What if I set X to 60 degrees?",
        "4 mm above the other",
        false,
    );
    t.click(&["Back to task"]);
    t.click(&["Isometric"]);
    turn_block(t, "0", "90", "adjust");
    t.typed(
        "pose-spin",
        "Did I turn the block?",
        "still face up and down",
        false,
    );
    t.click(&["Back to task"]);
    turn_block(t, "45", "0", "adjust");
    t.typed(
        "pose-tilt",
        "Did I turn the block?",
        "45° from upright",
        false,
    );
    t.click(&["Back to task"]);
    turn_block(t, "90", "0", "transfer");
    check_pose(t, 20., 6.3);
    t.typed(
        "pose-pin-before",
        "Would a 6.4 mm pin fit?",
        "0.1 mm narrower",
        false,
    );
    t.click(&["Back to task"]);
    t.save("Side");
    t.export("Side");
    t.capture("pose-transfer");
    t.typed(
        "pose-roof",
        "Where is the roof?",
        "10 mm off the bed",
        false,
    );
    t.click(&["Back to task"]);
    t.click(&["First hole"]);
    t.capture("pose-transfer-retry");
    t.click(&["Second hole"]);
    t.await_step("C3b", "complete");
    t.capture("pose-complete");
    let l = t.ui("inspect", json!({}))["state"]["annie"]["workbench"]["lesson"].clone();
    assert_eq!(l["first_prediction_correct"], false);
    assert_eq!(l["first_transfer_correct"], false);
    // Still sideways, but the changed opening spoils the comparison.
    for (diameter, step) in [("6.6", "repair"), ("6.3", "transfer")] {
        t.open_feature("Hole1");
        let labels = ["Diameter", "Diameter (mm)"];
        if t.control(&labels, Some("textbox")).is_none() {
            t.click(&["Scroll feature down"]);
        }
        let id = t.control(&labels, Some("textbox")).expect("diameter");
        t.ui("set_value", json!({"target":id,"value":diameter}));
        t.click(&["Apply Hole", "Apply"]);
        t.await_step("C3b", step);
        if step == "repair" {
            t.capture("pose-repair");
            t.typed("pose-size", "Did I turn the block?", "6.6 mm across", false);
            t.click(&["Back to task"]);
            t.typed(
                "pose-pin",
                "Would a 6.4 mm pin fit?",
                "0.2 mm across",
                false,
            );
            t.click(&["Back to task"]);
        }
    }
    turn_block(t, "45", "0", "adjust");
    turn_block(t, "90", "0", "transfer");
    t.click(&["Second hole"]);
    t.await_step("C3b", "complete");
    t.save("SideRetested");
    assert_eq!(fs::read(t.directory.join("Flat.limo")).unwrap(), bytes);
}

#[test]
#[ignore = "opens a private Windows CAD window for visual review"]
fn annie_history_demonstration() {
    private_run("axle", history_demo);
}

#[test]
#[ignore = "opens a private Windows CAD window for visual review"]
fn annie_wheel_order() {
    private_run("axle", order_lesson);
}

#[test]
#[ignore = "opens private copies of the published orders on Windows"]
fn annie_reopen_wheels() {
    private_run("wheel-orders/GuideHub", |t| {
        revise_tread(t, 18., 6.3, 2.5, 3.5, Some(12.3))
    });
    private_run("wheel-orders/MarginHub", |t| {
        revise_tread(t, 18., 6.3, 2.5, 3.5, Some(12.5))
    });
    private_run("wheel-orders/FullTread", |t| {
        revise_tread(t, 18., 6.3, 5., 5.5, None)
    });
    private_run("wheel-orders/RaiseLimit", |t| {
        revise_tread(t, 13.3, 6.3, 4., 3.5, None)
    });
    private_run("wheel-orders/ChangeAxle", |t| {
        revise_tread(t, 13., 6., 4., 3.5, None)
    });
}

// A longer tread should move the shoulder but leave both ends of the
// second extrusion alone. A flat wheel has no second extrusion.
fn revise_tread(t: &mut Trial, outside: f64, bore: f64, before: f64, after: f64, hub: Option<f64>) {
    for width in [before, after] {
        if width == after {
            t.set_depth(after);
        }
        assert_eq!(t.model()["extrudes"][0]["extent"]["distance"], width);
        let end = if hub.is_some() { 5. } else { width };
        let body = t.scene();
        let mut circles = vec![(outside, 0.), (outside, width), (bore, 0.), (bore, end)];
        if let Some(d) = hub {
            circles.extend([(d, width), (d, end)]);
        }
        for (diameter, z) in circles {
            assert!(
                body["edges"].as_array().unwrap().iter().any(|edge| {
                    let c = &edge["circle"];
                    c["closed"] == true
                        && c["radius"]
                            .as_f64()
                            .is_some_and(|r| (2. * r - diameter).abs() < 1e-6)
                        && c["center"]["z"]
                            .as_f64()
                            .is_some_and(|h| (h - z).abs() < 1e-6)
                }),
                "Missing Ø{diameter} at {z} mm"
            );
        }
        eprintln!("Checked Ø{outside}, bore Ø{bore}, tread {width}, total width {end}");
    }
    t.capture("revised");
    t.save("RevisedWheel");
}

fn order_lesson(t: &mut Trial) {
    t.click(&["Turn Annie on"]);
    t.click(&["Help"]);
    t.click(&["Annie’s workshop"]);
    t.sheet("C1 · The bump nobody drew", "order-sheet");
    t.click(&["Open CAD job"]);
    t.click(&["Run in new design"]);
    t.attach_new();
    t.await_step("C1", "predict");
    t.click(&["Mute lesson"]);
    t.click(&["No"]);
    t.await_step("C1", "practice");
    assert!(t.control(&["Wheel order"], None).is_none());
    t.bore(6.3);
    read_bore(t, "C1", false);
    assert_eq!(
        t.ui("inspect", json!({}))["state"]["annie"]["workbench"]["lesson"]
            ["first_reading_correct"],
        true
    );
    t.click(&["Can’t tell"]);
    t.await_step("C1", "complete");
    t.save("Coupon");
    let session = t.session.clone();
    let coupon = t.model();
    let path = t.directory.join("Coupon.limo");
    let original = fs::read(&path).unwrap();
    t.click(&["Wheel order"]);
    let field = |t: &mut Trial, label: &str, value: &str| {
        let id = t.control(&[label], Some("textbox")).expect("wheel input");
        t.ui("set_value", json!({"target":id,"value":value}));
    };
    field(t, "Outside limit (mm)", "18");
    field(t, "Minimum rim (mm)", "3");
    field(t, "Between stops (mm)", "1");
    t.click(&["Check order"]);
    t.capture("short-stops");
    assert!(t.control(&["Build in Creative"], None).is_none());
    t.click(&["Edit order"]);
    field(t, "Between stops (mm)", "5.4");
    t.capture("order");
    t.click(&["Check order"]);
    t.capture("predict-volume");
    t.click(&["Build in Creative"]);
    let back = |t: &mut Trial| {
        for _ in 0..6 {
            let tabs = ["Coupon", "Coupon.limo", "Give a printed pin room"];
            if t.control(&tabs, None).is_some() {
                t.click(&tabs);
            } else {
                t.click(&["Previous document"]);
            }
            t.attach_new();
            if t.session == session {
                break;
            }
        }
        assert_eq!(t.session, session);
        assert_eq!(t.model(), coupon);
        assert_eq!(fs::read(&path).unwrap(), original);
        t.await_step("C1", "complete");
    };
    t.proposal("Full tread", "FullTread", [18., 18., 5.], [18., 6.3]);
    back(t);
    t.proposal(
        "Narrow tread with hub",
        "GuideHub",
        [18., 18., 5.],
        [18., 6.3],
    );
    let hub = t.model();
    assert_eq!(hub["extrudes"].as_array().unwrap().len(), 2);
    assert_eq!(hub["extrudes"][0]["extent"]["distance"], 2.5);
    assert_eq!(hub["extrudes"][1]["extent"]["distance"], 5.);
    assert!(t.scene()["faces"]
        .as_array()
        .unwrap()
        .iter()
        .any(|face| face["cylinder"]["radius"]
            .as_f64()
            .is_some_and(|r| (r - 6.15).abs() < 1e-6)));
    back(t);
    t.click(&["Wheel order"]);
    field(t, "Outside limit (mm)", "13");
    field(t, "Minimum rim (mm)", "3.5");
    field(t, "Between stops (mm)", "4.4");
    t.click(&["Check order"]);
    t.capture("two-promises");
    t.click(&["Build in Creative"]);
    t.proposal(
        "Raise the wheel limit",
        "RaiseLimit",
        [13.3, 13.3, 4.],
        [13.3, 6.3],
    );
    back(t);
    t.proposal("Change the axle", "ChangeAxle", [13., 13., 4.], [13., 6.]);
    back(t);
    // An exact 3 mm wall in CAD dipped below 3 in the exported polygon.
    // Give the hub a little margin. The outer envelope must stay put.
    let reprice = |t: &mut Trial| {
        t.click(&["Wheel order"]);
        field(t, "Outside limit (mm)", "18");
        field(t, "Minimum rim (mm)", "3.1");
        field(t, "Between stops (mm)", "5.4");
        t.click(&["Check order"]);
        t.click(&["Build in Creative"]);
    };
    reprice(t);
    t.proposal("Full tread", "Control", [18., 18., 5.], [18., 6.3]);
    back(t);
    t.proposal(
        "Narrow tread with hub",
        "MarginHub",
        [18., 18., 5.],
        [18., 6.3],
    );
    assert!(t.scene()["faces"].as_array().unwrap().iter().any(|face| {
        face["cylinder"]["radius"]
            .as_f64()
            .is_some_and(|r| (r - 6.25).abs() < 1e-6)
    }));
    back(t);
    // Leave an idea ready. A source edit should retire it.
    reprice(t);
    t.await_idea("Full tread");
    t.bore(6.5);
    t.await_step("C1", "adjust");
    assert!(t.control(&["Wheel order"], None).is_none());
    assert!(!t
        .controls()
        .iter()
        .any(|s| s.starts_with("Open Annie idea:")));
    t.save("Changed");
    assert_eq!(fs::read(path).unwrap(), original);
}

fn history_demo(t: &mut Trial) {
    t.click(&["Turn Annie on"]);
    t.click(&["Help"]);
    t.click(&["Annie’s workshop"]);
    t.sheet("B5 · My hole disappeared!", "history-sheet");
    t.click(&["Open CAD job"]);
    t.click(&["Run in new design"]);
    t.attach_new();
    t.await_step("B5", "predict");
    t.click(&["Mute lesson"]);
    t.capture("paused");
    let source = t.session.clone();
    let before = t.model();
    t.click(&["Show me"]);
    t.click(&["Run in new design"]);
    t.attach_new();
    // The first completed Hole precedes the animation. Saving on that
    // revision races the rollback and can freeze the demo at Extrude.
    let mut trace = Vec::new();
    let deadline = Instant::now() + Duration::from_secs(20);
    while Instant::now() < deadline {
        let snapshot = t.model();
        let history = &snapshot["document"]["history"];
        if history["features"].as_array().unwrap().len() == 3 {
            let position = history["rollback_index"].as_u64().unwrap();
            if trace.last() != Some(&position) {
                trace.push(position);
                eprintln!("Demo positions {trace:?}");
            }
            if trace.ends_with(&[2, 3]) {
                break;
            }
        }
        pause(80);
    }
    assert!(trace.ends_with(&[2, 3]), "{trace:?}");
    t.capture("history-demonstration");
    let demo = t.model();
    assert_eq!(demo["document"]["history"]["rollback_index"], 3);
    assert_eq!(demo["holes"][0]["diameter"], 4.);
    assert!(t.scene()["faces"]
        .as_array()
        .unwrap()
        .iter()
        .any(|f| f["cylinder"]["radius"] == 2.));
    t.save("Demonstration");
    t.click(&["Previous document"]);
    t.attach_new();
    assert_eq!(source, t.session);
    assert_eq!(before, t.model());
    let returned = t.ui("inspect", json!({}));
    let attempts = &returned["state"]["annie"]["workbench"]["lesson"]["guided_attempts"];
    assert_eq!(attempts["support"]["show_me_requested"], true);
    assert!(attempts["prediction"].is_null() && attempts["transfer"].is_null());
    history_lesson(t);
}

fn history_lesson(t: &mut Trial) {
    t.await_step("B5", "predict");
    let paused = t.model();
    let initial = &paused["document"]["history"];
    assert_eq!(initial["rollback_index"], 2);
    assert_eq!(initial["features"].as_array().unwrap().len(), 3);
    assert!(t.scene()["faces"]
        .as_array()
        .unwrap()
        .iter()
        .all(|f| f["cylinder"].is_null()));
    t.click(&["Next feature"]);
    t.await_step("B5", "repair");
    t.click(&["Previous feature"]);
    t.await_step("B5", "predict");
    t.click(&["Still solid"]);
    t.capture("cover-card");
    t.click(&["Hole returns"]);
    t.await_step("B5", "practice");
    t.typed(
        "waiting-hole",
        "Where did my hole go?",
        "beyond the marker",
        false,
    );
    t.click(&["Back to task"]);
    t.click(&["Previous feature"]);
    t.await_step("B5", "repair");
    assert_eq!(t.model()["document"]["history"]["rollback_index"], 1);
    t.typed("missing-plate", "Where did my hole go?", "1 of 3", false);
    t.click(&["Back to task"]);
    t.click(&["Next feature"]);
    t.await_step("B5", "practice");
    t.click(&["Next feature"]);
    t.await_step("B5", "inspect");
    let restored = t.model();
    assert_eq!(restored["document"]["history"]["rollback_index"], 3);
    assert_eq!(
        restored["document"]["history"]["features"],
        initial["features"]
    );
    assert_eq!(restored["holes"], paused["holes"]);
    t.typed(
        "recovered-hole",
        "Where did my hole go?",
        "past Hole1",
        false,
    );
    t.click(&["Back to task"]);
    t.click(&["Measure rim"]);
    t.capture("recovered-rim");
    let measurement = t.ui("inspect", json!({}))["state"]["annie"]["workbench"]["measure"].clone();
    assert_eq!(measurement["targets"][0]["target"]["kind"], "edge");
    assert_eq!(measurement["report"]["selections"][0]["radius"], 3.);
    t.click(&["Close Measure"]);
    t.await_step("B5", "transfer");
    t.click(&["Undo Hole"]);
    t.capture("refused-edit");
    t.click(&["Cancel edit"]);
    t.await_step("B5", "complete");
    t.save("Recovered");
}

fn fit_lesson(t: &mut Trial) {
    t.await_step("C3", "predict");
    check_ladder(t, 4.);
    t.save("ShortLadder");
    let source = fs::read(t.directory.join("ShortLadder.limo")).unwrap();
    t.click(&["CAD view"]);
    t.capture("slicer-retry");
    t.click(&["Slicer"]);
    t.await_step("C3", "practice");
    t.typed(
        "pin-swap",
        "Would a 6.1 mm pin fit?",
        "-0.1, 0.2 and 0.5",
        false,
    );
    t.click(&["Back to task"]);
    t.depth_on(6., [48., 18.]);
    t.await_step("C3", "adjust");
    t.depth_on(8., [48., 18.]);
    t.await_step("C3", "inspect");
    check_ladder(t, 8.);
    t.save("DeepLadder");
    assert_eq!(
        fs::read(t.directory.join("ShortLadder.limo")).unwrap(),
        source
    );
    for (pick, r, step) in [
        ("Right", 3.3, "inspect"),
        ("Left", 3., "inspect"),
        ("Middle", 3.15, "transfer"),
    ] {
        t.click(&[pick]);
        t.capture(&format!("rim-{pick}"));
        let a = t.ui("inspect", json!({}))["state"]["annie"].clone();
        let measure = &a["workbench"]["measure"];
        assert_eq!(measure["targets"][0]["target"]["kind"], "edge", "{measure}");
        assert_eq!(measure["report"]["selections"][0]["radius"], r);
        t.click(&["Close Measure"]);
        t.await_step("C3", step);
        if step == "inspect" {
            let ui = t.ui("inspect", json!({}));
            let expected = if pick == "Right" {
                "0.6 mm extra"
            } else {
                "0 mm extra"
            };
            let review = ui["ui"]["surfaces"]
                .as_array()
                .unwrap()
                .iter()
                .find(|s| s["name"] == "annie/review")
                .unwrap();
            assert!(
                review["text"].as_str().unwrap().contains(expected),
                "{review}"
            );
        }
        if pick == "Right" {
            t.capture("too-roomy");
        }
    }
    t.click(&["Accept it"]);
    t.capture("no-report");
    t.click(&["Check play"]);
    t.await_step("C3", "complete");
    t.capture("bench-test");
    // Reaching the same dimensions on a later revision needs a fresh report.
    t.depth_on(7., [48., 18.]);
    t.await_step("C3", "adjust");
    t.depth_on(8., [48., 18.]);
    t.await_step("C3", "inspect");
    check_ladder(t, 8.);
    t.capture("new-measurement");
    t.click(&["Middle"]);
    for _ in 0..40 {
        if t.ui("inspect", json!({}))["state"]["annie"]["workbench"]["measure"]["report"]
            .is_object()
        {
            break;
        }
        pause(100);
    }
    t.click(&["Close Measure"]);
    t.await_step("C3", "transfer");
    t.click(&["Check play"]);
    t.await_step("C3", "complete");
    let l = t.ui("inspect", json!({}))["state"]["annie"]["workbench"]["lesson"].clone();
    assert_eq!(l["first_prediction_correct"], false);
    assert_eq!(l["first_transfer_correct"], false);
    t.save("RetestedLadder");
    assert_eq!(
        fs::read(t.directory.join("ShortLadder.limo")).unwrap(),
        source
    );
}

fn check_ladder(t: &mut Trial, depth: f64) {
    let body = t.scene();
    let mut holes: Vec<[f64; 3]> = body["faces"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|face| {
            let c = &face["cylinder"];
            Some([
                c["origin"]["x"].as_f64()?,
                c["origin"]["y"].as_f64()?,
                2. * c["radius"].as_f64()?,
            ])
        })
        .collect();
    holes.sort_by(|a, b| a[0].total_cmp(&b[0]));
    assert_eq!(holes, [[8., 9., 6.], [24., 9., 6.3], [40., 9., 6.6]]);
    let mut rims = Vec::new();
    for e in body["edges"].as_array().unwrap() {
        let c = &e["circle"];
        if c["closed"] == true {
            rims.push([
                c["center"]["x"].as_f64().unwrap(),
                c["center"]["y"].as_f64().unwrap(),
                c["center"]["z"].as_f64().unwrap(),
                2. * c["radius"].as_f64().unwrap(),
            ]);
        }
    }
    assert_eq!(rims.len(), 6);
    for [x, y, d] in holes {
        for z in [0., depth] {
            assert!(
                rims.iter().any(|rim| rim
                    .iter()
                    .zip([x, y, z, d])
                    .all(|(a, b)| (a - b).abs() < 1e-6)),
                "{rims:?}"
            );
        }
    }
    eprintln!("Native through guide at {depth} mm {rims:?}");
}

fn ladder(t: &mut Trial) {
    check_ladder(t, 4.);
    t.capture("ladder");
    t.export("FitLadder");
}

#[test]
#[ignore = "D1 checks sampled contact times, two editable drives and the native timeline on private copies"]
fn annie_motion_samples() {
    private_run("axle", |t| {
        let before = t.model();
        t.click(&["Help"]);
        t.click(&["Annie’s workshop"]);
        t.sheet("D1 · Room for the banner", "d1");
        assert!(t.control(&["Save 3D kit"], None).is_some());
        t.click(&["Contents"]);
        t.click(&["Help guides"]);
        t.click(&["Close example"]);
        assert_eq!(before, t.model());
    });
    private_display("slider-stop", "light", 1.5, motion);
    private_run("motion/Travel390", |t| {
        check_shorter_trip(t);
        let unchanged = t.model();
        open_assembly_panel(t);
        t.click(&["Assembly Motion"]);
        t.capture("motion");
        let times = t
            .control(&["Motion study time"], None)
            .expect("timeline visible");
        t.ui("set_value", json!({"target":times,"value":"0.75"}));
        t.capture("time075");
        t.click(&["Stop motion study"]);
        pause(300);
        t.click(&["Back to model browser"]);
        pause(300);
        assert_eq!(t.model(), unchanged);

        assert!(t.ui("inspect", json!({}))["state"]["annie"].is_null());
    });
}

fn open_assembly_panel(t: &mut Trial) {
    let current = t.ui("inspect", json!({}));
    let menu = group_control(&current["ui"], "Assembly");
    t.ui("key", json!({"target":menu["id"],"key":"Enter"}));
    pause(350);
    let opened = t.ui("inspect", json!({}));
    let assembly = opened["ui"]["surfaces"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|s| s["name"] == "workbench-menu")
        .flat_map(|s| s["controls"].as_array().into_iter().flatten())
        .find(|c| c["label"] == "ASSEMBLY" && c["disabled"] != true && !c["expanded"].is_boolean())
        .unwrap();
    t.ui("click", json!({"target":assembly["id"]}));
    pause(300);
}

#[test]
#[ignore = "Windows Inspect distinguishes a positive gap from contact and overlap at two sample rates"]
fn standard_help_swept_clearance() {
    for (theme, scale) in [("light", 1.), ("dark", 1.75)] {
        private_display("motion/Travel390", theme, scale, |t| {
            let before = t.model();
            open_assembly_panel(t);

            t.click(&["Assembly Inspect"]);
            pause(350);
            let set = |t: &mut Trial, label: &str, value: &str| {
                let target = t.control(&[label], None).expect("Inspection field");
                t.ui("set_value", json!({"target":target,"value":value}));
                pause(250);
            };
            set(t, "Inspection clearance", "0.50");
            set(t, "Inspection sample rate", "0");
            assert!(t.control(&["Check swept collisions"], None).is_none());
            t.capture("bad-rate");
            set(t, "Inspection sample rate", "20");
            t.click(&["Stop at first flagged sample"]);
            for (index, (hz, gap, expected, distance, overlap)) in [
                (20, 0.5, 0.70, 0.40, 0.),
                (50, 0.5, 0.68, 0.50, 0.),
                (50, 0., 0.78, 0., 0.),
                (20, 0., 0.80, 0., 8.),
            ]
            .into_iter()
            .enumerate()
            {
                if index == 1 {
                    set(t, "Inspection sample rate", "50");
                }
                if index == 2 {
                    set(t, "Inspection clearance", "0");
                }
                if index == 3 {
                    set(t, "Inspection sample rate", "20");
                }
                t.click(&["Check swept collisions"]);
                pause(500);
                let down = scale > 1. && t.control(&["Scroll assembly down"], None).is_some();
                if down {
                    t.click(&["Scroll assembly down"]);
                }
                t.capture(&format!("swept{index}"));
                if down {
                    t.click(&["Scroll assembly up"]);
                }
                let request = json!({"study_id":before["assembly"]["motion_studies"][0]["id"],"sample_rate_hz":hz,"clearance_threshold_mm":gap,"stop_at_first":true});
                let check = t.tool("assembly_swept_collision_check", request.clone());
                fs::write(
                    t.directory.join(format!("swept{index}.json")),
                    serde_json::to_vec_pretty(&json!({"request":request,"report":check})).unwrap(),
                )
                .unwrap();
                assert_eq!(check["exact"], true);
                let first = &check["events"][0];
                for (key, value) in [
                    ("first_time_seconds", expected),
                    ("last_time_seconds", expected),
                    ("minimum_clearance_mm", distance),
                    ("maximum_overlap_volume_mm3", overlap),
                ] {
                    assert!(
                        (first[key].as_f64().unwrap() - value).abs() < 1e-6,
                        "{key} at {hz} Hz"
                    );
                }
                eprintln!(
                    "Check {index} {hz}Hz threshold {gap} time {:?} gap {:?} overlap {:?}",
                    first["first_time_seconds"],
                    first["minimum_clearance_mm"],
                    first["maximum_overlap_volume_mm3"]
                );
            }
            t.click(&["Back to model browser"]);
            pause(350);
            assert_eq!(before, t.model());
        });
    }
}

fn check_shorter_trip(t: &mut Trial) {
    let before = t.model();
    let study = &before["assembly"]["motion_studies"][0];
    assert_eq!(study["drivers"][0]["law"]["initial_value"], 3.9);
    for (when, expected) in [
        (0.0, 3.9),
        (0.55, 1.15),
        (0.58, 1.0),
        (0.60, 0.90),
        (0.65, 0.65),
        (0.68, 0.50),
        (0.70, 0.40),
        (0.75, 0.15),
        (0.78, 0.),
        (0.80, -0.10),
        (1., -1.1),
    ] {
        let eval = t.tool(
            "assembly_evaluate_motion_study",
            json!({"study_id":study["id"],"time_seconds":when}),
        );
        let offset = eval["sample"]["joint_motions"][0]["linear_offset_mm"]
            .as_f64()
            .unwrap();
        assert!(
            (offset - expected).abs() < 1e-6,
            "time {when} expected {expected} saw {offset}"
        );
        assert_eq!(eval["sample"]["solution"]["solved"], true);
    }
    for (hz, limit, expected) in [
        (20, 0.5, 0.70),
        (50, 0.5, 0.68),
        (20, 0.0, 0.80),
        (50, 0.0, 0.78),
    ] {
        let check=t.tool("assembly_swept_collision_check",json!({"study_id":study["id"],"sample_rate_hz":hz,"clearance_threshold_mm":limit,"stop_at_first":false}));
        assert_eq!(check["exact"], true);
        let first = &check["events"][0];
        let start = first["first_time_seconds"].as_f64().unwrap();
        let volume = first["maximum_overlap_volume_mm3"].as_f64().unwrap();
        eprintln!("{hz} Hz, {limit} mm clearance threshold first sampled at {start} s");
        assert!((start - expected).abs() < 1e-6 && (volume - 88.).abs() < 1e-5);
        assert_eq!(t.model(), before);
    }
}

#[test]
#[ignore = "sample the active slider locally and invalidate the response after an edit"]
fn annie_slider_question() {
    private_display("motion/Travel390", "light", 1.5, |t| {
        let before = t.model();
        t.click(&["Turn Annie on"]);
        let open = ["Ask Annie about this design locally"];
        t.click(&open);
        ask_local(t, "Where is the slider?", "one time");
        ask_local(t, "Where is the slider at 0.75 s?", "0.15 mm");
        t.capture("slider-offset");
        ask_local(t, "When does it touch?", "when two faces first touch");
        ask_local(t, "slider at 1.1 seconds", "runs from 0 to 1 s");
        ask_local(t, "slider at 0.75 mm", "one time");
        ask_local(t, "slider at 0.8 s", "-0.1 mm");
        assert_eq!(before, t.model());
        let old = t.ui("inspect", json!({}))["state"]["annie"]["revision"].clone();
        let mut study = before["assembly"]["motion_studies"][0].clone();
        study["name"] = json!("Parcel return");
        study["drivers"][0]["law"]["initial_value"] = json!(4.25);
        t.tool("assembly_update_motion_study", study.clone());
        pause(850);
        assert_ne!(
            old,
            t.ui("inspect", json!({}))["state"]["annie"]["revision"]
        );
        assert!(t.control(&["Close answer"], None).is_none());
        let pose = t.tool(
            "assembly_evaluate_motion_study",
            json!({"study_id":study["id"],"time_seconds":0.75}),
        );
        assert_eq!(pose["sample"]["solution"]["solved"], true);
        assert_eq!(pose["sample"]["joint_motions"][0]["linear_offset_mm"], 0.5);
        t.click(&open);
        ask_local(t, "Where is the slider at 0.75 s?", "0.5 mm");
        t.capture("slider-revised");
        t.click(&["Close answer"]);
        study["drivers"][0]["enabled"] = json!(false);
        t.tool("assembly_update_motion_study", study);
        pause(850);
        t.click(&open);
        ask_local(t, "slider at 0.75 s", "one active drive");
        t.click(&["Close answer"]);
        t.save("ChangedDrive");
    });
    private_run("print-fit", |t| {
        t.click(&["Turn Annie on"]);
        t.click(&["Ask Annie about this design locally"]);
        ask_local(t, "slider at 0 s", "one active drive");
        t.click(&["Close answer"]);
    });
}

fn motion(t: &mut Trial) {
    let before = t.model();
    let study = &before["assembly"]["motion_studies"][0];
    assert_eq!(study["name"], "Travel");
    for (gap, time) in [(0.5, 0.70), (0.25, 0.75), (0., 0.80)] {
        let pose = t.tool(
            "assembly_evaluate_motion_study",
            json!({"study_id":study["id"],"time_seconds":time}),
        );
        let x = pose["sample"]["joint_motions"][0]["linear_offset_mm"]
            .as_f64()
            .unwrap();
        assert!((x - gap).abs() < 1e-6);
        let check=t.tool("assembly_swept_collision_check",json!({"study_id":study["id"],"sample_rate_hz":20,"clearance_threshold_mm":gap,"stop_at_first":false}));
        assert_eq!(check["exact"], true);
        assert_eq!(check["sample_count"], 21);
        let hit = &check["events"][0];
        let first = hit["first_time_seconds"].as_f64().unwrap();
        assert!((first - time).abs() < 1e-6);
        if gap == 0. {
            assert!((hit["maximum_overlap_volume_mm3"].as_f64().unwrap() - 80.).abs() < 1e-6);
        }
        eprintln!("At {time} s the gap reaches {gap} mm");
        fs::write(
            t.directory.join(format!("gap-{gap}.json")),
            serde_json::to_vec_pretty(&check).unwrap(),
        )
        .unwrap();
        assert_eq!(t.model(), before);
    }
    t.capture("stop");
}

#[test]
#[ignore = "edits private copies of both orientation examples on Windows"]
fn annie_reopen_prints() {
    private_run("orientation/Flat", |t| {
        swap_pose(t, 8., 20., "90");
    });
    private_run("orientation/Side", |t| {
        swap_pose(t, 20., 8., "0");
    });
}

fn swap_pose(t: &mut Trial, before: f64, after: f64, angle: &str) {
    check_pose(t, before, 6.3);
    assert_eq!(t.model()["document"]["history"]["rollback_index"], 4);
    t.open_feature("MoveCopy1");
    let id = t.control(&["Rotation X"], Some("textbox")).unwrap();
    t.ui("set_value", json!({"target":id,"value":angle}));
    t.click(&["Apply Move/Copy"]);
    pause(600);
    check_pose(t, after, 6.3);
    t.save("Turned");
    assert_eq!(
        t.model()["document"]["history"]["features"]
            .as_array()
            .unwrap()
            .len(),
        4
    );
}

#[test]
#[ignore = "opens six private two-pin studies and edits local copies"]
fn annie_two_pins() {
    // First align the left pin. D and E share the error between both pins.
    // Each expected wall gives the center of a circle or of a slot end.
    for (lid, second, offset, gap, overlap) in [
        ("A", &[(36.4, 10.)][..], 0., 0., 4.738579),
        ("B", &[(35.9, 10.), (36.9, 10.)], 0., 0.15, 0.),
        ("C", &[(36.4, 9.5), (36.4, 10.5)], 0., 0., 1.869920),
        ("D", &[(36.2, 10.)], 0.1, 0.05, 0.),
        ("E", &[(36.4, 10.)], 0.2, 0., 0.),
        ("F", &[(36., 10.)], 0., 0.15, 0.),
    ] {
        private_run(&format!("two-pins/Lid{lid}"), |t| {
            let radius = if lid == "E" { 3.2 } else { 3.15 };
            let near = |a: f64, b: f64| (a - b).abs() < 1e-6;
            t.click(&["Top", "Top view"]);
            t.capture(&format!("Lid{lid}"));
            for depth in [4., 2.] {
                t.tool("cad_refresh", json!({}));
                let before = t.model();
                assert_eq!(before["document"]["history"]["rollback_index"], 6);
                assert_eq!(before["extrudes"][0]["extent"]["distance"], depth);
                let scene = t.tool("solid_scene", json!({}));
                assert_eq!(scene["errors"], json!([]));
                let bodies = scene["bodies"].as_array().unwrap();
                assert_eq!(bodies.len(), 3);
                for b in bodies {
                    let walls = b["faces"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .filter_map(|f| f["cylinder"].as_object())
                        .collect::<Vec<_>>();
                    let (expected, r) = match b["id"].as_u64().unwrap() {
                        1 => ([&[(12., 10.)][..], second].concat(), radius),
                        2 => (vec![(12. + offset, 10.)], 3.),
                        3 => (vec![(36. + offset, 10.)], 3.),
                        id => panic!("Unexpected body {id}"),
                    };
                    assert_eq!(walls.len(), expected.len());
                    for (x, y) in expected {
                        assert!(
                            walls.iter().any(|c| near(c["radius"].as_f64().unwrap(), r)
                                && near(c["origin"]["x"].as_f64().unwrap(), x)
                                && near(c["origin"]["y"].as_f64().unwrap(), y)
                                && near(c["axis"]["z"].as_f64().unwrap().abs(), 1.)),
                            "{walls:?}"
                        );
                    }
                }
                let check = t.tool(
                    "assembly_interference_check",
                    json!({"clearance_threshold_mm":0.4}),
                );
                assert_eq!(check["exact"], true);
                let pairs = check["pairs"].as_array().unwrap();
                assert_eq!(pairs.len(), 2);
                for (id, clearance, volume) in [
                    (2, if lid == "A" || lid == "C" { 0.15 } else { gap }, 0.),
                    (3, gap, overlap * depth / 4.),
                ] {
                    let pair = pairs
                        .iter()
                        .find(|p| p["body_a"] == 1 && p["body_b"] == id)
                        .unwrap();
                    eprintln!(
                        "Lid {lid} thickness {depth} pin {id} gap {} overlap {}",
                        pair["minimum_clearance_mm"], pair["overlap_volume_mm3"]
                    );
                    assert_eq!(pair["interfering"], volume > 0.);
                    assert!(near(
                        pair["minimum_clearance_mm"].as_f64().unwrap(),
                        clearance
                    ));
                    assert!(near(pair["overlap_volume_mm3"].as_f64().unwrap(), volume));
                }
                assert_eq!(before, t.model());
                if depth == 4. {
                    t.edit_depth(2.);
                }
            }
            t.save("ThinnerLid");
        });
    }
}

#[test]
#[ignore = "opens F1 and inspects the editable lid in an isolated Windows session"]
fn annie_inspect_lid() {
    private_run("axle", |t| {
        t.click(&["Turn Annie on"]);
        t.click(&["Help"]);
        t.click(&["Annie’s workshop"]);
        t.sheet("F1 · Both pins fit. The lid jams.", "lid-page");
        assert!(t.control(&["Save lids"], None).is_some());
        t.click(&["Open CAD job"]);
        t.click(&["Run in new design"]);
        t.attach_new();
        t.await_step("F1", "predict");
        t.click(&["Mute lesson"]);
        let verify_prediction = |t: &mut Trial, depth: f64, expected: f64| {
            t.tool("cad_refresh", json!({}));
            let m = t.model();
            assert_eq!(m["extrudes"][0]["extent"]["distance"], depth);
            let check = t.tool(
                "assembly_interference_check",
                json!({"clearance_threshold_mm":0.4}),
            );
            assert_eq!(check["exact"], true);
            let right = check["pairs"]
                .as_array()
                .unwrap()
                .iter()
                .find(|p| p["body_a"] == 1 && p["body_b"] == 3)
                .unwrap();
            let measured = right["overlap_volume_mm3"].as_f64().unwrap();
            assert!((measured - expected).abs() < 1e-6, "{check}");
            eprintln!("F1 lid {depth} mm, actual overlap {measured} mm3");
            assert_eq!(m, t.model());
        };
        let original = t.model();
        t.click(&["Yes"]);
        t.await_step("F1", "predict");
        t.capture("separate");
        t.click(&["No"]);
        t.await_step("F1", "inspect");
        t.click(&["Show me"]);
        t.await_step("F1", "inspect");
        t.capture("before-check");
        t.click(&["Check current interference", "Check current"]);
        t.await_step("F1", "reading");
        t.capture("first-result");
        t.typed(
            "predict-three",
            "What if the lid is 3 mm thick?",
            "1.4024",
            false,
        );
        t.click(&["Back to task"]);
        t.typed("flag", "Why is it red?", "0.4 mm limit flags", false);
        t.click(&["Back to task"]);
        let id = t
            .control(&["Inspection clearance"], Some("textbox"))
            .unwrap();
        t.ui("set_value", json!({"target":id,"value":"0.1"}));
        t.await_step("F1", "inspect");
        t.typed("reset", "Why is it red?", "small gap", false);
        t.click(&["Back to task"]);
        t.click(&["Check current interference", "Check current"]);
        t.await_step("F1", "reading");
        t.typed("accepted", "Why is it red?", "0.1 mm limit accepts", false);
        t.click(&["Back to task"]);
        t.typed("overlap", "Which pin?", "1.870 cubic mm", false);
        t.click(&["Back to task"]);
        assert_eq!(t.model(), original);
        t.click(&["Clearance"]);
        t.await_step("F1", "reading");
        t.capture("books");
        t.click(&["Overlap"]);
        t.await_step("F1", "practice");
        t.edit_depth(3.);
        t.await_step("F1", "adjust");
        t.capture("too-thick");
        verify_prediction(t, 3., 1.402440);
        t.typed("no-reading", "3 mm lid", "fresh number", false);
        t.click(&["Back to task"]);
        t.edit_depth(2.);
        t.await_step("F1", "inspect");
        t.click(&["Show me"]);
        t.click(&["Check current interference", "Check current"]);
        t.await_step("F1", "transfer");
        t.capture("less-overlap");
        t.typed("predict-six", "6 mm lid", "1.8699", false);
        t.click(&["Back to task"]);
        t.typed("compare", "Why does it still jam?", "0.935", false);
        t.click(&["Back to task"]);
        t.click(&["Left–right"]);
        t.await_step("F1", "transfer");
        t.capture("along");
        t.click(&["Up–down"]);
        t.await_step("F1", "complete");
        t.capture("caught");
        t.click(&["Why?"]);
        t.capture("explain");
        t.click(&["Back"]);
        let s = t.ui("inspect", json!({}));
        let l = &s["state"]["annie"]["workbench"]["lesson"];
        for key in [
            "first_prediction_correct",
            "first_reading_correct",
            "first_transfer_correct",
        ] {
            assert_eq!(l[key], false, "{l}");
        }
        t.edit_depth(6.);
        t.await_step("F1", "adjust");
        verify_prediction(t, 6., 1.869920);
        t.edit_depth(4.);
        t.await_step("F1", "practice");
        t.edit_depth(2.);
        t.await_step("F1", "inspect");
        t.click(&["Show me"]);
        t.click(&["Check current interference", "Check current"]);
        t.await_step("F1", "transfer");
        t.click(&["Up–down"]);
        t.await_step("F1", "complete");
        t.save("PinLid");
    });
}

#[test]
#[ignore = "opens unmarked F1 samples, measures both and restores the original heights on copies"]
fn annie_compare_lid_edits() {
    for (letter, feature, heights) in [
        ("J", "Extrude3", [4., 4., 2.]),
        ("K", "Extrude1", [2., 4., 4.]),
    ] {
        private_run(&format!("two-pins/Sample{letter}"), |t| {
            t.click(&["Top", "Top view"]);
            t.capture(&format!("top-{letter}"));
            let verify = |t: &mut Trial, expected: [f64; 3], volume: f64| {
                t.tool("cad_refresh", json!({}));
                let m = t.model();
                assert_eq!(m["document"]["history"]["rollback_index"], 6);
                let s = t.tool("cad_compare_solids", json!({}));
                assert_eq!(s["bodies"].as_array().unwrap().len(), 3);
                for (i, h) in expected.into_iter().enumerate() {
                    let b = &s["bodies"][i];
                    assert!((b["bbox_max"][2].as_f64().unwrap() - h).abs() < 1e-5, "{s}");
                    assert!(b["bbox_min"][2].as_f64().unwrap().abs() < 1e-5);
                    assert_eq!(m["extrudes"][i]["extent"]["distance"], h);
                }
                let check = t.tool(
                    "assembly_interference_check",
                    json!({"clearance_threshold_mm":0.4}),
                );
                let pair = |id| {
                    check["pairs"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .find(|p| p["body_a"] == 1 && p["body_b"] == id)
                        .unwrap()
                };
                assert_eq!(check["exact"], true);
                let gap = pair(2)["minimum_clearance_mm"].as_f64().unwrap();
                let overlap = pair(3)["overlap_volume_mm3"].as_f64().unwrap();
                assert!((gap - 0.15).abs() < 1e-6 && (overlap - volume).abs() < 1e-6);
                eprintln!("Study {letter} {expected:?} gap {gap}, overlap {overlap}");
                assert_eq!(t.model(), m);
            };
            verify(t, heights, 0.934960);
            t.click(&["Front", "Front view"]);
            t.capture(&format!("front-{letter}"));
            t.open_feature(feature);
            let field = t
                .control(&["Distance (mm)", "Side 1 distance"], Some("textbox"))
                .unwrap();
            t.ui("set_value", json!({"target":field,"value":"4"}));
            t.click(&["Apply Extrude", "Apply"]);
            for _ in 0..60 {
                if t.model()["extrudes"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .all(|e| e["extent"]["distance"] == 4.)
                {
                    break;
                }
                pause(100);
            }
            verify(t, [4.; 3], 1.869920);
            t.save("Restored");
        });
    }
}

#[test]
#[ignore = "asks about real picks on an ordinary saved part in a private Windows process"]
fn annie_ask_here() {
    private_run("print-fit", |t| {
        let open = ["Ask Annie about this design locally"];
        let pick = |t: &mut Trial, point: [f64; 3]| {
            t.ui("viewport", json!({"gesture":"click","world":point}));
            pause(300);
            assert!(t.control(&["Close answer"], None).is_none());
            t.click(&open);
        };
        assert!(t.control(&open, None).is_none());
        t.click(&["Turn Annie on"]);
        t.click(&["Top", "Top view"]);
        pause(680);
        let m = t.model();
        let rev = t.ui("inspect", json!({}))["state"]["annie"]["revision"].clone();
        pick(t, [9., 6., 8.]);
        check_local(t, "flat face");
        t.capture("picked-face");
        ask_local(t, "Would a 6 mm pin fit?", "inner circular rim");
        pick(t, [15., 0., 8.]);
        check_local(t, "caught an edge");
        t.capture("picked-edge");
        pick(t, [18.15, 10., 8.]);
        check_local(t, "6.3 mm across");
        t.capture("picked-ring");
        ask_local(t, "Is my diameter 3.15 mm?", "belongs to the radius");
        ask_local(t, "What is the circumference?", "19.792");
        ask_local(t, "Would a 6.1 mm pin fit?", "0.1 mm on each side");
        t.capture("trial-size");
        ask_local(t, "6 mm pin and 7 mm pin", "one size");
        t.click(&["History"]);
        check_local(t, "3 of 3");
        t.click(&["Last measure"]);
        check_local(t, "no completed measurement");
        t.click(&["My pick"]);
        t.click(&["Measure pick"]);
        rim_report(t, 3.15, None);
        measure_choice(t, "Precision", "0");
        expect_reading(t, "Copy Diameter: 6 mm");
        let state = t.ui("inspect", json!({}));
        let display = &state["state"]["annie"]["workbench"]["measure"]["display"];
        assert_eq!(display["reading"]["shown"], "6 mm");
        assert_eq!(display["reading"]["metric"], "6.3 mm");
        assert_eq!(display["reading"]["rounded"], true);
        t.click(&["Close Measure"]);
        pick(t, [9., 6., 8.]);
        check_local(t, "flat face");
        ask_local(t, "Did the hole shrink?", "Last Diameter showed 6 mm");
        check_local(t, "6.3 mm");
        t.capture("rounding");
        ask_local(t, "What did I measure?", "radius was 3.15");
        t.capture("earlier-ring");
        t.click(&["Last measure"]);
        t.click(&["Explain the digits"]);
        check_local(t, "6.3 mm");
        t.click(&["My pick"]);
        check_local(t, "flat face");
        assert_eq!(
            rev,
            t.ui("inspect", json!({}))["state"]["annie"]["revision"]
        );
        assert_eq!(m, t.model());
        t.click(&["Previous feature"]);
        pause(500);
        assert!(t.control(&["Close answer"], None).is_none());
        t.click(&open);
        ask_local(t, "Where did my hole go?", "beyond the marker");
        t.capture("rolled");
        t.click(&["Last measure"]);
        check_local(t, "no completed measurement");
        ask_local(t, "Where did the decimal go?", "reading from this revision");
        // Require a presented answer on the rolled-back document before
        // requesting a history change. Never replay an uncertain click.
        t.capture("retired-reading");
        assert_eq!(t.model()["document"]["history"]["rollback_index"], 2);
        check_local(t, "reading from this revision");
        t.click(&["Next feature"]);
        pause(400);
        t.bore(6.);
        t.click(&["Top", "Top view"]);
        pause(580);
        pick(t, [18., 10., 8.]);
        ask_local(t, "Would a 6.1 mm pin fit?", "0.1 mm wider");
        t.capture("rejected-size");
        t.click(&["Close answer"]);
        t.capture("quiet");
        assert!(t.control(&["Close answer"], None).is_none());
        t.click(&open);
        t.click(&["Turn Annie off"]);
        assert!(t.control(&open, None).is_none());
        assert!(t.ui("inspect", json!({}))["state"]["annie"].is_null());
        t.save("BenchCoupon");
    });
}

fn check_local(t: &mut Trial, expected: &str) {
    let s = t.ui("inspect", json!({}));
    let a = &s["state"]["annie"];
    assert!(a["workbench"]["lesson"].is_null());
    let text = s["ui"]["surfaces"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["name"] == "annie/review")
        .and_then(|s| s["text"].as_str())
        .unwrap_or_default();
    assert!(
        text.contains(expected) && !text.contains(['{', '}']),
        "expected {expected}: {text}"
    );
    assert!(t.control(&["Stop voice"], None).is_none());
    eprintln!(
        "Local design answer on revision {} includes {expected}",
        a["revision"]
    );
}
fn ask_local(t: &mut Trial, question: &str, expected: &str) {
    let m = t.model();
    t.click(&["Type a question"]);
    let field = t.control(&["Your question"], Some("textbox")).unwrap();
    t.ui("set_value", json!({"target":field,"value":question}));
    t.click(&["Ask locally"]);
    check_local(t, expected);
    assert_eq!(m, t.model());
    assert!(!t.ui("inspect", json!({}))["state"]["annie"]
        .to_string()
        .contains(question));
}

#[test]
#[ignore = "compares actual post and wheel rims and two guides with identical entrances in Windows"]
fn annie_guide_questions() {
    for (name, radius, top, expected, end, photo) in [
        ("print/FitPin", 3., true, "post", "can’t trace", "post"),
        (
            "print/CartWheel",
            3.15,
            true,
            "0.15 mm on each side",
            "second opening about 4 mm",
            "wheel",
        ),
        (
            "print/LowWheel",
            3.,
            true,
            "zero room",
            "second opening about 4 mm",
            "same",
        ),
        (
            "guide-ends/GuideB",
            4.15,
            false,
            "0.15 mm on each side",
            "flat floor about 8 mm",
            "guide",
        ),
        (
            "guide-ends/GuideC",
            4.15,
            false,
            "0.15 mm on each side",
            "second opening about 8 mm",
            "through",
        ),
    ] {
        private_run(name, |t| {
            t.click(&["Turn Annie on"]);
            if top {
                t.click(&["Top", "Top view"])
            } else {
                t.click(&["Bottom view (−Z)"])
            }
            pause(720);
            let m = t.model();
            let b = t.scene();
            let c = b["edges"]
                .as_array()
                .unwrap()
                .iter()
                .map(|e| &e["circle"])
                .filter(|c| {
                    c["closed"] == true && (c["radius"].as_f64().unwrap() - radius).abs() < 1e-5
                })
                .max_by(|a, b| {
                    let cmp = a["center"]["z"]
                        .as_f64()
                        .unwrap()
                        .total_cmp(&b["center"]["z"].as_f64().unwrap());
                    if top {
                        cmp
                    } else {
                        cmp.reverse()
                    }
                })
                .unwrap();
            let pos = [
                // The +X generator of the test pin projects onto its seam.
                // Pick a quarter turn away, then verify the edge actually hit.
                c["center"]["x"].as_f64().unwrap(),
                c["center"]["y"].as_f64().unwrap() + radius,
                c["center"]["z"].as_f64().unwrap(),
            ];
            eprintln!("{photo} {pos:?}");
            t.ui("viewport", json!({"gesture":"click","world":pos}));
            pause(450);
            t.click(&["Ask Annie about this design locally"]);

            check_local(
                t,
                if photo == "post" {
                    "complete circle"
                } else {
                    "circular opening"
                },
            );
            let ask = if top {
                "Would a 6 mm pin fit?"
            } else {
                "Would an 8 mm axle fit?"
            };
            ask_local(t, ask, expected);
            if photo != "post" {
                check_local(t, end);
            }
            t.capture(photo);
            ask_local(t, "Does this hole go all the way through?", end);
            assert!(
                t.ui("inspect", json!({}))["state"]["annie"]["workbench"]["last_measurement"]
                    .is_null()
            );
            assert_eq!(t.model(), m);
        });
    }
}

#[test]
#[ignore = "checks a whole body measurement and a tab round trip in an isolated Windows window"]
fn annie_body_and_tab() {
    private_run("print-fit", |t| {
        let a = t.model();
        let source = t.session.clone();
        t.click(&["Turn Annie on"]);
        t.click(&["Body1", "Body 1"]);
        t.click(&["Ask Annie about this design locally"]);
        check_local(t, "whole solid");
        t.click(&["Measure pick"]);
        pause(400);
        t.click(&["Close Measure"]);
        pause(360);
        t.click(&["Ask Annie about this design locally"]);
        t.click(&["Last measure"]);
        check_local(t, "30 × 20 × 8 mm");
        t.capture("body-report");
        t.ui("file", json!({"command":"new"}));
        t.attach_published(false);
        assert_ne!(source, t.session);
        assert!(t.control(&["Close answer"], None).is_none());
        t.click(&[
            "Give a printed pin room",
            "Practice.limo",
            "Practice",
            "Previous document",
        ]);
        t.attach_new();
        assert_eq!(source, t.session);
        assert!(t.control(&["Close answer"], None).is_none());
        assert_eq!(a, t.model());
        eprintln!("New and return invalidated the old answer. Original model preserved.");
    });
}

fn ask_for_body(t: &mut Trial) {
    let s = t.ui("inspect", json!({}));
    let work = &s["state"]["annie"]["workbench"];
    if work["selected_bodies"].as_array().is_none_or(Vec::is_empty) {
        t.click(&["Body1", "Body 1"]);
    }
    t.click(&["Ask Annie about this design locally"]);
}
#[test]
#[ignore = "predict and check ordinary sketch edits in isolated Windows documents"]
fn annie_intent_on_an_ordinary_body() {
    for (name, linked) in [("independent-square", false), ("square-lid", true)] {
        private_run(name, |t| {
            t.click(&["Turn Annie on"]);
            ask_for_body(t);
            check_local(t, "whole solid");
            t.click(&["Predict edit"]);
            check_local(t, "both change");
            t.capture("guess-width");
            t.click(&["Read aloud"]);
            t.click(&["Stop voice"]);
            t.click(&["Both change"]);
            check_local(
                t,
                if linked {
                    "Watch the side"
                } else {
                    "second ruler"
                },
            );
            t.capture("my-bet");
            t.click(&["Close answer"]);
            ask_for_body(t);
            check_local(t, "Watch the side");
            t.click(&["Close answer"]);
            if !linked {
                t.resize(false, true, 27, [25., 27., 10.]);
                assert!(t.control(&["Close answer"], None).is_none());
                ask_for_body(t);
                check_local(t, "Restore the side to 25 mm");
                t.capture("wrong-side");
                t.click(&["Close answer"]);
                t.resize(false, true, 25, [25., 25., 10.]);
            }
            t.resize(
                linked,
                false,
                27,
                [27., if linked { 27. } else { 25. }, 10.],
            );
            ask_for_body(t);
            check_local(
                t,
                if linked {
                    "Equal brought the side along"
                } else {
                    "You expected both"
                },
            );
            t.capture("after-width");
            ask_local(
                t,
                "Will the door close with 26 mm of depth?",
                if linked { "1 mm past" } else { "1 mm left" },
            );
            t.capture(if linked { "past-door" } else { "room-left" });
            ask_local(
                t,
                if linked {
                    "Cupboard depth 27 mm"
                } else {
                    "Cupboard depth 25 mm"
                },
                "zero room",
            );
            ask_local(
                t,
                "Will it stay square?",
                if linked { "Equal ties" } else { "own 25 mm" },
            );
            ask_local(
                t,
                "What if I change the width to 29 mm?",
                if linked {
                    "29 × 29 × 10 mm"
                } else {
                    "29 × 25 × 10 mm"
                },
            );
            t.capture("next-width");
            // A hypothetical width cannot change the shelf under the ruler.
            ask_local(
                t,
                "The cupboard is 26 mm deep",
                if linked { "1 mm past" } else { "1 mm left" },
            );
            ask_local(
                t,
                "Width 29 mm",
                if linked {
                    "29 × 29 × 10 mm"
                } else {
                    "29 × 25 × 10 mm"
                },
            );
            t.click(&["Track width"]);
            check_local(t, "front to 29 mm");
            t.click(&["Close answer"]);
            t.resize(
                linked,
                false,
                28,
                [28., if linked { 28. } else { 25. }, 10.],
            );
            ask_for_body(t);
            check_local(t, "test needs 29 mm");
            t.click(&["Close answer"]);
            t.resize(
                linked,
                false,
                29,
                [29., if linked { 29. } else { 25. }, 10.],
            );
            ask_for_body(t);
            check_local(
                t,
                if linked {
                    "checked 29 × 29 × 10 mm"
                } else {
                    "checked 29 × 25 × 10 mm"
                },
            );
            t.capture("width-checked");
            t.click(&["Predict edit"]);
            t.click(&["Width only"]);
            t.click(&["Forget"]);
            check_local(t, "whole solid");
            t.click(&["Predict edit"]);
            t.click(&["Width only"]);
            t.click(&["Turn Annie off"]);
            t.click(&["Turn Annie on"]);
            ask_for_body(t);
            check_local(t, "whole solid");
            assert!(t.control(&["Forget"], None).is_none());
            t.save("Revised");
        });
    }
    private_run("tile", |t| {
        t.click(&["Turn Annie on"]);
        ask_for_body(t);
        ask_local(t, "What can still move?", "can still stretch");
        t.capture("free-width");
        assert!(t.control(&["Predict edit"], None).is_none());
    });
    private_run("print-fit", |t| {
        t.click(&["Turn Annie on"]);
        ask_for_body(t);
        ask_local(
            t,
            "What if I change the width to 29 mm?",
            "can’t tell from the outline",
        );
        assert!(t.control(&["Track width"], None).is_none());
    });
}

#[test]
#[ignore = "checks a camera demonstration and the evidence preceding each answer in a private Windows tab"]
fn annie_guided_attempts() {
    private_run("axle", |t| {
        let lesson = |t: &mut Trial| {
            t.ui("inspect", json!({}))["state"]["annie"]["workbench"]["lesson"].clone()
        };
        t.click(&["Turn Annie on"]);
        t.click(&["Help"]);
        t.click(&["Annie’s workshop"]);
        t.sheet("A1 · Who sent the tall one?", "sheet");
        t.click(&["Open CAD job"]);
        t.click(&["Run in new design"]);
        t.attach_new();
        t.await_step("A1", "predict");
        t.click(&["Mute lesson"]);
        let initial = t.model();
        t.click(&["Questions"]);
        t.click(&["Back to task"]);
        t.click(&["Different"]);
        let first = lesson(t)["guided_attempts"]["prediction"].clone();
        assert_eq!(first["correct"], false);
        assert!(first["revision"].is_u64());
        assert_eq!(first["support"]["question_requested"], false);
        assert_eq!(first["support"]["show_me_requested"], false);
        t.click(&["Questions"]);
        t.ask("Try by hand", "hands", "hand flat", "retry_prediction");
        t.click(&["Back to task"]);
        t.click(&["Alike"]);
        t.click(&["Show me"]);
        pause(900);
        t.capture("shown");
        let shown = lesson(t);
        assert_eq!(shown["phase"], "reset");
        assert!(shown["guided_attempts"]["transfer"].is_null());
        assert_eq!(shown["guided_attempts"]["prediction"], first);
        assert_eq!(
            shown["guided_attempts"]["support"]["show_me_requested"],
            true
        );
        t.click(&["ISO", "Isometric", "Isometric view"]);
        pause(900);
        t.click(&["Top", "Top view"]);
        t.await_step("A1", "transfer");
        t.click(&["Front"]);
        t.await_step("A1", "complete");
        let result = lesson(t);
        let attempts = &result["guided_attempts"];
        assert_eq!(attempts["prediction"], first);
        assert_eq!(attempts["transfer"]["correct"], true);
        assert_eq!(attempts["transfer"]["support"]["question_requested"], true);
        assert_eq!(attempts["transfer"]["support"]["show_me_requested"], true);
        assert_eq!(attempts["independent_transfer"], "unassessed");
        assert_eq!(result["first_prediction_correct"], false);
        assert_eq!(result["first_transfer_correct"], true);
        t.click(&["Front", "Front view"]);
        pause(900);
        t.capture("front");
        assert_eq!(initial, t.model());
        let solids = t.tool("cad_compare_solids", json!({}));
        let body = &solids["bodies"][0];
        for (i, span) in [30., 20., 8.].into_iter().enumerate() {
            let extent =
                body["bbox_max"][i].as_f64().unwrap() - body["bbox_min"][i].as_f64().unwrap();
            assert!((extent - span).abs() < 1e-5);
        }
        t.click(&["Turn Annie off"]);
        assert!(t.ui("inspect", json!({}))["state"]["annie"].is_null());
        // The guided recipe opened a dirty tab. Leave the close guard intact.
        t.save("Tile");
        assert_eq!(initial, t.model());
    });
}

#[test]
#[ignore = "checks the shelf sheet, save control and guided recipe in an isolated Windows tab"]
fn annie_shelf_sheet() {
    private_run("axle", |t| {
        let m = t.model();
        t.click(&["Help"]);
        t.click(&["Annie’s workshop"]);
        t.capture("workshop");
        t.sheet("B2b · Will the door close?", "shelf-sheet");
        assert!(t.control(&["Save shelves"], None).is_some());
        assert!(t.control(&["Open CAD job"], None).is_some());
        assert!(t.control(&["Turn Annie on"], None).is_some());
        t.click(&["Next sheet"]);
        pause(520);
        assert!(t.control(&["Save shelves"], None).is_none());
        t.click(&["Previous sheet"]);
        t.click(&["Turn Annie on"]);
        assert_eq!(m, t.model());
        t.click(&["Open CAD job"]);
        t.click(&["Run in new design"]);
        t.attach_new();
        t.await_step("B2b", "predict");
        t.capture("choice");
        t.click(&["25 mm"]);
        t.await_step("B2b", "practice");
        t.resize(false, false, 27, [27., 25., 10.]);
        t.await_step("B2b", "transfer");
        t.click(&["No"]);
        t.await_step("B2b", "complete");
        t.capture("shelf-from-help");
        t.save("Order");
    });
}

#[test]
#[ignore = "checks a second edit and two formula-linked driving lengths in Windows"]
fn annie_intent_second_edit_and_formula() {
    private_run("independent-square", |t| {
        t.click(&["Turn Annie on"]);
        ask_for_body(t);
        t.click(&["Predict edit"]);
        t.click(&["Width only"]);
        t.click(&["Close answer"]);
        t.resize(false, false, 27, [27., 25., 10.]);
        t.depth_on(12., [27., 25.]);
        ask_for_body(t);
        check_local(t, "Restore the pull to 10 mm");
        t.capture("changed-pull");
        t.click(&["Close answer"]);
        t.depth_on(10., [27., 25.]);
        ask_for_body(t);
        check_local(t, "checked 27 × 25 × 10 mm");
        t.save("OneChange");
    });
    private_run("independent-square", |t| {
        t.click(&["Turn Annie on"]);
        ask_for_body(t);
        t.click(&["Predict edit"]);
        t.click(&["Width only"]);
        t.click(&["Close answer"]);
        let before = t.model();
        let sketch = t.tool("sketch_edit", json!({"name":"Box stock"}));
        let s = &before["sketches"][0]["snapshot"];
        let first = sketch["dimensions"][0]["constraint_id"].as_u64().unwrap();
        let pid = &s["dim_params"][first.to_string()];
        let name = s["params"]["params"]
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["id"] == *pid)
            .unwrap()["name"]
            .as_str()
            .unwrap();
        let second = &sketch["dimensions"][1]["constraint_id"];
        t.tool(
            "sketch_edit_dimension",
            json!({"constraint_id":second,"text":format!("={name}")}),
        );
        t.tool("sketch_finish", json!({}));
        t.tool("solid_recompute", json!({}));
        let m = t.model();
        assert!(m["sketches"][0]["snapshot"]["params"]["params"]
            .as_array()
            .unwrap()
            .iter()
            .any(|p| p["expression"] == name));
        eprintln!("Side uses expression ={name}. Neither direction has changed length yet.");
        ask_for_body(t);
        check_local(t, "set our test aside");
        t.capture("different-rule");
        ask_local(t, "Width 27 mm", "can’t tell from the outline");
        assert!(t.control(&["Track width"], None).is_none());
        t.click(&["Close answer"]);
        t.save("Formula");
        t.resize(false, false, 27, [27., 27., 10.]);
        ask_for_body(t);
        ask_local(t, "Will it stay square?", "can’t tell from the outline");
        assert!(t.control(&["Predict edit"], None).is_none());
        t.save("LinkedResult");
    });
}

#[test]
#[ignore = "opens the formula twin from the published files and tests a fresh edit in Windows"]
fn annie_intent_formula_twin() {
    private_run("cupboard/Sample3", |t| {
        t.click(&["Turn Annie on"]);
        let model = t.model();
        let ps = &model["sketches"][0]["snapshot"]["params"]["params"];
        assert!(ps
            .as_array()
            .unwrap()
            .iter()
            .any(|p| p["name"] == "d2" && p["expression"] == "d1"));
        ask_for_body(t);
        check_local(t, "whole solid");
        assert!(t.control(&["Predict edit"], None).is_none());
        ask_local(
            t,
            "What if I change the width to 31 mm?",
            "can’t tell from the outline",
        );
        t.click(&["Close answer"]);
        t.resize(false, false, 31, [31., 31., 10.]);
        ask_for_body(t);
        assert!(t.control(&["Predict edit"], None).is_none());
        ask_local(t, "Why is it square?", "can’t tell from the outline");
        t.save("Wider");
    });
}

#[test]
#[ignore = "checks large text and light theme on a private Windows desktop"]
fn standard_help_large_text() {
    private_display("axle", "light", 1.5, |t| {
        let before = t.model();
        t.click(&["Help"]);
        t.capture("help-light");
        t.click(&["Find a tool"]);
        t.capture("finder-light");
        t.click(&["Drawings"]);
        t.click(&["Drawings · Baseline dimension"]);
        t.click(&["Show me"]);
        t.click(&["Stuck?"]);
        t.click(&["Resume"]);
        t.click(&["Check result"]);
        t.capture("base-light");
        t.click(&["Try a change"]);
        t.click(&["Compare"]);
        t.capture("compare-light");
        t.click(&["Back to results"]);
        t.click(&["Clear"]);
        t.click(&["Next"]);
        pause(240);
        t.click(&["Previous"]);
        pause(240);
        assert!(t
            .control(&["Everyday · Orbit, pan, zoom and fit"], None)
            .is_some());
        assert_eq!(t.model(), before);
    });
}

#[test]
#[ignore = "Opens a private Windows desktop with a copy of a sample"]
fn standard_help_walkthroughs() {
    private_run("axle", |t| {
        let before = t.model();
        t.click(&["Help"]);
        t.capture("help-home");
        t.click(&["Find a tool"]);
        t.capture("finder");
        t.click(&["Clear"]);
        for (query, label, file) in [
            (
                "no such operation",
                "Drawings · Baseline dimension",
                "baseline",
            ),
            (
                "secondary units",
                "Solid · Measure precision and units",
                "precision",
            ),
            (
                "radius diameter",
                "Solid · Measure a round opening",
                "round-opening",
            ),
            (
                "XYZ delta",
                "Solid · Measure distance along an axis",
                "axis-span",
            ),
            (
                "local axes",
                "Solid · Measure distance along an axis",
                "local-axes",
            ),
            (
                "hidden body",
                "Everyday · Browser and visibility",
                "body-visibility",
            ),
            (
                "missing hole",
                "Everyday · Design History and rollback",
                "missing-hole",
            ),
            (
                "outside the bed",
                "Everyday · 3D print layout and preflight",
                "print-layout",
            ),
            ("joint", "Assembly · Joint", "joint"),
            ("pocket", "CAM · 2D pocket", "pocket"),
            (
                "rollback",
                "Everyday · Design History and rollback",
                "rollback",
            ),
        ] {
            let set = |t: &mut Trial, s: &str| {
                let field = t
                    .control(&["Search Help"], Some("textbox"))
                    .expect("Search field");
                t.ui("set_value", json!({"target":field,"value":s}));
                pause(240);
            };
            set(t, query);
            if file == "baseline" {
                assert!(t.control(&[label, "CAM · Post events"], None).is_none());
                t.capture("no-results");
                set(t, "smooth shoulder");
                assert!(t
                    .controls()
                    .iter()
                    .any(|title| title.starts_with("Solid · ")));
                t.click(&["Clear"]);
                t.click(&["Drawings"]);
                set(t, "baseline");
                t.capture("filter");
            }
            t.click(&[label]);
            if file == "baseline" {
                t.capture("before");
            }
            t.click(&["Show me"]);
            if file == "baseline" {
                t.capture("action");
                t.click(&["Stuck?"]);
                t.capture("pick-tip");
                t.click(&["Resume"]);
                t.capture("resumed");
                assert!(t.control(&["Check result"], None).is_some());
            }
            t.click(&["Check result"]);
            t.capture(file);
            t.click(&["Try a change"]);
            t.click(&["Compare"]);
            if file == "baseline" {
                t.capture("compare");
            } else if file == "print-layout" {
                t.capture("print-comparison");
            }
            t.click(&["Stuck?"]);
            if file == "baseline" {
                t.capture("hint");
                t.click(&["Resume"]);
                pause(250);
                assert!(t.control(&["Replay"], None).is_some());
                t.click(&["Stuck?"]);
            }
            t.click(&["Start again"]);
            t.click(&["Back to results"]);
            t.click(&["Clear"]);
            assert_eq!(t.model(), before);
        }
        t.click(&["Solid"]);
        t.click(&["Solid · Bevel the bracket top rim"]);
        pause(1100);
        t.click(&["Instructions"]);
        t.capture("chamfer");
        t.click(&["Back to guided examples"]);
        t.click(&["Back to Help"]);
        t.click(&["Close example"]);
        assert_eq!(t.model(), before);
        assert!(t.ui("inspect", json!({}))["state"]["annie"].is_null());
    });
}

#[test]
#[ignore = "compares complete local MCP responses with the same sources as the Finder"]
fn standard_help_articles() {
    use limo_cad_help::{guides, lessons};
    private_run("axle", |t| {
        let before = t.model();
        for (query, id) in [
            ("secondary units", "measure_precision"),
            ("local axes", "measure_delta"),
            ("missing hole", "history"),
            ("hidden body", "browser"),
            ("outside the bed", "print_prep"),
        ] {
            let result = t.tool(
                "cad_help",
                json!({"action":"search","query":query,"limit":5}),
            );
            assert!(
                result["hits"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|hit| { hit["id"] == format!("guides.{id}") }),
                "Missing {id} for {query}"
            );
        }
        let pages = guides::all()
            .iter()
            .map(|g| g.page())
            .chain(lessons::ALL.map(|id| lessons::page("en", id)));
        let mut checked = std::collections::BTreeSet::new();
        let mut bytes = 0;
        for source in pages {
            let response = t.tool("cad_help", json!({"action":"get","id":source.id}));
            assert_eq!(response["id"], source.id);
            assert_eq!(response["truncated"], false, "{}", source.id);
            assert_eq!(response["body"], source.body, "{}", source.id);
            for section in ["get stuck", "Try a change", "Compare your reasoning"] {
                assert!(
                    source.body.contains(section),
                    "{} lacks {section}",
                    source.id
                );
            }
            bytes += source.body.len();
            assert!(checked.insert(source.id));
        }
        assert_eq!(checked.len(), guides::all().len() + lessons::ALL.len());
        eprintln!("{} complete local articles, {bytes} bytes", checked.len());
        assert_eq!(t.model(), before);
        assert!(t.ui("inspect", json!({}))["state"]["annie"].is_null());
    });
}

#[test]
#[ignore = "Walks every finder entry in a private Windows desktop"]
fn standard_help_catalog() {
    private_run("axle", |t| {
        let before = t.model();
        t.click(&["Help"]);
        t.click(&["Find a tool"]);
        pause(500);
        let mut illustrated = 0;
        let mut titles = std::collections::BTreeSet::new();
        loop {
            let shown = t.controls();
            let old = titles.len();
            for s in &shown {
                if matches!(
                    s.split_once(" · ").map(|(group, _)| group),
                    Some("Drawings" | "CAM" | "Assembly" | "Sketch" | "Solid" | "Everyday")
                ) {
                    assert!(titles.insert(s.clone()), "Repeated result {s}");
                    t.click(&[s]);
                    // One workspace offers both illustrated and model examples.
                    if t.control(&["Instructions"], None).is_some() {
                        t.click(&["Instructions"]);
                        t.click(&["Back to guided examples"]);
                    } else {
                        for label in [
                            "Show me",
                            "Check result",
                            "Try a change",
                            "Compare",
                            "Stuck?",
                            "Back to results",
                        ] {
                            t.click(&[label]);
                        }
                        illustrated += 1;
                    }
                }
            }
            assert!(titles.len() > old, "No new results on this page");
            assert_eq!(t.model(), before);
            if !shown.iter().any(|s| s == "Next") {
                break;
            }
            t.click(&["Next"]);
            pause(260);
        }
        eprintln!(
            "{} distinct tool entries from the native finder",
            titles.len()
        );
        let walks = limo_cad_help::guides::all().len();
        assert_eq!(titles.len(), walks + limo_cad_help::lessons::ALL.len());
        assert_eq!(illustrated, walks);
        t.click(&["Back to Help"]);
        t.click(&["Close example"]);
        assert_eq!(t.model(), before);
        assert!(t.ui("inspect", json!({}))["state"]["annie"].is_null());
    });
}

#[test]
#[ignore = "exercises Measure in private Windows copies without turning on Annie"]
fn standard_help_measure() {
    for (theme, scale) in [("dark", 1.), ("light", 1.5), ("dark", 1.75)] {
        private_display("print-fit", theme, scale, |t| {
            let before = t.model();
            t.click(&["Top", "Top view"]);
            pause(680);
            t.click(&["Measure"]);
            t.capture("measure-empty");
            for field in [
                "Selection filter",
                "Precision",
                "Secondary units",
                "XYZ delta",
                "Show snap points",
                "Clear measurement selections",
                "Close Measure",
            ] {
                assert!(t.control(&[field], None).is_some(), "Missing {field}");
            }
            t.click(&["Show snap points"]);
            t.click(&["Show snap points"]);
            t.ui(
                "viewport",
                json!({"gesture":"click","world":[18.15,10.,8.]}),
            );
            pause(550);
            t.capture("measure-rim");
            for value in [
                "Copy Length: 19.792 mm",
                "Copy Radius: 3.150 mm",
                "Copy Diameter: 6.300 mm",
            ] {
                assert!(t.control(&[value], None).is_some(), "Missing {value}");
            }
            if t.control(&["Scroll down"], None).is_some() {
                t.click(&["Scroll down"]);
                pause(250);
                assert!(t.control(&["Copy Center Z: 8.000 mm"], None).is_some());
                t.click(&["Scroll up"]);
            }
            t.click(&["Clear measurement selections"]);
            pause(240);
            assert!(t.control(&["Copy Radius: 3.150 mm"], None).is_none());
            t.click(&["Close Measure"]);
            assert_eq!(before, t.model());
            assert!(t.ui("inspect", json!({}))["state"]["annie"].is_null());
        });
    }
}

#[test]
#[ignore = "checks the radius trace with a large interface in private Windows practice"]
fn annie_large_measure() {
    private_display("axle", "light", 1.5, |t| {
        t.click(&["Turn Annie on"]);
        t.click(&["Help"]);
        t.click(&["Annie’s workshop"]);
        t.sheet("C1 · The bump nobody drew", "order-sheet");
        t.click(&["Open CAD job"]);
        t.click(&["Run in new design"]);
        t.attach_new();
        t.await_step("C1", "predict");
        t.capture("compact-predict");
        t.click(&["Mute lesson"]);
        t.click(&["No"]);
        t.await_step("C1", "practice");
        assert!(t.control(&["Wheel order"], None).is_none());
        t.bore(6.3);

        t.await_step("C1", "inspect");
        let before = t.model();
        t.click(&["Show me"]);
        rim_report(t, 3.15, Some("radius"));
        t.capture("trace-radius");
        t.click(&["Trace diameter"]);
        rim_report(t, 3.15, Some("diameter"));
        t.capture("trace-diameter");
        t.click(&["Trace radius"]);
        rim_report(t, 3.15, Some("radius"));
        t.click(&["Close Measure"]);
        assert_eq!(before, t.model());
        t.save("MeasuredWheel");
    });
}

fn measure_choice(t: &mut Trial, name: &str, value: &str) {
    let field = t.control(&[name], Some("combobox")).expect(name);
    t.ui("set_value", json!({"target":field,"value":value}));
    pause(180);
}

fn expect_reading(t: &mut Trial, value: &str) {
    for _ in 0..12 {
        if t.control(&[value], None).is_some() {
            return;
        }
        pause(100);
    }
    let readings: Vec<_> = t
        .controls()
        .into_iter()
        .filter(|s| s.starts_with("Copy "))
        .collect();
    panic!("Missing {value} in {readings:?}");
}

#[test]
#[ignore = "exercises the Measure display controls without copying or editing"]
fn standard_help_measure_choices() {
    for (theme, scale) in [("dark", 1.75), ("light", 1.5), ("dark", 1.)] {
        private_display("print-fit", theme, scale, |t| {
            let before = t.model();
            t.click(&["Top", "Top view"]);
            pause(700);
            t.click(&["Measure"]);
            t.ui(
                "viewport",
                json!({"gesture":"click","world":[18.15,10.,8.]}),
            );
            expect_reading(t, "Copy Diameter: 6.300 mm");
            measure_choice(t, "Precision", "0");
            expect_reading(t, "Copy Diameter: 6 mm");
            t.capture("whole");
            measure_choice(t, "Precision", "6");
            measure_choice(t, "Secondary units", "in");
            t.capture("dual");
            expect_reading(t, "Copy Length: 19.792034 mm (0.779214 in)");
            expect_reading(t, "Copy Radius: 3.150000 mm (0.124016 in)");
            expect_reading(t, "Copy Diameter: 6.300000 mm (0.248031 in)");
            measure_choice(t, "Precision", "3");
            measure_choice(t, "Secondary units", "none");
            measure_choice(t, "Selection filter", "body");
            assert!(t
                .control(&["Copy Diameter: 6.300 mm", "Show snap points"], None)
                .is_none());
            t.ui("viewport", json!({"gesture":"click","world":[9.,6.,8.]}));
            pause(450);
            t.capture("body");
            expect_reading(t, "Copy Size X: 30.000 mm");
            measure_choice(t, "Selection filter", "vertex");
            for y in [0., 20.] {
                t.ui("viewport", json!({"gesture":"click","world":[0.,y,8.]}));
                pause(420);
            }
            t.capture("delta");
            expect_reading(t, "Copy Minimum distance: 20.000 mm");
            expect_reading(t, "Copy Δ Y: 20.000 mm");
            measure_choice(t, "XYZ delta", "none");
            assert!(t.control(&["Copy Δ Y: 20.000 mm"], None).is_none());
            expect_reading(t, "Copy Minimum distance: 20.000 mm");
            t.click(&["Clear measurement selections"]);
            measure_choice(t, "XYZ delta", "global");
            for y in [20., 0.] {
                t.ui("viewport", json!({"gesture":"click","world":[0.,y,8.]}));
                pause(420);
            }
            expect_reading(t, "Copy Minimum distance: 20.000 mm");
            expect_reading(t, "Copy Δ Y: -20.000 mm");
            t.capture("reverse");
            t.click(&["Close Measure"]);
            assert_eq!(before, t.model());
            assert!(t.ui("inspect", json!({}))["state"]["annie"].is_null());
        });
    }
}

#[test]
#[ignore = "Private file launch, attached MCP book and Scripts library only. No execution."]
fn standard_help_scripts_entry() {
    for (theme, scale) in [("light", 1.75), ("dark", 1.0)] {
        private_display("print-fit", theme, scale, |t| {
            let before = t.model();
            t.capture("start");
            let status = t.control(&["MCP attached"], Some("status")).unwrap();
            let response = t.ui("click", json!({"target":status}));
            assert_eq!(response["session_id"], t.session);
            assert_eq!(response["value"]["mcp"], "attached");
            pause(350);
            t.capture("status");
            assert!(t.control(&["MCP attached"], Some("status")).is_some());
            t.click(&["MCP and desktop control"]);
            t.click(&["Show me"]);
            t.capture("mcp-action");
            t.click(&["Close example"]);
            t.click(&["Scripts"]);
            t.capture("scripts");
            assert!(t.control(&["Scripts and example builds"], None).is_none());
            let list = |t: &mut Trial| {
                let frame = t.ui("inspect", json!({}));
                frame["ui"]["surfaces"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .flat_map(|s| s["controls"].as_array().into_iter().flatten())
                    .filter(|row| row["surface"] == "document/scripts")
                    .map(|row| {
                        (
                            row["label"].as_str().unwrap().to_owned(),
                            row["disabled"] == true,
                        )
                    })
                    .collect::<Vec<_>>()
            };
            let controls = list(t);
            assert!(controls.contains(&("Load script".to_string(), true)));
            t.click(&["Browse examples"]);
            t.capture("examples");
            let first = list(t);
            assert!(first.contains(&("Sketch, extrude, ease the edges".to_string(), false)));
            assert!(first.contains(&("Previous examples".to_string(), true)));
            let next = first
                .iter()
                .find(|(s, disabled)| s.starts_with("Next examples") && !disabled)
                .unwrap();
            t.click(&[next.0.as_str()]);
            t.capture("next");
            assert_ne!(first, list(t));
            t.click(&["Previous examples"]);
            assert_eq!(first, list(t));
            t.click(&["Back to Scripts"]);
            t.click(&["Scripts"]);
            assert!(t.control(&["Browse examples"], None).is_none());
            assert_eq!(before, t.model());
            assert!(t.ui("inspect", json!({}))["state"]["annie"].is_null());
        });
    }
}

fn layout_controls(t: &mut Trial) -> Vec<Value> {
    let s = t.ui("inspect", json!({}));
    s["ui"]["surfaces"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|s| s["controls"].as_array().into_iter().flatten())
        .filter(|c| c["surface"] == "document/views")
        .cloned()
        .collect()
}
fn layout_row(t: &mut Trial, label: &str) -> Value {
    let mut start = true;
    for _ in 0..20 {
        let rows = layout_controls(t);
        if let Some(row) = rows.iter().find(|c| {
            c["label"].as_str().is_some_and(|s| s.starts_with(label)) && c["disabled"] != true
        }) {
            return row.clone();
        }
        let can = |s: &str| {
            rows.iter()
                .any(|c| c["label"] == s && c["disabled"] != true)
        };
        if start && can("Previous named-view fields") {
            t.click(&["Previous named-view fields"]);
        } else if can("More named-view fields") {
            start = false;
            t.click(&["More named-view fields"]);
        } else {
            break;
        }
        pause(300);
    }
    t.capture("missing-view-field");
    let last: Vec<_> = layout_controls(t)
        .into_iter()
        .map(|c| c["label"].to_string())
        .collect();
    panic!("Missing {label} {last:?}")
}
fn layout_value(t: &mut Trial, label: &str, value: &str) {
    let id = layout_row(t, label)["id"].clone();
    t.ui("set_value", json!({"target":id,"value":value}));
    pause(280);
}
fn layout_report(t: &mut Trial, name: &str, issue: bool) {
    t.click(&["Check print layout"]);
    // A check must reveal its result without hunting through unrelated fields.
    for _ in 0..50 {
        if t.control(&["Layout diagnostic summary"], None).is_some() {
            break;
        }
        pause(100);
    }
    t.capture(name);
    let rows = layout_controls(t);
    fs::write(
        t.directory.join(format!("{name}.json")),
        serde_json::to_vec_pretty(&rows).unwrap(),
    )
    .unwrap();
    let result = |label: &str| {
        rows.iter()
            .find(|r| r["label"] == label)
            .unwrap_or_else(|| panic!("Missing {label} after {name}"))["value"]
            .as_str()
            .unwrap()
    };
    assert_eq!(
        result("Layout diagnostic summary"),
        "Instances 1 · Print groups 1 · Excluded 0"
    );
    if issue {
        let detail = result("Layout issue 1 · outside_bed");
        assert_eq!(detail.matches("Body1 (occurrence 1)").count(), 1);
        assert!(detail.contains("usable envelope"));
        let proposal = layout_row(t, "Proposed correction");
        assert!(proposal["value"]
            .as_str()
            .unwrap()
            .ends_with("Check the draft again."));
        let movement = layout_row(t, "Move group by · occurrence 1");
        let delta = movement["value"].as_str().unwrap();
        assert_eq!(
            delta,
            "World axes (mm)   X -1000.00000   Y -10.00000   Z +0.00000"
        );
        t.capture(&format!("{name}-proposal"));
    } else {
        assert_eq!(result("Layout check"), "No layout issues found");
        assert!(!rows.iter().any(|r| r["label"] == "Proposed correction"));
    }
}

#[test]
#[ignore = "Named Views on a private Windows print layout, no printer or slicer"]
fn standard_help_print_layout() {
    for (theme, scale, automatic) in [("dark", 1.75, true), ("light", 1., false)] {
        private_display("print-fit", theme, scale, |t| {
            let before = t.model();
            t.click(&["Named Views"]);
            pause(450);
            layout_value(t, "View name", "Check the plate without moving the hole");
            layout_value(t, "View purpose", "true");
            let field = layout_row(t, "Printer bed");
            let bed = field["options"]
                .as_array()
                .unwrap()
                .iter()
                .find_map(|o| {
                    o["value"]
                        .as_str()
                        .filter(|&k| k == "bambu-studio-x2d:main")
                })
                .unwrap();
            layout_value(t, "Printer bed", bed);
            eprintln!("Embedded virtual bed {bed}");
            layout_value(t, "CAD occurrence or body", "body:1");
            layout_value(t, "View offset X", "1000");
            layout_value(t, "View offset Y", "10");
            layout_row(t, "Check print layout");
            layout_report(t, "outside", true);
            assert_eq!(t.model(), before);
            if automatic {
                t.click(&["More named-view fields"]);
                pause(300);
                t.capture("outside-apply");
                t.click(&["Apply proposed group corrections to draft"]);
                pause(450);
                assert!(t.control(&["Check print layout"], None).is_some());
            } else {
                layout_value(t, "View offset X", "10");
                layout_row(t, "Check print layout");
            }
            assert!(t.control(&["Layout diagnostic summary"], None).is_none());
            layout_report(t, "inside", false);
            assert_eq!(t.model(), before);
            t.click(&["Discard edits"]);
            pause(400);
            assert!(t.control(&["Discard edits"], None).is_none());
            t.click(&["Close named views"]);
            pause(350);
            assert_eq!(t.model(), before);
            assert!(t.ui("inspect", json!({}))["state"]["annie"].is_null());
        });
    }
}

fn switch_workspace(t: &mut Trial, destination: &str) {
    t.click(&["Switch workspace"]);
    pause(370);
    t.click(&[destination]);
    pause(520);
}

fn workspace_control<'a>(ui: &'a Value, label: &str) -> &'a Value {
    ui["surfaces"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|s| s["controls"].as_array().into_iter().flatten())
        .find(|r| r["label"] == label)
        .unwrap_or_else(|| panic!("Missing {label}"))
}

fn check_sheet(t: &mut Trial, capture: &str, status: &str, has_sheet: bool, has_view: bool) {
    t.capture(capture);
    let frame = t.ui("inspect", json!({}));
    let ui = &frame["ui"];
    assert_eq!(workspace_control(ui, status)["disabled"], true);
    assert_eq!(
        workspace_control(ui, "Delete sheet")["disabled"],
        !has_sheet
    );
    assert_eq!(
        workspace_control(ui, "Linear dimension")["disabled"],
        !has_view
    );
    let mut rectangles = Vec::new();
    for label in [
        "Front View",
        "Top View",
        "Bottom View",
        "Left View",
        "Right View",
        "Isometric",
    ] {
        let button = workspace_control(ui, label);
        assert_eq!(button["disabled"], !has_sheet);
        let b = &button["bounds"];
        let [x, y, w, h] = ["x", "y", "width", "height"].map(|k| b[k].as_f64().unwrap());
        assert!(
            w >= 43.
                && h >= 23.
                && x + w <= ui["client"]["width"].as_f64().unwrap() + 0.5
                && y + h <= 87.,
            "{label} {b}"
        );
        for &(left, top, right, bottom) in &rectangles {
            assert!(
                x + w <= left || x >= right || y + h <= top || y >= bottom,
                "Overlapping {label}"
            );
        }
        rectangles.push((x, y, x + w, y + h));
    }
}

#[test]
#[ignore = "Private two-sheet drawing and return to a solid. No printing."]
fn standard_help_drawing_sheets() {
    for (theme, scale) in [("light", 1.75), ("dark", 1.)] {
        private_display("print-fit", theme, scale, |t| {
            let before = t.model();
            switch_workspace(t, "Drawing");
            check_sheet(t, "blank-sheet", "No sheet", false, false);
            assert_eq!(t.model(), before);
            t.click(&["New Sheet"]);
            pause(770);
            check_sheet(t, "one-sheet", "Sheet 1 · 0 views", true, false);
            t.click(&["Top View"]);
            pause(1100);
            check_sheet(t, "top-view", "Sheet 1 · 1 view", true, true);
            let original = t.model()["drawings"]["sheets"][0].clone();
            assert_eq!(original["format"], "a4");
            assert_eq!(original["orientation"], "landscape");
            assert_eq!(original["views"][0]["kind"], "top");
            assert_eq!(original["views"][0]["scale"], 1.);
            t.click(&["New Sheet"]);
            pause(770);
            check_sheet(t, "two-sheets", "Sheet 2 · 0 views", true, false);
            t.click(&["Sheet 1"]);
            pause(1000);
            check_sheet(t, "first-again", "Sheet 1 · 1 view", true, true);
            let frame = t.ui("inspect", json!({}));
            let ui = &frame["ui"];
            let hint = &workspace_control(ui, "New sheet")["bounds"];
            assert!(hint["y"].as_f64().unwrap() + hint["height"].as_f64().unwrap() <= 112.);
            assert_eq!(workspace_control(ui, "Sheet 1")["selected"], true);
            switch_workspace(t, "Solid Modeling");
            let after = t.model();
            let pages = &after["drawings"];
            assert_eq!(pages["active_sheet_id"], original["id"]);
            assert_eq!(pages["sheets"][0], original);
            assert_eq!(pages["sheets"][1]["views"], json!([]));
            for key in ["document", "sketches", "extrudes", "holes", "assembly"] {
                assert_eq!(after[key], before[key]);
            }
            t.save("TwoPages");
        });
    }
}

#[test]
#[ignore = "Inspect a private design with no manufacturing setup. No toolpath or machine output."]
fn standard_help_manufacture() {
    for (theme, scale) in [("dark", 1.75), ("light", 1.)] {
        private_display("print-fit", theme, scale, |t| {
            let before = t.model();
            switch_workspace(t, "Manufacture");
            t.capture("manufacture");
            let frame = t.ui("inspect", json!({}));
            let ui = &frame["ui"];
            assert_eq!(workspace_control(ui, "Setups")["selected"], true);
            assert_eq!(workspace_control(ui, "New setup")["disabled"], false);
            for name in ["Simulate", "Report", "Show toolpaths"] {
                assert_eq!(workspace_control(ui, name)["disabled"], true);
            }
            for name in ["Post NC", "Post events"] {
                let b = &workspace_control(ui, name)["bounds"];
                assert!(b["y"].as_f64().unwrap() + b["height"].as_f64().unwrap() <= 112.);
            }
            switch_workspace(t, "Solid Modeling");
            t.capture("back");
            assert_eq!(t.model(), before);
        });
    }
}

fn check_file_menu(t: &mut Trial) {
    let frame = t.ui("inspect", json!({}));
    let ui = &frame["ui"];
    let rows: Vec<_> = ui["surfaces"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|s| s["controls"].as_array().into_iter().flatten())
        .filter(|c| c["surface"] == "file-menu" && c["role"] == "menuitem")
        .collect();
    assert_eq!(rows.len(), 19);
    for row in rows {
        let b = &row["bounds"];
        for (axis, dimension) in [("x", "width"), ("y", "height")] {
            let end = b[axis].as_f64().unwrap() + b[dimension].as_f64().unwrap();
            assert!(
                end <= ui["client"][dimension].as_f64().unwrap() + 0.5,
                "{row}"
            );
        }
        assert!(b["height"].as_f64().unwrap() >= 23., "Clipped {row}");
    }
    for (from, key, expected) in [
        ("Settings", "End", "Exit"),
        ("Exit", "ArrowUp", "Settings"),
        ("Settings", "Home", "Open…"),
        ("Open…", "ArrowDown", "Save"),
    ] {
        let target = t.control(&[from], Some("menuitem")).expect("File command");
        t.ui("key", json!({"target":target, "key":key}));
        pause(200);
        let next = t.ui("inspect", json!({}));
        let ui = &next["ui"];
        let focused = ui["surfaces"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|s| s["controls"].as_array().into_iter().flatten())
            .find(|c| c["id"] == ui["focused_control"])
            .expect("focused menu command");
        assert_eq!(focused["label"], expected, "{key} from {from}");
    }
}

#[test]
#[ignore = "Windows File menu, private preferences and invariant bore after changing scale"]
fn standard_help_settings() {
    private_display("print-fit", "dark", 1., |t| {
        let initial = t.model();
        let file = t.directory.join("config/app-preferences.json");
        let read = || serde_json::from_slice::<Value>(&fs::read(&file).unwrap()).unwrap();
        for (size, theme, next, previous) in [
            ("175%", "Light", 1.75, 1.),
            ("150%", "Dark", 1.5, 1.75),
            ("100%", "Light", 1., 1.5),
        ] {
            assert_eq!(read()["ui_scale"], previous);
            t.click(&["File"]);
            t.capture(&format!("file-{previous}"));
            check_file_menu(t);
            t.click(&["Settings"]);
            t.capture(&format!("settings-{previous}"));
            for _ in 0..8 {
                if t.control(&[theme], None).is_some() {
                    break;
                }
                t.click(&["Previous settings"]);
                pause(320);
            }
            t.click(&[theme]);
            pause(550);
            for _ in 0..8 {
                if t.control(&[size], None).is_some() {
                    break;
                }
                t.click(&["More settings"]);
                pause(320);
            }
            t.capture(&format!("size-{previous}"));
            t.click(&[size]);
            t.capture(&format!("changed-{next}"));
            assert_eq!(read()["ui_scale"], next);
            assert_eq!(read()["theme"], theme.to_ascii_lowercase());
            for _ in 0..9 {
                if !t.controls().iter().any(|s| s == "More settings") {
                    break;
                }
                t.click(&["More settings"]);
                pause(340);
            }
            t.capture(&format!("units-{next}"));
            t.click(&["Close settings"]);
            pause(460);
            assert_eq!(initial, t.model());
            t.click(&["Top", "Top view"]);
            pause(750);
            t.click(&["Fit"]);
            pause(500);
            t.click(&["Measure"]);
            t.ui(
                "viewport",
                json!({"gesture":"click","world":[18.15,10.,8.]}),
            );
            expect_reading(t, "Copy Diameter: 6.300 mm");
            t.capture(&format!("same-opening-{next}"));
            t.click(&["Close Measure"]);
            assert!(t.ui("inspect", json!({}))["state"]["annie"].is_null());
            assert_eq!(initial, t.model());
        }
    });
}

fn group_control<'a>(ui: &'a Value, name: &str) -> &'a Value {
    ui["surfaces"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|s| s["controls"].as_array().into_iter().flatten())
        .find(|c| {
            c["label"]
                .as_str()
                .is_some_and(|s| s.eq_ignore_ascii_case(name))
                && c["expanded"].is_boolean()
                && c["disabled"] != true
        })
        .unwrap_or_else(|| panic!("Missing ribbon menu {name}"))
}

#[test]
#[ignore = "solid ribbon overflow and menu commands on an isolated Windows copy"]
fn standard_help_ribbon_input() {
    for (theme, scale) in [("dark", 1.75), ("light", 1.5)] {
        private_display("print-fit", theme, scale, |t| {
            let original = t.model();
            t.capture("before-menu");
            for (name, item) in [
                ("Repeat", "Rectangular Pattern"),
                ("Reference", "Offset Plane"),
                ("Assembly", "Joint"),
                ("Check", "Measure"),
            ] {
                let current = t.ui("inspect", json!({}));
                let group = group_control(&current["ui"], name);
                assert_eq!(group["expanded"], false);
                let target = &group["id"];
                t.ui("key", json!({"target":target,"key":"Enter"}));
                pause(350);
                t.capture(name);
                let opened = t.ui("inspect", json!({}));
                assert_eq!(group_control(&opened["ui"], name)["expanded"], true);
                let entry = opened["ui"]["surfaces"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .filter(|s| s["name"] == "workbench-menu")
                    .flat_map(|s| s["controls"].as_array().into_iter().flatten())
                    .find(|c| c["label"] == item && c["disabled"] != true)
                    .unwrap_or_else(|| panic!("Missing {item} in {name}"));
                if name == "Check" {
                    t.ui("click", json!({"target":entry["id"]}));
                    t.click(&["Close Measure"]);
                } else {
                    t.ui("key", json!({"target":entry["id"],"key":"Escape"}));
                }
                pause(300);
                let closed = t.ui("inspect", json!({}));
                assert_eq!(group_control(&closed["ui"], name)["expanded"], false);
            }
            assert_eq!(original, t.model());
            assert!(t.ui("inspect", json!({}))["state"]["annie"].is_null());
        });
    }
}

#[test]
#[ignore = "long document title, occupied destination and dirty Close on a disposable model"]
fn standard_help_save_recovery() {
    private_display("print-fit", "light", 1.5, |t| {
        let original = t.model();
        let occupied = t.directory.join("Another part.limo");
        fs::copy(t.directory.join("Practice.limo"), &occupied).unwrap();
        let bytes = fs::read(&occupied).unwrap();
        t.bore(5.8);
        pause(400);
        let name = "Pin guide — clearance comparison — version 02";
        t.ui("file", json!({"command":"rename","name":name}));
        t.capture("long-tab");
        assert!(t.control(&[name], Some("tab")).is_some());
        t.ui("file", json!({"command":"rename","name":"Guide 02"}));
        pause(350);
        assert!(t.control(&["Guide 02"], Some("tab")).is_some());
        assert!(t.control(&[name], Some("tab")).is_none());
        let edited = t.model();
        assert_ne!(edited, original);
        assert_eq!(edited["holes"][0]["diameter"], 5.8);
        let r = t.tool(
            "cad_interface",
            json!({"session_id":t.session,"action":"file","command":"save","path":occupied}),
        );
        assert_eq!(r["status"], "failed");
        assert!(
            r["error"]
                .as_str()
                .is_some_and(|e| e.contains("destination exists")),
            "{}",
            r["error"]
        );
        assert_eq!(fs::read(&occupied).unwrap(), bytes);
        assert_eq!(edited, t.model());
        t.capture("save-refused");
        t.ui("file", json!({"command":"close"}));
        pause(450);
        t.capture("unsaved");
        assert!(t.control(&["Save"], None).is_some());
        t.click(&["Cancel"]);
        pause(300);
        assert_eq!(edited, t.model());
        t.save("Recovered580");
        assert!(t.directory.join("Recovered580.limo").is_file());
        assert_eq!(fs::read(&occupied).unwrap(), bytes);
        assert_eq!(t.model()["holes"][0]["diameter"], 5.8);
        t.capture("new-file");
    });
}

#[test]
#[ignore = "reorder two independent steps and restore both components across Undo and Redo"]
fn standard_help_history_undo() {
    private_display("slider-stop", "dark", 1.5, |t| {
        let before = t.model();
        let original = &before["document"]["history"];
        open_history_menu(t, "Slide");
        t.capture("slide-menu");
        t.click(&["Move earlier"]);
        pause(700);
        t.capture("slide-ahead");
        let changed = t.model();
        let history = &changed["document"]["history"];
        let order = |h: &Value| {
            h["features"]
                .as_array()
                .unwrap()
                .iter()
                .map(|s| s["name"].as_str().unwrap().to_owned())
                .collect::<Vec<_>>()
        };
        assert_eq!(order(history), ["Base", "Slide", "Extrude1", "Extrude2"]);
        assert_eq!(history["rollback_index"], 4);
        assert_eq!(changed["assembly"], before["assembly"]);
        motion(t);
        for (prefix, expected) in [("Undo", original), ("Redo", history), ("Undo", original)] {
            t.click(&[prefix]);
            // Undo and Redo replace the published session. The earlier id is stale.
            t.attach_new();
            pause(350);
            let state = t.model();
            let result = &state["document"]["history"];
            eprintln!("After {prefix} order {:?}", order(result));
            assert_eq!(order(result), order(expected));
            assert_eq!(result["rollback_index"], 4);
            assert_eq!(state["assembly"], before["assembly"]);
            let scene = t.tool("solid_scene", json!({}));
            assert_eq!(scene["errors"], json!([]));
            let bodies = scene["bodies"].as_array().unwrap();
            assert_eq!(bodies.len(), 2);
            for body in bodies {
                assert_eq!(body["faces"].as_array().unwrap().len(), 6);
                assert_eq!(body["edges"].as_array().unwrap().len(), 12);
            }
        }
        t.capture("undo-complete");
        t.save("Returned");
    });
}

#[test]
#[ignore = "pan and orbit on the scaled native canvas, then recover the pick through Top and Fit"]
fn standard_help_navigation() {
    private_display("print-fit", "light", 1.5, |t| {
        let before = t.model();
        let initial = t.ui("inspect", json!({}));
        // Input uses logical client coordinates. Stay inside the reported
        // canvas and away from the dial and bottom toolbar at 150%.
        let canvas = initial["ui"]["canvases"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["name"] == "viewport")
            .unwrap();
        let x = canvas["x"].as_f64().unwrap() + canvas["width"].as_f64().unwrap() * 0.375;
        let y = canvas["y"].as_f64().unwrap() + canvas["height"].as_f64().unwrap() * 0.4;
        t.click(&["Top", "Top view"]);
        pause(800);
        t.click(&["Fit"]);
        t.capture("top");
        for (shift, name) in [(false, "panned"), (true, "orbited")] {
            let reply=t.ui("viewport",json!({"gesture":"drag","button":"middle","shift":shift,"point":[x,y],"to":[x+75.,y+45.]}));
            assert_eq!(reply["value"]["navigation"], true, "{name}");
            t.capture(name);
            assert_eq!(before, t.model());
        }
        t.click(&["Front", "Front view"]);
        t.capture("front");
        t.click(&["Top", "Top view"]);
        pause(750);
        t.click(&["Fit"]);
        t.capture("return-top");
        t.click(&["Measure"]);
        t.ui("viewport", json!({"gesture":"move","world":[18.15,10.,8.]}));
        t.capture("hover");
        t.ui(
            "viewport",
            json!({"gesture":"click","world":[18.15,10.,8.]}),
        );
        expect_reading(t, "Copy Diameter: 6.300 mm");
        t.click(&["Close Measure"]);
        assert_eq!(before, t.model());
        assert!(t.ui("inspect", json!({}))["state"]["annie"].is_null());
    });
}

fn section_field(t: &mut Trial, label: &str, value: &str) {
    let field = t
        .control(&[label], None)
        .unwrap_or_else(|| panic!("Missing {label}"));
    t.ui("set_value", json!({"target":field,"value":value}));
}

fn section_ready(t: &mut Trial) {
    // Export availability is fenced by the completed generation. Don't copy.
    let end = Instant::now() + Duration::from_secs(12);
    while t.control(&["Copy section SVG"], None).is_none() {
        assert!(
            Instant::now() < end,
            "Section did not finish: {:?}",
            t.controls()
        );
        pause(125);
    }
}

fn section_article(t: &mut Trial) {
    t.click(&["Help"]);
    t.click(&["Find a tool"]);
    let wanted = "Solid · Inspect the bracket with a section";
    for query in ["look inside", "cutaway", "section analysis"] {
        let field = t.control(&["Search Help"], Some("textbox")).unwrap();
        t.ui("set_value", json!({"target":field,"value":query}));
        pause(250);
        assert!(t.control(&[wanted], None).is_some(), "{query}");
        let docs = t.tool(
            "cad_help",
            json!({"action":"search","query":query,"limit":5}),
        );
        assert!(
            docs["hits"]
                .as_array()
                .unwrap()
                .iter()
                .any(|h| h["id"] == "concepts.show-me-section-analysis"),
            "{query}"
        );
    }
    t.click(&[wanted]);
    t.click(&["Instructions"]);
    let target = t
        .control(
            &["Inspect the bracket with a section: Instructions"],
            Some("region"),
        )
        .unwrap();
    let result = t.ui("key", json!({"target":target,"key":"End"}));
    assert!(result["value"]["help_scroll"].as_f64().unwrap() > 0.);
    t.capture("section-answer");
    t.click(&["Back to guided examples"]);
    assert!(t.control(&[wanted], None).is_some());
    t.click(&["Clear"]);
    t.click(&["Back to Help"]);
    t.click(&["Close example"]);
}

fn section_spans(t: &mut Trial, id: &Value, probe: f64, above: bool) -> Vec<Value> {
    let report = t.tool(
        "solid_section_review",
        json!({"body_id":id,"plane":"xy","offset_mm":4.,"probe_mm":probe,"keep_positive":above}),
    );
    report["probe_spans"].as_array().unwrap().clone()
}

#[test]
#[ignore = "Section Analysis from the compact Check menu and the direct button on disposable coupons"]
fn standard_help_section_analysis() {
    for (theme, scale) in [("light", 1.75), ("dark", 1.5), ("dark", 1.0)] {
        private_display("print-fit", theme, scale, |t| {
            let before = t.model();
            let plate = t.scene();
            if scale == 1.75 {
                section_article(t);
            }
            if scale == 1.0 {
                t.click(&["Section Analysis"]);
            } else {
                let entry = section_menu(t);
                t.ui("click", json!({"target":entry}));
            }
            section_ready(t);
            assert!(t.control(&["Close section analysis"], None).is_some());
            assert!(t.control(&["Section Analysis"], Some("menuitem")).is_none());
            section_field(t, "Section plane", "xy");
            section_ready(t);
            section_field(t, "Probe Y coordinate (optional)", "10");
            section_ready(t);
            t.click(&["Show or hide section diagram"]);
            section_ready(t);
            t.capture("section-centre");
            let centre = section_spans(t, &plate["id"], 10., false);
            assert_eq!(centre.len(), 2);
            // Nominal (30 - 6.3)/2. These are intersections with the
            // sampled contours, which need not hit both extrema exactly.
            for span in &centre {
                assert!((span["length_mm"].as_f64().unwrap() - 11.85).abs() < 0.011);
            }
            if scale > 1.0 {
                assert!(t.control(&["Retained side"], None).is_none());
                assert!(t.control(&["Body1"], None).is_none());
            }
            t.click(&["Show or hide section diagram"]);
            section_ready(t);
            section_field(t, "Retained side", "positive");
            section_ready(t);
            t.capture("section-reverse");
            assert_eq!(section_spans(t, &plate["id"], 10., true), centre);
            section_field(t, "Probe Y coordinate (optional)", "6");
            section_ready(t);
            t.capture("section-miss");
            let spans = section_spans(t, &plate["id"], 6., true);
            assert_eq!(spans.len(), 1);
            assert_eq!(spans[0]["length_mm"], 30.);
            let offset = "Z offset (document units or explicit mm/in)";
            section_field(t, offset, "12 mm");
            pause(850);
            t.capture("section-outside");
            assert!(t
                .control(&["Copy section SVG", "Show or hide section diagram"], None)
                .is_none());
            section_field(t, offset, "4 mm");
            section_ready(t);
            t.click(&["Choose section bodies"]);
            t.click(&["Clear"]);
            pause(400);
            t.capture("section-empty");
            assert!(t.control(&["Copy section SVG"], None).is_none());
            t.click(&["Select all"]);
            t.click(&["Done"]);
            section_ready(t);
            t.click(&["Close section analysis"]);
            pause(350);
            assert!(t.control(&["Body1"], None).is_some());
            assert!(t.control(&["Close section analysis"], None).is_none());
            assert_eq!(t.model(), before);
            assert_eq!(t.scene(), plate);
            assert!(t.ui("inspect", json!({}))["state"]["annie"].is_null());
        });
    }
}

fn section_menu(t: &mut Trial) -> Value {
    let current = t.ui("inspect", json!({}));
    let group = group_control(&current["ui"], "Check");
    t.ui("key", json!({"target":group["id"],"key":"Enter"}));
    pause(350);
    t.control(&["Section Analysis"], Some("menuitem"))
        .expect("Section in Check")
}

#[test]
#[ignore = "Try the same off-center probe on two saved designs whose rounded diameters agree"]
fn standard_help_section_transfer() {
    for (part, diameter) in [("rounding/OpeningA", 5.9), ("rounding/OpeningB", 6.1)] {
        private_display(part, "light", 1.75, |t| {
            let before = t.model();
            let plate = t.scene();
            assert_eq!(before["holes"][0]["diameter"], diameter);
            let entry = section_menu(t);
            t.ui("key", json!({"target":entry,"key":"Enter"}));
            section_ready(t);
            section_field(t, "Section plane", "xy");
            section_ready(t);
            section_field(t, "Probe Y coordinate (optional)", "7");
            section_ready(t);
            t.click(&["Show or hide section diagram"]);
            section_ready(t);
            t.capture("section-transfer");
            let spans = section_spans(t, &plate["id"], 7., false);
            // Center Y=10. The near-tangent chord is neither the diameter nor
            // the available clearance. Sampling magnifies error near tangency.
            if diameter < 6.0 {
                assert_eq!(spans.len(), 1);
                assert_eq!(spans[0]["length_mm"], 30.);
            } else {
                assert_eq!(spans.len(), 2);
                let gap =
                    spans[1]["start_mm"].as_f64().unwrap() - spans[0]["end_mm"].as_f64().unwrap();
                let chord = 2. * ((diameter / 2.0_f64).powi(2) - 9.).sqrt();
                eprintln!("Probe at Y7 gave {gap} mm across a nominal {chord} mm chord");
                // For this round bore, compare to an inscribed contour
                // inset by the requested 0.01 mm deflection.
                let inner = 2. * ((diameter / 2. - 0.01).powi(2) - 9.).sqrt();
                assert!(gap >= inner - 1e-6 && gap <= chord + 1e-6);
            }
            t.click(&["Close section analysis"]);
            assert_eq!(t.model(), before);
            assert_eq!(t.scene(), plate);
            assert!(t.ui("inspect", json!({}))["state"]["annie"].is_null());
        });
    }
}

fn open_history_menu(t: &mut Trial, label: &str) {
    let target = t.control(&[label], None).expect("feature chip");
    t.ui("context_menu", json!({"target":target}));
    pause(350);
}
#[test]
#[ignore = "real History menu rejection and return in a private Windows copy"]
fn standard_help_history_recovery() {
    private_display("print-fit", "light", 1.75, |t| {
        let before = t.model();
        t.click(&["Collapse Bodies"]);
        assert!(t.control(&["Body1"], None).is_none());
        t.click(&["Expand Bodies"]);
        assert!(t.control(&["Body1"], None).is_some());
        open_history_menu(t, "Hole1");
        t.capture("end-menu");
        assert!(t
            .control(
                &["Roll forward after", "Roll forward to end", "Move later"],
                None
            )
            .is_none());
        t.click(&["Delete feature…"]);
        t.capture("warn");
        t.click(&["Cancel"]);
        assert_eq!(before, t.model());
        open_history_menu(t, "Hole1");
        t.click(&["Rename feature"]);
        let field = t.control(&["Feature name"], Some("textbox")).unwrap();
        t.ui("set_value", json!({"target":field,"value":"  "}));
        t.capture("blank-name");
        assert!(t.control(&["Rename"], None).is_none());
        let field = t.control(&["Feature name"], Some("textbox")).unwrap();
        t.ui(
            "set_value",
            json!({"target":field,"value":"Pin entrance — leave room for the printed shaft"}),
        );
        t.capture("long-name");
        t.click(&["Cancel"]);
        assert_eq!(before, t.model());
        open_history_menu(t, "Hole1");
        t.click(&["Roll back before"]);
        pause(650);
        assert_eq!(t.model()["document"]["history"]["rollback_index"], 2);
        open_history_menu(t, "Hole1");
        t.capture("earlier-menu");
        assert!(t
            .control(&["Move earlier", "Roll back before"], None)
            .is_none());
        t.click(&["Roll forward to end"]);
        pause(650);
        assert_eq!(
            before["document"]["history"],
            t.model()["document"]["history"]
        );
        open_history_menu(t, "Hole1");
        let target = t.control(&["Move earlier"], None).expect("move one place");
        let r = t.tool(
            "cad_interface",
            json!({"action":"click","target":target,"session_id":t.session}),
        );
        assert_eq!(r["status"], "failed");
        assert!(
            r["error"].as_str().is_some_and(
                |reason| reason.contains("cannot move Hole1 before its dependency Extrude1")
            ),
            "{}",
            r["error"]
        );
        assert_eq!(r["presented"], false);
        assert_eq!(r["active_session_id"], t.session);
        pause(900);
        t.capture("dependency");
        t.click(&["Close menu"]);
        pause(350);
        assert!(t.control(&["Move earlier"], None).is_none());
        assert!(t.scene()["edges"]
            .as_array()
            .unwrap()
            .iter()
            .any(|e| e["circle"]["radius"] == 3.15));
        t.capture("dependency-return");
        assert_eq!(
            t.model()["document"]["history"],
            before["document"]["history"]
        );
        assert_eq!(t.model()["holes"], before["holes"]);
        t.save("Recovered");
    });
}

#[test]
#[ignore = "verify both published assemblies independently of the creation session"]
fn standard_help_reopen_frames() {
    for (name, points, distance, x, y) in [
        (
            "frames/QuarterTurn",
            [[0., 20., 8.], [20., 35., 8.]],
            25,
            15,
            -20,
        ),
        (
            "frames/TwoStops",
            [[27., 0., 10.], [36., 12., 10.]],
            15,
            -12,
            9,
        ),
    ] {
        private_run(name, |t| {
            let before = t.model();
            let document = t.tool("assembly_document", json!({}));
            let pair = document["component_structure"]["occurrences"]
                .as_array()
                .unwrap();
            assert_eq!(pair.len(), 2);
            assert_ne!(pair[0]["id"], pair[1]["id"]);
            assert_eq!(pair[0]["component_id"], pair[1]["component_id"]);
            t.click(&["Top", "Top view"]);
            pause(680);
            t.click(&["Fit"]);
            pause(600);
            t.click(&["Measure"]);
            measure_choice(t, "Selection filter", "vertex");
            for point in points {
                t.ui("viewport", json!({"gesture":"click","world":point}));
                pause(400);
            }
            measure_choice(t, "XYZ delta", "second");
            t.capture("reopened");
            expect_reading(t, &format!("Copy Minimum distance: {distance}.000 mm"));
            expect_reading(t, &format!("Copy Δ X: {x}.000 mm"));
            expect_reading(t, &format!("Copy Δ Y: {y}.000 mm"));
            t.click(&["Close Measure"]);
            assert_eq!(before, t.model());
            let changed = t.tool("assembly_set_occurrence_pose", json!({"occurrence_id":pair[1]["id"],"local_pose":{"translation":[60.,0.,0.],"rotation":[0.,0.,0.,1.]}}));
            assert!(!changed.is_null());
            pause(500);
            let new = t.tool("assembly_document", json!({}));
            let updated = &new["component_structure"]["occurrences"];
            assert_eq!(updated[0], pair[0]);
            assert_eq!(
                updated[1]["local_pose"]["translation"][0].as_f64(),
                Some(60.)
            );
            t.save("Moved");
        });
    }
}

#[test]
#[ignore = "Measure on a Browser body, miss a vertex, recover and roll history both ways"]
fn standard_help_measure_history() {
    private_display("print-fit", "dark", 1.75, |t| {
        let original = t.model();
        t.click(&["Top", "Top view"]);
        pause(680);
        t.click(&["Body1", "Body 1"]);
        t.click(&["Measure"]);
        t.capture("from-browser");
        expect_reading(t, "Copy Size X: 30.000 mm");
        measure_choice(t, "Selection filter", "vertex");
        for (i, point) in [[0., 0., 8.], [9., 6., 8.], [0., 20., 8.]]
            .into_iter()
            .enumerate()
        {
            t.ui("viewport", json!({"gesture":"click","world":point}));
            pause(480);
            if i == 1 {
                t.capture("missed-vertex");
                expect_reading(t, "Copy Position X: 0.000 mm");
                assert!(!t
                    .controls()
                    .iter()
                    .any(|s| s.starts_with("Copy Minimum distance")));
            }
        }
        expect_reading(t, "Copy Minimum distance: 20.000 mm");
        t.capture("recovered");
        t.click(&["Close Measure"]);
        pause(350);
        t.capture("restored-pick");
        assert_eq!(original, t.model());
        t.click(&["Hide Body1", "Hide Body 1"]);
        pause(400);
        t.capture("hidden-body");
        assert_eq!(
            original["document"]["history"],
            t.model()["document"]["history"]
        );
        t.click(&["Show Body1", "Show Body 1"]);
        pause(400);
        t.capture("visible-body");
        assert_eq!(
            original["document"]["history"],
            t.model()["document"]["history"]
        );
        t.click(&["Previous feature"]);
        pause(550);
        assert_eq!(t.model()["document"]["history"]["rollback_index"], 2);
        assert!(!t.scene()["edges"]
            .as_array()
            .unwrap()
            .iter()
            .any(|e| e["circle"].is_object()));
        t.capture("earlier");
        t.click(&["Next feature"]);
        pause(550);
        assert_eq!(t.model()["document"]["history"]["rollback_index"], 3);
        assert!(t.scene()["edges"]
            .as_array()
            .unwrap()
            .iter()
            .any(|e| e["circle"]["radius"] == 3.15));
        t.capture("returned");
        assert!(t.ui("inspect", json!({}))["state"]["annie"].is_null());
        t.save("Returned");
    });
}

#[test]
#[ignore = "create a second, independently editable challenge with a different turn"]
fn standard_help_frame_transfer() {
    private_run("independent-square", |t| {
        t.click(&["Turn Annie on"]);
        t.resize(false, false, 27, [27., 25., 10.]);
        t.click(&["Turn Annie off"]);
        let assembly = t.tool("assembly_document", json!({}));
        let original = &assembly["component_structure"]["occurrences"][0];
        let q = std::f64::consts::FRAC_1_SQRT_2;
        let turned = t.tool(
            "assembly_create_occurrence",
            json!({
                "component_id":original["component_id"],"name":"Clockwise",
                "local_pose":{"translation":[36.,39.,0.],"rotation":[0.,0.,-q,q]}
            }),
        );
        assert_ne!(original["id"], turned["id"]);
        pause(650);
        t.save("TwoStops");
        let original = t.model();
        t.click(&["Top", "Top view"]);
        pause(680);
        t.click(&["Fit"]);
        pause(650);
        t.click(&["Measure"]);
        measure_choice(t, "Selection filter", "vertex");
        for point in [[27., 0., 10.], [36., 12., 10.]] {
            t.ui("viewport", json!({"gesture":"click","world":point}));
            pause(420);
        }
        for (frame, x, y) in [("global", 9, 12), ("second", -12, 9)] {
            measure_choice(t, "XYZ delta", frame);
            t.capture(frame);
            expect_reading(t, "Copy Minimum distance: 15.000 mm");
            expect_reading(t, &format!("Copy Δ X: {x}.000 mm"));
            expect_reading(t, &format!("Copy Δ Y: {y}.000 mm"));
        }
        t.click(&["Close Measure"]);
        assert_eq!(original, t.model());
    });
}

#[test]
#[ignore = "two instances of the same editable part in an isolated Windows window"]
fn standard_help_rotated_frame() {
    private_run("print-fit", |t| {
        let assembly = t.tool("assembly_document", json!({}));
        let original = &assembly["component_structure"]["occurrences"][0];
        assert!(original["component_id"].is_number());
        let q = std::f64::consts::FRAC_1_SQRT_2;
        let turned = t.tool(
            "assembly_create_occurrence",
            json!({
                "component_id":original["component_id"],"name":"Quarter turn",
                "local_pose":{"translation":[20.,35.,0.],"rotation":[0.,0.,q,q]}
            }),
        );
        assert_ne!(original["id"], turned["id"]);
        pause(650);
        t.save("QuarterTurn");
        let before = t.model();
        t.click(&["Top", "Top view"]);
        pause(680);
        t.click(&["Fit"]);
        pause(650);
        t.capture("two-frames");
        t.click(&["Measure"]);
        measure_choice(t, "Selection filter", "vertex");
        // Same 20 by 15 offset, expressed in either occurrence's coordinates.
        let points = [[0., 20., 8.], [20., 35., 8.]];
        for (reverse, global, local) in
            [(false, [20, 15], [15, -20]), (true, [-20, -15], [-15, 20])]
        {
            t.click(&["Clear measurement selections"]);
            for index in [usize::from(reverse), usize::from(!reverse)] {
                t.ui(
                    "viewport",
                    json!({"gesture":"click", "world":points[index]}),
                );
                pause(420);
            }
            for (frame, expected) in [
                ("global", global),
                ("first", if reverse { local } else { global }),
                ("second", if reverse { global } else { local }),
            ] {
                measure_choice(t, "XYZ delta", frame);
                let order = if reverse { "return" } else { "out" };
                t.capture(&format!("{order}-{frame}"));
                expect_reading(t, "Copy Minimum distance: 25.000 mm");
                for (axis, value) in ["X", "Y"].into_iter().zip(expected) {
                    expect_reading(t, &format!("Copy Δ {axis}: {value}.000 mm"));
                }
            }
        }
        t.click(&["Close Measure"]);
        assert_eq!(before, t.model());
        assert!(t.ui("inspect", json!({}))["state"]["annie"].is_null());
    });
}

#[test]
#[ignore = "consistency between local coaching context and rendered choices"]
fn annie_visible_readings() {
    private_display("print-fit", "light", 1.5, |t| {
        let original = t.model();
        t.click(&["Turn Annie on"]);
        t.click(&["Top", "Top view"]);
        pause(680);
        t.click(&["Measure"]);
        t.ui(
            "viewport",
            json!({"gesture":"click","world":[18.15,10.,8.]}),
        );
        expect_reading(t, "Copy Diameter: 6.300 mm");
        for (unit, factor) in [("none", 1.0), ("mm", 1.0), ("in", 25.4), ("cm", 10.0)] {
            measure_choice(t, "Secondary units", unit);
            for places in 0..=6 {
                measure_choice(t, "Precision", &places.to_string());
                let mut expected = format!("{:.places$} mm", 6.3);
                if factor != 1.0 {
                    expected.push_str(&format!(" ({:.places$} {unit})", 6.3 / factor));
                }
                expect_reading(t, &format!("Copy Diameter: {expected}"));
                let v = t.ui("inspect", json!({}));
                let display = &v["state"]["annie"]["workbench"]["measure"]["display"];
                assert_eq!(display["reading"]["shown"], expected);
                assert_eq!(display["reading"]["metric"], "6.3 mm");
                assert_eq!(display["precision"], places.to_string());
                assert_eq!(display["secondary"], unit);
                if unit == "in" && places == 0 {
                    assert_eq!(display["reading"]["finer"], "6.300 mm (0.248 in)");
                    t.capture("zero-inches");
                }
            }
        }
        measure_choice(t, "Secondary units", "none");
        measure_choice(t, "Precision", "3");
        for show in [false, true] {
            t.click(&["Show snap points"]);
            pause(250);
            let v = t.ui("inspect", json!({}));
            assert_eq!(
                v["state"]["annie"]["workbench"]["measure"]["display"]["snap_points"],
                show
            );
        }
        measure_choice(t, "Selection filter", "vertex");
        for y in [0., 20.] {
            t.ui("viewport", json!({"gesture":"click","world":[0.,y,8.]}));
            pause(360);
        }
        for frame in ["none", "global", "first", "second"] {
            measure_choice(t, "XYZ delta", frame);
            expect_reading(t, "Copy Minimum distance: 20.000 mm");
            let v = t.ui("inspect", json!({}));
            let display = &v["state"]["annie"]["workbench"]["measure"]["display"];
            assert_eq!(display["delta"], frame);
            assert_eq!(display["reading"]["metric"], "20 mm");
            assert_eq!(display["filter"], "vertex");
            assert_eq!(
                t.control(&["Copy Δ Y: 20.000 mm"], None).is_some(),
                frame != "none"
            );
        }
        measure_choice(t, "Selection filter", "geometry");
        t.ui(
            "viewport",
            json!({"gesture":"click","world":[18.15,10.,8.]}),
        );
        expect_reading(t, "Copy Diameter: 6.300 mm");
        measure_choice(t, "Precision", "0");
        measure_choice(t, "Secondary units", "in");
        expect_reading(t, "Copy Diameter: 6 mm (0 in)");
        t.click(&["Close Measure"]);
        t.click(&["Ask Annie about this design locally"]);
        ask_local(t, "Why does it say zero inches?", "6.300 mm (0.248 in)");
        check_local(t, "6 mm (0 in)");
        t.capture("fractional");
        t.click(&["Close answer"]);
        assert_eq!(original, t.model());
    });
}

#[test]
#[ignore = "checks a rounded nonzero secondary unit in an ordinary private document"]
fn annie_secondary_digits() {
    private_display("print-fit", "light", 1.75, |t| {
        let before = t.model();
        t.click(&["Turn Annie on"]);
        t.click(&["Top", "Top view"]);
        pause(680);
        t.click(&["Measure"]);
        measure_choice(t, "Selection filter", "vertex");
        for y in [0., 20.] {
            t.ui("viewport", json!({"gesture":"click","world":[0.,y,8.]}));
            pause(360);
        }
        measure_choice(t, "Precision", "0");
        measure_choice(t, "Secondary units", "in");
        expect_reading(t, "Copy Minimum distance: 20 mm (1 in)");
        t.click(&["Close Measure"]);
        t.click(&["Ask Annie about this design locally"]);
        t.click(&["Last measure"]);
        t.click(&["Explain the digits"]);
        check_local(t, "20 mm (1 in)");
        check_local(t, "20.000 mm (0.787 in)");
        t.capture("second-unit");
        t.click(&["Close answer"]);
        assert_eq!(before, t.model());
    });
}

#[test]
#[ignore = "explicit questions stay actionable on short scaled Browser panels"]
fn annie_scaled_ask_here() {
    private_display("rounding/OpeningB", "dark", 1.75, |t| {
        let original = t.model();
        t.click(&["Turn Annie on"]);
        t.click(&["Top", "Top view"]);
        pause(680);
        t.click(&["Measure"]);
        t.ui(
            "viewport",
            json!({"gesture":"click","world":[18.05,10.,8.]}),
        );
        expect_reading(t, "Copy Diameter: 6.100 mm");
        measure_choice(t, "Precision", "0");
        measure_choice(t, "Secondary units", "in");
        expect_reading(t, "Copy Diameter: 6 mm (0 in)");
        t.click(&["Close Measure"]);
        t.click(&["Ask Annie about this design locally"]);
        t.click(&["Last measure"]);
        t.capture("compact-last");
        t.click(&["Explain the digits"]);
        check_local(t, "6.100 mm (0.240 in)");
        t.capture("compact-digits");
        // The report survives closing Measure, but a point picked inside it
        // is not a current selection. Don't guess whether this is a bore.
        ask_local(t, "Would a 6 mm pin fit?", "inner circular rim");
        t.capture("compact-no-pick");
        t.click(&["Close answer"]);
        t.ui(
            "viewport",
            json!({"gesture":"click","world":[18.05,10.,8.]}),
        );
        pause(350);
        t.click(&["Ask Annie about this design locally"]);
        ask_local(t, "Would a 6 mm pin fit?", "0.05 mm on each side");
        t.capture("compact-fit");
        let source = t.session.clone();
        t.click(&["Read aloud"]);
        pause(300);
        assert!(t.control(&["Stop voice"], None).is_some());
        t.capture("compact-speaking");
        t.click(&["Stop voice"]);
        ask_local(t, "Why does it say zero inches?", "6.100 mm (0.240 in)");
        t.click(&["Close answer"]);
        pause(300);
        assert!(t.control(&["Type a question"], None).is_none());
        t.click(&["Ask Annie about this design locally"]);
        t.click(&["Last measure"]);
        t.click(&["Read aloud"]);
        pause(350);
        t.ui("file", json!({"command":"new"}));
        t.attach_published(false);
        assert_ne!(source, t.session);
        assert!(t.control(&["Close answer", "Stop voice"], None).is_none());
        t.click(&[
            "Give a printed pin room",
            "Practice.limo",
            "Practice",
            "Previous document",
        ]);
        t.attach_new();
        assert_eq!(source, t.session);
        assert!(t.control(&["Close answer", "Stop voice"], None).is_none());
        t.capture("compact-back");
        assert_eq!(t.model(), original);
    });
}

#[test]
#[ignore = "checks paper records and printable supplements without a printer or file picker"]
fn annie_partner_sheet() {
    for (theme, scale) in [("dark", 1.), ("light", 1.75)] {
        private_display("axle", theme, scale, |t| {
            let initial = t.model();
            t.click(&["Help"]);
            t.click(&["Annie’s workshop"]);
            t.sheet("R1 · Partner record", "partner-sheet");
            assert!(t.control(&["Save sheet PDF"], None).is_some());
            assert!(t.control(&["Open CAD job", "Save book"], None).is_none());
            t.click(&["Next sheet"]);
            pause(750);
            assert!(t.control(&["Save lids"], None).is_some());
            assert!(t.control(&["Save sheet PDF"], None).is_none());
            t.click(&["Previous sheet"]);
            pause(750);
            assert!(t.control(&["Save sheet PDF"], None).is_some());
            t.capture("partner-return");
            t.click(&["Contents"]);
            t.click(&["Help guides"]);
            t.click(&["Close example"]);
            assert_eq!(t.model(), initial);
            assert!(t.ui("inspect", json!({}))["state"]["annie"].is_null());
        });
    }
}

#[test]
#[ignore = "checks the printable partner challenge in ordinary Help with Annie off"]
fn annie_rounding_sheet() {
    private_run("axle", |t| {
        let original = t.model();
        t.click(&["Help"]);
        t.click(&["Annie’s workshop"]);
        t.capture("kit-contents");
        t.sheet("A2c · Both say six", "number-line");
        assert!(t.control(&["Save sheet PDF"], None).is_some());
        assert!(t.control(&["Save 3D kit"], None).is_some());
        assert!(t.control(&["Open CAD job"], None).is_none());
        t.click(&["Next sheet"]);
        pause(550);
        t.capture("turn-axes");
        assert!(t.control(&["Save sheet PDF"], None).is_some());
        assert!(t.control(&["Save 3D kit"], None).is_some());
        assert!(t.control(&["Open CAD job"], None).is_none());
        assert!(t.control(&["Print sheet"], None).is_some());
        t.click(&["Next sheet"]);
        pause(450);
        t.capture("hole-view");
        assert!(t.control(&["Save 3D kit"], None).is_some());
        t.click(&["Next sheet"]);
        pause(450);
        assert!(t.control(&["Save 3D kit"], None).is_none());
        t.click(&["Previous sheet"]);
        t.click(&["Contents"]);
        t.click(&["Help guides"]);
        t.click(&["Close example"]);
        assert_eq!(t.model(), original);
        assert!(t.ui("inspect", json!({}))["state"]["annie"].is_null());
    });
}

#[test]
#[ignore = "reopens the two published diameter challenges and reverses each decision"]
fn annie_reopen_rounding_pair() {
    for (part, initial, changed) in [
        ("rounding/OpeningA", 5.9, 6.1),
        ("rounding/OpeningB", 6.1, 5.9),
    ] {
        private_run(part, |t| {
            for diameter in [initial, changed] {
                if diameter == changed {
                    t.bore(changed);
                }
                let model = t.model();
                assert_eq!(model["holes"][0]["diameter"], diameter);
                assert_eq!(model["holes"][0]["extent"]["type"], "through_all");
                let scene = t.scene();
                for end in [0., 8.] {
                    assert!(
                        scene["edges"].as_array().unwrap().iter().any(|edge| {
                            let ring = &edge["circle"];
                            ring["closed"] == true
                                && ring["radius"]
                                    .as_f64()
                                    .is_some_and(|r| (2. * r - diameter).abs() < 1e-6)
                                && ring["center"]["z"]
                                    .as_f64()
                                    .is_some_and(|z| (z - end).abs() < 1e-6)
                        }),
                        "{part} needs a {diameter} mm rim at {end} mm"
                    );
                }
            }
            t.save("Reversed");
        });
    }
}

#[test]
#[ignore = "compares independent edits that round to the same displayed diameter"]
fn annie_rounding_transfer() {
    for (d, answer, name) in [
        (5.9, "0.1 mm wider", "Small"),
        (6.1, "0.05 mm on each side", "Large"),
    ] {
        private_run("print-fit", |t| {
            t.click(&["Turn Annie on"]);
            t.bore(d);
            t.click(&["Top", "Top view"]);
            pause(680);
            let before = t.model();
            t.ui(
                "viewport",
                json!({"gesture":"click","world":[15. + d/2.,10.,8.]}),
            );
            pause(350);
            t.click(&["Ask Annie about this design locally"]);
            t.click(&["Measure pick"]);
            expect_reading(t, &format!("Copy Diameter: {d:.3} mm"));
            measure_choice(t, "Precision", "0");
            expect_reading(t, "Copy Diameter: 6 mm");
            t.click(&["Close Measure"]);
            t.click(&["Ask Annie about this design locally"]);
            t.click(&["Last measure"]);
            t.click(&["Explain the digits"]);
            check_local(t, "Last Diameter showed 6 mm");
            check_local(t, &format!("{d} mm"));
            t.capture("rounded");
            ask_local(t, "Would a 6 mm pin fit?", answer);
            t.capture("verdict");
            assert_eq!(before, t.model());
            t.click(&["Close answer"]);
            t.save(name);
        });
    }
}
