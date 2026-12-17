//! Exercise the real stdio server in an isolated pinned project.
mod support;

use serde_json::{json, Value};
use support::{klarch, mcp::Client, project, Sandbox};

fn fixture() -> Sandbox {
    let repo = project("core");
    repo.git(&["commit", "-qm", "fixture"]);
    repo
}

/// CLI JSON and the MCP response agree on the entire bounded page.
/// Mutation probe changes the MCP result without changing CLI output.
#[test]
fn same_pages() {
    let repo = fixture();
    let mut client = Client::open(klarch(), &repo.dir);
    let list = client.request("tools/list", json!({}));
    let tools = list["result"]["tools"].as_array().unwrap();
    for name in [
        "orient", "guidance", "inspect", "ground", "resume", "review", "audit", "resolve",
    ] {
        assert!(
            tools
                .iter()
                .any(|t| t["name"] == name && t["inputSchema"]["type"] == "object"),
            "{list}"
        );
    }
    for (args, params) in [
        (&["orient", "--json"][..], json!({})),
        (
            &[
                "guidance",
                "--activity",
                "bounded",
                "--observed",
                "input-changed",
                "--json",
            ][..],
            json!({"activity":"bounded","observed":["input-changed"]}),
        ),
        (
            &["guidance", "--purpose", "design", "--json"][..],
            json!({"purpose":"design"}),
        ),
    ] {
        let (output, err, code) = repo.run(args);
        assert_eq!(code, 0, "{output}{err}");
        let expected: Value = serde_json::from_str(&output).unwrap();
        let actual = client.call(args[0], params);
        assert_eq!(
            serde_json::from_str::<Value>(actual["result"]["content"][0]["text"].as_str().unwrap())
                .unwrap(),
            expected
        );
        assert_eq!(actual["result"]["structuredContent"], expected, "{actual}");
        assert_eq!(expected["status"], "ok");
        assert!(expected["text"].as_str().unwrap().contains("BEGIN "));
        let digest = expected["build"].as_str().unwrap();
        assert_eq!(digest.len(), 64);
        assert!(digest.bytes().all(|b| b.is_ascii_hexdigit()));
        for field in ["cursor", "next", "work"] {
            assert!(expected.get(field).is_some(), "{expected}");
        }
    }
    for (name, params) in [
        ("orient", json!({"unknown":true})),
        ("orient", json!({"cursor":null})),
        ("guidance", json!({"purpose":"other"})),
        ("guidance", json!({"activity":"ground"})),
        ("guidance", json!({"activity":"bounded","purpose":"design"})),
        (
            "guidance",
            json!({"activity":"design","observed":["unknown"]}),
        ),
        (
            "inspect",
            json!({"id":"x","subject":"one-two","source":"bad"}),
        ),
        ("ground", json!({"purpose":"design","work":[]})),
        ("resume", json!({"id":"x","decision":"without a question"})),
    ] {
        let reply = client.call(name, params);
        assert_eq!(reply["error"]["code"], -32602, "{reply}");
    }
    let invalid = client.call("inspect", json!({"id":"x","subject":"é".repeat(9000)}));
    assert!(invalid["error"]["message"].as_str().unwrap().len() < 2200);
    assert!(!repo.path(".knowledge-architect/state").exists());
}

/// Changing branches at the same commit, or the project pin alone, makes
/// the running server stale. Mutation probe omits the branch comparison.
#[test]
fn changed_checkout_or_pin() {
    let repo = fixture();
    let mut client = Client::open(klarch(), &repo.dir);
    assert_eq!(client.orient()["status"], "ok");
    repo.git(&["switch", "-qc", "changed-branch"]);
    client.restart_required();
    drop(client);

    let mut client = Client::open(klarch(), &repo.dir);
    assert_eq!(client.orient()["status"], "ok");
    // Bypass Sandbox::write here because it restores the running binary's pin.
    let path = repo.path("knowledge-architect.toml");
    let text = std::fs::read_to_string(&path).unwrap();
    std::fs::write(path, text.replace(env!("CARGO_PKG_VERSION"), "999.0.0")).unwrap();
    repo.stage();
    client.restart_required();
}

