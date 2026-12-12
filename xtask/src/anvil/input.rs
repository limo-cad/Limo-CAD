use super::Options;
use crate::replay::Client;
use anyhow::{ensure, Context, Result};
use limo_cad_project_file::{
    ProjectArchive, PublicationReceipt, LEGACY_FORMAT, PREVIOUS_FORMAT, PROJECT_FORMAT,
};
use limo_cad_session_publication::annie;
use serde_json::{json, Map, Value};
use std::{
    fs::File,
    io::{ErrorKind, Read},
    path::{Path, PathBuf},
    process::Command,
    sync::Arc,
    time::Duration,
};

const MODEL_LIMIT: usize = 32 * 1024 * 1024;
const SOURCE_LIMIT: usize = 8 * 1024;
const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);
const PUBLISHER_TIMEOUT_MS: u64 = 60_000;

#[derive(Debug)]
pub(super) struct SessionEnded;

impl std::fmt::Display for SessionEnded {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("The reviewed CAD document is no longer live")
    }
}

impl std::error::Error for SessionEnded {}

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
            (Some(server), Some(session)) => Some(Live::attach(
                server,
                &options.server_args,
                session,
                options.publish,
            )?),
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
    end_on_close: bool,
    bound_owner: Option<PublicationReceipt>,
}

impl Live {
    fn attach(
        server: &Path,
        arguments: &[String],
        session: &str,
        end_on_close: bool,
    ) -> Result<Self> {
        Ok(Self {
            client: Self::connect(server, arguments, session)?,
            server: server.into(),
            arguments: arguments.into(),
            session: session.into(),
            cached: None,
            end_on_close,
            bound_owner: None,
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
        if self.end_on_close && self.has_close_marker() {
            return Err(SessionEnded.into());
        }
        if !self.client.is_running()? {
            self.client = Self::connect(&self.server, &self.arguments, &self.session)?;
            self.cached = None;
        }
        let status = self.client.call("cad_session_status", json!({}))?;
        if self.end_on_close
            && status["session_id"] == self.session
            && status["heartbeat_stale"] == true
            && status["heartbeat_age_ms"]
                .as_u64()
                .is_some_and(|age| age >= PUBLISHER_TIMEOUT_MS)
        {
            return Err(SessionEnded.into());
        }
        ensure!(
            status["session_id"] == self.session && status["heartbeat_stale"] == false,
            "CAD session is unavailable or its heartbeat is stale"
        );
        let Some(revision) = ready_revision(&status, &self.session) else {
            return Ok(None);
        };
        if self.end_on_close && !self.check_publish_owner(&status, revision)? {
            return Ok(None);
        }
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
            || (self.end_on_close && !self.check_publish_owner(&after, revision)?)
        {
            return Ok(None);
        }
        self.cached = Some((revision, Arc::clone(&model)));
        Ok(Some((revision, model)))
    }

    fn check_publish_owner(&mut self, status: &Value, revision: u64) -> Result<bool> {
        let directory = limo_cad_session_storage::root().join(&self.session);
        let receipt = match annie::committed_receipt(&directory) {
            Ok(receipt) => receipt,
            Err(error) if matches!(error.kind(), ErrorKind::NotFound | ErrorKind::WouldBlock) => {
                return Ok(false);
            }
            Err(error) => return Err(error).context("Check the live CAD publication receipt"),
        };
        if self.bound_owner.as_ref().is_some_and(|owner| {
            owner.session_id != receipt.session_id
                || owner.process_instance_id != receipt.process_instance_id
                || owner.window_id != receipt.window_id
                || owner.document_id != receipt.document_id
                || owner.epoch != receipt.epoch
        }) {
            return Err(SessionEnded.into());
        }
        if receipt.engine_revision != revision
            || status["document_id"] != receipt.document_id
            || status["window_id"] != receipt.window_id
        {
            return Ok(false);
        }

        let heartbeat = limo_cad_session_storage::read_to_string_bounded(
            directory.join("heartbeat.json"),
            4096,
        )?;
        let heartbeat: Value = serde_json::from_str(&heartbeat).context("Read CAD heartbeat")?;
        if heartbeat["publication_receipt"] != json!(&receipt)
            || heartbeat["generation"] != revision
            || heartbeat["published_generation"] != revision
            || heartbeat["model_generation"] != revision
            || !heartbeat["active_sketch_generation"].is_null()
        {
            return Ok(false);
        }
        self.bound_owner = Some(receipt);
        Ok(true)
    }

    fn has_close_marker(&self) -> bool {
        let path = limo_cad_session_storage::root()
            .join(&self.session)
            .join("closed.json");
        limo_cad_session_storage::read_to_string_bounded(path, 4096)
            .ok()
            .and_then(|text| serde_json::from_str::<Value>(&text).ok())
            .is_some_and(|record| record["session_id"] == self.session)
    }
}

fn ready_revision(status: &Value, session: &str) -> Option<u64> {
    let revision = status["model_generation"].as_u64()?;
    (status["session_id"] == session
        && status["heartbeat_stale"] == false
        && status["generation"] == revision
        && status["published_generation"] == revision
        && status["active_sketch_generation"].is_null())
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
        assert_eq!(ready_revision(&status, "one"), None);
        status["active_sketch_generation"] = Value::Null;
        assert_eq!(ready_revision(&status, "one"), Some(5));
        status["published_generation"] = json!(4);
        assert_eq!(ready_revision(&status, "one"), None);
        status["published_generation"] = json!(5);
        assert_eq!(ready_revision(&status, "two"), None);
        status["heartbeat_stale"] = json!(true);
        assert_eq!(ready_revision(&status, "one"), None);
        status["heartbeat_stale"] = json!(false);
        status["model_generation"] = Value::Null;
        assert_eq!(ready_revision(&status, "one"), None);
    }
}
