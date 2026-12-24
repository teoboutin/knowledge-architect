//! `klarch worktree`, run as a caller runs it, over a copy of a mock project that is a repository
//! with one commit, per `design@testing@binary-tests-in-testing`. The pool's own behaviour is tested
//! in `knowledge-architect-worktree-pool`; these tests hold what the binary adds: the declaration,
//! the dispatch with the located project's root, and the output as a caller reads it.

mod support;

use std::path::{Path, PathBuf};
use support::{run_in, run_with_env, Sandbox};

/// A copy of the mock `minimal`, its `.gitignore` ignoring `target/`, as `take` asks, committed so
/// that HEAD names a commit.
fn committed(tag: &str) -> Sandbox {
    let sandbox = Sandbox::seeded(
        tag,
        "minimal",
        &[(
            ".gitignore",
            "/.knowledge-architect/worktrees/\n/.knowledge-architect/local.md\n/target/\n",
        )],
    );
    sandbox.git(&["commit", "-q", "-m", "fixture"]);
    sandbox
}

/// The working directories under the ignored root of the principal checkout.
fn pool(sandbox: &Sandbox) -> PathBuf {
    sandbox.path(".knowledge-architect/worktrees")
}

/// The commit HEAD names in the copy.
fn head(sandbox: &Sandbox) -> String {
    let out = sandbox
        .git_command(&["rev-parse", "HEAD"])
        .output()
        .expect("git runs");
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

/// The claim: `klarch worktree --help` lists the five verbs, from any directory.
#[test]
fn worktree_help_lists_the_five_verbs() {
    let dir = tempfile::TempDir::with_prefix("klarch-worktree-help-").expect("a scratch directory");
    let (out, err, code) = run_in(dir.path(), &["worktree", "--help"]);
    assert_eq!(code, 0, "{out}{err}");
    let verbs: Vec<&str> = out
        .lines()
        .filter_map(|l| l.strip_prefix("  "))
        .filter_map(|l| l.split_whitespace().next())
        .collect();
    for verb in ["take", "release", "list", "prune", "feature"] {
        assert!(verbs.contains(&verb), "{verb} missing: {out}");
    }
}

/// The claim of `design@cli@arguments-parse-through-clap` on each verb: an argument the verb
/// does not declare, beside every argument it requires, is exit 2, and nothing is written, the
/// ignored pool and its metadata included. The same `take`
/// without that argument does write the pool, so the absence is the refusal's.
#[test]
fn each_verb_refuses_an_undeclared_argument_and_writes_nothing() {
    let sandbox = committed("worktree-refused");
    let status = || {
        let out = sandbox
            .git_command(&["status", "--porcelain", "--ignored"])
            .output()
            .expect("git status");
        String::from_utf8_lossy(&out.stdout).into_owned()
    };
    let before = status();
    for args in [
        &["worktree", "take", "--agent", "a", "--no-such-argument"][..],
        &[
            "worktree",
            "release",
            "20261205-101530",
            "--no-such-argument",
        ],
        &["worktree", "list", "--no-such-argument"],
        &[
            "worktree",
            "prune",
            "--unused-for",
            "1",
            "--no-such-argument",
        ],
        &["worktree", "feature", "feat", "--no-such-argument"],
    ] {
        let (out, err, code) = sandbox.run(args);
        assert_eq!(code, 2, "{args:?}: {out}{err}");
        assert!(err.contains("--no-such-argument"), "{args:?}: {err}");
        assert_eq!(status(), before, "{args:?} touched the tree");
        assert!(!pool(&sandbox).exists(), "{args:?} wrote the pool");
        assert!(
            !sandbox.path(".git/klarch").exists(),
            "{args:?} wrote pool metadata"
        );
    }
    let (out, err, code) = sandbox.run(&["worktree", "take", "--agent", "a"]);
    assert_eq!(code, 0, "{out}{err}");
    assert!(pool(&sandbox).exists(), "{out}{err}");
}

/// The claim: a take through the binary, in the located project, prints the take id and the commit,
/// then for each agent its slot, the slot's path, its target, its scratch directory and its job
/// count, each path existing where the pool makes it; a release of that take ends each lease, exit
/// 0, and a second release ends none, exit 1.
#[test]
fn a_take_prints_each_agent_s_slot_and_a_release_ends_its_leases() {
    let sandbox = committed("worktree-take");
    let (out, err, code) = sandbox.run(&["worktree", "take", "--agent", "a", "--agent", "b"]);
    assert_eq!(code, 0, "{out}{err}");
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines.len(), 3, "{out}");
    let first: Vec<&str> = lines[0].split_whitespace().collect();
    assert_eq!(
        (first[0], first.get(2), first.get(3)),
        ("take", Some(&"at"), Some(&"commit")),
        "{out}"
    );
    let take = first[1];
    assert_eq!(first[4], head(&sandbox), "{out}");
    // Each printed path is compared canonicalized, as the pool is: on Windows `canonicalize` gives
    // a verbatim `\\?\` path, which a printed path does not start with.
    let pool = pool(&sandbox).canonicalize().expect("the pool exists");
    for (line, agent) in lines[1..].iter().zip(["a", "b"]) {
        let fields: Vec<&str> = line.split("  ").collect();
        assert_eq!(fields.len(), 5, "{line}");
        assert_eq!(fields[0], agent, "{line}");
        let slot = fields[1].strip_prefix("slot ").expect("a slot");
        let path = Path::new(fields[2]);
        let canonical = path.canonicalize().expect("the slot exists");
        assert_eq!(canonical, pool.join("slots").join(slot), "{line}");
        assert!(path.join("README.md").is_file(), "{line}");
        let target = fields[3].strip_prefix("target ").expect("a target");
        assert_eq!(Path::new(target), path.join("target"), "{line}");
        let scratch = fields[4].strip_prefix("scratch ").expect("a scratch");
        assert_eq!(
            Path::new(scratch)
                .canonicalize()
                .expect("the scratch directory exists"),
            pool.join("scratch").join(take).join(agent),
            "{line}"
        );
        assert!(Path::new(scratch).is_dir(), "{line}");
        assert!(slot.parse::<u32>().is_ok(), "{line}");
    }

    let (out, err, code) = sandbox.run(&["worktree", "release", take]);
    assert_eq!(code, 0, "{out}{err}");
    assert_eq!(out.matches("released slot").count(), 2, "{out}");
    let (out, err, code) = sandbox.run(&["worktree", "release", take]);
    assert_eq!(code, 1, "{out}{err}");
}

