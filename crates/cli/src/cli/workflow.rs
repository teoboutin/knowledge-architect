//! Continuation and bounded diagnostics shared by MCP tools.
mod server;
use knowledge_architect_methodology::{Cursor, Delivery};
use serde_json::{json, Value};
pub(super) use server::embedded;
pub use server::mcp;

struct Response {
    outcome: Result<Delivery, String>,
}

fn position(cursor: &Cursor) -> String {
    format!("{}:{}@{}", cursor.artifact, cursor.unit, cursor.offset)
}

// Do not echo an entire rejected argument or underlying tool output.
pub(super) fn diagnostic(message: &str) -> String {
    const LIMIT: usize = 2048;
    if message.len() <= LIMIT {
        return message.to_owned();
    }
    format!(
        "{}… [diagnostic truncated]",
        &message[..message.floor_char_boundary(LIMIT)]
    )
}

fn cursor(value: &str) -> Result<Cursor, String> {
    let error = "expected DIGEST:UNIT@BYTE";
    let (digest, range) = value.split_once(':').ok_or(error)?;
    let (unit, offset) = range.split_once('@').ok_or(error)?;
    if digest.len() != 64 || !digest.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(error.into());
    }
    Ok(Cursor {
        artifact: digest.into(),
        unit: unit.parse().map_err(|_| error)?,
        offset: offset.parse().map_err(|_| error)?,
    })
}

impl Response {
    fn envelope(&self, build: &str) -> Value {
        let (status, text, cursor, next) = match &self.outcome {
            Ok(p) => (
                "ok",
                p.text.clone(),
                Some(position(&p.start)),
                p.next.as_ref().map(position),
            ),
            Err(e) => ("blocked", diagnostic(e), None, None),
        };
        json!({"version":2,"status":status,"text":text,"cursor":cursor,"next":next,"build":build})
    }
}
