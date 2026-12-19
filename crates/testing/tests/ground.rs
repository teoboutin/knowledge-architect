//! Exercise the real transport without authenticating or calling a provider.
#![cfg(unix)]
mod support;
use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
};
use support::{run_with_env, worklist_project, Sandbox, WORKLIST_MANIFEST};

const REPORT:&str = "- goal@top-goal | verdict: constrains | against: - | action: none | owner-question: | quote: one two three four five six seven eight | reason: existing rule\n\n## Decided\n\n## Met outside the task\n\n## Demands\n- goal@top-goal | check source\n## End demands";
const GROUND: &[&str] = &["ground", "--purpose", "design", "--work", "discussion.txt"];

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
    let encoded = |reply: &str| serde_json::to_string(reply).unwrap();
    let seed = encoded("## Seed doubts\nnone\n## Omissions\nnone\n## Outside findings\nnone");
    let search = encoded(REPORT);
    let review = encoded("KEY\n## Coverage\n- consistency\n## Checks\nRead the changed record\n## Outside\nRead its callers\n## Findings\n- docs/goals.md | missing reason | new paragraph\n- docs/design.md | caller relies on goal | first head\n## Gaps\nnone\n## End review");
    let (prefix, suffix) = review.split_once("KEY").unwrap();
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
case "$role" in
    draft-l1-1)
        for file in material-*.md; do
            while IFS= read -r line || [ -n "$line" ]; do printf '%s\n' "$line"; done <"$file"
        done >"$bin/delivered"
        reply='{search}' ;;
    seed-review) reply='{seed}' ;;
    consistency)
        IFS= read -r line < material-1.md
        key=${{line#Assignment key: }}
        reply='{prefix}'"$key"'{suffix}' ;;
    *) reply='{search}' ;;
esac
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

/// Main-only additions survive a restart and an oversized first page
/// continues through inspect. Missing original input withdraws coverage.
/// Mutation probe removes selection of the pending-decision condition.
#[test]
fn saved_guidance_and_search() {
    let (repo, bin) = fixture("ground", &["claude"]);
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
    install(&bin, "claude");
    let run = |args: &[&str]| {
        let (output, err, code) = run_with_env(&repo.dir, args, &[("PATH", &bin)]);
        assert_eq!(code, 0, "{output}{err}");
        output
    };
    let page = run(GROUND);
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
    repo.write("knowledge-architect.toml", WORKLIST_MANIFEST);
    repo.write("discussion.txt", "");
    assert_ne!(
        run_with_env(&repo.dir, &["resume", id], &[("PATH", &bin)]).2,
        0
    );
    assert!(run(&["inspect", id]).contains("Stale after"));
}

fn answer(page: &str) -> [&str; 8] {
    let id = page
        .split("Work \"")
        .nth(1)
        .unwrap()
        .split('"')
        .next()
        .unwrap();
    let question = page
        .split("Question ")
        .nth(1)
        .unwrap()
        .split_whitespace()
        .next()
        .unwrap();
    [
        "resume",
        id,
        "--question",
        question,
        "--respondent",
        "another-session",
        "--decision",
        "keep the goal",
    ]
}

/// An absent or signed-out searcher leaves the seed review intact. The
/// saved role choices including models survive a new invocation.
/// Both clients issue the same native id. Mutations skip the Codex
/// sign-in check or ignore withdrawal while checking readiness.
#[test]
fn mixed_resume() {
    let (repo, bin) = fixture("mixed-resume", &["claude", "codex"]);
    install(&bin, "claude");
    let run = |args: &[&str]| run_with_env(&repo.dir, args, &[("PATH", &bin)]);
    let mut args = GROUND.to_vec();
    args.extend([
        "--worker",
        "codex",
        "--seed-worker",
        "claude",
        "--model",
        "search-model",
        "--seed-model",
        "review-model",
    ]);
    let (page, err, code) = run(&args);
    assert_eq!(code, 0, "{page}{err}");
    let decision = answer(&page);
    let id = decision[1];
    let blocked = |args: &[&str]| {
        let (out, err, code) = run(args);
        assert_ne!(code, 0, "{out}{err}");
        assert!(
            err.contains("codex") && err.contains(&format!("inspect \"{id}\"")),
            "{out}{err}"
        );
        assert_eq!(
            fs::read_to_string(bin.join("launches"))
                .unwrap()
                .lines()
                .count(),
            1
        );
    };
    blocked(&decision);
    install(&bin, "codex");
    let signed_out = bin.join("signed-out");
    fs::write(&signed_out, "").unwrap();
    let resume = ["resume", id];
    blocked(&resume);
    fs::remove_file(signed_out).unwrap();
    let revoke = bin.join("revoke");
    let enabled = fs::read_to_string(repo.dir.join("knowledge-architect.toml")).unwrap();
    fs::write(&revoke, enabled.replace("[\"claude\", \"codex\"]", "[]")).unwrap();
    blocked(&resume);
    fs::remove_file(revoke).unwrap();
    // Revoking integration blocks even an already queued worker.
    repo.write("knowledge-architect.toml", WORKLIST_MANIFEST);
    blocked(&resume);
    repo.write(
        "knowledge-architect.toml",
        &WORKLIST_MANIFEST.replace("harness = []", "harness = [\"codex\"]"),
    );
    let (out, err, code) = run(&resume);
    assert_eq!(code, 0, "{out}{err}");
    assert!(out.contains("Partition checks complete"), "{out}");
    assert_eq!(run(&resume).0, out);
    let log = fs::read_to_string(bin.join("launches")).unwrap();
    let launches: Vec<_> = log.lines().collect();
    assert_eq!(launches.len(), 2, "{log}");
    assert!(
        launches[0].starts_with("claude seed-review ") && launches[0].contains("review-model"),
        "{log}"
    );
    assert!(
        launches[1].starts_with("codex ") && launches[1].contains("search-model"),
        "{log}"
    );
}

/// No provider means no Work or leases. A Codex-only checkout also
/// rejects explicit Claude, and completes both roles without Claude.
/// Mutation probe changes the Codex-only default to Claude.
#[test]
fn allowed_set() {
    for harnesses in [vec![], vec!["codex"]] {
        let (repo, bin) = fixture("allowed-set", &harnesses);
        install(&bin, "codex");
        let run = |args: &[&str]| run_with_env(&repo.dir, args, &[("PATH", &bin)]);
        let mut disabled = GROUND.to_vec();
        if !harnesses.is_empty() {
            disabled.extend(["--worker", "claude"]);
        }
        let (out, err, code) = run(&disabled);
        assert_ne!(code, 0, "{out}{err}");
        assert!(!repo.dir.join(".knowledge-architect/state").exists());
        assert!(!repo.dir.join(".knowledge-architect/worktrees").exists());
        assert!(!bin.join("launches").exists());
        assert_eq!(run(&["orient"]).2, 0);
        if !harnesses.is_empty() {
            let (page, err, code) = run(GROUND);
            assert_eq!(code, 0, "{page}{err}");
            let (out, err, code) = run(&answer(&page));
            assert_eq!(code, 0, "{out}{err}");
            assert!(out.contains("Partition checks complete"), "{out}");
        }
    }
}

/// Losing the MCP reply preserves the question. Resume through the CLI,
/// retrieve the remainder over MCP and reject the previous cursor.
/// Mutation probe drops the continuation from the shared envelope.
#[test]
fn disconnected_client() {
    use serde_json::{json, Value};
    use support::{klarch, mcp::Client};
    let (repo, bin) = fixture("disconnect", &["codex"]);
    install(&bin, "codex");
    repo.write(
        ".knowledge-architect/methodology.toml",
        &format!(
            r#"version = 1
[[addition]]
id = "extra-material"
activity = "ground"
role = "main"
text = "Read all of this {}"
"#,
            "abc ".repeat(4800)
        ),
    );
    repo.stage();
    repo.git(&["commit", "-qm", "addition"]);
    let open = || {
        Client::spawn(
            std::process::Command::new(klarch()).env("PATH", &bin),
            &repo.dir,
        )
    };
    let mut observer = open();
    open().disconnect(
        "ground",
        json!({"purpose":"design","work":["discussion.txt"]}),
    );
    let discovered = observer.orient();
    let id = discovered["text"]
        .as_str()
        .unwrap()
        .split("Work \"")
        .nth(1)
        .unwrap()
        .split('"')
        .next()
        .unwrap();
    let inspect = |client: &mut Client, params| {
        client.call("inspect", params)["result"]["structuredContent"].clone()
    };
    let mut page = inspect(&mut observer, json!({"id":id}));
    assert_eq!(page["status"], "question", "{page}");
    let stale = page["next"].as_str().unwrap().to_string();
    let mut read = String::new();
    loop {
        read.push_str(page["text"].as_str().unwrap());
        if page["next"].is_null() {
            break;
        }
        page = inspect(&mut observer, json!({"id":id,"cursor":page["next"]}));
    }
    let mut args = answer(&read).to_vec();
    args.push("--json");
    let (output, err, code) = run_with_env(&repo.dir, &args, &[("PATH", &bin)]);
    assert_eq!(code, 0, "{output}{err}");
    let cli: Value = serde_json::from_str(&output).unwrap();
    assert_eq!(cli["work"], id);
    assert_eq!(cli["status"], "ok");
    let replay = observer.call("resume", json!({"id":id}));
    assert_eq!(replay["result"]["structuredContent"], cli);
    assert!(cli["next"].is_string());
    let next = inspect(&mut observer, json!({"id":id,"cursor":cli["next"]}));
    assert_eq!(next["cursor"], cli["next"]);
    assert_eq!(next["status"], "ok");
    let blocked = inspect(&mut observer, json!({"id":id,"cursor":stale}));
    assert_eq!(blocked["status"], "blocked");
    let (output, _, code) = repo.run(&["inspect", id, "--cursor", &stale, "--json"]);
    assert_eq!(code, 2);
    assert_eq!(serde_json::from_str::<Value>(&output).unwrap(), blocked);
    assert_eq!(
        fs::read_to_string(bin.join("launches"))
            .unwrap()
            .lines()
            .count(),
        2
    );
}

/// Resolve a pair of concerns together without answering the main
/// session question. Exact replay through another transport preserves
/// the revision. Mutations drop exact replay or accept duplicate indices.
#[test]
fn review_and_resolve() {
    use serde_json::{json, Value};
    use support::{klarch, mcp::Client};
    let (repo, bin) = fixture("review", &["codex"]);
    repo.git(&["branch", "fixture-base"]);
    repo.write(
        "docs/goals.md",
        "# Goals\n\n### One goal `##top-goal`\n\nNew paragraph.\n",
    );
    repo.stage();
    repo.git(&["commit", "-qm", "change the goal"]);
    install(&bin, "codex");
    let scope = repo.outside("review.json");
    fs::write(&scope,json!({
        "task":"Review the changed goal",
        "standards":["docs/design.md"],
        "baseline":"fixture-base",
        "basis":{"moment":"checkpoint","changes":[],"rationale":"Only consistency in this fixture"},
        "grounding":["project/discussion.txt"], "sessions":[]
    }).to_string()).unwrap();
    let cli = |args: &[&str]| -> Value {
        let (output, err, code) = run_with_env(&repo.dir, args, &[("PATH", &bin)]);
        assert_eq!(code, 0, "{output}{err}");
        serde_json::from_str(&output).unwrap()
    };
    let mut client = Client::spawn(
        std::process::Command::new(klarch()).env("PATH", &bin),
        &repo.dir,
    );
    let preview = client.call("review", json!({"scope":scope,"preview":true}))["result"]
        ["structuredContent"]
        .clone();
    assert_eq!(preview["status"], "ok", "{preview}");
    assert!(preview["text"].as_str().unwrap().contains("consistency"));
    assert!(!bin.join("launches").exists());
    let review = cli(&["review", "--scope", scope.to_str().unwrap(), "--json"]);
    assert_eq!(review["status"], "question", "{review}");
    let page = review["text"].as_str().unwrap();
    assert!(page.contains("2 open concerns"), "{page}");
    let id = review["work"].as_str().unwrap();
    let question = answer(page)[3];
    let args = json!({"id":id,"disposition":"retired","reason":"both claims use outdated wording","respondent":"main","evidence":"discussion.txt","concerns":[1,0]});
    let mut invalid = args.clone();
    invalid["concerns"] = json!([0, 0]);
    assert_eq!(
        client.call("resolve", invalid.clone())["error"]["code"],
        -32602
    );
    invalid["concerns"] = json!([0, 99]);
    assert_eq!(
        client.call("resolve", invalid)["result"]["structuredContent"]["status"],
        "blocked"
    );
    assert_eq!(cli(&["inspect", id, "--json"]), review);
    let retired = client.call("resolve", args.clone())["result"]["structuredContent"].clone();
    assert_eq!(retired["status"], "question", "{retired}");
    assert!(retired["text"]
        .as_str()
        .unwrap()
        .contains("0 open concerns"));
    assert_eq!(
        cli(&[
            "resolve",
            id,
            "--concern",
            "0",
            "--concern",
            "1",
            "--disposition",
            "retired",
            "--reason",
            "both claims use outdated wording",
            "--respondent",
            "main",
            "--evidence",
            "discussion.txt",
            "--json"
        ]),
        retired
    );

    let decision = "I checked both claims against the recorded goal";
    let resumed = client.call(
        "resume",
        json!({"id":id,"question":question,"decision":decision,"respondent":"main"}),
    )["result"]["structuredContent"]
        .clone();
    assert_eq!(resumed["status"], "ok", "{resumed}");
    assert_eq!(cli(&["resume", id, "--json"]), resumed);
    assert_eq!(
        fs::read_to_string(bin.join("launches"))
            .unwrap()
            .lines()
            .count(),
        1
    );
    let mut reopen = args.clone();
    reopen["disposition"] = json!("reopened");
    reopen["reason"] = json!("new evidence concerns both claims");
    let reopened = client.call("resolve", reopen)["result"]["structuredContent"].clone();
    assert!(reopened["text"]
        .as_str()
        .unwrap()
        .contains("2 open concerns"));
    assert_eq!(
        client.call("resolve", args)["result"]["structuredContent"]["status"],
        "blocked"
    );
    assert_eq!(cli(&["inspect", id, "--json"]), reopened);
}

/// An audit can preview an unchanged checkout without reserving Work
/// or dispatching a client. Mutation probe removes the preview branch.
#[test]
fn audit_without_change() {
    use serde_json::json;
    use support::{klarch, mcp::Client};
    let (repo, bin) = fixture("audit", &["codex"]);
    let scope = repo.outside("audit.json");
    fs::write(&scope,json!({"task":"Audit the existing record","standards":["docs/goals.md"],"axis":"design-record"}).to_string()).unwrap();
    let mut client = Client::spawn(
        std::process::Command::new(klarch()).env("PATH", &bin),
        &repo.dir,
    );
    let preview = client.call("audit", json!({"scope":scope,"preview":true}))["result"]
        ["structuredContent"]
        .clone();
    assert_eq!(preview["status"], "ok", "{preview}");
    let text = preview["text"].as_str().unwrap();
    assert!(
        text.contains("independent assignments") && text.contains("no workers launched"),
        "{text}"
    );
    let (output, err, code) = run_with_env(
        &repo.dir,
        &[
            "audit",
            "--scope",
            scope.to_str().unwrap(),
            "--preview",
            "--json",
        ],
        &[("PATH", &bin)],
    );
    assert_eq!(code, 0, "{output}{err}");
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&output).unwrap(),
        preview
    );
    assert!(!repo.path(".knowledge-architect/state").exists());
    assert!(!repo.path(".knowledge-architect/worktrees").exists());
}

