//! `klarch worktree` over a whole project. The pool and the text of each result are tested in
//! `knowledge-architect-worktree-pool`. These tests show what the program adds: the arguments, the
//! root of the project, and that the result, the warnings and the exit code reach the caller. Start the
//! program only to show that last part, per `design@testing@nested-cargo-builds-the-binary`.

mod support;

use knowledge_architect_worktree_pool as pool_library;
use std::path::{Path, PathBuf};
use support::{refusal_in, run_in, run_with_env, Sandbox};

/// A copy of the mock `minimal` with one commit. Its `.gitignore` covers `target/`, or `take` would
/// refuse it.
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

/// The directory of the pool, which git ignores.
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

/// Lease a slot to `agent` without starting the program.
fn take(sandbox: &Sandbox, agent: &str, at: Option<&str>) -> pool_library::Taken {
    let args = pool_library::TakeArgs {
        agents: vec![agent.to_string()],
        at: at.map(str::to_string),
    };
    pool_library::take(&sandbox.dir, &args)
        .result
        .expect("a take")
}

/// What clap answers to `worktree` with `args`, which it does not run.
fn answered_by_clap(args: &[&str]) -> clap::Error {
    let words = [&["klarch", "worktree"], args].concat();
    match knowledge_architect::klarch::parse(words) {
        Ok(_) => panic!("{args:?} is a command"),
        Err(e) => e,
    }
}

/// A new verb has to be added by hand to this test and the next one, which pass without it.
#[test]
fn worktree_help_lists_the_five_verbs() {
    let help = answered_by_clap(&["--help"]);
    assert_eq!(help.exit_code(), 0, "{help}");
    let help = help.to_string();
    let verbs: Vec<&str> = help
        .lines()
        .filter_map(|l| l.strip_prefix("  "))
        .filter_map(|l| l.split_whitespace().next())
        .collect();
    for verb in ["take", "release", "list", "prune", "feature"] {
        assert!(verbs.contains(&verb), "{verb} missing: {help}");
    }
}

/// Each verb refuses an unknown argument while parsing, before anything can be written.
#[test]
fn each_verb_refuses_an_undeclared_argument() {
    for args in [
        &["take", "--agent", "a", "--no-such-argument"][..],
        &["release", "20261205-101530", "--no-such-argument"],
        &["list", "--no-such-argument"],
        &["prune", "--unused-for", "1", "--no-such-argument"],
        &["feature", "feat", "--no-such-argument"],
    ] {
        let refusal = answered_by_clap(args);
        assert_eq!(refusal.exit_code(), 2, "{args:?}: {refusal}");
        assert!(
            refusal.to_string().contains("--no-such-argument"),
            "{args:?}: {refusal}"
        );
    }
}

