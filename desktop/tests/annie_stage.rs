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
        let response = self.request("tools/call", json!({"name":name,"arguments":args}));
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
                        .is_some_and(|doc| doc["extrudes"][0].is_object())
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
                    if r["status"] == "applied" {
                        return;
                    }
                    break;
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
    let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_owned();
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let directory = repo
        .join("target/annie-learning")
        .join(format!("stage-{stamp}-{}", std::process::id()));
    eprintln!("{}", directory.display());
    fs::create_dir_all(directory.parent().unwrap()).unwrap();
    fs::create_dir(&directory).unwrap();
    for sub in ["config", "sessions"] {
        fs::create_dir(directory.join(sub)).unwrap();
    }
    fs::write(
        directory.join("config/app-preferences.json"),
        br#"{"schema_version":1,"theme":"dark","locale":"en","ui_scale":1,"annie":false}"#,
    )
    .unwrap();
    let sample = repo.join("examples/annie/axle.limo");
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
    t.click(&["Turn Annie on"]);
    t.capture("dock");
    let axle = t.model();
    t.click(&["Help"]);
    t.click(&["Annie’s workshop"]);
    t.capture("contents");
    assert!(t.controls().iter().any(|s| s == "Save workbook PDF"));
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
    assert_eq!(fs::read(&fixture).unwrap(), data);
    assert_eq!(fs::read(sample).unwrap(), data);
    t.ui(
        "file",
        json!({"command":"save","path":t.directory.join("Result.limo")}),
    );
    t.click(&["Turn Annie on"]);
    t.click(&["Help"]);
    t.click(&["Annie’s workshop"]);
    t.sheet("B2 · Twins with a secret", "twins");
    t.click(&["Open CAD job"]);
    t.click(&["Run in new design"]);
    t.attach_new();
    t.await_step("B2", "predict");
    t.click(&["Stays put"]);
    t.click(&["Grows"]);
    t.await_step("B2", "practice");
    t.resize(true, false, 26, [26., 26., 10.]);
    t.await_step("B2", "adjust");
    t.click(&["Questions"]);
    t.ask("My part", "width", "26 mm", "edit");
    t.click(&["Back to task"]);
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
    t.resize(false, false, 27, [27., 25., 10.]);
    t.await_step("B2b", "transfer");
    t.click(&["No"]);
    t.await_step("B2b", "complete");
    t.capture("shelf");
    t.ui(
        "file",
        json!({"command":"save","path":t.directory.join("Shelf.limo")}),
    );
    assert_eq!(fs::read(&fixture).unwrap(), data);
    assert_eq!(
        fs::read(repo.join("examples/annie/axle.limo")).unwrap(),
        data
    );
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
