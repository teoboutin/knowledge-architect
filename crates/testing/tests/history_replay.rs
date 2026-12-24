//! `klarch history move-commits`, run as a caller runs it, over a copy of a mock project whose
//! commits each write a generated file: the hook `cli` builds where the manifest is found
//! regenerates each new commit's generated files, and the rewritten branch passes `commits`.
//!
//! The generated file most of these commits write is the assembled changelog of a project of two
//! changelog crates, the root's package and the Component `lib`: a register no longer has a
//! generated listing, and each entry a crate's changelog gains changes the assembled file.
//!
//! Each project is a copy of `core`, configured in its own repository so the machine's
//! configuration reaches no commit, per `issue@check@the-tests-read-the-machine-s-git-configuration`.

mod support;

use std::process::Command;
use support::Sandbox;

/// The `[changelog]` table that has the two crates' changelogs assembled at `ALL-CHANGES.md`.
const TABLE: &str = "\n[changelog]\nassembled = \"ALL-CHANGES.md\"\ncategories = [\"Migration\", \"New features\"]\n";

/// The changelog of the crate `package`, its preamble naming the assembled file, then `entries`
/// under `## Next release`.
fn changelog(package: &str, entries: &str) -> String {
    format!(
        "# Changelog of {package}\n\nThis file holds the entries of this crate only. The \
         changelog of the whole project is ALL-CHANGES.md in its repository.\n\nCategories, \
         in order: Migration, New features.\n\n## Next release\n\n{entries}"
    )
}

/// The root's changelog entries in every project below; a test adds its own after them.
const ROOT_ENTRIES: &str = "- Migration, minor: the root moves.\n";

/// The files that make `core` a project of two changelog crates: `lib` declared a Component, a
/// Cargo workspace of the root's package and `lib`'s, the root's changelog holding
/// [`ROOT_ENTRIES`] and `lib`'s none yet. With `table`, the manifest declares [`TABLE`], so the
/// changelogs are assembled; without it, nothing is.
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

/// A copy of `core`, `extra` written into it, its generated files written by `generate`, committed
/// and tagged `base`; with `nested`, the repository's top is the directory above the project, so
/// the project lies below the top level.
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

/// Write the generated files, stage everything and commit it under `subject`; the new commit's id.
fn commit_generated(sandbox: &Sandbox, subject: &str) -> String {
    sandbox.stage();
    let (out, err, code) = sandbox.run(&["generate"]);
    assert_eq!(code, 0, "{out}{err}");
    sandbox.stage();
    sandbox.git(&["commit", "-q", "-m", subject]);
    stdout(sandbox, &["rev-parse", "HEAD"])
}