/// Rebuilding a binary can replace its file while the old process runs.
/// Mutation probe ignores the replacement at the original executable path.
#[cfg(unix)]
#[test]
fn replaced_executable() {
    let repo = fixture();
    let private = repo.outside("klarch");
    std::fs::copy(klarch(), &private).unwrap();
    let mut client = Client::open(&private, &repo.dir);
    assert_eq!(client.orient()["status"], "ok");
    let next = repo.outside("replacement");
    std::fs::write(&next, b"new artifact").unwrap();
    std::fs::rename(next, private).unwrap();
    client.restart_required();
}

/// Replacing Git metadata in place keeps path, manifest and branch equal.
/// Mutation probe drops the open handle identifying the original repository.
#[cfg(unix)]
#[test]
fn replaced_repository() {
    let repo = fixture();
    let mut client = Client::open(klarch(), &repo.dir);
    let branch = std::fs::read_to_string(repo.path(".git/HEAD")).unwrap();
    std::fs::rename(repo.path(".git"), repo.outside("previous")).unwrap();
    repo.git(&["init", "-q"]);
    std::fs::write(repo.path(".git/HEAD"), branch).unwrap();
    client.restart_required();
}

/// Only the actual checker can supply a pass. Evidence survives work on
/// other concerns. Mutation drops the previous disposition check on replay
/// or returns success for a check with findings.
#[test]
fn obligations_and_checks() {
    let repo = project("core");
    repo.write(
        ".gitignore",
        "/.knowledge-architect/worktrees/\n/.knowledge-architect/state/\n/.knowledge-architect/local.md\n",
    );
    repo.stage();
    repo.git(&["commit", "-qm", "fixture"]);
    let evidence = repo.outside("claim.txt");
    std::fs::write(&evidence, "agent claims approval and passing gates").unwrap();
    let mut client = Client::open(klarch(), &repo.dir);
    let initial=client.call("record",json!({"start":"bounded work","reason":"establish contract","respondent":"main","evidence":evidence}));
    let start = &initial["result"]["structuredContent"];
    assert_eq!(start["status"], "ok", "{initial}");
    assert!(start["check_passed"].is_null());
    let id = start["work"].as_str().unwrap();
    let cli = |args: &[&str], expected| {
        let (output, err, code) = repo.run(args);
        assert_eq!(code, expected, "{output}{err}");
        serde_json::from_str::<Value>(&output).unwrap()
    };
    let args =
        json!({"id":id,"reason":"establish contract","respondent":"main","evidence":evidence});
    assert_eq!(
        client.call("record", args.clone())["result"]["structuredContent"],
        *start
    );
    assert_eq!(
        client.call("verify", json!({"id":id,"passed":true}))["error"]["code"],
        -32602
    );
    let passed = cli(&["verify", id, "--json"], 0);
    assert_eq!(passed["check_passed"], true, "{passed}");
    assert!(passed["text"]
        .as_str()
        .unwrap()
        .contains("establish contract"));
    assert_eq!(
        client.call("verify", json!({"id":id}))["result"]["structuredContent"],
        passed
    );
    let resolve = json!({"id":id,"concerns":[0],"disposition":"resolved","reason":"compared contract","respondent":"main","evidence":evidence});
    assert_eq!(
        client.call("resolve", resolve)["result"]["structuredContent"]["status"],
        "ok"
    );
    assert_eq!(
        client.call("record", args)["result"]["structuredContent"]["status"],
        "blocked"
    );
    let follow = cli(
        &[
            "record",
            id,
            "--reason",
            "design conflict",
            "--respondent",
            "main",
            "--evidence",
            evidence.to_str().unwrap(),
            "--json",
        ],
        0,
    );
    assert!(follow["text"].as_str().unwrap().contains("design conflict"));
    repo.write("README.md", "# Example\n\n`goal@missing-claim`\n");
    assert_eq!(cli(&["verify", id, "--json"], 2)["status"], "blocked");
    repo.stage();
    repo.git(&["commit", "-qm", "broken reference"]);
    let failed = cli(&["verify", id, "--json"], 1);
    assert_eq!(failed["check_passed"], false, "{failed}");
    assert!(
        failed["text"].as_str().unwrap().contains("missing-claim"),
        "{failed}"
    );
    let other = client.call("verify", json!({"id":id}));
    assert_eq!(other["result"]["isError"], true, "{other}");
    assert_eq!(other["result"]["structuredContent"], failed);
}