/// The claim: `take --json` prints one JSON object on stdout, `{"take", "commit", "slots": [{"agent",
/// "slot", "path", "target", "scratch"}]}`, at the commit `--at` names, behind HEAD.
#[test]
fn a_take_with_json_prints_one_object() {
    let sandbox = committed("worktree-json");
    // `--at` names the first commit, behind HEAD, so the commit printed is the one asked for.
    let commit = head(&sandbox);
    sandbox.git(&["commit", "-q", "--allow-empty", "-m", "a second commit"]);
    let (out, err, code) = sandbox.run(&[
        "worktree", "take", "--agent", "a", "--at", &commit, "--json",
    ]);
    assert_eq!(code, 0, "{out}{err}");
    let value: serde_json::Value = serde_json::from_str(&out).expect("one JSON value");
    let object = value.as_object().expect("an object");
    let mut keys: Vec<&str> = object.keys().map(String::as_str).collect();
    keys.sort_unstable();
    assert_eq!(keys, ["commit", "slots", "take"], "{out}");
    assert_eq!(object["commit"], commit.as_str(), "{out}");
    let slots = object["slots"].as_array().expect("an array");
    assert_eq!(slots.len(), 1, "{out}");
    let slot = slots[0].as_object().expect("an object");
    let mut keys: Vec<&str> = slot.keys().map(String::as_str).collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        ["agent", "path", "scratch", "slot", "target"],
        "{out}"
    );
    assert_eq!(slot["agent"], "a", "{out}");
    let take = object["take"].as_str().expect("a take id");
    let (out, err, code) = sandbox.run(&["worktree", "release", take]);
    assert_eq!(code, 0, "{out}{err}");
}