/// A preview pages through the actual exclusions, groups and shared
/// calibration sample. The number of workers excludes the main judgement.
/// Mutations in ReviewScope::preview drop the assigned subjects or
/// the reason and count inventory rows as calls.
#[test]
fn audit_preview_coverage() {
    use serde_json::{json, Value};
    let (repo, bin) = fixture("audit-preview", &["codex"]);
    let mut design = String::from("# Design\n");
    for i in 1..=62 {
        design.push_str(&format!("\n### Decision {i} `##entry-{i}`\n\nArgument.\n"));
    }
    repo.write("docs/design.md", &design);
    repo.stage();
    repo.git(&["commit", "-qm", "two groups from one component"]);
    let scope = repo.outside("audit.json");
    fs::write(&scope,json!({
        "task":"Audit the existing record",
        "standards":["docs/goals.md"],
        "axis":"design-record",
        "exclusions":{"design@core-mock@entry-1":format!("Already checked {}end of reason", "a ".repeat(8000))}
    }).to_string()).unwrap();
    let mut text = String::new();
    let mut next = None::<String>;
    loop {
        let mut args = vec![
            "audit",
            "--scope",
            scope.to_str().unwrap(),
            "--preview",
            "--json",
        ];
        if let Some(cursor) = &next {
            args.extend(["--cursor", cursor]);
        }
        let (output, err, code) = run_with_env(&repo.dir, &args, &[("PATH", &bin)]);
        assert_eq!(code, 0, "{output}{err}");
        let page: Value = serde_json::from_str(&output).unwrap();
        text.push_str(page["text"].as_str().unwrap());
        let Some(cursor) = page["next"].as_str() else {
            break;
        };
        next = Some(cursor.to_owned());
    }
    assert!(text.contains("CONTINUE "));
    assert!(text.contains("11 independent assignments"));
    assert!(text.contains("Excluded \"design@core-mock@entry-1\""));
    assert!(text.contains("Already checked") && text.contains("end of reason"));
    assert!(text.contains("Included \"design@core-mock@entry-62\""));
    assert!(text.contains("draft-1 subjects [\"design@core-mock@entry-2\""));
    assert!(text.contains("draft-2 subjects [\"design@core-mock@entry-33\""));
    assert!(text.contains("calibrate subjects [\"design@core-mock@entry-2\""));
    assert!(text.contains("verify-2 subjects [\"design@core-mock@entry-33\""));
    assert!(!repo.path(".knowledge-architect/state").exists());
}