/// The program, from a take to its release. `take` prints its id and the commit, then for each agent
/// the slot, its path, its target and a scratch directory. `release` frees the slots, and a second
/// one finds nothing to free and exits 1. If `prune` lost its age, it would delete the slots
/// released a moment ago. A slot that somebody put on a branch is skipped, which `take` says on stderr
/// and `prune` by exit 1.
#[test]
fn the_program_takes_lists_releases_and_prunes() {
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

    let (out, err, code) = sandbox.run(&["worktree", "list", "--json"]);
    assert_eq!(code, 0, "{out}{err}");
    let listed: serde_json::Value = serde_json::from_str(&out).expect("one JSON value");
    assert_eq!(listed["slots"].as_array().map(Vec::len), Some(2), "{out}");
    assert_eq!(listed["takes"][0]["take"], take, "{out}");

    let (out, err, code) = sandbox.run(&["worktree", "release", take]);
    assert_eq!(code, 0, "{out}{err}");
    assert_eq!(out.matches("released slot").count(), 2, "{out}");
    let (out, err, code) = sandbox.run(&["worktree", "release", take]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(out.contains("no lease was ended"), "{out}");

    let (out, err, code) = sandbox.run(&["worktree", "prune", "--unused-for", "1"]);
    assert_eq!(code, 0, "{out}{err}");
    assert!(out.contains("nothing was unused for 1 days"), "{out}");

    let slot = pool.join("slots").join("1");
    let slot = slot.to_str().expect("a UTF-8 path");
    sandbox.git(&["-C", slot, "switch", "-q", "-c", "kept"]);
    let (out, err, code) = sandbox.run(&["worktree", "take", "--agent", "c", "--json"]);
    assert_eq!(code, 0, "{out}{err}");
    let taken: serde_json::Value = serde_json::from_str(&out).expect("one JSON value");
    assert_eq!(taken["slots"][0]["slot"], 2, "{out}");
    assert!(err.starts_with("warning: slot 1 "), "{err}");
    let (out, err, code) = sandbox.run(&["worktree", "prune", "--unused-for", "1"]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(out.starts_with("skipped slot 1: "), "{out}");
}

/// What cannot be removed is an error on stderr, beside what was done on stdout. Without the line the
/// caller would get an exit code and no reason. Windows has no Unix mode bits, per
/// `design@knowledge-architect@platform-skips`.
#[cfg(unix)]
#[test]
fn a_release_and_a_prune_name_what_they_could_not_remove() {
    use std::os::unix::fs::PermissionsExt;
    let sandbox = committed("worktree-stuck");
    let taken = take(&sandbox, "a", None);
    let kept = taken.slots[0].scratch.join("kept");
    std::fs::create_dir(&kept).expect("a directory");
    std::fs::write(kept.join("report.md"), "a report\n").expect("a report");
    // The permissions are given back before the first assertion, or the sandbox could not be removed.
    let read_only = |dir: &Path, args: &[&str]| {
        let mode = |m| {
            std::fs::set_permissions(dir, PermissionsExt::from_mode(m)).expect("a mode");
        };
        mode(0o555);
        // Root can write all the same, and there is then nothing to test.
        let root = std::fs::write(dir.join("probe"), "").is_ok();
        let ran = sandbox.run(args);
        if dir.exists() {
            mode(0o755);
        }
        (!root).then_some(ran)
    };
    let release = ["worktree", "release", &taken.take];
    let Some((out, err, code)) = read_only(&sandbox.path(".git/worktrees/1"), &release) else {
        return;
    };
    assert_eq!((out.as_str(), code), ("", 2), "{err}");
    let why = "error: cannot end the lease of slot 1: ";
    assert!(err.lines().any(|line| line.starts_with(why)), "{err}");

    let (out, err, code) = sandbox.run(&release);
    assert_eq!(code, 0, "{out}{err}");
    let prune = ["worktree", "prune", "--unused-for", "0"];
    let (out, err, code) = read_only(&kept, &prune).expect("no root");
    assert_eq!((out.as_str(), code), ("removed slot 1\n", 1), "{err}");
    let why = "error: cannot remove all of ";
    assert!(err.lines().any(|line| line.starts_with(why)), "{err}");
}

/// A program outlives the agent that started it. The release names it on stderr and still frees the
/// slot, exit 0. It finds the program in `/proc`, which Linux alone has, per
/// `design@knowledge-architect@platform-skips`.
#[cfg(target_os = "linux")]
#[test]
fn a_program_left_in_a_slot_is_named_on_stderr_by_release() {
    struct Stopped(std::process::Child);
    impl Drop for Stopped {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
    let sandbox = committed("worktree-leftover");
    let taken = take(&sandbox, "a", None);
    let left = Stopped(
        std::process::Command::new("sleep")
            .arg("300")
            .current_dir(&taken.slots[0].path)
            .spawn()
            .expect("a program"),
    );
    let (out, err, code) = sandbox.run(&["worktree", "release", &taken.take]);
    assert_eq!(code, 0, "{out}{err}");
    assert!(
        err.starts_with("warning: programs still work in slot 1 "),
        "{err}"
    );
    let named = format!("\n  {}  sleep 300\n", left.0.id());
    assert!(err.contains(&named), "{err}");
    assert!(out.starts_with("released slot 1, "), "{out}");
}

/// `feature` prints the path of the new worktree alone on its first line, where contributors are
/// told to look for it, then the branch and its commit. With `GIT_INDEX_FILE` set it is refused and
/// writes nothing.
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
    let taken = take(&sandbox, "reader", None);
    let scratch = &taken.slots[0].scratch;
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
    let taken = take(&sandbox, "reader", None);
    let scratch = &taken.slots[0].scratch;
    let report = scratch.join("report.md");
    std::fs::write(&report, "the only copy").unwrap();
    let ours = pool_library::ReleaseArgs::Take {
        take: taken.take,
        slots: Vec::new(),
    };
    let released = pool_library::release(&sandbox.dir, &ours);
    assert_eq!(released.result.map(|r| r.ended.len()), Ok(1));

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
        let why = refusal_in(&trial, args);
        assert!(why.contains("another"), "{args:?}: {why}");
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
    let taken = take(&sandbox, "a", Some("before"));
    let slot = &taken.slots[0].path;
    assert!(!slot.join("knowledge-architect.toml").exists());
    // The checker reads files, and those it would find are not the ones in the slot.
    let why = refusal_in(slot, &["check"]);
    assert!(why.contains("another Git work tree"), "{why}");
    let (out, err, code) = run_in(slot, &["worktree", "release", &taken.take]);
    assert_eq!(code, 0, "{out}{err}");
}
