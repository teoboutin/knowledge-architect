//! Exercise the real transport without authenticating or calling a provider.
#![cfg(unix)]
mod support;
use std::{fs, os::unix::fs::PermissionsExt};
use support::{run_with_env, worklist_project};

/// Only the local script and git are discoverable on this PATH.
fn script(reply: &str) -> String {
    let encoded = serde_json::to_string(&serde_json::json!({"report":reply}).to_string()).unwrap();
    format!(
        r#"#!/bin/sh
set -eu
while [ "$1" != "--session-id" ]; do shift; done
while read -r line; do :; done
printf '{{"type":"system","subtype":"init","session_id":"%s"}}\n' "$2"
printf '{{"type":"result","subtype":"success","session_id":"%s","is_error":false,"result":%s}}\n' "$2" '{encoded}'
"#
    )
}

/// Main-only additions survive a restart and an oversized first page
/// continues through inspect. Missing original input withdraws coverage.
/// Mutation probe removes selection of the pending-decision condition.
#[test]
fn saved_guidance_and_search() {
    let (repo, bin) = worklist_project("ground");
    repo.write(
        ".gitignore",
        "/target/\n/.knowledge-architect/state/\n/.knowledge-architect/worktrees/\n",
    );
    repo.write(
        "docs/goals.md",
        "# Goals\n\n## One goal `##top-goal`\n\none two three four five six seven eight\n",
    );
    repo.write(
        ".knowledge-architect/methodology.toml",
        &format!(
            r#"version = 1
[[addition]]
id = "original-guidance"
activity = "ground"
role = "main"
when = ["decision-pending"]
text = "Pending ruling guidance {}"
"#,
            "abc ".repeat(4800)
        ),
    );
    repo.stage();
    repo.git(&["commit", "-qm", "fixture"]);
    assert_eq!(repo.run(&["orient"]).2, 0);
    assert!(!repo.dir.join(".knowledge-architect/state").exists());
    fs::create_dir(&bin).unwrap();
    let git = std::env::split_paths(&std::env::var_os("PATH").unwrap())
        .map(|p| p.join("git"))
        .find(|p| p.is_file())
        .unwrap();
    std::os::unix::fs::symlink(git.canonicalize().unwrap(), bin.join("git")).unwrap();
    let worker = bin.join("claude");
    fs::write(
        &worker,
        script("## Seed doubts\nnone\n## Omissions\nnone\n## Outside findings\nnone"),
    )
    .unwrap();
    fs::set_permissions(&worker, fs::Permissions::from_mode(0o755)).unwrap();
    let run = |args: &[&str]| {
        let (output, err, code) = run_with_env(&repo.dir, args, &[("PATH", &bin)]);
        assert_eq!(code, 0, "{output}{err}");
        output
    };
    repo.write("discussion.txt", "grounding discussion");
    let page = run(&["ground", "--purpose", "design", "--work", "discussion.txt"]);
    let id = page
        .split("Work \"")
        .nth(1)
        .unwrap()
        .split('"')
        .next()
        .unwrap();
    assert_eq!(page, run(&["inspect", id]));
    let digest = page.split_whitespace().nth(1).unwrap();
    let mut next = page.clone();
    let mut read = String::new();
    loop {
        read.push_str(&next);
        let Some((_, tail)) = next.lines().next().unwrap().split_once("CONTINUE ") else {
            break;
        };
        let pos = tail.split_whitespace().next().unwrap();
        next = run(&["inspect", id, "--cursor", &format!("{digest}:{pos}")]);
    }
    assert!(read.contains("Pending ruling guidance"));
    let q = read
        .split("Question ")
        .nth(1)
        .unwrap()
        .split_whitespace()
        .next()
        .unwrap();
    fs::write(&worker,script("- goal@top-goal | verdict: constrains | against: - | action: none | owner-question: | quote: one two three four five six seven eight | reason: existing rule\n\n## Decided\n\n## Met outside the task\n\n## Demands\n- goal@top-goal | check source\n## End demands")).unwrap();
    let args = [
        "resume",
        id,
        "--question",
        q,
        "--respondent",
        "main",
        "--decision",
        "keep the goal",
    ];
    let result = run(&args);
    assert!(result.contains("Partition checks complete"), "{result}");
    assert!(result.contains("check source"));
    assert_eq!(result, run(&args));
    repo.write("discussion.txt", "");
    assert_ne!(
        run_with_env(&repo.dir, &["resume", id], &[("PATH", &bin)]).2,
        0
    );
    assert!(run(&["inspect", id]).contains("Stale after"));
}
