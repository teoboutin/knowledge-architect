//! Exercise the real stdio server in an isolated pinned project.
mod support;

use serde_json::json;
use support::{klarch, mcp::Client, project, Sandbox};

fn fixture() -> Sandbox {
    let repo = project("core");
    repo.git(&["commit", "-qm", "fixture"]);
    repo
}

#[test]
fn discovery_offers_journal_without_a_work_ledger() {
    let repo = fixture();
    let mut client = Client::open(klarch(), &repo.dir);
    let list = client.request("tools/list", json!({}));
    let tools = list["result"]["tools"].as_array().unwrap();
    assert!(tools.iter().any(|t| t["name"] == "journal_list"));
    assert!(tools
        .iter()
        .all(|t| t["name"] != "orient" && t["name"] != "record"));
    let reply = client.list_manual();
    assert_eq!(reply["version"], 2);
    assert!(reply.get("work").is_none());
    assert!(!repo.path(".knowledge-architect/state").exists());
}

/// Changing branches at the same commit, or the project pin alone, makes
/// the running server stale. Mutation probe omits the branch comparison.
#[test]
fn changed_checkout_or_pin() {
    let repo = fixture();
    let mut client = Client::open(klarch(), &repo.dir);
    assert_eq!(client.list_manual()["status"], "ok");
    repo.git(&["switch", "-qc", "changed-branch"]);
    client.restart_required();
    drop(client);

    let mut client = Client::open(klarch(), &repo.dir);
    assert_eq!(client.list_manual()["status"], "ok");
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
    assert_eq!(client.list_manual()["status"], "ok");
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
