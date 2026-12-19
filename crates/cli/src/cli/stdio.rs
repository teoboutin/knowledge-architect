//! One MCP session on stdin/stdout. Only a complete, validated request
//! can dispatch work. The server makes no requests of its own.
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use std::io::{BufRead, Read, Write};

const MAX_FRAME: usize = 1024 * 1024;

#[derive(Default)]
enum Phase {
    #[default]
    New,
    Handshake,
    Ready,
}

#[derive(Default)]
struct Session {
    phase: Phase,
    ids: HashSet<[u8; 32]>,
}

fn error(id: &Value, code: i32, message: &str) -> Value {
    json!({"jsonrpc":"2.0", "id":id, "error":{"code":code,"message":message}})
}

impl Session {
    fn request(
        &mut self,
        row: Value,
        tools: &Value,
        call: &mut impl FnMut(&str, Value) -> Result<Value, String>,
    ) -> Option<Value> {
        let invalid = || Some(error(&Value::Null, -32600, "Invalid Request"));
        let Some(method) = row["method"].as_str() else {
            return invalid();
        };
        if row["jsonrpc"] != "2.0" || row.get("result").is_some() || row.get("error").is_some() {
            return invalid();
        }
        let params = row.get("params");
        let Some(id) = row.get("id") else {
            // Sequential delivery means cancellation arrives after dispatch
            // has returned. Never interpret a notification as a tool call.
            if method == "notifications/initialized"
                && matches!(self.phase, Phase::Handshake)
                && params.is_none_or(Value::is_object)
            {
                self.phase = Phase::Ready;
            }
            return None;
        };
        if !(id.is_string() || id.is_i64() || id.is_u64()) {
            return invalid();
        }
        if !self
            .ids
            .insert(Sha256::digest(id.to_string().as_bytes()).into())
        {
            return Some(error(id, -32600, "Repeated request id"));
        }
        let bad = || Some(error(id, -32602, "Invalid params"));
        if params.is_some_and(|p| !p.is_object())
            || params.is_some_and(|p| p.get("_meta").is_some_and(|m| !m.is_object()))
        {
            return bad();
        }
        let p = &row["params"];
        let result = match method {
            "ping" => json!({}),
            "initialize" if matches!(self.phase, Phase::New) => {
                if !p["protocolVersion"].is_string()
                    || !p["capabilities"].is_object()
                    || !p["clientInfo"]["name"].is_string()
                    || !p["clientInfo"]["version"].is_string()
                {
                    return bad();
                }
                self.phase = Phase::Handshake;
                json!({
                    "protocolVersion":"2025-11-25",
                    "capabilities":{"tools":{}},
                    "serverInfo":{"name":"klarch","version":env!("CARGO_PKG_VERSION")}
                })
            }
            "initialize" => return Some(error(id, -32600, "Already initialized")),
            _ if !matches!(self.phase, Phase::Ready) => {
                return Some(error(id, -32002, "Complete initialization first"));
            }
            "tools/list" if p.get("cursor").is_none() => json!({"tools":tools}),
            "tools/list" => return bad(),
            "tools/call" => {
                let Some(name) = p["name"].as_str() else {
                    return bad();
                };
                if !tools
                    .as_array()
                    .is_some_and(|list| list.iter().any(|t| t["name"] == name))
                {
                    return Some(error(id, -32602, "Unknown tool"));
                }
                let args = p.get("arguments").cloned().unwrap_or_else(|| json!({}));
                if !args.is_object() {
                    return bad();
                }
                match call(name, args) {
                    Ok(result) => result,
                    Err(reason) => {
                        return Some(error(id, -32602, &super::workflow::diagnostic(&reason)))
                    }
                }
            }
            _ => return Some(error(id, -32601, "Method not found")),
        };
        Some(json!({"jsonrpc":"2.0","id":id,"result":result}))
    }
}

pub(super) fn serve(
    mut input: impl BufRead,
    mut output: impl Write,
    tools: Value,
    mut call: impl FnMut(&str, Value) -> Result<Value, String>,
    mut delivered: impl FnMut(&Value, Option<&std::io::Error>),
) -> Result<(), String> {
    let mut session = Session::default();
    let mut line = Vec::new();
    loop {
        line.clear();
        let size = input
            .by_ref()
            .take(MAX_FRAME as u64 + 1)
            .read_until(b'\n', &mut line)
            .map_err(|e| e.to_string())?;
        if size == 0 {
            return Ok(());
        }
        let reply = if !line.ends_with(b"\n") {
            // Drain the entire rejected frame. Its suffix might itself
            // be a complete request, including a paid launch.
            input.skip_until(b'\n').map_err(|e| e.to_string())?;
            error(&Value::Null, -32700, "Oversized or unfinished message")
        } else if let Ok(row) = serde_json::from_slice(&line) {
            let Some(response) = session.request(row, &tools, &mut call) else {
                continue;
            };
            response
        } else {
            error(&Value::Null, -32700, "Parse error")
        };
        let delivery = writeln!(output, "{reply}").and_then(|()| output.flush());
        delivered(&reply, delivery.as_ref().err());
        delivery.map_err(|e| e.to_string())?;
    }
}

#[cfg(test)]
mod tests;
