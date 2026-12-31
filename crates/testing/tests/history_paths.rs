//! `klarch history split-by-path` and `prune-dead-paths`, run as a caller runs them, for what they
//! print and for what a manifest declares. `path@history@tests/same_files.rs` has the other cases.

mod support;

use std::process::Command;
use support::Sandbox;

/// `minimal` on a branch `work` cut from `main`, with `table` in its manifest.
fn project(tag: &str, table: &str) -> Sandbox {
    let sandbox = Sandbox::new(tag, "minimal");
    let path = sandbox.path("knowledge-architect.toml");
    let manifest = std::fs::read_to_string(&path).expect("the manifest");
    std::fs::write(&path, format!("{manifest}{table}")).expect("the manifest rewritten");
    commit(&sandbox, "the project");
    sandbox.git(&["branch", "-M", "main"]);
    sandbox.git(&["switch", "-q", "-c", "work"]);
    sandbox
}

fn commit(sandbox: &Sandbox, subject: &str) {
    sandbox.git(&["add", "-A"]);
    sandbox.git(&["commit", "-q", "-m", subject]);
}

/// What one Git command prints.
fn git(sandbox: &Sandbox, args: &[&str]) -> String {
    let out = Command::new("git")
        .args(args)
        .current_dir(sandbox.path(""))
        .output()
        .expect("git runs");
    assert!(out.status.success(), "git {args:?}");
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// The names of the files in every commit of the branch, those since deleted included.
fn in_history(sandbox: &Sandbox) -> String {
    git(
        sandbox,
        &[
            "log",
            "--format=",
            "--name-only",
            "--no-renames",
            "main..HEAD",
        ],
    )
}

/// The ids that the split prints gather the records into one last commit, which is what most callers
/// want them for. A commit that held records alone is among them.
#[test]
fn the_ids_a_split_prints_gather_the_records_in_one_commit() {
    let sandbox = project("split-gather", "");
    for step in ["one", "two"] {
        sandbox.write("src.rs", &format!("// {step}\n"));
        sandbox.write("notes.md", &format!("# {step}\n"));
        commit(&sandbox, &format!("Take step {step}"));
    }
    sandbox.write("notes.md", "# three\n");
    commit(&sandbox, "Correct the notes");

    let args = [
        "history",
        "split-by-path",
        "--group",
        "records=*.md",
        "--base",
        "main",
    ];
    let (plan, err, code) = sandbox.run(&args);
    assert_eq!(code, 0, "{plan}{err}");
    let (out, err, code) = sandbox.run(&[&args[..], &["--apply"]].concat());
    assert_eq!(code, 0, "{out}{err}");
    let ids = |out: &str| -> Vec<String> {
        let line = out
            .lines()
            .find_map(|l| l.strip_prefix("commits of records: "));
        let ids = line.expect("the ids").split(' ');
        ids.map(str::to_string).collect()
    };
    assert_eq!(ids(&out).len(), 3, "{out}");
    assert_eq!(
        ids(&plan),
        ids(&out),
        "the plan names the commits that --apply writes"
    );

    let ids = ids(&out);
    let mut gather = vec!["history", "squash-scattered", "--anchor", "newest"];
    gather.extend(["--base", "main", "--apply"]);
    gather.extend(ids.iter().map(String::as_str));
    let (out, err, code) = sandbox.run(&gather);
    assert_eq!(code, 0, "{out}{err}");
    assert_eq!(
        git(
            &sandbox,
            &[
                "log",
                "--reverse",
                "--format=%s",
                "--name-only",
                "main..HEAD"
            ]
        ),
        "Take step one\n\nsrc.rs\nTake step two\n\nsrc.rs\nTake step one (records)\n\nnotes.md\n"
    );
}

/// Git cannot follow a file whose two names end up in different commits.
#[test]
fn a_split_names_a_move_between_two_groups_and_a_group_that_matches_nothing() {
    let sandbox = project("split-move", "");
    let text: String = (0..30).map(|n| format!("line {n}\n")).collect();
    sandbox.write("a.txt", &text);
    commit(&sandbox, "Add a text");
    sandbox.git(&["mv", "a.txt", "a.md"]);
    commit(&sandbox, "Make it a page");
    let (out, err, code) = sandbox.run(&[
        "history",
        "split-by-path",
        "--group",
        "records=*.md",
        "--group",
        "data=*.csv",
        "--base",
        "main",
    ]);
    assert_eq!(code, 0, "{out}{err}");
    assert!(out.contains("history cut: a.txt becomes a.md"), "{out}");
    assert!(out.contains("group data: no commit of the range"), "{out}");
}

/// The archive, the working document and the issue are there on purpose, and `samples` because the
/// manifest says so. The exact name of a file removes it all the same.
#[test]
fn a_prune_in_a_project_keeps_its_records_and_what_the_manifest_names() {
    let sandbox = project("prune-keep", "\n[history]\nkeep = [\"samples/\"]\n");
    let kept = [
        "open-issues/another.md",
        ".knowledge-architect/history/talk/README.md",
        "docs/open-issues/an-issue.md",
        "docs/work/a-plan/README.md",
        "samples/a.bin",
    ];
    for (at, path) in kept.iter().chain(&["big.bin"]).enumerate() {
        sandbox.write(path, &format!("text {at}\n"));
    }
    commit(&sandbox, "Add the measurements by mistake");
    for path in kept.iter().chain(&["big.bin"]) {
        std::fs::remove_file(sandbox.path(path)).expect("removed");
    }
    commit(&sandbox, "Remove them");
    let prune = |more: &[&str]| {
        let args = ["history", "prune-dead-paths", "--base", "main"];
        let (out, err, code) = sandbox.run(&[&args[..], more].concat());
        assert_eq!(code, 0, "{out}{err}");
        out
    };
    let out = prune(&["--apply"]);
    assert!(out.contains("remove big.bin, 7 bytes, added by "), "{out}");
    for path in kept {
        assert!(out.contains(&format!("keep {path}: our methods")), "{out}");
        assert!(in_history(&sandbox).contains(path), "{path}");
    }
    assert!(!in_history(&sandbox).contains("big.bin"));
    prune(&["samples/a.bin", "--apply"]);
    assert!(!in_history(&sandbox).contains("samples"));
}

/// The message of a dropped commit is lost, so a text that quotes it leads nowhere.
#[test]
fn a_prune_names_what_quotes_the_subject_of_a_commit_it_drops() {
    let sandbox = project("prune-quoted", "");
    sandbox.write("big.bin", "big\n");
    commit(&sandbox, "Add the big sample file");
    std::fs::remove_file(sandbox.path("big.bin")).expect("removed");
    sandbox.write("src.rs", "// one\n");
    commit(&sandbox, "Undo \"Add the big sample file\"");
    let (out, err, code) = sandbox.run(&["history", "prune-dead-paths", "--base", "main"]);
    assert_eq!(code, 0, "{out}{err}");
    let dropped = format!("drop {}", git(&sandbox, &["rev-parse", "HEAD~1"]).trim());
    assert!(out.contains(&dropped), "{out}");
    let quoted = out
        .split_once("old subject still quoted: Add the big sample file\n    commit ")
        .expect(&out);
    assert!(
        quoted.1.lines().next().expect("a line").contains("Undo"),
        "{out}"
    );
}

/// Gathering all records folds the commit that archives a text into the one that removes it. Nothing at
/// HEAD shows that the text is gone from the history.
#[test]
fn a_gather_names_a_file_that_no_commit_holds_afterwards() {
    let sandbox = project("gather-archive", "");
    let archive = ".knowledge-architect/history/talk/README.md";
    sandbox.write(archive, "a talk\n");
    sandbox.write("notes.md", "one\n");
    commit(&sandbox, "Archive the talk");
    let added = git(&sandbox, &["rev-parse", "HEAD"]);
    std::fs::remove_file(sandbox.path(archive)).expect("removed");
    commit(&sandbox, "Retire the archive");
    sandbox.write("notes.md", "two\n");
    commit(&sandbox, "Correct the notes");
    let gather = |commits: &[&str]| {
        let args = ["history", "squash-scattered", "--base", "main"];
        let (out, err, code) = sandbox.run(&[&args[..], commits].concat());
        assert_eq!(code, 0, "{out}{err}");
        out
    };
    let out = gather(&["HEAD~2", "HEAD~1", "HEAD"]);
    let line = format!(
        "in no commit afterwards: {archive}, as {} has it",
        added.trim()
    );
    assert!(out.contains(&line), "{out}");
    let out = gather(&["HEAD~1", "HEAD"]);
    assert!(!out.contains("in no commit afterwards"), "{out}");
}

/// The text to look for is the one that was deleted. An earlier version in another commit does not
/// replace it, and neither does a later file of the same path. A file that was only moved is not lost.
#[test]
fn a_gather_looks_for_the_text_that_was_deleted() {
    let sandbox = project("gather-retired", "");
    let plan = "docs/plan.md";
    sandbox.write(plan, "first draft\n");
    sandbox.write("old.md", "a note that moves\n");
    commit(&sandbox, "Plan the work");
    sandbox.write(plan, "what we did\n");
    commit(&sandbox, "Finish the plan");
    let last = git(&sandbox, &["rev-parse", "HEAD"]);
    std::fs::remove_file(sandbox.path(plan)).expect("removed");
    std::fs::rename(sandbox.path("old.md"), sandbox.path("new.md")).expect("moved");
    commit(&sandbox, "Retire the plan");
    sandbox.write(plan, "another plan\n");
    commit(&sandbox, "Plan the next work");
    let args = ["history", "squash-scattered", "--base", "main"];
    let (out, err, code) = sandbox.run(&[&args[..], &["HEAD~2", "HEAD~1"]].concat());
    assert_eq!(code, 0, "{out}{err}");
    let named: Vec<&str> = out
        .lines()
        .filter(|l| l.starts_with("in no commit afterwards"))
        .collect();
    let line = format!("in no commit afterwards: {plan}, as {} has it", last.trim());
    assert_eq!(named, [line], "{out}");
    let (out, err, code) = sandbox.run(&[&args[..], &["HEAD~3", "HEAD~2", "HEAD~1"]].concat());
    assert_eq!(code, 0, "{out}{err}");
    assert!(
        out.contains(plan) && !out.contains("afterwards: old.md"),
        "{out}"
    );
}
