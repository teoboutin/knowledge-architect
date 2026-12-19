//! Synchronous stdio client shared by workflow fixtures.
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Child, ChildStdout, Command, Stdio};
pub struct Client {
    child: Child,
    replies: Option<BufReader<ChildStdout>>,
    id: u32,
}

impl Client {
    pub fn open(binary: &Path, root: &Path) -> Self {
        Self::spawn(&mut Command::new(binary), root)
    }
    pub fn spawn(command: &mut Command, root: &Path) -> Self {
        let mut child = command
            .arg("mcp")
            .current_dir(root)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let replies = BufReader::new(child.stdout.take().unwrap());
        let mut client = Self {
            child,
            replies: Some(replies),
            id: 0,
        };
        let hello = client.request(
            "initialize",
            json!({
                "protocolVersion": "2025-11-25",
                "capabilities": {},
                "clientInfo": {"name": "fixture", "version": "1"}
            }),
        );
        assert_eq!(hello["result"]["protocolVersion"], "2025-11-25", "{hello}");
        assert!(hello["result"]["capabilities"]["tools"].is_object());
        client.send(json!({"jsonrpc":"2.0","method":"notifications/initialized"}));
        client
    }

    pub fn send(&mut self, message: Value) {
        let input = self.child.stdin.as_mut().unwrap();
        writeln!(input, "{message}").unwrap();
        input.flush().unwrap();
    }

    pub fn request(&mut self, method: &str, params: Value) -> Value {
        self.id += 1;
        self.send(json!({"jsonrpc":"2.0","id":self.id,"method":method,"params":params}));
        let mut line = String::new();
        self.replies.as_mut().unwrap().read_line(&mut line).unwrap();
        let reply: Value = serde_json::from_str(&line).unwrap_or_else(|e| panic!("{e}: {line}"));
        assert_eq!(reply["jsonrpc"], "2.0");
        assert_eq!(reply["id"], self.id);
        reply
    }

    pub fn disconnect(mut self, name: &str, args: Value) {
        self.id += 1;
        self.send(json!({"jsonrpc":"2.0","id":self.id,"method":"tools/call","params":{"name":name,"arguments":args}}));
        drop(self.child.stdin.take());
        drop(self.replies.take());
    }

    pub fn call(&mut self, name: &str, arguments: Value) -> Value {
        self.request("tools/call", json!({"name":name,"arguments":arguments}))
    }

    pub fn list_manual(&mut self) -> Value {
        let mut reply = self.call("journal_list", json!({"manual":true}));
        assert!(reply["result"]["structuredContent"].is_object(), "{reply}");
        reply["result"]["structuredContent"].take()
    }

    pub fn restart_required(&mut self) {
        let answer = self.list_manual();
        assert_eq!(answer["status"], "blocked", "{answer}");
        assert!(
            answer["text"]
                .as_str()
                .unwrap()
                .to_lowercase()
                .contains("restart"),
            "{answer}"
        );
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        // Close stdin before the fixture disappears, including on assertion failure.
        drop(self.child.stdin.take());
        drop(self.replies.take());
        let _ = self.child.wait();
    }
}
