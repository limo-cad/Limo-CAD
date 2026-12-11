use super::{Rejected, REVIEW_TIMEOUT, SUBSCRIPTION_HEADERS};
use anyhow::{anyhow, bail, Result};
use serde_json::Value;
use std::{
    fmt,
    net::{TcpStream, ToSocketAddrs},
    time::{Duration, Instant},
};
use tungstenite::{
    client::IntoClientRequest, client_tls_with_config, protocol::WebSocketConfig,
    stream::MaybeTlsStream, Message, WebSocket,
};

const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
const RESPONSE_LIMIT: usize = 4 * 1024 * 1024;

pub(super) struct Socket(WebSocket<MaybeTlsStream<TcpStream>>);

#[derive(Debug)]
pub(super) struct SocketUnavailable;

impl fmt::Display for SocketUnavailable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Grok Responses socket could not continue the review")
    }
}

impl std::error::Error for SocketUnavailable {}

impl Socket {
    // One open connection carries the draft and its verification. Never follow
    // an upgrade redirect with either kind of credential.
    pub(super) fn connect(token: &str, model: &str, subscription: bool) -> Option<Self> {
        let host = if subscription {
            "cli-chat-proxy.grok.com"
        } else {
            "api.x.ai"
        };
        let mut request = format!("wss://{host}/v1/responses")
            .into_client_request()
            .ok()?;
        request
            .headers_mut()
            .insert("authorization", format!("Bearer {token}").parse().ok()?);
        if subscription {
            for (name, value) in SUBSCRIPTION_HEADERS {
                request.headers_mut().insert(name, value.parse().ok()?);
            }
            request
                .headers_mut()
                .insert("x-grok-model-override", model.parse().ok()?);
        }

        let started = Instant::now();
        let mut addresses = (host, 443).to_socket_addrs().ok()?;
        let stream = addresses.find_map(|address| {
            let remaining = CONNECT_TIMEOUT.checked_sub(started.elapsed())?;
            if remaining.is_zero() {
                return None;
            }
            TcpStream::connect_timeout(&address, remaining).ok()
        })?;
        stream.set_read_timeout(Some(CONNECT_TIMEOUT)).ok()?;
        stream.set_write_timeout(Some(CONNECT_TIMEOUT)).ok()?;
        let config = WebSocketConfig::default()
            .max_message_size(Some(RESPONSE_LIMIT))
            .max_frame_size(Some(RESPONSE_LIMIT));
        let (socket, _) = client_tls_with_config(request, stream, Some(config), None).ok()?;
        let stream = match socket.get_ref() {
            MaybeTlsStream::Rustls(tls) => &tls.sock,
            _ => return None,
        };
        stream.set_read_timeout(Some(REVIEW_TIMEOUT)).ok()?;
        stream.set_write_timeout(Some(CONNECT_TIMEOUT)).ok()?;
        Some(Self(socket))
    }

    pub(super) fn send(&mut self, body: &[u8]) -> Result<Value> {
        let message = std::str::from_utf8(body)?;
        self.0
            .send(Message::Text(message.into()))
            .map_err(|_| SocketUnavailable)?;
        let started = Instant::now();
        while started.elapsed() < REVIEW_TIMEOUT {
            let message = self.0.read().map_err(|_| SocketUnavailable)?;
            match message {
                Message::Text(text) => {
                    let event: Value = serde_json::from_str(&text).map_err(|_| {
                        Rejected("Grok returned an invalid Responses socket event".into())
                    })?;
                    if let Some(response) = completed_event(event)? {
                        return Ok(response);
                    }
                }
                Message::Ping(_) => self.0.flush().map_err(|_| SocketUnavailable)?,
                Message::Close(_) => break,
                _ => {}
            }
        }
        bail!(SocketUnavailable)
    }
}

fn completed_event(mut event: Value) -> Result<Option<Value>> {
    match event["type"].as_str() {
        Some("response.completed") => Ok(Some(event["response"].take())),
        Some("response.incomplete") => {
            bail!(Rejected("Grok returned an incomplete design review".into()))
        }
        Some("response.failed" | "error") => {
            let code = event
                .pointer("/error/code")
                .or_else(|| event.pointer("/response/error/code"));
            match code.and_then(Value::as_str) {
                Some("previous_response_not_found" | "websocket_connection_limit_reached") => {
                    bail!(SocketUnavailable)
                }
                Some("rate_limit_exceeded" | "server_error" | "overloaded") => {
                    Err(anyhow!("Grok Responses socket is temporarily unavailable"))
                }
                _ => bail!(Rejected(
                    "Grok failed to generate a design review over the Responses socket".into()
                )),
            }
        }
        _ => Ok(None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::{net::TcpListener, thread};

    #[test]
    fn a_socket_carries_the_draft_and_delta_in_order() {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let addr = listener.local_addr().unwrap();
        let server = thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            let mut ws = tungstenite::accept(stream).unwrap();
            for step in 0..4 {
                let request: Value =
                    serde_json::from_str(&ws.read().unwrap().into_text().unwrap()).unwrap();
                assert_eq!(request["type"], "response.create");
                assert_eq!(request["store"], false);
                assert_eq!(request["prompt_cache_key"], "fixture");
                assert_eq!(
                    request["input"].as_array().unwrap().len(),
                    if step % 2 == 0 { 2 } else { 1 }
                );
                if step % 2 == 1 {
                    assert_eq!(request["previous_response_id"], "resp_draft");
                } else {
                    assert!(request.get("previous_response_id").is_none());
                }
                ws.send(Message::Text(json!({
                    "type":"response.completed",
                    "response":{
                        "id":"resp_draft", "status":"completed",
                        "usage":{"input_tokens":2048,"input_tokens_details":{"cached_tokens":1024}},
                        "output":[
                            {"type":"reasoning","id":"rs_fixture"},
                            {"type":"message","role":"assistant",
                             "content":[{"type":"output_text","text":"{\"recommendations\":[]}"}]}
                        ]
                    }
                }).to_string().into())).unwrap();
            }
        });
        let stream = TcpStream::connect(addr).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        let (ws, _) =
            tungstenite::client(format!("ws://{addr}"), MaybeTlsStream::Plain(stream)).unwrap();
        let mut socket = Socket(ws);
        let review = super::super::run_review(
            "fixture-model",
            &json!({"source":"unchanged input".repeat(150)}),
            "fixture",
            super::super::Continuation::Socket,
            |body| socket.send(body),
        )
        .unwrap();
        assert_eq!(review.draft.cached_input_tokens, Some(1024));
        assert!(review.verification.request_bytes < review.draft.request_bytes / 3);
        super::super::run_review(
            "fixture-model",
            &json!({"source":"a different revision"}),
            "fixture",
            super::super::Continuation::Socket,
            |body| socket.send(body),
        )
        .unwrap();
        server.join().unwrap();
    }

    #[test]
    fn expired_socket_references_are_recoverable() {
        let error = completed_event(json!({
            "type":"error","error":{"code":"previous_response_not_found"}
        }))
        .unwrap_err();
        assert!(error.is::<SocketUnavailable>());
    }
}
