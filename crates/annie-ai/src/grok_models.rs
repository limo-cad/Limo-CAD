use super::{Auth, SUBSCRIPTION_HEADERS};
use anyhow::{ensure, Context, Result};
use serde::Deserialize;
use std::collections::BTreeSet;

const API_MODELS: &str = "https://api.x.ai/v1/models";
const SUBSCRIPTION_MODELS: &str = "https://cli-chat-proxy.grok.com/v1/models";
const CATALOG_LIMIT: u64 = 1024 * 1024;

// These are the supported single-agent Grok reasoning families. Prefer the
// regular model within a family, followed by advertised aliases and Build IDs.
const REASONING_MODELS: &[&str] = &[
    "grok-4.7",
    "grok-4.7-latest",
    "grok-4.7-build",
    "grok-4.6",
    "grok-4.6-latest",
    "grok-4.6-build",
    "grok-4.5",
    "grok-4.5-latest",
    "grok-4.3",
];

/// Only the public, supported identifiers are serializable. No response text,
/// authentication state or error message is part of this output type.
#[derive(serde::Serialize)]
pub struct ModelList {
    models: Vec<&'static str>,
    recommended: Option<&'static str>,
}

#[derive(Deserialize)]
pub(super) struct Catalog {
    data: Vec<Model>,
}

#[derive(Deserialize)]
struct Model {
    id: String,
    aliases: Option<Vec<String>>,
}

impl Catalog {
    pub(super) fn discover(agent: &ureq::Agent, auth: &mut Auth) -> Result<Self> {
        let subscription = auth.is_subscription();
        let url = if subscription {
            SUBSCRIPTION_MODELS
        } else {
            API_MODELS
        };
        Self::fetch(agent, auth, url).context("Discover Grok models")
    }

    fn fetch(agent: &ureq::Agent, auth: &mut Auth, url: &str) -> Result<Self> {
        let subscription = auth.is_subscription();
        let mut response = auth.request(|bearer| {
            let mut request = agent
                .get(url)
                .header("Authorization", format!("Bearer {bearer}"))
                .header("Accept", "application/json");
            if subscription {
                for (name, value) in SUBSCRIPTION_HEADERS {
                    request = request.header(name, value);
                }
            }
            request.call()
        })?;
        let reader = response
            .body_mut()
            .with_config()
            .limit(CATALOG_LIMIT)
            .reader();
        let catalog: Self = serde_json::from_reader(reader)
            .map_err(|_| anyhow::anyhow!("Grok returned an invalid model catalog"))?;
        ensure!(
            catalog.data.iter().all(|model| !model.id.trim().is_empty()),
            "Grok returned an empty model identifier"
        );
        Ok(catalog)
    }

    // CLI output is limited to known public names. Never forward server text,
    // including an echoed Authorization header or an unexpected response field.
    pub(super) fn public_list(&self) -> ModelList {
        let ids = self.ids();
        let models = REASONING_MODELS
            .iter()
            .copied()
            .filter(|id| ids.contains(id))
            .collect();
        ModelList {
            models,
            recommended: self.preferred(),
        }
    }

    pub(super) fn ids(&self) -> BTreeSet<&str> {
        self.data.iter().map(|model| model.id.as_str()).collect()
    }

    pub(super) fn preferred(&self) -> Option<&'static str> {
        REASONING_MODELS.iter().copied().find(|candidate| {
            self.data.iter().any(|model| {
                model.id == *candidate
                    || model
                        .aliases
                        .iter()
                        .flatten()
                        .any(|alias| alias.as_str() == *candidate)
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        io::{BufRead, BufReader, Write},
        net::TcpListener,
        thread,
        time::Duration,
    };

    #[test]
    fn model_catalog_uses_subscription_get_and_selects_4_7() {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let address = listener.local_addr().unwrap();
        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            let mut headers = String::new();
            let mut reader = BufReader::new(&stream);
            loop {
                let mut line = String::new();
                if reader.read_line(&mut line).unwrap() == 0 || line == "\r\n" {
                    break;
                }
                headers.push_str(&line);
            }
            let headers = headers.to_ascii_lowercase();
            assert!(headers.starts_with("get /v1/models http/1.1\r\n"));
            assert!(headers.contains("authorization: bearer synthetic\r\n"));
            assert!(headers.contains("x-xai-token-auth: xai-grok-cli\r\n"));
            assert!(headers.contains("x-grok-client-version: 1.0.24\r\n"));
            assert!(!headers.contains("x-grok-model-override:"));
            let data = r#"{"object":"list","data":[{"id":"grok-4.6"},{"id":"grok-imagine"},{"id":"grok-4.7"}]}"#;
            write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                data.len(), data
            ).unwrap();
        });
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .proxy(None)
            .timeout_global(Some(Duration::from_secs(5)))
            .build()
            .into();
        let mut auth = Auth::AccessToken("synthetic".into());
        let catalog =
            Catalog::fetch(&agent, &mut auth, &format!("http://{address}/v1/models")).unwrap();
        assert_eq!(catalog.preferred(), Some("grok-4.7"));
        assert_eq!(catalog.ids().len(), 3);
        server.join().unwrap();
    }

    #[test]
    fn cli_catalog_never_prints_untrusted_identifiers() {
        let catalog: Catalog = serde_json::from_str(
            r#"{"data":[{"id":"Bearer synthetic"},{"id":"grok-4.7","aliases":["synthetic"]}]}"#,
        )
        .unwrap();
        assert_eq!(
            serde_json::to_value(catalog.public_list()).unwrap(),
            serde_json::json!({"models":["grok-4.7"],"recommended":"grok-4.7"})
        );
        assert_eq!(catalog.preferred(), Some("grok-4.7"));
    }

    #[test]
    fn recognizes_catalog_aliases_and_falls_back_only_to_known_reasoning_models() {
        let aliases: Catalog = serde_json::from_str(
            r#"{"data":[{"id":"grok-4.7-snapshot","aliases":["grok-4.7"]},{"id":"grok-4.6"}]}"#,
        )
        .unwrap();
        assert_eq!(aliases.preferred(), Some("grok-4.7"));
        let older: Catalog = serde_json::from_str(
            r#"{"data":[{"id":"grok-4.3"},{"id":"grok-4.6"},{"id":"grok-4.20-multi-agent"},{"id":"grok-imagine"}]}"#,
        ).unwrap();
        assert_eq!(older.preferred(), Some("grok-4.6"));
        let unsupported: Catalog =
            serde_json::from_str(r#"{"data":[{"id":"grok-imagine"}]}"#).unwrap();
        assert_eq!(unsupported.preferred(), None);
    }
}