/// Only an explicit choice can include private material in a workflow
/// audit from a linked checkout. Preview never prints its bytes. Mutations
/// checked by looking in the linked tree and by bypassing disclosure.
#[test]
fn shared_local_audit() {
    use serde_json::json;
    let (repo, bin) = fixture("local-audit", &["codex"]);
    let local = ".knowledge-architect/local.md";
    repo.write(".gitignore","/.knowledge-architect/local.md\n/.knowledge-architect/state/\n/.knowledge-architect/worktrees/\n");
    repo.write("AGENTS.md", "Project instructions");
    repo.stage();
    repo.git(&["commit", "-qm", "entry"]);
    let linked = repo.outside("linked");
    repo.git(&[
        "worktree",
        "add",
        "--detach",
        linked.to_str().unwrap(),
        "HEAD",
    ]);
    let scope = repo.outside("workflow.json");
    let preview = |extra: serde_json::Value| {
        let mut request =
            json!({"task":"Audit","standards":["docs/goals.md"],"axis":"agentic-workflow"});
        request
            .as_object_mut()
            .unwrap()
            .extend(extra.as_object().unwrap().clone());
        fs::write(&scope, request.to_string()).unwrap();
        let (out, err, code) = run_with_env(
            &linked,
            &[
                "audit",
                "--scope",
                scope.to_str().unwrap(),
                "--preview",
                "--json",
            ],
            &[("PATH", &bin)],
        );
        let result = format!("{out}{err}");
        assert!(!result.contains("machine-marker"));
        (code, result)
    };
    let (code, text) = preview(json!({}));
    assert_eq!(code, 0, "{text}");
    repo.write(local, "machine-marker");
    let (code, text) = preview(json!({}));
    assert_ne!(code, 0, "{text}");
    assert!(text.contains("include_local"), "{text}");
    for extra in [
        json!({"exclusions":{(local):"Private"}}),
        json!({"include_local":true}),
    ] {
        let (code, text) = preview(extra);
        assert_eq!(code, 0, "{text}");
        assert!(text.contains("reads all included subjects"));
    }
    assert!(!repo.path(".knowledge-architect/state").exists());
}