/// The stdout of one git command in the copy, which must succeed, trimmed.
fn stdout(sandbox: &Sandbox, args: &[&str]) -> String {
    let out = sandbox.git_command(args).output().expect("git runs");
    assert!(out.status.success(), "git {args:?}");
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

/// With the CLI hook, in a project whose commits each add an entry to a crate's changelog, the
/// first the root's, the second `lib`'s, each under a category the assembled file held no entry
/// of, moving the newer commit first conflicts in the assembled file at both commits, each
/// conflict is resolved by the regeneration, and `--apply` leaves a branch every commit of which
/// `commits` passes, the tree at HEAD unchanged and `git status` printing nothing; the two undo
/// commands the report prints, run in order, bring the branch, the index and the working tree
/// back to the old tip. It holds for a project at the top level of its repository and for one
/// below it, whose generated files the hook names from the top. Mutations checked: in the `history`
/// arm of `run` of `path@cli@src/cli/mod.rs`,
/// `knowledge_architect_history::run(&top, &command, manifest.base(), Some(&hook))` made
/// `knowledge_architect_history::run(&top, &command, manifest.base(), None)`, which stops
/// the plan at the first conflict; in `regenerate` of `path@cli@src/cli/generated_files.rs`,
/// `git::write_tree(root, Some(&tree), &changes)` made `git::write_tree(root, Some(&tree), &[])`,
/// which keeps the conflicted file; in `GeneratedFiles::new` of
/// `path@cli@src/cli/generated_files.rs`,
/// `prefix: prefix.into_bytes(),` made `prefix: Vec::new(),`, which writes the nested project's
/// generated file at the top; each caught.
#[test]
fn a_reorder_regenerates_the_assembled_changelog_and_passes_commits() {
    for nested in [false, true] {
        reorder(nested);
    }
}

/// The run of [`a_reorder_regenerates_the_assembled_changelog_and_passes_commits`], the project at
/// the top level of its repository or below it.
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

    // The undo, as the report prints it: one command that moves the branch back, then the index
    // and the working tree.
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

/// The claim (C16): a commit whose tree holds a crate changelog with a line the parse cannot read
/// stops the rewrite at that commit, naming it and the line, exit 1, and `--apply` moves no ref.
/// Mutation checked, in `generated_files_of_commit` of
/// `path@check@src/commands/history/tree.rs`: the `generated_list(` call's `.map_err(|r| {` arm made
/// to answer an empty list, which writes no changelog and refuses nothing; caught.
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

/// The files that make `lib` a Component of the `core` copy, beside its declaration.
const LIB: [(&str, &str); 5] = [
    ("lib/README.md", "# lib\n\nThe library.\n"),
    (
        "lib/docs/design/README.md",
        "# lib — design\n\nNo decision recorded yet.\n",
    ),
    (
        "lib/docs/rejected.md",
        "# lib — rejected designs\n\nNo design rejected yet.\n",
    ),
    (
        "lib/docs/tripwires.md",
        "# Tripwires — lib\n\nNo tripwire yet.\n",
    ),
    (
        "lib/docs/open-issues/README.md",
        "# Open issues — lib\n\nNothing outstanding.\n",
    ),
];

/// `move-commits <commit> --after base --base base`, its plan run; the output and the code.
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

/// The claim (C3 and C5 with the hook `cli` builds): a conflict at a generated file that the
/// replayed commit's own regeneration does not write stops the plan, exit 1, naming the path,
/// since the commit would keep what the merge left there. Here the commit moved before the one that
/// declares the `[changelog]` table no longer generates the assembled changelog, which its change
/// edits and the merge leaves conflicted against its absence. Mutation checked, in `unresolved` of
/// `path@history@src/replay.rs`: `.filter(|p| !generated.contains(p))` made `.filter(|_| false)`,
/// which commits the stale file and exits 0.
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

/// The claim (C16): a commit of the range whose manifest the checker refuses stops the plan as a
/// refusal, exit 1, not as a run that could not answer, and the line says which commit of the range
/// the commit written for the hook stands for. Mutation checked, in `generated_files_of_commit` of
/// `path@check@src/commands/history/tree.rs`: `if e.repair == GIT_REPAIR {` made
/// `if e.repair != GIT_REPAIR {`, which reports exit 2.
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

/// The claim (C16): a commit whose tree gives an incomplete model stops the plan, exit 1. Here the
/// commit before it keeps `ALL-CHANGES.md` by hand and declares no `[changelog]` table, so the file
/// is a document the walk reads; the move conflicts there, and the conflict's `=======` line under
/// text reads as a heading the checker does not, a finding of phase 2. Mutation checked, in
/// `generated_files_of_commit` of
/// `path@check@src/commands/history/tree.rs`: `.filter(|_| assembly.stopped.is_some())` made
/// `.filter(|_| false)`, which panics.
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

/// The claim: a commit whose tree holds no manifest needs no generated file, so commits made before
/// the project's manifest exists are reordered with the hook. Mutation checked, in
/// `generated_files_of_commit` of `path@check@src/commands/history/tree.rs`: the early
/// `return Ok(Vec::new());` for a tree with no manifest removed, which refuses them.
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

/// What the lines of a run tell its reader: a note is announced for a commit the rewrite replaces
/// and not for one it leaves in place, the count is of commits written, and a rewrite refused
/// because HEAD held a stale generated file names that file, which is what the reader has to
/// commit first.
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
/// written. Two commits share a subject, and each keeps its own change.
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