/// The claim: `list --json` reaches the pool's listing with its flag, one JSON object whose slot is
/// free after the release, and `prune --unused-for 1` reaches the prune with its age: a slot and a
/// take released a moment ago stay, exit 0. Mutations checked, in `run` of
/// `path@cli@src/cli/worktree.rs`: `Typed::List(args) => pool::list(root, args),` made
/// `Typed::List(args) => pool::list(root, &ListArgs { json: !args.json }),`; caught.
/// `Typed::Prune(args) => pool::prune(root, args),` made
/// `Typed::Prune(_) => pool::prune(root, &PruneArgs { unused_for_days: 0, ..*args }),`; caught.
#[test]
fn list_and_prune_reach_the_pool_with_their_values() {
    let sandbox = committed("worktree-list-prune");
    let (out, err, code) = sandbox.run(&["worktree", "take", "--agent", "a", "--json"]);
    assert_eq!(code, 0, "{out}{err}");
    let taken: serde_json::Value = serde_json::from_str(&out).expect("one JSON value");
    let take = taken["take"].as_str().expect("a take id").to_string();
    let slot = PathBuf::from(taken["slots"][0]["path"].as_str().expect("a path"));
    let (out, err, code) = sandbox.run(&["worktree", "release", &take]);
    assert_eq!(code, 0, "{out}{err}");

    let (out, err, code) = sandbox.run(&["worktree", "list", "--json"]);
    assert_eq!(code, 0, "{out}{err}");
    let listed: serde_json::Value = serde_json::from_str(&out).expect("one JSON value");
    let slots = listed["slots"].as_array().expect("an array");
    assert_eq!(slots.len(), 1, "{out}");
    assert!(slots[0]["holder"].is_null(), "the slot is free: {out}");
    assert_eq!(listed["takes"][0]["take"], take.as_str(), "{out}");

    let (out, err, code) = sandbox.run(&["worktree", "prune", "--unused-for", "1"]);
    assert_eq!(code, 0, "{out}{err}");
    assert!(out.contains("nothing was unused for 1 days"), "{out}");
    assert!(slot.join(".git").is_file(), "the fresh slot stays");
}