/// An adopting project needs no copy of the producer's source tree.
/// Inspect the frozen files the first workflow worker actually receives,
/// including inactive additions and worker standards. An excluded activity
/// stays out. Probes drop an activity, checkpoint briefs, first audit
/// jobs or expansion, or bypass the exclusion.
#[test]
fn workflow_bundle() {
    use serde_json::json;
    let (repo, bin) = fixture("workflow-bundle", &["codex"]);
    repo.write(
        ".knowledge-architect/methodology.toml",
        r#"version = 1
[fragments]
body = "expanded project instruction"
[[addition]]
id = "extra"
activity = "ground"
role = "searcher"
when = ["report-rejected"]
text = """%% suppressed marker
{{fragment:body}}"""
"#,
    );
    repo.stage();
    repo.git(&["commit", "-qm", "conditional guidance"]);
    install(&bin, "codex");
    let scope = repo.outside("workflow.json");
    fs::write(
        &scope,
        json!({
            "task":"Audit","standards":["docs/goals.md"],"axis":"agentic-workflow",
            "exclusions":{"bundle:guidance:Development":"excluded for this pass"}
        })
        .to_string(),
    )
    .unwrap();
    let args = ["audit", "--scope", scope.to_str().unwrap()];
    let (preview, err, code) = run_with_env(
        &repo.dir,
        &[args.as_slice(), &["--preview"]].concat(),
        &[("PATH", &bin)],
    );
    assert_eq!(code, 0, "{preview}{err}");
    assert!(preview.contains("Included \"bundle:review-briefs\""));
    assert!(preview.contains("Excluded \"bundle:guidance:Development\""));
    assert!(!preview.contains("expanded project instruction"));
    // The test client gives a malformed report. Stop at the resulting
    // question after verifying the delivered material, without a paid run.
    let (out, err, code) = run_with_env(&repo.dir, &args, &[("PATH", &bin)]);
    assert_eq!(code, 0, "{out}{err}");
    assert!(out.contains("Question "), "{out}{err}");
    let delivered = fs::read_to_string(bin.join("delivered")).unwrap();
    for marker in [
        "You can meet all five responsibilities without creating Work",
        "Doubt seeds",
        "Recheck diagnosed lines",
        "## spec-first",
        "Read each guarded entry whole and history for owner grounds",
        "## transcript-last",
        "Compare every group's verdict",
        "Find incompatible instructions or terms",
        "expanded project instruction",
        "ReportRejected",
    ] {
        assert!(delivered.contains(marker), "missing {marker}");
    }
    assert!(!delivered.contains("suppressed marker"));
    assert!(!delivered.contains("Ground and define the claims"));
}

