//! Exercise the real transport without authenticating or calling a provider.
#![cfg(unix)]
mod support;
use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
};
use support::{run_with_env, worklist_project, Sandbox, WORKLIST_MANIFEST};

const REPORT: &str = "The change covers the requested case.";

fn fixture(tag: &str, harnesses: &[&str]) -> (Sandbox, PathBuf) {
    let (repo, bin) = worklist_project(tag);
    repo.write(
        ".gitignore",
        "/target/\n/.knowledge-architect/state/\n/.knowledge-architect/local.md\n/.knowledge-architect/worktrees/\n",
    );
    repo.write(
        "docs/goals.md",
        "# Goals\n\n### One goal `##top-goal`\n\none two three four five six seven eight\n",
    );

    repo.write(
        "knowledge-architect.toml",
        &WORKLIST_MANIFEST.replace("harness = []", &format!("harness = {harnesses:?}")),
    );
    repo.write("discussion.txt", "grounding discussion");
    repo.stage();
    repo.git(&["commit", "-qm", "fixture"]);
    fs::create_dir(&bin).unwrap();
    let git = std::env::split_paths(&std::env::var_os("PATH").unwrap())
        .map(|p| p.join("git"))
        .find(|p| p.is_file())
        .unwrap();
    std::os::unix::fs::symlink(git.canonicalize().unwrap(), bin.join("git")).unwrap();

    (repo, bin)
}

/// The PATH contains only the requested clients and git. Record launches
/// separately from sign-in checks so a replay cannot hide another call.
fn install(bin: &Path, provider: &str) {
    install_with_prompt(
        bin,
        provider,
        r#"while IFS= read -r line; do
    case "$line" in Role\ instructions\ changed*) printf changed >"$bin/changed";; edition-*) printf '%s\n' "$line" >>"$bin/editions";; esac
done"#,
    );
}