/// A program outlives the agent that started it. The release names it and still frees the slot, exit
/// 0. A prune, dry or not, then leaves that slot and names the program, exit 1, removes the other
/// slot, and removes this one once the program has ended.
#[cfg(target_os = "linux")]
#[test]
fn a_program_left_in_a_slot_is_named_by_release_and_keeps_the_slot_from_prune() {
    struct Stopped(std::process::Child);
    impl Drop for Stopped {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
    let sandbox = committed("worktree-leftover");
    let (out, err, code) = sandbox.run(&["worktree", "take", "--agent", "a", "--agent", "b"]);
    assert_eq!(code, 0, "{out}{err}");
    let take = out.split_whitespace().nth(1).expect("a take id");
    let slot = pool(&sandbox).join("slots/1");
    let left = Stopped(
        std::process::Command::new("sleep")
            .arg("300")
            .current_dir(&slot)
            .spawn()
            .expect("a program"),
    );
    let named = format!("\n  {}  sleep 300\n", left.0.id());

    let (out, err, code) = sandbox.run(&["worktree", "release", take]);
    assert_eq!(code, 0, "{out}{err}");
    assert!(
        err.contains("warning: programs still work in slot 1 "),
        "{err}"
    );
    assert!(err.contains(&named), "{err}");
    assert_eq!(out.matches("released slot").count(), 2, "{out}");

    let prune = ["worktree", "prune", "--slots-only", "--unused-for", "0"];
    let dry = [&prune[..], &["--dry-run"]].concat();
    for (args, other) in [
        (&dry[..], "would remove slot 2"),
        (&prune, "removed slot 2"),
    ] {
        let (out, err, code) = sandbox.run(args);
        assert_eq!(code, 1, "{out}{err}");
        assert!(out.contains(other), "{out}");
        assert!(
            out.contains("skipped slot 1: programs still work in it:"),
            "{out}"
        );
        assert!(out.contains(&named), "{out}");
        assert!(slot.join(".git").is_file(), "{out}");
    }
    drop(left);
    let (out, err, code) = sandbox.run(&prune);
    assert_eq!(code, 0, "{out}{err}");
    assert!(!slot.exists(), "{out}");
}

/// The claims: `feature` through the binary, in the located project, prints the feature worktree's
/// absolute path alone on its first line, a worktree at the commit `--at` names on the new branch,
/// then the branch and its commit; and with `GIT_INDEX_FILE` set it is refused at its entry, exit
/// 2, writing nothing, no pool and no branch. Mutations checked, in `run` of `path@cli@src/cli/worktree.rs`:
/// `Typed::Feature(args) => pool::feature(root, args),` made
/// `Typed::Feature(_args) => Ok(ExitCode::SUCCESS),`; caught. In `WorktreeFeatureArgs`:
/// `#[arg(long, value_name = "COMMIT")]` on `at` made `#[arg(long = "start", value_name = "COMMIT")]`;
/// caught. In `feature_worktree` of `path@worktree-pool@src/feature.rs`: the refusal
/// `if std::env::var_os("GIT_INDEX_FILE").is_some() {` made `if false {`; caught. In `made_text`
/// of the same file, the printed path alone made wrong, `made.path.display(),` made
/// `made.path.join("..").display(),`, which the canonicalized comparison still tells apart; caught.
#[test]
fn a_feature_prints_its_path_first_and_is_refused_under_the_index_variable() {
    let sandbox = committed("worktree-feature");
    let first = head(&sandbox);
    sandbox.write("b.md", "# B\n");
    sandbox.git(&["add", "-A"]);
    sandbox.git(&["commit", "-q", "-m", "second"]);

    let index = sandbox.path(".git/index");
    let (out, err, code) = run_with_env(
        &sandbox.path(""),
        &["worktree", "feature", "refused"],
        &[("GIT_INDEX_FILE", &index)],
    );
    assert_eq!(code, 2, "{out}{err}");
    assert!(err.contains("run `feature` without the variable"), "{err}");
    assert!(!pool(&sandbox).exists(), "nothing was written: {err}");
    assert!(
        !sandbox.path(".git/klarch").exists(),
        "metadata written: {err}"
    );
    let refused = sandbox
        .git_command(&["rev-parse", "--verify", "--quiet", "refs/heads/refused"])
        .output()
        .expect("git runs");
    assert!(!refused.status.success(), "no branch was made: {err}");

    let (out, err, code) = sandbox.run(&["worktree", "feature", "feat/x", "--at", &first]);
    assert_eq!(code, 0, "{out}{err}");
    let mut lines = out.lines();
    let path = PathBuf::from(lines.next().expect("the path line"));
    assert!(path.is_absolute(), "{out}");
    // Compared canonicalized, as the take's test compares its slots: the printed path spells the
    // temporary directory as git does, `/private/var` on macOS and `C:/Users/<long name>` with
    // mixed separators on Windows, where the sandbox spells it otherwise.
    assert_eq!(
        path.canonicalize().expect("the worktree exists"),
        pool(&sandbox)
            .join("features")
            .join("feat+x")
            .canonicalize()
            .expect("the pool's worktree exists"),
        "{out}"
    );
    assert_eq!(
        lines.next(),
        Some(format!("branch feat/x at commit {first}").as_str()),
        "{out}"
    );
    let at = sandbox
        .git_command(&[
            "-C",
            path.to_str().expect("a UTF-8 path"),
            "rev-parse",
            "HEAD",
        ])
        .output()
        .expect("git runs");
    assert_eq!(String::from_utf8_lossy(&at.stdout).trim(), first);
}

/// Git and `init` run in a scratch directory stay there, and `git clean` in the principal checkout
/// leaves its report. The checker must actually walk the new project.
#[test]
fn a_scratch_directory_is_a_repository_of_its_own() {
    let sandbox = committed("scratch-project");
    let (out, err, code) = sandbox.run(&["worktree", "take", "--agent", "reader", "--json"]);
    assert_eq!(code, 0, "{out}{err}");
    let result: serde_json::Value = serde_json::from_str(&out).unwrap();
    let scratch = Path::new(result["slots"][0]["scratch"].as_str().unwrap());
    let git = |dir: &Path, args: &[&str]| {
        let ran = std::process::Command::new("git")
            .args(args)
            .current_dir(dir)
            .output()
            .unwrap();
        assert!(ran.status.success(), "{args:?}: {ran:?}");
        String::from_utf8(ran.stdout).unwrap()
    };
    std::fs::write(sandbox.path("unfinished.md"), "someone's work").unwrap();
    std::fs::write(scratch.join("report.md"), "the only copy").unwrap();
    git(scratch, &["add", "-A"]);
    let staged = git(&sandbox.dir, &["diff", "--cached", "--name-only"]);
    assert_eq!(staged, "", "nothing of the principal checkout is staged");
    let status = git(&sandbox.dir, &["status", "--porcelain"]);
    assert!(status.contains("?? unfinished.md"), "{status}");

    let child = scratch.join("child");
    let (out, err, code) = run_in(scratch, &["init", "--docs-only", "child"]);
    assert_eq!(code, 0, "{out}{err}");
    let (out, err, code) = run_in(&child, &["check"]);
    assert_eq!(code, 0, "{out}{err}");
    assert!(out.contains("PASSED"), "{out}{err}");

    git(&sandbox.dir, &["clean", "-xdfq"]);
    assert!(!sandbox.path("unfinished.md").exists(), "the clean ran");
    assert!(scratch.join("report.md").is_file(), "the report stays");
}

/// A trial repository with no manifest lies inside a project, as one made in a scratch directory
/// does. The pool verbs must not reach the project around it, whose reports `prune` would delete.
#[test]
fn a_repository_inside_a_project_does_not_reach_its_pool() {
    let sandbox = committed("enclosing-pool");
    let (out, err, code) = sandbox.run(&["worktree", "take", "--agent", "reader", "--json"]);
    assert_eq!(code, 0, "{out}{err}");
    let result: serde_json::Value = serde_json::from_str(&out).unwrap();
    let scratch = Path::new(result["slots"][0]["scratch"].as_str().unwrap());
    let report = scratch.join("report.md");
    std::fs::write(&report, "the only copy").unwrap();
    let take = result["take"].as_str().unwrap();
    let (out, err, code) = sandbox.run(&["worktree", "release", take]);
    assert_eq!(code, 0, "{out}{err}");

    let trial = scratch.join("trial");
    let made = std::process::Command::new("git")
        .args(["init", "-q"])
        .arg(&trial)
        .output()
        .unwrap();
    assert!(made.status.success(), "{made:?}");
    for args in [
        &["worktree", "prune", "--unused-for", "0"][..],
        &["worktree", "take", "--agent", "a"],
        &["worktree", "feature", "stray"],
    ] {
        let (out, err, code) = run_in(&trial, args);
        assert_eq!(code, 2, "{args:?}: {out}{err}");
        assert!(err.contains("another"), "{args:?}: {err}");
    }
    assert_eq!(std::fs::read_to_string(&report).unwrap(), "the only copy");

    // From a directory of the project itself the verbs still work.
    let (out, err, code) = run_in(&sandbox.path("docs"), &["worktree", "list"]);
    assert_eq!(code, 0, "{out}{err}");
}

/// Someone takes a slot at a commit from before the project adopted the tool. No manifest lies in
/// the slot, so the search finds the one around it. Both are one repository, with one pool.
#[test]
fn a_slot_at_a_commit_with_no_manifest_still_reaches_its_pool() {
    let sandbox = committed("slot-before-adoption");
    let git = |args: &[&str]| {
        let ran = std::process::Command::new("git")
            .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
            .args(args)
            .current_dir(&sandbox.dir)
            .output()
            .unwrap();
        assert!(ran.status.success(), "{args:?}: {ran:?}");
    };
    git(&["rm", "-q", "--cached", "knowledge-architect.toml"]);
    git(&["commit", "-q", "-m", "before"]);
    git(&["tag", "before"]);
    git(&["reset", "-q", "HEAD~1"]);
    let (out, err, code) = sandbox.run(&[
        "worktree", "take", "--agent", "a", "--at", "before", "--json",
    ]);
    assert_eq!(code, 0, "{out}{err}");
    let result: serde_json::Value = serde_json::from_str(&out).unwrap();
    let slot = Path::new(result["slots"][0]["path"].as_str().unwrap()).to_owned();
    assert!(!slot.join("knowledge-architect.toml").exists());
    let take = result["take"].as_str().unwrap();
    // The checker reads files, and those it would find are not the ones in the slot.
    let (out, err, code) = run_in(&slot, &["check"]);
    assert_eq!(code, 2, "{out}{err}");
    assert!(err.contains("another Git work tree"), "{err}");
    for args in [&["worktree", "list"][..], &["worktree", "release", take]] {
        let (out, err, code) = run_in(&slot, args);
        assert_eq!(code, 0, "{args:?}: {out}{err}");
    }
}
