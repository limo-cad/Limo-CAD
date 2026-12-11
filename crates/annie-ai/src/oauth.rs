//! Grok subscription OAuth device authorization and in-process token refresh.
use anyhow::{anyhow, bail, ensure, Context, Result};
use serde::Deserialize;
use serde_json::Value;
use std::{
    thread,
    time::{Duration, Instant},
};

use super::{CredentialSlot, Rejected};

const DEVICE_URL: &str = "https://auth.x.ai/oauth2/device/code";
const TOKEN_URL: &str = "https://auth.x.ai/oauth2/token";
const CLIENT_ID: &str = "b1a00492-073a-47ea-816f-4c329264a828";
const SCOPES: &str = "openid profile email offline_access grok-cli:access api:access conversations:read conversations:write workspaces:read workspaces:write";
const DEVICE_GRANT: &str = "urn:ietf:params:oauth:grant-type:device_code";

#[derive(Deserialize)]
struct Authorization {
    device_code: String,
    user_code: String,
    verification_uri: String,
    verification_uri_complete: Option<String>,
    expires_in: u64,
    #[serde(default = "default_interval")]
    interval: u64,
}

impl Authorization {
    fn prefilled_url(&self) -> Option<&str> {
        self.verification_uri_complete
            .as_deref()
            .filter(|url| *url != self.verification_uri && verification_url(url))
    }
}

fn default_interval() -> u64 {
    5
}

pub struct DeviceApproval {
    pub url: String,
    pub code: String,
    pub expires_seconds: u64,
}

pub(super) struct Subscription {
    http: ureq::Agent,
    access: String,
    refresh: String,
    refresh_at: Instant,
    slot: Option<CredentialSlot>,
}

impl Subscription {
    fn agent() -> ureq::Agent {
        ureq::Agent::config_builder()
            .https_only(true)
            .max_redirects(0)
            .http_status_as_error(false)
            .timeout_global(Some(Duration::from_secs(20)))
            .build()
            .into()
    }

    pub(super) fn resume(slot: &CredentialSlot) -> Option<Self> {
        let refresh = slot.load()?;
        valid_token(Some(&refresh))?;
        Some(Self {
            http: Self::agent(),
            access: String::new(),
            refresh,
            refresh_at: Instant::now(),
            slot: Some(slot.clone()),
        })
    }