/// A blocked worker allocation leaves resumable Work even when the
/// caller used plain text. Mutation drops the pointer on dispatch error.
#[test]
fn blocked_review_identifies_work() {
    let (repo, bin) = fixture("blocked-review", &["codex"]);
    repo.git(&["branch", "fixture-base"]);
    repo.write("README.md", "Edited\n");
    repo.stage();
    repo.git(&["commit", "-qm", "documentation"]);
    install(&bin, "codex");
    let scope = repo.outside("review.json");
    fs::write(
        &scope,
        serde_json::json!({
            "task":"Check consistency","standards":["docs/goals.md"],"baseline":"fixture-base",
            "basis":{"moment":"checkpoint","changes":[],"rationale":"README only"}
        })
        .to_string(),
    )
    .unwrap();
    fs::write(repo.path(".git/klarch"), "occupied").unwrap();
    let run = |args: &[&str]| run_with_env(&repo.dir, args, &[("PATH", &bin)]);
    let (out, err, code) = run(&["review", "--scope", scope.to_str().unwrap()]);
    assert_ne!(code, 0, "{out}{err}");
    let (orientation, _, _) = run(&["orient"]);
    let id = orientation
        .split_once("Work \"")
        .unwrap()
        .1
        .split('"')
        .next()
        .unwrap();
    assert!(err.contains(&format!("inspect \"{id}\"")), "{err}");
    let (state, _, code) = run(&["inspect", id]);
    assert_eq!(code, 0);
    assert!(
        state.contains("consistency") && state.contains("Queued"),
        "{state}"
    );
    assert!(!bin.join("launches").exists());
    assert_eq!(
        fs::read_to_string(repo.path(".git/klarch")).unwrap(),
        "occupied"
    );
}

