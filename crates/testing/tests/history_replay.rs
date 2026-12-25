//! `klarch history move-commits`, run as a caller runs it, in a project whose commits write a
//! generated file. The generated files of each new commit are computed again, which also resolves a
//! conflict in one of them.
//!
//! That file is mostly the changelog assembled from two crates, the root and `lib`, because each
//! new entry changes it.

mod support;

use std::process::Command;
use support::Sandbox;

/// The table that assembles the changelogs of the two crates.
const TABLE: &str = "\n[changelog]\nassembled = \"ALL-CHANGES.md\"\ncategories = [\"Migration\", \"New features\"]\n";

/// A changelog of `package` with `entries` for the next release. Its opening has to be exactly the
/// one that the changelog check expects, and other test files spell it out too.
fn changelog(package: &str, entries: &str) -> String {
    format!(
        "# Changelog of {package}\n\nThis file holds the entries of this crate only. The \
         changelog of the whole project is ALL-CHANGES.md in its repository.\n\nCategories, \
         in order: Migration, New features.\n\n## Next release\n\n{entries}"
    )
}

/// The root's changelog entries in every project below. A test adds its own after them.
const ROOT_ENTRIES: &str = "- Migration, minor: the root moves.\n";

/// The files that make `core` a project of two crates, the root and `lib`. The root's changelog
/// holds [`ROOT_ENTRIES`], and that of `lib` no entry yet. With `table` the manifest declares
/// [`TABLE`], and without it nothing is assembled.
fn two_crates(table: bool) -> Vec<(&'static str, String)> {
    let manifest =
        std::fs::read_to_string(support::source("core").join("knowledge-architect.toml"))
            .expect("the manifest");
    let manifest = format!(
        "{}{}",
        manifest.replace(
            "components = []",
            "components = [{ path = \"lib\", description = \"Test lib records\" }]"
        ),
        if table { TABLE } else { "" }
    );
    let mut files: Vec<(&'static str, String)> = LIB
        .iter()
        .map(|(rel, text)| (*rel, (*text).to_string()))
        .collect();
    files.extend([
        ("knowledge-architect.toml", manifest),
        (
            "Cargo.toml",
            "[package]\nname = \"core-root\"\nversion.workspace = true\n\n[workspace]\nmembers = [\"lib\"]\n\n\
             [workspace.package]\nversion = \"0.1.0\"\n"
                .to_string(),
        ),
        (
            "lib/Cargo.toml",
            "[package]\nname = \"core-lib\"\nversion.workspace = true\ninclude = [\"/src/**\", \"/CHANGELOG.md\"]\n"
                .to_string(),
        ),
        ("CHANGELOG.md", changelog("core-root", ROOT_ENTRIES)),
        ("lib/CHANGELOG.md", changelog("core-lib", "")),
    ]);
    files
}

/// [`based`] over the files of [`two_crates`].
fn based_on_two_crates(tag: &str, table: bool, nested: bool) -> Sandbox {
    let files = two_crates(table);
    let extra: Vec<(&str, &str)> = files
        .iter()
        .map(|(rel, text)| (*rel, text.as_str()))
        .collect();
    based(tag, &extra, nested)
}

/// A copy of `core` with `extra`, its files generated, committed and tagged `base`. With `nested`
/// the repository begins one directory above the project.
fn based(tag: &str, extra: &[(&str, &str)], nested: bool) -> Sandbox {
    let sandbox = if nested {
        let sandbox = Sandbox::without_git(tag, "core");
        for (rel, text) in extra {
            sandbox.write(rel, text);
        }
        let top = sandbox.outside("");
        let out = Command::new("git")
            .args(["init", "-q"])
            .current_dir(&top)
            .env_remove("GIT_DIR")
            .env_remove("GIT_INDEX_FILE")
            .env_remove("GIT_WORK_TREE")
            .output()
            .expect("git runs");
        assert!(out.status.success(), "{out:?}");
        sandbox
    } else {
        Sandbox::seeded(tag, "core", extra)
    };
    // In the repository and not with `-c`, because `klarch` starts Git too and has to meet the same
    // settings.
    let hooks = sandbox.outside("no-hooks");
    for (key, value) in [
        ("user.name", "fixture"),
        ("user.email", "fixture@example.invalid"),
        ("commit.gpgSign", "false"),
        ("core.hooksPath", hooks.to_str().expect("UTF-8")),
        ("core.autocrlf", "false"),
    ] {
        sandbox.git(&["config", key, value]);
    }
    commit_generated(&sandbox, "the project");
    sandbox.git(&["tag", "base"]);
    sandbox
}

/// Generates the files, stages and commits everything. Returns the commit's identifier.
fn commit_generated(sandbox: &Sandbox, subject: &str) -> String {
    sandbox.stage();
    let (out, err, code) = sandbox.run(&["generate"]);
    assert_eq!(code, 0, "{out}{err}");
    sandbox.stage();
    sandbox.git(&["commit", "-q", "-m", subject]);
    stdout(sandbox, &["rev-parse", "HEAD"])
}

/// What one Git command in the copy prints, trimmed. It must succeed.
fn stdout(sandbox: &Sandbox, args: &[&str]) -> String {
    let out = sandbox.git_command(args).output().expect("git runs");
    assert!(out.status.success(), "git {args:?}");
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

/// Two commits each add an entry to the changelog of another crate, and both change the assembled
/// one. Moving the second commit first conflicts there at both, and generating the file again
/// resolves it. After `--apply` every commit passes `commits`, the tree at HEAD is the same, and
/// the undo that the report prints brings the branch, the index and the files back.
///
/// It has to work for a project below the top of its repository too, where Git names the generated
/// file by a longer path.
#[test]
fn a_reorder_regenerates_the_assembled_changelog_and_passes_commits() {
    for nested in [false, true] {
        reorder(nested);
    }
}

/// The test above, for a project at the top of its repository or below it.
fn reorder(nested: bool) {
    let sandbox = based_on_two_crates("history-reorder", true, nested);
    sandbox.write(
        "CHANGELOG.md",
        &changelog(
            "core-root",
            &format!("{ROOT_ENTRIES}- New features, minor: alpha adds.\n"),
        ),
    );
    commit_generated(&sandbox, "alpha");
    sandbox.write(
        "lib/CHANGELOG.md",
        &changelog("core-lib", "- New features, patch: beta adds.\n"),
    );
    let beta = commit_generated(&sandbox, "beta");
    let old = stdout(&sandbox, &["rev-parse", "HEAD"]);
    let old_tree = stdout(&sandbox, &["rev-parse", "HEAD^{tree}"]);
    let args = [
        "history",
        "move-commits",
        &beta,
        "--after",
        "base",
        "--base",
        "base",
    ];

    let (out, err, code) = sandbox.run(&args);
    assert_eq!(code, 0, "{out}{err}");
    assert_eq!(
        out.matches("conflict resolved by regenerating: ").count(),
        2,
        "{out}"
    );
    assert!(out.contains("ALL-CHANGES.md"), "{out}");
    assert_eq!(stdout(&sandbox, &["rev-parse", "HEAD"]), old);

    let mut apply = args.to_vec();
    apply.push("--apply");
    let (out, err, code) = sandbox.run(&apply);
    assert_eq!(code, 0, "{out}{err}");
    assert_eq!(
        stdout(&sandbox, &["log", "--format=%s", "base..HEAD"]),
        "alpha\nbeta"
    );
    assert_eq!(stdout(&sandbox, &["rev-parse", "HEAD^{tree}"]), old_tree);
    assert_eq!(stdout(&sandbox, &["status", "--porcelain=v2"]), "");
    let (checked, err, code) = sandbox.run(&["commits", "base..HEAD"]);
    assert_eq!(code, 0, "{checked}{err}");

    // The undo is one command line, which moves the branch back and then the index and the files.
    let undo: Vec<&str> = out
        .lines()
        .filter_map(|l| l.strip_prefix("undo:   "))
        .collect();
    assert_eq!(undo.len(), 1, "{out}");
    for line in undo {
        let ran = Command::new("sh")
            .args(["-c", line])
            .current_dir(&sandbox.dir)
            .env_remove("GIT_DIR")
            .env_remove("GIT_INDEX_FILE")
            .env_remove("GIT_WORK_TREE")
            .output()
            .expect("sh runs");
        assert!(ran.status.success(), "{line}: {ran:?}");
    }
    assert_eq!(stdout(&sandbox, &["rev-parse", "HEAD"]), old);
    assert_eq!(stdout(&sandbox, &["status", "--porcelain=v2"]), "");
}

/// An entry that we cannot read keeps the assembled changelog from being computed. The rewrite
/// stops at that commit, names the line, and moves no ref with `--apply` either.
#[test]
fn a_changelog_line_the_parse_cannot_read_stops_the_rewrite() {
    let sandbox = based_on_two_crates("history-unread-changelog", true, false);
    let (out, err, code) = sandbox.run(&["check"]);
    assert_eq!(code, 0, "the project passes: {out}{err}");
    sandbox.write(
        "lib/CHANGELOG.md",
        &changelog(
            "core-lib",
            "- New features, patch: the library adds.\nA line of no grammar.\n",
        ),
    );
    sandbox.stage();
    sandbox.git(&["commit", "-q", "-m", "unread"]);
    let unread = stdout(&sandbox, &["rev-parse", "HEAD"]);
    sandbox.write("README.md", "# core-mock\n\nEdited.\n");
    sandbox.stage();
    sandbox.git(&["commit", "-q", "-m", "edited"]);
    let edited = stdout(&sandbox, &["rev-parse", "HEAD"]);
    let refs = || stdout(&sandbox, &["for-each-ref"]);
    let before = refs();
    for apply in [false, true] {
        let mut args = vec![
            "history",
            "move-commits",
            edited.as_str(),
            "--after",
            "base",
            "--base",
            "base",
        ];
        if apply {
            args.push("--apply");
        }
        let (out, err, code) = sandbox.run(&args);
        assert_eq!(code, 1, "{out}{err}");
        assert!(
            out.contains(&format!("refused: commit {unread}: ")),
            "{out}"
        );
        assert!(out.contains("lib/CHANGELOG.md:"), "{out}");
        assert_eq!(refs(), before);
    }
}

/// The files that make `lib` a component, apart from its declaration.
const LIB: [(&str, &str); 3] = [
    ("lib/README.md", "# lib\n\nThe library.\n"),
    (
        "lib/docs/design/README.md",
        "# lib — design\n\nNo decision recorded yet.\n",
    ),
    (
        "lib/docs/open-issues/README.md",
        "# Open issues — lib\n\nNothing outstanding.\n",
    ),
];

/// The plan that moves `commit` to directly after `base`.
fn plan_move(sandbox: &Sandbox, commit: &str) -> (String, String, i32) {
    sandbox.run(&[
        "history",
        "move-commits",
        commit,
        "--after",
        "base",
        "--base",
        "base",
    ])
}

/// The commit moves before the one that declares the `[changelog]` table, so the assembled
/// changelog is no longer generated for it. Nothing resolves the conflict in that file, and going
/// on would commit what the merge left there. So the plan stops and names it.
#[test]
fn a_conflict_at_a_file_the_commit_does_not_generate_stops_the_rewrite() {
    let sandbox = based_on_two_crates("history-ungenerated-conflict", false, false);
    let manifest =
        std::fs::read_to_string(sandbox.path("knowledge-architect.toml")).expect("the manifest");
    sandbox.write("knowledge-architect.toml", &format!("{manifest}{TABLE}"));
    commit_generated(&sandbox, "assembled");
    sandbox.write(
        "CHANGELOG.md",
        &changelog(
            "core-root",
            &format!("{ROOT_ENTRIES}- New features, minor: beta adds.\n"),
        ),
    );
    commit_generated(&sandbox, "beta");
    sandbox.write(
        "lib/CHANGELOG.md",
        &changelog("core-lib", "- New features, patch: gamma adds.\n"),
    );
    let gamma = commit_generated(&sandbox, "gamma");
    let (out, err, code) = plan_move(&sandbox, &gamma);
    assert_eq!(code, 1, "{out}{err}");
    assert!(out.contains("conflicts at ALL-CHANGES.md"), "{out}");
}

/// A commit of the branch has a manifest that is refused. The plan exits with 1, a refusal, and not
/// with 2, which would mean that it could not run.
#[test]
fn a_commit_whose_manifest_is_refused_stops_the_rewrite_as_a_refusal() {
    let sandbox = based("history-refused-manifest", &[], false);
    let manifest =
        std::fs::read_to_string(sandbox.path("knowledge-architect.toml")).expect("the manifest");
    sandbox.write(
        "knowledge-architect.toml",
        &format!("{manifest}bogus = [\n"),
    );
    sandbox.stage();
    sandbox.git(&["commit", "-q", "-m", "broken"]);
    sandbox.write("knowledge-architect.toml", &manifest);
    sandbox.stage();
    sandbox.git(&["commit", "-q", "-m", "fixed"]);
    sandbox.write("README.md", "# core-mock\n\nEdited.\n");
    let edited = commit_generated(&sandbox, "edited");
    let (out, err, code) = plan_move(&sandbox, &edited);
    assert_eq!(code, 1, "{out}{err}");
    assert!(out.contains("as the rewrite would write it"), "{out}");
}

/// A commit wrote ALL-CHANGES.md by hand and declared no `[changelog]` table. Another commit is
/// moved to directly after it and conflicts in that file, which is an ordinary document there. The
/// conflict leaves a `=======` line under text. Markdown reads that as a heading and our checker
/// does not, which is a finding of phase 2. The files cannot be generated then, and the plan stops.
#[test]
fn a_commit_whose_model_is_incomplete_stops_the_rewrite() {
    let sandbox = based_on_two_crates("history-incomplete-model", false, false);
    sandbox.write(
        "ALL-CHANGES.md",
        "# All changes\n\nNone yet, kept by hand.\n",
    );
    sandbox.stage();
    sandbox.git(&["commit", "-q", "-m", "assembled by hand"]);
    std::fs::remove_file(sandbox.path("ALL-CHANGES.md")).expect("the hand-kept file");
    let manifest =
        std::fs::read_to_string(sandbox.path("knowledge-architect.toml")).expect("the manifest");
    sandbox.write("knowledge-architect.toml", &format!("{manifest}{TABLE}"));
    commit_generated(&sandbox, "assembled declared");
    sandbox.write(
        "lib/CHANGELOG.md",
        &changelog("core-lib", "- New features, patch: beta adds.\n"),
    );
    let beta = commit_generated(&sandbox, "beta");
    let by_hand = stdout(&sandbox, &["rev-parse", "HEAD~2"]);
    let (out, err, code) = sandbox.run(&[
        "history",
        "move-commits",
        &beta,
        "--after",
        &by_hand,
        "--base",
        "base",
    ]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(out.contains(&format!("refused: commit {beta}: ")), "{out}");
    assert!(out.contains("gives an incomplete model"), "{out}");
}

/// A commit without a manifest needs no generated file, so commits from before the project had one
/// can be moved.
#[test]
fn commits_with_no_manifest_are_reordered_with_the_hook() {
    let sandbox = based("history-no-manifest", &[], false);
    sandbox.git(&["rm", "-q", "knowledge-architect.toml"]);
    sandbox.git(&["commit", "-q", "-m", "no manifest"]);
    let dropped = stdout(&sandbox, &["rev-parse", "HEAD"]);
    sandbox.write("x1.txt", "x1\n");
    sandbox.stage();
    sandbox.git(&["commit", "-q", "-m", "x1"]);
    sandbox.write("x2.txt", "x2\n");
    sandbox.stage();
    sandbox.git(&["commit", "-q", "-m", "x2"]);
    let x2 = stdout(&sandbox, &["rev-parse", "HEAD"]);
    sandbox.git(&["checkout", "-q", "base", "--", "knowledge-architect.toml"]);
    commit_generated(&sandbox, "the manifest again");
    let (out, err, code) = sandbox.run(&[
        "history",
        "move-commits",
        &x2,
        "--after",
        &dropped,
        "--base",
        "base",
    ]);
    assert_eq!(code, 0, "{out}{err}");
}

/// What the report tells its reader. It mentions the notes of the commits that are replaced, and
/// not of those left in place, and counts the commits written. If HEAD holds a stale generated
/// file, the refusal names it, because the reader has to commit that first.
#[test]
fn a_rewrite_says_which_commits_and_which_files_it_touches() {
    let sandbox = based_on_two_crates("history-report", true, false);
    for name in ["a", "b", "c"] {
        sandbox.write(&format!("{name}.txt"), "x\n");
        let id = commit_generated(&sandbox, name);
        sandbox.git(&["notes", "add", "-m", "seen", &id]);
    }
    let ids = stdout(&sandbox, &["log", "--reverse", "--format=%H", "base..HEAD"]);
    let ids: Vec<&str> = ids.lines().collect();
    let args = [
        "history",
        "move-commits",
        ids[2],
        "--after",
        ids[0],
        "--base",
        "base",
        "--apply",
    ];
    let (out, err, code) = sandbox.run(&args);
    assert_eq!(code, 0, "{out}{err}");
    for (id, announced) in ids.iter().zip([false, true, true]) {
        assert_eq!(out.contains(&format!("note: {id} ")), announced, "{out}");
    }
    assert!(
        out.contains("applied: 2 commit(s) written, 1 left as they were; tree at HEAD unchanged"),
        "{out}"
    );

    let sandbox = based_on_two_crates("history-stale", true, false);
    sandbox.write("a.txt", "x\n");
    let first = commit_generated(&sandbox, "a");
    sandbox.write(
        "lib/CHANGELOG.md",
        &changelog("core-lib", "- New features, patch: alpha adds.\n"),
    );
    sandbox.stage();
    sandbox.git(&["commit", "-q", "-m", "assembled file stale"]);
    let (out, err, code) = sandbox.run(&[
        "history",
        "move-commits",
        &first,
        "--after",
        "HEAD",
        "--base",
        "base",
    ]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(
        out.contains("the files at HEAD would differ from what they are now, at ALL-CHANGES.md"),
        "{out}"
    );
}

/// Agents read the order in the plan before they add `--apply`, so it has to be the order that is
/// written. The commits share a subject, and each keeps its own change.
#[test]
fn the_plan_lists_the_commits_in_the_order_that_is_written() {
    let sandbox = based_on_two_crates("history-order", true, false);
    let mut ids = Vec::new();
    for name in ["a", "b", "c"] {
        sandbox.write(&format!("{name}.txt"), "x\n");
        ids.push(commit_generated(&sandbox, "same"));
    }
    let args = [
        "history",
        "move-commits",
        &ids[2],
        "--after",
        "base",
        "--base",
        "base",
    ];
    let (out, err, code) = sandbox.run(&args);
    assert_eq!(code, 0, "{out}{err}");
    let planned: Vec<&str> = out
        .lines()
        .filter(|l| l.contains(" same"))
        .filter_map(|l| ids.iter().find(|id| l.contains(&id[..7])))
        .map(String::as_str)
        .collect();
    assert_eq!(planned, [&*ids[2], &*ids[0], &*ids[1]], "{out}");
    let (out, err, code) = sandbox.run(&[&args[..], &["--apply"]].concat());
    assert_eq!(code, 0, "{out}{err}");
    for (at, file) in [("HEAD~2", "c.txt"), ("HEAD~1", "a.txt"), ("HEAD", "b.txt")] {
        assert_eq!(
            stdout(&sandbox, &["show", "--format=", "--name-only", at]),
            file
        );
    }
}