fn install_with_prompt(bin: &Path, provider: &str, consume_prompt: &str) {
    let search = serde_json::to_string(REPORT).unwrap();
    let script = format!(
        r#"#!/bin/sh
set -eu
bin=${{0%/*}}
case "$1 $2" in
    "auth status"|"login status")
        if [ -e "$bin/revoke" ]; then
            while IFS= read -r line; do printf '%s\n' "$line"; done <"$bin/revoke" >knowledge-architect.toml
        fi
        test ! -f "$bin/signed-out"; exit ;;
esac
read -r role
{consume_prompt}
printf '%s %s %s\n' '{provider}' "$role" "$*" >>"$bin/launches"
reply='{search}'
if [ "{provider}" = claude ]; then
    while [ "$1" != "--session-id" ]; do shift; done
    printf '%s\n' "$2" >"$bin/thread"
    printf '{{"type":"system","subtype":"init","session_id":"%s"}}\n' "$2"
    printf '{{"type":"result","subtype":"success","session_id":"%s","is_error":false,"result":%s}}\n' "$2" "$reply"
else
    id=local
    if [ -f "$bin/thread" ]; then read -r id <"$bin/thread"; fi
    printf '{{"type":"thread.started","thread_id":"%s"}}\n{{"type":"turn.started"}}\n' "$id"
    printf '{{"type":"item.completed","item":{{"type":"agent_message","phase":"final_answer","text":%s}}}}\n' "$reply"
    printf '{{"type":"turn.completed"}}\n'
fi
"#
    );
    let worker = bin.join(provider);
    fs::write(&worker, script).unwrap();
    fs::set_permissions(&worker, fs::Permissions::from_mode(0o755)).unwrap();
}

#[test]
fn partition_without_workers() {
    let (repo, bin) = fixture("partition-only", &[]);
    let read = |extra: &[&str]| {
        let (text, err, status) = run_with_env(
            &repo.dir,
            &[&["partition", "goal", "--partitions", "4"][..], extra].concat(),
            &[("PATH", &bin)],
        );
        assert_eq!(status, 0, "{err}");
        text
    };
    let inventory = read(&[]);
    assert!(
        inventory.contains("Partition 1 of 1") && inventory.contains("top-goal"),
        "{inventory}"
    );
    assert!(!inventory.contains("one two three"));
    let full = read(&["--bodies"]);
    assert!(
        full.starts_with(&inventory) && full.contains("one two three"),
        "{full}"
    );
    assert!(!bin.join("launches").exists());
}

#[cfg(target_os = "linux")]
#[test]
#[allow(clippy::print_stderr, reason = "explain a skipped platform trial")]
fn supervised_followup_survives_the_starting_cli() {
    if !std::process::Command::new("systemctl")
        .args(["--user", "show", "--property=Version"])
        .output()
        .is_ok_and(|o| o.status.success())
    {
        eprintln!("Skipping worker dispatch trial without a user manager");
        return;
    }
    let (repo, bin) = fixture("supervised", &["codex"]);
    for program in ["systemd-run", "systemctl"] {
        std::os::unix::fs::symlink(format!("/usr/bin/{program}"), bin.join(program)).unwrap();
    }
    install(&bin, "codex");
    let run = |args: &[&str]| {
        let (output, err, code) = run_with_env(
            &repo.dir,
            &[&["operation"][..], args].concat(),
            &[("PATH", &bin)],
        );
        assert_eq!(code, 0, "{output}{err}");
        output
    };
    let role = ".knowledge-architect/handbook/roles/project/independent.md";
    for body in ["edition-A", "edition-B"] {
        repo.write(role, body);
        repo.stage();
        repo.git(&["commit", "-qm", body]);
    }
    repo.write(role, "edition-dirty");
    let args = [
        "start",
        "--worker",
        "codex",
        "--purpose",
        "review",
        "--role",
        "project/independent",
        "--task",
        "inspect changes",
        "--subject",
        "HEAD~1",
        "--summary",
        "review HEAD",
    ];
    let old_store = repo.path(".knowledge-architect/state/work.sqlite");
    fs::create_dir_all(old_store.parent().unwrap()).unwrap();
    fs::write(&old_store, b"unknown version").unwrap();
    let preview = run(&args);
    assert!(
        preview.contains("Unable to inspect previous workers"),
        "{preview}"
    );
    assert!(preview.contains("inspect changes"));
    assert!(preview.contains("edition-A") && !preview.contains("edition-B"));
    // Keep the journal unavailable for both turns. A lost offer must never
    // prevent the worker returning or cause the operation to run again.
    let operations = repo.path(".knowledge-architect/state/operations");
    let unavailable = operations.join("journal.sqlite");
    fs::create_dir_all(&unavailable).unwrap();
    let mut missing = args;
    *missing.last_mut().unwrap() = "missing edition";
    missing[10] = "HEAD~2";
    let (_, err, code) = run_with_env(
        &repo.dir,
        &[&["operation"][..], &missing, &["--launch"]].concat(),
        &[("PATH", &bin)],
    );
    assert_ne!(code, 0);
    assert!(err.contains("--instructions"), "{err}");
    assert!(!bin.join("launches").exists());
    let started = run(&[&args[..], &["--launch"]].concat());
    assert!(
        started.contains("Unable to inspect previous workers"),
        "{started}"
    );
    assert_eq!(fs::read(old_store).unwrap(), b"unknown version");
    let id = started.split_whitespace().nth(1).unwrap();
    let first = run(&["wait", id, "--seconds", "10"]);
    assert!(first.contains("reports received"), "{first}");
    assert!(first.contains(REPORT));
    assert!(run(&["list"]).contains(id));
    let conversation = first
        .split("Conversation ")
        .nth(1)
        .unwrap()
        .split_whitespace()
        .next()
        .unwrap();
    run(&[
        "continue",
        id,
        conversation,
        "1",
        "--message",
        "check again",
        "--subject",
        "HEAD",
    ]);
    let second = run(&["wait", id, "--seconds", "10"]);
    assert_eq!(second.matches(REPORT).count(), 2, "{second}");
    assert_eq!(run(&["show", id]), second);
    assert_eq!(
        fs::read_to_string(bin.join("editions")).unwrap(),
        "edition-A\nedition-B\n"
    );
    assert!(bin.join("changed").is_file());
    fs::remove_dir(&unavailable).unwrap();
    // Two catch-up reads of both replies are still two observations.
    for _ in 0..2 {
        assert_eq!(run(&["show", id]), second);
    }
    let (inventory, err, status) = run_with_env(
        &repo.dir,
        &["journal", "list", "--operation", id, "--kind", "worker"],
        &[("PATH", &bin)],
    );
    assert_eq!(status, 0, "{err}");
    assert_eq!(inventory.matches("exit 0").count(), 2, "{inventory}");
    assert!(inventory.contains("inspect changes"), "{inventory}");
    check_independent_reports(&repo.dir, &operations);
    let launches = fs::read_to_string(bin.join("launches")).unwrap();
    assert_eq!(launches.lines().count(), 2);
    assert!(launches.lines().nth(1).unwrap().contains("resume local"));
}

#[cfg(target_os = "linux")]
#[test]
fn operation_pages_cannot_repeat_a_launch() {
    use serde_json::json;
    let (repo, bin) = fixture("operation-pages", &["codex"]);
    install(&bin, "codex");
    let mut command = std::process::Command::new(support::klarch());
    let mut client = support::mcp::Client::spawn(command.env("PATH", &bin), &repo.dir);
    let args = json!({"purpose":"search","worker":"codex","role":"reader","summary":"inspect","instructions":"look","task":["hello ".repeat(4500)]});
    let preview = client.call("operation_start", args.clone());
    let cursor = preview["result"]["structuredContent"]["next"]
        .as_str()
        .expect("preview has another page");
    let next = client.call("operation_page", json!({"cursor":cursor}));
    assert_eq!(next["result"]["structuredContent"]["cursor"], cursor);
    let mut invalid = args;
    invalid["action"] = json!("start");
    invalid["launch"] = json!(true);
    let denied = client.call("operation_list", invalid);
    assert_eq!(denied["result"]["isError"], true);
    assert!(!bin.join("launches").exists());
    assert!(!repo.dir.join(".knowledge-architect/state").exists());
}

#[cfg(target_os = "linux")]
#[test]
fn journal_selection_matches_across_transports_and_binds_the_preview() {
    use serde_json::json;
    let (repo, bin) = fixture("journal-preview", &["claude"]);
    install(&bin, "claude");
    let mut command = std::process::Command::new(support::klarch());
    let mut client = support::mcp::Client::spawn(command.env("PATH", &bin), &repo.dir);
    let mut args = json!({"purpose":"search","worker":"claude","role":"reader","summary":"inspect","instructions":"look","task":["trace changes"]});
    let plain = content(&client.call("operation_start", args.clone()));
    assert!(
        plain.contains("No journal helper") && plain.contains("WebSearch"),
        "{plain}"
    );
    args["journal"] = json!(true);
    let preview = content(&client.call("operation_start", args));
    assert!(preview.contains("Journal helper enabled"), "{preview}");
    let digest = preview
        .split_once("--expect ")
        .unwrap()
        .1
        .split('.')
        .next()
        .unwrap();
    let cli = [
        "operation",
        "start",
        "--purpose",
        "search",
        "--worker",
        "claude",
        "--role",
        "reader",
        "--summary",
        "inspect",
        "--instructions",
        "look",
        "--task",
        "trace changes",
        "--expect",
        digest,
    ];
    let (out, err, code) = run_with_env(
        &repo.dir,
        &[&cli[..], &["--journal"]].concat(),
        &[("PATH", &bin)],
    );
    assert_eq!(code, 0, "{out}{err}");
    assert_eq!(out.trim(), preview.trim());
    let (out, err, code) = run_with_env(&repo.dir, &cli, &[("PATH", &bin)]);
    assert_ne!(code, 0);
    assert!(format!("{out}{err}").contains("assignment changed"));
    assert!(!bin.join("launches").exists());
}

/// Material reaches the first scratch as frozen bytes, and a follow-up
/// carries only the selected supplement into a fresh scratch. The fake
/// worker checks its own scratch and records any failure for the test.
#[cfg(target_os = "linux")]
#[test]
#[allow(clippy::print_stderr, reason = "explain a skipped platform trial")]
fn operation_material_carries_one_selected_supplement() {
    if !std::process::Command::new("systemctl")
        .args(["--user", "show", "--property=Version"])
        .output()
        .is_ok_and(|o| o.status.success())
    {
        eprintln!("Skipping worker dispatch trial without a user manager");
        return;
    }
    check_material_and_journal("review", &[]);
    check_material_and_journal("search", &["--journal"]);
}

#[cfg(target_os = "linux")]
fn check_material_and_journal(purpose: &str, extra: &[&str]) {
    let (repo, bin) = fixture("operation-material", &["codex"]);
    for program in ["systemd-run", "systemctl"] {
        std::os::unix::fs::symlink(format!("/usr/bin/{program}"), bin.join(program)).unwrap();
    }
    // No trailing newline and a control byte, so a text rewrite would differ.
    let original: &[u8] = b"first line\n\tsecond line \x01 without newline";
    fs::write(repo.path("discussion.txt"), original).unwrap();
    repo.stage();
    repo.git(&["commit", "-qm", "material"]);
    fs::write(bin.join("original"), original).unwrap();
    // PATH holds only the fixture's clients, so use absolute tool paths.
    let checks = r#"fail() { printf '%s\n' "$1" >>"$bin/failed"; exit 1; }
./journal list --kind worker --latest --operation "$KLARCH_OPERATION" > /dev/null || fail "journal helper"
case "$*" in
    *"resume "*)
        /usr/bin/cmp -s inputs/case/repro "$bin/original" || fail "carried bytes differ"
        test "$(/usr/bin/find inputs -type f)" = inputs/case/repro || fail "other inputs present"
        test ! -e supplements/other.txt || fail "other supplement present"
        test ! -e supplements/case/repro || fail "old supplement present"
        /usr/bin/mkdir -p supplements/case
        printf 'second version' >supplements/case/repro ;;
    *)
        if test -f inputs/case/repro; then
            /usr/bin/cmp -s inputs/case/repro "$bin/original" || fail "replace did not retain original input"
            printf ok >"$bin/replaced"
        else
        /usr/bin/cmp -s inputs/discussion.txt "$bin/original" || fail "material bytes differ"
        /usr/bin/mkdir -p supplements/case
        /usr/bin/cp inputs/discussion.txt supplements/case/repro
        printf 'unselected' >supplements/other.txt
        fi ;;
esac
prompt=$(/usr/bin/cat)
case "$prompt" in
    *"Journal helper enabled"*'./journal list'*) ;;
    *) fail "journal missing from assignment" ;;
esac
test -n "$KLARCH_JOURNAL_THROUGH" || fail "missing cutoff"
printf '%s\n' "$KLARCH_JOURNAL_THROUGH" >>"$bin/cutoffs""#;
    install_with_prompt(&bin, "codex", checks);
    let run = |args: &[&str]| {
        let (output, err, code) = run_with_env(
            &repo.dir,
            &[&["operation"][..], args].concat(),
            &[("PATH", &bin)],
        );
        assert_eq!(code, 0, "{output}{err}");
        output
    };
    let failed = || fs::read_to_string(bin.join("failed")).unwrap_or_default();
    let started = run(&[
        &[
            "start",
            "--worker",
            "codex",
            "--purpose",
            purpose,
            "--role",
            "independent",
            "--task",
            "reproduce the case",
            "--instructions",
            "keep a reproduction",
            "--summary",
            "reproduce",
            "--material",
            "discussion.txt",
            "--launch",
        ][..],
        extra,
    ]
    .concat());
    let id = started.split_whitespace().nth(1).unwrap();
    let first = run(&["wait", id, "--seconds", "10"]);
    assert_eq!(failed(), "", "{first}");
    assert!(first.contains("reports received"), "{first}");
    let shown = run(&["show", id]);
    assert!(shown.contains("supplements/case/repro"), "{shown}");
    let conversation = first
        .split("Conversation ")
        .nth(1)
        .unwrap()
        .split_whitespace()
        .next()
        .unwrap();
    run(&[
        "continue",
        id,
        conversation,
        "1",
        "--message",
        "check the reproduction",
        "--carry",
        "case/repro",
    ]);
    let second = run(&["wait", id, "--seconds", "10"]);
    assert_eq!(failed(), "", "{second}");
    assert!(second.contains("reports received"), "{second}");
    assert_eq!(second.matches(REPORT).count(), 2, "{second}");
    let listed = run(&["show", id]);
    let copies = listed
        .lines()
        .filter(|l| l.starts_with("supplements/case/repro "))
        .map(|l| fs::read(l.split_once(" bytes) ").unwrap().1).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(copies, [original, b"second version"]);
    run(&[
        "continue",
        id,
        conversation,
        "2",
        "--replace",
        "--carry-input",
        "case/repro",
        "--message",
        "inspect the previous input",
    ]);
    let third = run(&["wait", id, "--seconds", "10"]);
    assert_eq!(failed(), "", "{third}");
    assert!(bin.join("replaced").exists(), "{third}");

    let launches = fs::read_to_string(bin.join("launches")).unwrap();
    assert_eq!(launches.lines().count(), 3, "{launches}");
    let cutoffs = fs::read_to_string(bin.join("cutoffs")).unwrap();
    assert_eq!(cutoffs.lines().count(), 3);
    assert!(cutoffs.lines().all(|v| Some(v) == cutoffs.lines().next()));
}

#[cfg(target_os = "linux")]
#[test]
#[allow(clippy::print_stderr, reason = "explain a skipped platform trial")]
fn worker_check_and_collection_use_the_frozen_selection() {
    if !std::process::Command::new("systemctl")
        .args(["--user", "show", "--property=Version"])
        .output()
        .is_ok_and(|o| o.status.success())
    {
        eprintln!("Skipping worker dispatch trial without a user manager");
        return;
    }
    let (repo, bin) = fixture("worksheet", &["codex"]);
    for program in ["systemd-run", "systemctl"] {
        std::os::unix::fs::symlink(format!("/usr/bin/{program}"), bin.join(program)).unwrap();
    }
    let run = |args: &[&str]| {
        let (output, err, code) = run_with_env(
            &repo.dir,
            &[&["operation"][..], args].concat(),
            &[("PATH", &bin)],
        );
        assert_eq!(code, 0, "{output}{err}");
        output
    };
    let checks = r#"prompt=$(/usr/bin/cat)
test ! -e ./journal
case "$prompt" in *"No journal helper"*) ;; *) exit 37 ;; esac
check=$(printf '%s\n' "$prompt" | /usr/bin/grep '^./klarch-check ')
/usr/bin/grep -q 'top-goal' inputs/register/inventory.md
/usr/bin/grep -q 'one two three' inputs/register/collection.md
case "$*" in
    *"resume "*)
        /usr/bin/grep -q 'incomplete' classification.md
        printf '## goal@top-goal\n\ncurrent\n' >classification.md
        /bin/sh -c "$check" || exit 34 ;;
    *)
        if /bin/sh -c "$check"; then exit 35; fi
        printf '## goal@top-goal\n\ncurrent\n' >classification.md
        /bin/sh -c "$check" || exit 36
        printf '## incomplete\n\ndraft\n' >classification.md ;;
esac"#;
    install_with_prompt(&bin, "codex", checks);
    let args = [
        "start",
        "--worker",
        "codex",
        "--purpose",
        "search",
        "--role",
        "classify",
        "--task",
        "judge relevance",
        "--instructions",
        "classify",
        "--summary",
        "coverage",
        "--register",
        "goal",
        "--classify",
    ];
    let preview = run(&args);
    let digest = preview
        .split("--expect ")
        .nth(1)
        .unwrap()
        .split('.')
        .next()
        .unwrap();
    let launch = [&args[..], &["--expect", digest, "--launch"]].concat();
    let original = fs::read(repo.path("docs/goals.md")).unwrap();
    repo.write(
        "docs/goals.md",
        "# Goals\n\n### One goal `##top-goal`\n\nchanged body\n",
    );
    let (out, err, code) = run_with_env(
        &repo.dir,
        &[&["operation"][..], &launch].concat(),
        &[("PATH", &bin)],
    );
    assert_ne!(code, 0);
    assert!(format!("{out}{err}").contains("assignment changed"));
    assert!(!bin.join("launches").exists());
    fs::write(repo.path("docs/goals.md"), original).unwrap();
    let started = run(&launch);
    let id = started.split_whitespace().nth(1).unwrap();
    let first = run(&["wait", id, "--seconds", "10"]);
    assert!(first.contains("missing section goal@top-goal"), "{first}");
    assert!(first.contains(REPORT), "{first}");
    assert!(!first.contains("Combined classification"));
    let draft = first
        .lines()
        .find_map(|line| line.strip_prefix("draft/classification.md "))
        .unwrap();
    let conversation = first
        .split("Conversation ")
        .nth(1)
        .unwrap()
        .split_whitespace()
        .next()
        .unwrap();
    repo.write(
        "docs/goals.md",
        "# Goals\n\n### Another `##other`\n\nnew text\n",
    );
    run(&[
        "continue",
        id,
        conversation,
        "1",
        "--message",
        "repair the draft",
    ]);
    let second = run(&["wait", id, "--seconds", "10"]);
    assert!(second.contains("reports received"), "{second}");
    let result = second
        .lines()
        .find_map(|line| line.strip_prefix("Combined classification (section coverage checked) "))
        .unwrap();
    assert_eq!(
        fs::read_to_string(result).unwrap().trim(),
        "## goal@top-goal\n\ncurrent"
    );
    assert_eq!(
        fs::read_to_string(draft).unwrap(),
        "## incomplete\n\ndraft\n"
    );
    assert_eq!(
        fs::read_to_string(bin.join("launches"))
            .unwrap()
            .lines()
            .count(),
        2
    );
}

#[cfg(target_os = "linux")]
fn check_independent_reports(project: &Path, operations: &Path) {
    use knowledge_architect_journal::{Event, Journal, WorkerEvent};
    let journal = Journal::existing(project).unwrap().unwrap();
    let reports = (1..=journal.position().unwrap())
        .filter_map(|id| match journal.get(id).unwrap()?.event {
            Event::Worker {
                observation: WorkerEvent::Report { file },
                ..
            } => Some(file),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(reports.len(), 2);
    assert_eq!(reports[0], reports[1]);
    // The test project has no native transcript. Set the execution
    // database aside as well and retrieve the original through the journal.
    fs::rename(
        operations.join("execution.sqlite"),
        operations.join("held.sqlite"),
    )
    .unwrap();
    assert_eq!(journal.read(&reports[0]).unwrap(), REPORT.as_bytes());
    use knowledge_architect_journal::{Scope, Selection};
    let records = journal
        .select(&Selection {
            scope: Scope::Operation(journal.get(1).unwrap().unwrap().context.operation.unwrap()),
            through: None,
            kind: Some("report".into()),
            call: None,
            pattern: None,
        })
        .unwrap();
    assert!(records.gaps.is_empty());
    let records = records.records;
    assert_eq!(records.len(), 2);
    let first = &records[0];
    assert!(journal.detail(first).unwrap().contains(REPORT));
    assert!(journal
        .related(first, None)
        .unwrap()
        .iter()
        .any(|r| r.id == records[1].id));
    assert!(journal
        .related(first, Some(first.id))
        .unwrap()
        .iter()
        .all(|r| r.id < first.id));
}

/// Identifiers the journal reads. The test runner may itself be a session.
const SESSION_VARIABLES: [&str; 8] = [
    "KLARCH_NATIVE_THROUGH",
    "CODEX_THREAD_ID",
    "CLAUDE_CODE_SESSION_ID",
    "CODEX_TOOL_CALL_ID",
    "KLARCH_WORKER_ATTEMPT",
    "KLARCH_PARENT_FAMILY",
    "KLARCH_OPERATION",
    "KLARCH_JOURNAL_THROUGH",
];
const SESSION: (&str, &str) = ("CLAUDE_CODE_SESSION_ID", "s1");
const FAMILY: &str = "CLAUDE_CODE_SESSION_ID=s1";

/// A command seeing only the given session identifiers.
fn isolated(bin: &Path, vars: &[(&str, &str)]) -> std::process::Command {
    let mut command = std::process::Command::new(support::klarch());
    for name in SESSION_VARIABLES {
        command.env_remove(name);
    }
    command.env("PATH", bin).envs(vars.iter().copied());
    command
}

fn journal(dir: &Path, bin: &Path, vars: &[(&str, &str)], args: &[&str]) -> Result<String, String> {
    let out = isolated(bin, vars)
        .arg("journal")
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    let stdout = String::from_utf8(out.stdout).unwrap();
    if out.status.success() {
        Ok(stdout)
    } else {
        Err(stdout + &String::from_utf8(out.stderr).unwrap())
    }
}

fn listed(text: &str) -> usize {
    text.lines()
        .filter(|l| l.starts_with(|c: char| c.is_ascii_digit()))
        .count()
}

fn content(reply: &serde_json::Value) -> String {
    assert_ne!(reply["result"]["isError"], true, "{reply}");
    reply["result"]["structuredContent"]["text"]
        .as_str()
        .unwrap_or_else(|| panic!("{reply}"))
        .split_once("]\n")
        .unwrap()
        .1
        .rsplit_once("\nEND ")
        .unwrap()
        .0
        .to_owned()
}

/// The default view is one reliable family, sessionless notes need
/// --manual, and both interfaces share one journal and one rendering.
/// Searches are literal unless --regex. Consulting the journal records
/// nothing, so a repeated search cannot find its own arguments.
#[test]
fn journal_selects_one_population_across_interfaces() {
    use serde_json::json;
    use support::mcp::Client;
    let (repo, bin) = fixture("journal", &["codex"]);
    install(&bin, "codex");
    let run = |vars: &[(&str, &str)], args: &[&str]| journal(&repo.dir, &bin, vars, args);
    assert_eq!(
        run(&[], &["list", "--manual"]).unwrap().trim(),
        "No observations"
    );
    assert!(!repo.dir.join(".knowledge-architect/state").exists());

    run(&[], &["note", "manual lead"]).unwrap();
    let sourced = run(
        &[SESSION],
        &[
            "note",
            "found lead-x.q here",
            "--source",
            "docs/goals.md",
            "--source",
            "chat",
        ],
    )
    .unwrap();
    let sourced = sourced.trim().strip_prefix("Note ").unwrap();
    let mut client = Client::spawn(&mut isolated(&bin, &[SESSION]), &repo.dir);
    let bare = content(&client.call("journal_note", json!({"text":"found lead-xyq here"})));
    let bare = bare.trim().strip_prefix("Note ").unwrap();

    let family = run(&[SESSION], &["list"]).unwrap();
    assert_eq!(listed(&family), 2, "{family}");
    assert!(!family.contains("manual lead"), "{family}");
    assert_eq!(
        content(&client.call("journal_list", json!({}))).trim(),
        family.trim()
    );
    assert_eq!(run(&[], &["list", "--family", FAMILY]).unwrap(), family);
    let manual = run(&[SESSION], &["list", "--manual"]).unwrap();
    assert_eq!(listed(&manual), 1, "{manual}");
    assert!(manual.contains("manual lead"));
    assert_eq!(
        content(&client.call("journal_list", json!({"manual":true}))).trim(),
        manual.trim()
    );

    // Without one reliable family, no default population is guessed.
    assert!(run(&[], &["list"]).unwrap_err().contains("--manual"));
    let both = [SESSION, ("CODEX_THREAD_ID", "t1")];
    assert!(run(&both, &["list"]).is_err());
    assert!(run(&[], &["list", "--manual", "--family", FAMILY]).is_err());

    let literal = run(&[SESSION], &["search", "lead-x.q"]).unwrap();
    assert_eq!(listed(&literal), 1, "{literal}");
    let regex = run(&[SESSION], &["search", "lead-x.q", "--regex"]).unwrap();
    assert_eq!(listed(&regex), 2, "{regex}");
    let over_mcp = client.call("journal_search", json!({"text":"lead-x.q","regex":true}));
    assert_eq!(content(&over_mcp).trim(), regex.trim());
    assert!(run(&[SESSION], &["search", "lead(", "--regex"]).is_err());
    let unmatched = run(&[SESSION], &["search", "lead("]).unwrap();
    assert!(
        unmatched.contains("No matching observations"),
        "{unmatched}"
    );

    let shown = run(&[], &["show", sourced]).unwrap();
    assert!(
        shown.contains("docs/goals.md") && shown.contains("chat"),
        "{shown}"
    );
    let shown = run(&[], &["show", bare]).unwrap();
    assert!(shown.contains("\"sources\": []"), "{shown}");
    let id: i64 = bare.parse().unwrap();
    assert_eq!(
        content(&client.call("journal_show", json!({"id":id}))).trim(),
        shown.trim()
    );
    assert!(run(&[], &["show", "999"]).is_err());
    assert!(run(&[], &["note", "  "]).is_err());

    let reviewer = [
        ("KLARCH_WORKER_ATTEMPT", "scope"),
        ("KLARCH_PARENT_FAMILY", FAMILY),
        ("KLARCH_JOURNAL_THROUGH", sourced),
    ];
    let frozen = run(&reviewer, &["list"]).unwrap();
    assert!(frozen.contains("lead-x.q") && !frozen.contains("lead-xyq"));
    assert!(run(&reviewer, &["show", bare])
        .unwrap_err()
        .contains("--latest"));
    assert_eq!(run(&reviewer, &["list", "--latest"]).unwrap(), family);

    // Every consultation above left the populations unchanged.
    assert_eq!(run(&[SESSION], &["list"]).unwrap(), family);
    assert_eq!(run(&[SESSION], &["list", "--manual"]).unwrap(), manual);
    assert_eq!(run(&[SESSION], &["search", "lead-x.q"]).unwrap(), literal);
    assert!(!bin.join("launches").exists());
}

/// Journal tools take the CLI fields without an action and reject
/// anything else before writing. A long result continues through
/// journal_page.
#[test]
fn journal_mcp_rejects_malformed_arguments_and_pages() {
    use serde_json::json;
    use support::mcp::Client;
    let (repo, bin) = fixture("journal-mcp", &["codex"]);
    install(&bin, "codex");
    let mut client = Client::spawn(&mut isolated(&bin, &[]), &repo.dir);
    for (tool, args) in [
        ("journal_note", json!({})),
        ("journal_note", json!({"text":5})),
        ("journal_note", json!({"text":"tagged","action":"note"})),
        ("journal_list", json!({"action":"note","text":"smuggled"})),
        ("journal_show", json!({"id":"one"})),
        ("journal_search", json!({"regex":true})),
    ] {
        let reply = client.call(tool, args.clone());
        assert_eq!(reply["result"]["isError"], true, "{tool} {args} {reply}");
    }
    assert!(!repo.dir.join(".knowledge-architect/state").exists());

    let long = format!("{}END-MARK", "lead ".repeat(6000));
    let note = content(&client.call("journal_note", json!({"text":long,"source":["chat"]})));
    let id: i64 = note.trim().strip_prefix("Note ").unwrap().parse().unwrap();
    let mut page =
        client.call("journal_show", json!({"id":id}))["result"]["structuredContent"].clone();
    page["next"].as_str().expect("a long detail continues");
    assert!(!page["text"].as_str().unwrap().contains("END-MARK"));
    let mut read = String::new();
    loop {
        read.push_str(page["text"].as_str().unwrap());
        let Some(cursor) = page["next"].as_str().map(str::to_owned) else {
            break;
        };
        page = client.call("journal_page", json!({"cursor":cursor}))["result"]["structuredContent"]
            .clone();
        assert_eq!(page["cursor"], cursor.as_str(), "{page}");
    }
    assert!(read.contains("END-MARK") && read.contains("chat"));
    let manual = journal(&repo.dir, &bin, &[], &["list", "--manual"]).unwrap();
    assert_eq!(listed(&manual), 1, "{manual}");
    assert!(manual.contains('…'), "{manual}");
    assert!(!bin.join("launches").exists());
}

/// A closed reader interrupts delivery, not the original query. The failed
/// and successful requests under one shell call keep separate identities.
#[test]
fn journal_distinguishes_two_invocations_and_a_lost_delivery() {
    use knowledge_architect_journal::{Event, Journal};
    use std::process::Stdio;
    let (repo, bin) = fixture("closed-reader", &["codex"]);
    repo.write(
        "docs/goals.md",
        &format!(
            "# Goals\n\n### One goal `##top-goal`\n\n{}END-OF-TEXT\n",
            "many words ".repeat(60000)
        ),
    );
    let mut command = isolated(&bin, &[SESSION, ("CODEX_TOOL_CALL_ID", "shared-call")]);
    command
        .current_dir(&repo.dir)
        .args(["show", "goal@top-goal"]);
    let good = command.output().unwrap();
    assert!(good.status.success(), "{:?}", good.stderr);
    let output = String::from_utf8(good.stdout).unwrap();
    assert!(output.contains("END-OF-TEXT"));
    let mut child = command.stdout(Stdio::piped()).spawn().unwrap();
    drop(child.stdout.take());
    assert_eq!(child.wait().unwrap().code(), Some(2));
    let journal = Journal::existing(&repo.dir).unwrap().unwrap();
    assert_eq!(journal.position().unwrap(), 4);
    let request = journal.get(1).unwrap().unwrap();
    assert_eq!(request.context.call.as_deref(), Some("shared-call"));
    let Event::Request { arguments, .. } = &request.event else {
        panic!()
    };
    assert_eq!(arguments, &serde_json::json!(["show", "goal@top-goal"]));
    let related = journal.related(&request, None).unwrap();
    assert_eq!(related.len(), 3);
    assert_eq!(related[0].context.invocation, request.context.invocation);
    assert_ne!(related[1].context.invocation, request.context.invocation);
    assert_eq!(related[1].context.invocation, related[2].context.invocation);
    for (record, lost) in [(&related[0], false), (&related[2], true)] {
        let Event::Response {
            output: bytes,
            write_failure,
            ..
        } = &record.event
        else {
            panic!()
        };
        assert_eq!(bytes, &output);
        assert_eq!(write_failure.is_some(), lost);
    }
}

/// A refused investigation is still informative. Retain the actual tool
/// payload, excluding the connection's JSON-RPC traffic and ambient call id.
#[cfg(target_os = "linux")]
#[test]
fn journal_captures_mcp_request_and_blocked_result() {
    use knowledge_architect_journal::{Event, Journal};
    use serde_json::json;
    let (repo, bin) = fixture("mcp-observation", &["codex"]);
    let mut client = support::mcp::Client::spawn(
        &mut isolated(&bin, &[SESSION, ("CODEX_TOOL_CALL_ID", "startup")]),
        &repo.dir,
    );
    let args = json!({"purpose":"search","worker":"codex","role":"reader","summary":"inspect","instructions":"look","task":[""],"launch":true});
    let reply = client.call("operation_start", args.clone());
    assert_eq!(reply["result"]["isError"], true);
    let journal = Journal::existing(&repo.dir).unwrap().unwrap();
    let request = journal.get(1).unwrap().unwrap();
    assert!(request.context.call.is_none());
    let Event::Request { arguments, .. } = request.event else {
        panic!()
    };
    assert_eq!(
        arguments,
        json!({"tool":"operation_start","arguments":args})
    );
    let Event::Response {
        output,
        write_failure,
        ..
    } = journal.get(2).unwrap().unwrap().event
    else {
        panic!()
    };
    assert!(write_failure.is_none());
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&output).unwrap(),
        reply["result"]
    );
    assert_eq!(journal.position().unwrap(), 2);
}

/// Reviewers see the same conversation even if one of them starts late.
/// Explicit later inspection remains possible without changing the export.
#[test]
fn journal_export_uses_the_review_prefix_and_redacts_selected_material() {
    use knowledge_architect_transcript::{Native, Source};
    use serde_json::json;
    let (repo, bin) = fixture("history-selection", &["codex"]);
    let home = tempfile::tempdir().unwrap();
    let sessions = home.path().join("sessions");
    fs::create_dir(&sessions).unwrap();
    let source = Source {
        native: Native::Codex,
        session: "native".into(),
        path: sessions.join("rollout-example-native.jsonl"),
    };
    let text=[
        json!({"type":"session_meta","payload":{"id":"native","cwd":"/repo","source":"exec"}}),
        json!({"type":"event_msg","payload":{"type":"item_completed","item":{"type":"AgentMessage","content":"first proposal from example@invalid.example"}}}),
        json!({"type":"event_msg","payload":{"type":"item_completed","item":{"type":"UserMessage","content":"unattributed input"}}}),
        json!({"type":"event_msg","payload":{"type":"item_completed","item":{"type":"ContextCompaction"}}}),
        json!({"type":"response_item","payload":{"type":"function_call","name":"read","call_id":"f","arguments":"private arguments"}})
    ].iter().map(|row|format!("{row}\n")).collect::<String>();
    fs::write(&source.path, &text).unwrap();
    let pos = serde_json::to_string(&source.mark().unwrap()).unwrap();
    let later = json!({"type":"event_msg","payload":{"type":"item_completed","item":{"type":"AgentMessage","content":"later revision"}}});
    fs::write(&source.path, format!("{text}{later}\n")).unwrap();
    let invoke = |known: bool, args: &[&str]| {
        let mut call = isolated(
            &bin,
            &[
                ("KLARCH_WORKER_ATTEMPT", "trial"),
                ("KLARCH_JOURNAL_THROUGH", "0"),
                ("KLARCH_PARENT_FAMILY", "CODEX_THREAD_ID=native"),
            ],
        );
        if known {
            call.env("KLARCH_NATIVE_THROUGH", &pos);
        }
        call.current_dir(&repo.dir)
            .env("HOME", home.path())
            .env("CODEX_HOME", home.path())
            .env("XDG_CONFIG_HOME", home.path())
            .arg("journal")
            .args(args)
            .output()
            .unwrap()
    };
    assert!(!invoke(false, &["transcript"]).status.success());
    let dialogue = invoke(true, &["transcript", "--conversation"]);
    let view = String::from_utf8_lossy(&dialogue.stdout);
    assert!(
        view.contains("first proposal")
            && !view.contains("later revision")
            && !view.contains("private arguments"),
        "{dialogue:?}"
    );
    assert!(
        view.contains("[compaction]") && !view.contains("unattributed input"),
        "{view}"
    );
    let read = invoke(true, &["transcript", "--latest", "--tool", "f"]);
    let shown = String::from_utf8_lossy(&read.stdout);
    assert!(
        shown.contains("later revision")
            && shown.contains("private arguments")
            && shown.contains("unattributed input"),
        "{read:?}"
    );
    let args = [
        "export",
        "trial",
        "--subject",
        "Review",
        "--circumstances",
        "Inspect an earlier proposal",
        "--transcript",
    ];
    let result = invoke(true, &args);
    assert!(result.status.success(), "{result:?}");
    let dest = repo.path(".knowledge-architect/history/trial/README.md");
    let doc = fs::read_to_string(&dest).unwrap();
    assert!(
        doc.contains("first proposal") && doc.contains("Agent") && doc.contains("L2."),
        "{doc}"
    );
    assert!(doc.contains("call without recorded result"), "{doc}");
    assert!(!doc.contains("example@invalid.example"));
    assert!(!doc.contains("later revision") && !doc.contains("private arguments"));
    assert!(!invoke(true, &args).status.success());
    assert_eq!(fs::read_to_string(&dest).unwrap(), doc);
}