/// Exercise the transport at the point where a seed ruling becomes a saved
/// partition. The same scope warning reaches the reader after the worker
/// replies and on an independent inspection of that completed search.
#[test]
fn resumed_partition_keeps_the_direct_scope_warning() {
    let (repo, bin) = fixture("ground-warning", &["claude"]);
    repo.write("docs/goals.md", "# Goals\n");
    repo.write(
        "docs/assumptions.md",
        "# Assumptions\n\n### Memory `##memory-budget`\n\none two three four five six seven eight\n\n**Applies to:**\n\n- `widged`\n",
    );
    repo.stage();
    repo.git(&["commit", "-qm", "misspelled scope"]);
    install(&bin, "claude");
    let worker = bin.join("claude");
    let script = fs::read_to_string(&worker).unwrap();
    fs::write(
        worker,
        script.replace("goal@top-goal", "assumption@memory-budget"),
    )
    .unwrap();
    let run = |args: &[&str]| {
        let (output, err, code) = run_with_env(&repo.dir, args, &[("PATH", &bin)]);
        assert_eq!(code, 0, "{output}{err}");
        output
    };
    let direct = run(&[
        "worklist",
        "--out",
        bin.join("direct").to_str().unwrap(),
        "--work",
        "discussion.txt",
    ]);
    let warning = direct
        .lines()
        .find(|line| line.contains("uncertain applicability: assumption@memory-budget"))
        .unwrap();
    assert!(warning.contains("widged"));
    let first = run(GROUND);
    let mut args = answer(&first);
    args[7] = "keep the assumption";
    let resumed = run(&args);
    assert!(resumed.contains("Partition checks complete"), "{resumed}");
    assert_eq!(resumed.matches(warning).count(), 1, "{resumed}");
    assert_eq!(run(&["inspect", args[1]]), resumed);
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
    let preview = run(&args);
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
    install(&bin, "codex");
    let worker = bin.join("codex");
    let script = fs::read_to_string(&worker).unwrap();
    // PATH holds only the fixture's clients, so use absolute tool paths.
    let checks = r#"fail() { printf '%s\n' "$1" >>"$bin/failed"; exit 1; }
case "$*" in
    *"resume "*)
        /usr/bin/cmp -s inputs/case/repro "$bin/original" || fail "carried bytes differ"
        test "$(/usr/bin/find inputs -type f)" = inputs/case/repro || fail "other inputs present"
        test ! -e supplements/other.txt || fail "other supplement present"
        test ! -e supplements/case/repro || fail "old supplement present"
        /usr/bin/mkdir -p supplements/case
        printf 'second version' >supplements/case/repro ;;
    *)
        /usr/bin/cmp -s inputs/discussion.txt "$bin/original" || fail "material bytes differ"
        /usr/bin/mkdir -p supplements/case
        /usr/bin/cp inputs/discussion.txt supplements/case/repro
        printf 'unselected' >supplements/other.txt ;;
esac
case "$role" in
    draft-l1-1)"#;
    let marker = "case \"$role\" in\n    draft-l1-1)";
    assert!(script.contains(marker));
    fs::write(&worker, script.replace(marker, checks)).unwrap();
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
        "start",
        "--worker",
        "codex",
        "--purpose",
        "review",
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
    ]);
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
    let launches = fs::read_to_string(bin.join("launches")).unwrap();
    assert_eq!(launches.lines().count(), 2, "{launches}");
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
