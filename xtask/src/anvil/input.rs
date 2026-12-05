use super::Options;
use crate::replay::Client;
use anyhow::{ensure, Context, Result};
use limo_cad_project_file::{ProjectArchive, LEGACY_FORMAT, PREVIOUS_FORMAT, PROJECT_FORMAT};
use serde_json::{json, Map, Value};
use std::{
    fs::File,
    io::Read,
    path::{Path, PathBuf},
    process::Command,
    sync::Arc,
    time::Duration,
};

const MODEL_LIMIT: usize = 32 * 1024 * 1024;
const SOURCE_LIMIT: usize = 8 * 1024;
const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Design {
    pub model: Option<Arc<Map<String, Value>>>,
    pub source: Option<String>,
    pub revision: Option<u64>,
}

pub(super) struct Observer {
    project: Option<PathBuf>,
    source: Option<PathBuf>,
    live: Option<Live>,
}

impl Observer {
    pub(super) fn validate_files(options: &Options) -> Result<()> {
        for path in &options.projects {
            read_project(path)?;
        }
        if let Some(path) = &options.source {
            read_source(path)?;
        }
        Ok(())
    }

    pub(super) fn new(options: &Options, project: Option<&Path>) -> Result<Self> {
        let live = match (&options.server, &options.session) {
            (Some(server), Some(session)) => {
                Some(Live::attach(server, &options.server_args, session)?)
            }
            _ => None,
        };
        Ok(Self {
            project: project.map(Path::to_path_buf),
            source: options.source.clone(),
            live,
        })
    }

    pub(super) fn read(&mut self) -> Result<Option<Design>> {
        let (model, revision) = if let Some(live) = &mut self.live {
            let Some((revision, model)) = live.read()? else {
                return Ok(None);
            };
            (Some(model), Some(revision))
        } else {
            (
                self.project
                    .as_deref()
                    .map(read_project)
                    .transpose()?
                    .map(Arc::new),
                None,
            )
        };
        let source = self.source.as_deref().map(read_source).transpose()?;
        Ok(Some(Design {
            model,
            source,
            revision,
        }))
    }
}

fn read_source(path: &Path) -> Result<String> {
    String::from_utf8(read_file(path, SOURCE_LIMIT)?).context("Design source must be UTF-8")
}

fn read_project(path: &Path) -> Result<Map<String, Value>> {
    let bytes = read_file(path, MODEL_LIMIT)?;
    if path
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("limo"))
    {
        let archive =
            ProjectArchive::decode_with_limits(bytes, MODEL_LIMIT as u64, MODEL_LIMIT as u64)?;
        return parse_model(archive.model_json());
    }
    parse_model(std::str::from_utf8(&bytes)?)
}

fn read_file(path: &Path, limit: usize) -> Result<Vec<u8>> {
    let file = File::open(path).with_context(|| format!("Open {}", path.display()))?;
    ensure!(
        file.metadata()?.is_file(),
        "Expected a regular file at {}",
        path.display()
    );
    let mut data = Vec::new();
    file.take(limit as u64 + 1).read_to_end(&mut data)?;
    ensure!(
        data.len() <= limit,
        "{} exceeds {limit} bytes",
        path.display()
    );
    Ok(data)
}

fn parse_model(text: &str) -> Result<Map<String, Value>> {
    ensure!(
        text.len() <= MODEL_LIMIT,
        "Project model exceeds {MODEL_LIMIT} bytes"
    );
    let model: Map<String, Value> =
        serde_json::from_str(text).context("Read project model JSON")?;
    ensure!(
        matches!(
            model.get("format").and_then(Value::as_str),
            Some(PROJECT_FORMAT | LEGACY_FORMAT | PREVIOUS_FORMAT)
        ) && model
            .get("schema_version")
            .and_then(Value::as_u64)
            .is_some(),
        "Expected a versioned Limo CAD project model"
    );
    Ok(model)
}

type PublishedModel = (u64, Arc<Map<String, Value>>);

struct Live {
    client: Client,
    server: PathBuf,
    arguments: Vec<String>,
    session: String,
    cached: Option<PublishedModel>,
}

impl Live {
    fn attach(server: &Path, arguments: &[String], session: &str) -> Result<Self> {
        Ok(Self {
            client: Self::connect(server, arguments, session)?,
            server: server.into(),
            arguments: arguments.into(),
            session: session.into(),
            cached: None,
        })
    }

    fn connect(server: &Path, arguments: &[String], session: &str) -> Result<Client> {
        let mut command = Command::new(server);
        command
            .args(arguments)
            .env_remove("XAI_API_KEY")
            .env_remove("LIMO_GROK_ACCESS_TOKEN");
        let mut client = Client::start_command(command, Some(REQUEST_TIMEOUT))?;
        let attached = client.call("cad_attach", json!({"session_id": session}))?;
        ensure!(
            attached["attached"] == true && attached["session_id"] == session,
            "MCP did not attach to the requested session"
        );
        Ok(client)
    }

    fn read(&mut self) -> Result<Option<PublishedModel>> {
        if !self.client.is_running()? {
            self.client = Self::connect(&self.server, &self.arguments, &self.session)?;
            self.cached = None;
        }
        let status = self.client.call("cad_session_status", json!({}))?;
        ensure!(
            status["session_id"] == self.session && status["heartbeat_stale"] == false,
            "CAD session is unavailable or its heartbeat is stale"
        );
        let Some(revision) = ready_revision(&status, &self.session) else {
            return Ok(None);
        };
        if let Some((cached_revision, model)) = &self.cached {
            if *cached_revision == revision && status["attached"] == true {
                return Ok(Some((revision, Arc::clone(model))));
            }
        }
        if status["attached"] != true || status["attached_generation"] != revision {
            let refreshed = self.client.call("cad_refresh", json!({}))?;
            if refreshed["session_id"] != self.session
                || refreshed["attached_generation"] != revision
            {
                return Ok(None);
            }
        }
        let model = self.client.call("cad_project_model", json!({}))?;
        let model = Arc::new(parse_model(
            model
                .as_str()
                .context("Expected model.json text from MCP")?,
        )?);
        let after = self.client.call("cad_session_status", json!({}))?;
        if ready_revision(&after, &self.session) != Some(revision)
            || after["attached"] != true
            || after["attached_generation"] != revision
        {
            return Ok(None);
        }
        self.cached = Some((revision, Arc::clone(&model)));
        Ok(Some((revision, model)))
    }
}

fn ready_revision(status: &Value, session: &str) -> Option<u64> {
    let revision = status["model_generation"].as_u64()?;
    (status["session_id"] == session
        && status["heartbeat_stale"] == false
        && status["generation"] == revision)
        .then_some(revision)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_current_completed_model_is_ready() {
        let mut status = json!({
            "session_id": "one",
            "heartbeat_stale": false,
            "generation": 5,
            "published_generation": 5,
            "model_generation": 4,
            "active_sketch_generation": 5
        });
        assert_eq!(ready_revision(&status, "one"), None);
        status["model_generation"] = json!(5);
        assert_eq!(ready_revision(&status, "one"), Some(5));
        assert_eq!(ready_revision(&status, "two"), None);
        status["heartbeat_stale"] = json!(true);
        assert_eq!(ready_revision(&status, "one"), None);
        status["heartbeat_stale"] = json!(false);
        status["model_generation"] = Value::Null;
        assert_eq!(ready_revision(&status, "one"), None);
    }
}