    pub(super) fn sign_in(
        approval: &mut impl FnMut(DeviceApproval),
        cancelled: &impl Fn() -> bool,
        slot: Option<CredentialSlot>,
    ) -> Result<Self> {
        let http = Self::agent();
        let (status, body) = post(
            &http,
            DEVICE_URL,
            &[
                ("client_id", CLIENT_ID),
                ("scope", SCOPES),
                ("referrer", "grok-build"),
            ],
        )?;
        ensure!(
            status == 200,
            "Grok device authorization failed (HTTP {status})"
        );
        let device = serde_json::from_value::<Authorization>(body)
            .map_err(|_| anyhow!("Invalid Grok device authorization"))?;
        ensure!(
            device.expires_in > 0
                && !device.device_code.is_empty()
                && !device.user_code.is_empty()
                && device
                    .user_code
                    .chars()
                    .all(|ch| ch.is_ascii_alphanumeric() || ch == '-')
                && verification_url(&device.verification_uri),
            "Invalid Grok device authorization"
        );
        let url = device
            .prefilled_url()
            .map(str::to_owned)
            .unwrap_or_else(|| {
                let (base, fragment) = device.verification_uri.split_once('#').map_or(
                    (device.verification_uri.as_str(), ""),
                    |(base, fragment)| (base, fragment),
                );
                let separator = if base.contains('?') { '&' } else { '?' };
                if fragment.is_empty() {
                    format!("{base}{separator}user_code={}", device.user_code)
                } else {
                    format!("{base}{separator}user_code={}#{fragment}", device.user_code)
                }
            });
        approval(DeviceApproval {
            url,
            code: device.user_code.clone(),
            expires_seconds: device.expires_in,
        });
        let expires = Instant::now()
            .checked_add(Duration::from_secs(device.expires_in))
            .context("Invalid Grok login expiry")?;
        let mut interval = Duration::from_secs(device.interval.max(1));
        let mut pending = 0u32;
        let mut retries = 0u32;
        loop {
            let wait = interval.min(expires.saturating_duration_since(Instant::now()));
            let next = Instant::now() + wait;
            while Instant::now() < next {
                ensure!(!cancelled(), "Grok setup cancelled");
                thread::sleep(
                    Duration::from_millis(150).min(next.saturating_duration_since(Instant::now())),
                );
            }
            ensure!(!cancelled(), "Grok setup cancelled");
            ensure!(Instant::now() < expires, "Grok device code expired ({pending} approval-pending replies, {retries} retryable failures)");
            let response = post(
                &http,
                TOKEN_URL,
                &[
                    ("grant_type", DEVICE_GRANT),
                    ("client_id", CLIENT_ID),
                    ("device_code", &device.device_code),
                ],
            );
            match response {
                Ok((200, token)) => {
                    let (access, refresh, refresh_at) = parse_token(&token, None)?;
                    if !cancelled() {
                        if let Some(slot) = &slot {
                            slot.save(&refresh);
                        }
                    }
                    return Ok(Self {
                        http,
                        access,
                        refresh,
                        refresh_at,
                        slot,
                    });
                }
                Ok((status, body)) => {
                    interval = poll_interval(status, &body, interval)?;
                    if body["error"] == "authorization_pending" {
                        pending = pending.saturating_add(1);
                    } else {
                        retries = retries.saturating_add(1);
                    }
                }
                Err(error) if error.is::<Transport>() => {
                    retries = retries.saturating_add(1);
                    interval = interval.saturating_mul(2);
                }
                Err(error) => return Err(error),
            }
        }
    }

    pub(super) fn access(&mut self, force_refresh: bool) -> Result<&str> {
        if force_refresh || Instant::now() >= self.refresh_at {
            static REFRESH: std::sync::Mutex<()> = std::sync::Mutex::new(());
            let _guard = REFRESH
                .lock()
                .map_err(|_| anyhow!("Grok refresh unavailable"))?;
            if let Some(current) = self.slot.as_ref().and_then(CredentialSlot::load) {
                if let Some(token) = valid_token(Some(&current)) {
                    self.refresh = token.to_owned();
                }
            }
            let (status, body) = post(
                &self.http,
                TOKEN_URL,
                &[
                    ("grant_type", "refresh_token"),
                    ("client_id", CLIENT_ID),
                    ("refresh_token", &self.refresh),
                ],
            )?;
            if status == 429 || status >= 500 {
                bail!("Grok token refresh temporarily unavailable (HTTP {status})");
            }
            if status != 200 {
                if body["error"] == "invalid_grant" || matches!(status, 401 | 403) {
                    if let Some(slot) = &self.slot {
                        if slot.load().as_deref() == Some(self.refresh.as_str()) {
                            slot.clear();
                        }
                    }
                }
                return Err(Rejected(format!(
                    "Grok token refresh rejected (HTTP {status}). Sign in again."
                ))
                .into());
            }
            let (access, refresh, refresh_at) = parse_token(&body, Some(&self.refresh))
                .map_err(|_| Rejected("Invalid Grok refresh response. Sign in again.".into()))?;
            self.access = access;
            if let Some(slot) = &self.slot {
                slot.save(&refresh);
            }
            self.refresh = refresh;
            self.refresh_at = refresh_at;
        }
        Ok(&self.access)
    }
}

fn verification_url(uri: &str) -> bool {
    if !uri.bytes().all(|byte| byte.is_ascii_graphic()) || uri.contains('\\') {
        return false;
    }
    let Some(rest) = uri.strip_prefix("https://") else {
        return false;
    };
    matches!(
        rest.split(['/', '?', '#']).next(),
        Some("auth.x.ai" | "accounts.x.ai" | "auth.x.ai:443" | "accounts.x.ai:443")
    )
}

