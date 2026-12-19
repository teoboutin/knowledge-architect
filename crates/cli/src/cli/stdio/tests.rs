//! Exercise the real frame reader with an in-memory client.
use super::*;

const START: &str = r#"{"jsonrpc":"2.0","id":"hello","method":"initialize","params":{"protocolVersion":"unknown","clientInfo":{"name":"client","version":"1"},"capabilities":{}}}"#;
const READY: &str = r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#;
const CALL: &str = r#"{"jsonrpc":"2.0","id":7,"method":"tools/call","params":{"name":"ground","arguments":{"work":["x"]}}}"#;

fn exchange(stream: &str) -> (Vec<Value>, Vec<Value>) {
    let mut output = Vec::new();
    let mut calls = Vec::new();
    serve(
        stream.as_bytes(),
        &mut output,
        json!([{"name":"ground","inputSchema":{"type":"object"}}]),
        |name, args| {
            assert_eq!(name, "ground");
            calls.push(args);
            Ok(json!({"content":[{"type":"text","text":"line\nline"}]}))
        },
        |_, _| {},
    )
    .unwrap();
    let replies = std::str::from_utf8(&output)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    (replies, calls)
}

/// Initialization needs the client's confirmation. Only an identified
/// request runs a tool, once. Catches dropping the ready check or
/// accepting a reused id.
#[test]
fn handshake_and_delivery() {
    let stream = format!(
        "{START}\n{}\n{READY}\n{}\n{}\n{}\n{CALL}\n{CALL}\n{}\n",
        CALL.replace('7', "6"),
        r#"{"jsonrpc":"2.0","method":"ping","id":1}"#,
        r#"{"jsonrpc":"2.0","method":"tools/list","id":2}"#,
        CALL.replace("\"id\":7,", ""),
        r#"{"jsonrpc":"2.0","method":"notifications/cancelled","params":{"requestId":7}}"#
    );
    let (r, calls) = exchange(&stream);
    assert_eq!(calls, [json!({"work":["x"]})]);
    assert_eq!(r.len(), 6);
    assert_eq!(r[0]["id"], "hello");
    assert_eq!(r[0]["result"]["protocolVersion"], "2025-11-25");
    assert_eq!(r[1]["error"]["code"], -32002);
    assert_eq!(r[2]["result"], json!({}));
    assert_eq!(r[3]["result"]["tools"][0]["name"], "ground");
    assert_eq!(r[4]["result"]["content"][0]["text"], "line\nline");
    assert_eq!(r[5]["error"]["code"], -32600);
}

/// An oversized prefix cannot smuggle a valid suffix to the dispatcher.
/// Catches reading a second frame before consuming the newline.
#[test]
fn discard_frame() {
    let stream = format!(
        "{START}\n{READY}\n{}{CALL}\n{}\n{CALL}",
        " ".repeat(MAX_FRAME + 1),
        r#"{"jsonrpc":"2.0","method":"ping","id":8}"#
    );
    let (r, calls) = exchange(&stream);
    assert!(calls.is_empty());
    assert_eq!(r.len(), 4);
    assert_eq!(r[1]["error"]["code"], -32700);
    assert_eq!(r[2]["id"], 8);
    assert_eq!(r[3]["error"]["code"], -32700);
}

/// Reject malformed requests at the protocol boundary. Catches
/// forwarding a non-object argument list to the application.
#[test]
fn protocol_errors() {
    for (row, code) in [
        ("{".to_owned(), -32700),
        ("[]".to_owned(), -32600),
        (CALL.replace('7', "null"), -32600),
        (CALL.replace("tools/call", "other"), -32601),
        (CALL.replace("ground", "other"), -32602),
        (CALL.replace(r#"{"work":["x"]}"#, "[]"), -32602),
    ] {
        let (r, calls) = exchange(&format!("{START}\n{READY}\n{row}\n"));
        assert!(calls.is_empty());
        assert_eq!(r.len(), 2);
        assert_eq!(r[1]["error"]["code"], code);
    }
}
