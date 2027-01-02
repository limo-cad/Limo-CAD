//! Verify the shipped binary in a disposable home, without the source tree at runtime.
use super::{package_command, Client, Options, SessionDirectory};
use anyhow::{bail, ensure, Context, Result};
use serde_json::{json, Value};
use std::{
    fs,
    process::Stdio,
    time::{Duration, Instant},
};

const WORKFLOW: &str = "concepts.agent-mcp-workflow";

pub(super) fn verify(
    options: &Options,
    sessions: &SessionDirectory,
    client: &mut Client,
    initialization: &Value,
) -> Result<Value> {
    let mut ids = Vec::new();
    let mut page = Value::Null;
    for id in [
        WORKFLOW,
        "concepts.show-me-sketch-circle",
        "concepts.show-me-sketch-rectangle",
        "concepts.validate-before-show",
    ] {
        let reply = client.call("cad_help", json!({"action":"get","id":id}))?;
        ensure!(
            reply["id"] == id
                && reply["truncated"] == false
                && reply["body"].as_str().is_some_and(|s| !s.is_empty()),
            "Incomplete packaged Help page {id}"
        );
        ids.push(id);
        if id == WORKFLOW {
            page = reply;
        }
    }
    let source =
        include_str!("../../../knowledge/concepts/agent-mcp-workflow.md").replace("\r\n", "\n");
    let (_, body) = source
        .split_once("\n---\n")
        .context("Workflow front matter")?;
    ensure!(
        page["body"] == body.trim(),
        "Package has a different workflow from the release source"
    );
    let description = page["description"]
        .as_str()
        .context("Workflow description")?;
    let expected = format!(
        "---\nname: limo-cad\ndescription: {}\n---\n\n{}\n",
        serde_json::to_string(description)?,
        body.trim()
    );

    let profile = tempfile::tempdir()?;
    let home = profile.path();
    let mut setup = options.clone();
    setup.arguments.retain(|a| a != "--headless");
    let run = |verb: &str| -> Result<Value> {
        let output = home.join("report.json");
        let mut child = package_command(&setup, sessions, false)?
            .args(["--agent-skill", verb, "codex"])
            .env("HOME", home)
            .env("USERPROFILE", home)
            .current_dir(home)
            .stdin(Stdio::null())
            .stdout(fs::File::create(&output)?)
            .spawn()?;
        let start = Instant::now();
        loop {
            if let Some(status) = child.try_wait()? {
                ensure!(status.success(), "Skill {verb} exited with {status}");
                break;
            }
            if start.elapsed() >= options.timeout {
                let _ = child.kill();
                let _ = child.wait();
                bail!("Timed out during packaged skill {verb}");
            }
            std::thread::sleep(Duration::from_millis(25));
        }
        serde_json::from_slice(&fs::read(output)?).context("Read packaged skill report")
    };
    let directory = home.join(".agents/skills/limo-cad");
    let preview = run("preview")?;
    ensure!(
        preview["action"] == "install"
            && preview["preview"] == true
            && !home.join(".agents").exists(),
        "Expected a read-only first-install preview"
    );
    let install = run("install")?;
    let file = directory.join("SKILL.md");
    ensure!(
        install["action"] == "install" && fs::read_to_string(&file)? == expected,
        "Installed skill differs from packaged Help"
    );
    let receipt: Value = serde_json::from_slice(&fs::read(directory.join(".limo-cad.json"))?)?;
    let version = initialization["serverInfo"]["version"]
        .as_str()
        .context("Package version")?;
    ensure!(
        receipt == install["bundled"]
            && receipt == preview["bundled"]
            && receipt["build"] == version
            && receipt["help_id"] == WORKFLOW
            && receipt["sha256"] == crate::hash::file(&file)?,
        "Mismatched skill receipt"
    );
    ensure!(
        run("install")?["action"] == "unchanged",
        "Repeated setup changed skill"
    );
    ensure!(
        run("remove")?["action"] == "remove" && !directory.exists(),
        "Skill removal failed"
    );
    Ok(json!({"receipt":receipt,"help_ids":ids,"lifecycle_verified":true}))
}
