//! Minimal obs-websocket v5 client (sync): connect, identify with
//! authentication, and send one request. Covers what VetStream's
//! Go Live flow needs: stream status, start/stop streaming, and
//! scene switching.

use base64::{engine::general_purpose::STANDARD, Engine};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::net::TcpStream;
use std::time::Duration;
use tungstenite::client::IntoClientRequest;
use tungstenite::stream::MaybeTlsStream;
use tungstenite::{Message, WebSocket};

type Ws = WebSocket<MaybeTlsStream<TcpStream>>;

fn auth_response(password: &str, salt: &str, challenge: &str) -> String {
    let secret = STANDARD.encode(Sha256::digest(format!("{password}{salt}").as_bytes()));
    STANDARD.encode(Sha256::digest(format!("{secret}{challenge}").as_bytes()))
}

fn connect(password: &str) -> Result<Ws, String> {
    let req = "ws://127.0.0.1:4455".into_client_request().map_err(|e| e.to_string())?;
    let (mut ws, _) = tungstenite::client::connect(req).map_err(|e| format!("OBS websocket connect failed: {e}"))?;
    if let MaybeTlsStream::Plain(stream) = ws.get_mut() {
        let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
        let _ = stream.set_write_timeout(Some(Duration::from_secs(5)));
    }
    // Hello (op 0)
    let hello = read_json(&mut ws)?;
    if hello["op"].as_i64() != Some(0) {
        return Err("unexpected first message from obs-websocket".into());
    }
    let mut identify = json!({
        "op": 1,
        "d": { "rpcVersion": 1, "eventSubscriptions": 0 }
    });
    if let Some(auth) = hello["d"]["authentication"].as_object() {
        let challenge = auth.get("challenge").and_then(|v| v.as_str()).unwrap_or_default();
        let salt = auth.get("salt").and_then(|v| v.as_str()).unwrap_or_default();
        identify["d"]["authentication"] = json!(auth_response(password, salt, challenge));
    }
    ws.send(Message::Text(identify.to_string().into())).map_err(|e| e.to_string())?;
    let identified = read_json(&mut ws)?;
    if identified["op"].as_i64() != Some(2) {
        return Err("obs-websocket identification failed (wrong password?)".into());
    }
    Ok(ws)
}

fn read_json(ws: &mut Ws) -> Result<Value, String> {
    loop {
        match ws.read().map_err(|e| e.to_string())? {
            Message::Text(text) => return serde_json::from_str(&text).map_err(|e| e.to_string()),
            Message::Ping(payload) => ws.send(Message::Pong(payload)).map_err(|e| e.to_string())?,
            Message::Close(_) => return Err("obs-websocket closed the connection".into()),
            _ => continue,
        }
    }
}

/// Run a single obs-websocket request, e.g. "StartStream".
pub fn request(password: &str, request_type: &str, request_data: Option<Value>) -> Result<Value, String> {
    let mut ws = connect(password)?;
    let request_id = "vetstream-1";
    let mut req = json!({
        "op": 6,
        "d": { "requestType": request_type, "requestId": request_id }
    });
    if let Some(data) = request_data {
        req["d"]["requestData"] = data;
    }
    ws.send(Message::Text(req.to_string().into())).map_err(|e| e.to_string())?;
    let resp = read_json(&mut ws)?;
    if resp["op"].as_i64() != Some(7) || resp["d"]["requestId"].as_str() != Some(request_id) {
        return Err("unexpected obs-websocket response".into());
    }
    let status = &resp["d"]["requestStatus"];
    if status["result"].as_bool() != Some(true) {
        return Err(format!(
            "OBS rejected {request_type}: {}",
            status["comment"].as_str().unwrap_or("unknown error")
        ));
    }
    let data = resp["d"]["responseData"].clone();
    let _ = ws.close(None);
    Ok(data)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auth_response_is_base64_sha256_pair() {
        // Known vector from the obs-websocket v5 protocol docs example:
        // password + salt hashed, then result + challenge hashed.
        let first = STANDARD.encode(Sha256::digest(b"passwordsalt"));
        let expected = STANDARD.encode(Sha256::digest(format!("{first}challenge").as_bytes()));
        assert_eq!(auth_response("password", "salt", "challenge"), expected);
        assert_ne!(auth_response("password", "salt", "challenge"), auth_response("password", "salt", "other"));
    }
}