fn poll_interval(status: u16, body: &Value, interval: Duration) -> Result<Duration> {
    match (status, body["error"].as_str()) {
        (400, Some("authorization_pending")) => Ok(interval),
        (400 | 429, Some("slow_down")) => Ok(interval.saturating_add(Duration::from_secs(5))),
        (429 | 500..=599, _) => Ok(interval.saturating_mul(2)),
        (_, Some("access_denied")) => bail!("Grok device sign-in was denied"),
        (_, Some("expired_token")) => bail!("Grok device code expired"),
        _ => bail!("Grok device sign-in failed (HTTP {status})"),
    }
}

fn parse_token(body: &Value, previous_refresh: Option<&str>) -> Result<(String, String, Instant)> {
    let access = valid_token(body["access_token"].as_str()).context("Missing Grok access token")?;
    let refresh = match body.get("refresh_token") {
        Some(value) => valid_token(value.as_str()),
        None => previous_refresh,
    }
    .context("Missing Grok refresh token")?;
    let expires = body["expires_in"]
        .as_u64()
        .filter(|seconds| *seconds > 0)
        .context("Missing Grok token lifetime")?;
    let buffer = (expires / 10).min(60);
    let refresh_at = Instant::now()
        .checked_add(Duration::from_secs(expires - buffer))
        .context("Invalid Grok token lifetime")?;
    Ok((access.into(), refresh.into(), refresh_at))
}

fn valid_token(value: Option<&str>) -> Option<&str> {
    value.filter(|token| !token.is_empty() && token.bytes().all(|byte| byte.is_ascii_graphic()))
}

#[derive(Debug)]
struct Transport;

impl std::fmt::Display for Transport {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("Could not connect to Grok's OAuth endpoint")
    }
}

impl std::error::Error for Transport {}

fn post(http: &ureq::Agent, url: &str, fields: &[(&str, &str)]) -> Result<(u16, Value)> {
    let mut response = http
        .post(url)
        .header("Accept", "application/json")
        .header("User-Agent", "Limo-CAD-Anvil")
        .header("x-grok-client-surface", "ui")
        .header("x-grok-client-version", "0.1.0")
        .send_form(fields.iter().copied())
        .map_err(|_| Transport)?;
    let status = response.status().as_u16();
    if matches!(status, 500..=599) {
        return Ok((status, Value::Null));
    }
    let body = response
        .body_mut()
        .with_config()
        .limit(64 * 1024)
        .read_to_vec()
        .map_err(|_| anyhow!("Could not read Grok OAuth response"))?;
    let payload =
        serde_json::from_slice(&body).map_err(|_| anyhow!("Invalid Grok OAuth response"))?;
    Ok((status, payload))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn rejects_redirect_origins_and_terminal_escape_characters() {
        assert!(verification_url("https://accounts.x.ai/activate"));
        for url in [
            "https://auth.x.ai.evil/activate",
            "https://auth.x.ai@evil/",
            "https://auth.x.ai\\@evil/",
            "https://auth.x.ai/\n",
            "http://auth.x.ai/",
        ] {
            assert!(!verification_url(url));
        }
    }

    #[test]
    fn device_pending_and_slow_down_keep_the_provider_interval() {
        let interval = Duration::from_secs(5);
        assert_eq!(
            poll_interval(400, &json!({"error": "authorization_pending"}), interval).unwrap(),
            interval
        );
        assert_eq!(
            poll_interval(400, &json!({"error": "slow_down"}), interval).unwrap(),
            Duration::from_secs(10)
        );
        assert!(poll_interval(400, &json!({"error": "access_denied"}), interval).is_err());
    }

    #[test]
    fn refresh_replaces_rotated_credentials_and_keeps_refresh_when_omitted() {
        let token = json!({"access_token": "new", "expires_in": 600});
        assert!(parse_token(&token, None).is_err());
        assert_eq!(parse_token(&token, Some("previous")).unwrap().1, "previous");
        let rotated =
            json!({"access_token": "newer", "refresh_token": "rotated", "expires_in": 600});
        assert_eq!(
            parse_token(&rotated, Some("previous")).unwrap().1,
            "rotated"
        );
    }
}
