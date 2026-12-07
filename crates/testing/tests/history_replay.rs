//! `klarch history move-commits`, run as a caller runs it, over a copy of a mock project whose
//! commits each write a generated file: the hook `cli` builds where the manifest is found
//! regenerates each new commit's generated files, and the rewritten branch passes `commits`.
//!
//! Each project is a copy of `core`, configured in its own repository so the machine's
//! configuration reaches no commit, per `issue@check@the-tests-read-the-machine-s-git-configuration`.

mod support;

use std::process::Command;
use support::Sandbox;

/// A copy of `core`, `extra` written into it, its generated files written by `index`, committed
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
    commit_indexed(&sandbox, "the project");
    sandbox.git(&["tag", "base"]);
    sandbox
}

/// Write the generated files, stage everything and commit it under `subject`; the new commit's id.
fn commit_indexed(sandbox: &Sandbox, subject: &str) -> String {
    sandbox.stage();
    let (out, err, code) = sandbox.run(&["index"]);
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

/// An issue entry of the root, which the root's issue index lists.
fn issue(title: &str) -> String {
    format!(
        "---\nkind: todo\n---\n# {title}\n\n## Summary\n\nx\n\n## Details\n\n### What\n\nx\n\n\
         ### Why it matters\n\nx\n\n### What would close it\n\nx\n"
    )
}

/// The claim (acceptance `reorder-passes-commits` of the history milestone, C5 with the hook `cli`
/// builds, and C18): in a project whose commits each write the root's issue index, moving the
/// newer commit first conflicts in that index at both commits, each conflict is resolved by the
/// regeneration, and `--apply` leaves a branch every commit of which `commits` passes, the tree at
/// HEAD unchanged and `git status` printing nothing; the two undo commands the report prints,
/// run in order, bring the branch, the index and the working tree back to the old tip. It holds
/// for a project at the top level of its repository and for one below it, whose generated files
/// the hook names from the top. Mutations checked: in the `history` arm of `run` of `path@cli@src/cli/mod.rs`,
/// `knowledge_architect_history::run(&top, &command, manifest.history_base(), Some(&hook))` made
/// `knowledge_architect_history::run(&top, &command, manifest.history_base(), None)`, which stops
/// the plan at the first conflict; in `regenerate` of `path@cli@src/cli/generated_files.rs`,
/// `git::write_tree(root, Some(&tree), &changes)` made `git::write_tree(root, Some(&tree), &[])`,
/// which keeps the conflicted index; in `report_move` of `path@history@src/rewrite.rs`, the line
/// printing `backup::undo_worktree` removed; in `GeneratedFiles::new` of
/// `path@cli@src/cli/generated_files.rs`,
/// `prefix: prefix.into_bytes(),` made `prefix: Vec::new(),`, which writes the nested project's
/// index at the top; each caught.
#[test]
fn a_reorder_regenerates_each_index_and_passes_commits() {
    for nested in [false, true] {
        reorder(nested);
    }
}

/// The run of [`a_reorder_regenerates_each_index_and_passes_commits`], the project at the top level
/// of its repository or below it.
fn reorder(nested: bool) {
    let sandbox = based("history-reorder", &[], nested);
    sandbox.write("docs/open-issues/alpha-one.md", &issue("Alpha"));
    commit_indexed(&sandbox, "alpha");
    sandbox.write("docs/open-issues/beta-two.md", &issue("Beta"));
    let beta = commit_indexed(&sandbox, "beta");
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
    assert!(out.contains("docs/open-issues/index.md"), "{out}");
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

    // The undo, as the report prints it: the move of the branch back, then the index and the
    // working tree, each a line of its own.
    let undo: Vec<&str> = out
        .lines()
        .filter_map(|l| {
            l.strip_prefix("undo:   ")
                .or_else(|| l.strip_prefix("        "))
        })
        .collect();
    assert_eq!(undo.len(), 2, "{out}");
    assert!(undo[1].starts_with("git read-tree -u -m "), "{out}");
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
    let preamble = |package: &str| {
        format!(
            "# Changelog of {package}\n\nThis file holds the entries of this crate only. The \
             changelog of the whole project is ALL-CHANGES.md in its repository.\n\nCategories, \
             in order: Migration, New features.\n\n"
        )
    };
    let manifest =
        std::fs::read_to_string(support::source("core").join("knowledge-architect.toml"))
            .expect("the manifest");
    let manifest = format!(
        "{}\n[changelog]\nassembled = \"ALL-CHANGES.md\"\ncategories = [\"Migration\", \"New features\"]\n",
        manifest.replace("components = []", "components = [\"lib\"]")
    );
    let root_log = format!(
        "{}## Next release\n\n- Migration, minor: the root moves.\n",
        preamble("core-root")
    );
    let lib_log = format!(
        "{}## Next release\n\n- New features, patch: the library adds.\n",
        preamble("core-lib")
    );
    let sandbox = based(
        "history-unread-changelog",
        &[
            ("knowledge-architect.toml", &manifest),
            ("lib/README.md", "# lib\n\nThe library crate.\n"),
            ("lib/docs/design.md", "# lib — design\n\nNo decision recorded yet.\n"),
            ("lib/docs/rejected.md", "# lib — rejected designs\n\nNo design rejected yet.\n"),
            ("lib/docs/tripwires.md", "# Tripwires — lib\n\nNo tripwire yet.\n"),
            ("lib/docs/open-issues/README.md", "# Open issues — lib\n\nNothing outstanding.\n"),
            (
                "Cargo.toml",
                "[package]\nname = \"core-root\"\nversion.workspace = true\n\n[workspace]\nmembers = [\"lib\"]\n\n\
                 [workspace.package]\nversion = \"0.1.0\"\n",
            ),
            (
                "lib/Cargo.toml",
                "[package]\nname = \"core-lib\"\nversion.workspace = true\ninclude = [\"/src/**\", \"/CHANGELOG.md\"]\n",
            ),
            ("CHANGELOG.md", &root_log),
            ("lib/CHANGELOG.md", &lib_log),
        ],
        false,
    );
    let (out, err, code) = sandbox.run(&["check"]);
    assert_eq!(code, 0, "the project passes: {out}{err}");
    sandbox.write(
        "lib/CHANGELOG.md",
        &format!("{lib_log}A line of no grammar.\n"),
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
        "lib/docs/design.md",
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
/// declares `lib` no longer generates lib's issue index, which the merge leaves holding an issue
/// the tree lacks. Mutation checked, in `unresolved` of `path@history@src/replay.rs`:
/// `.filter(|p| !generated.contains(p))` made `.filter(|_| false)`, which commits the stale index
/// and exits 0.
#[test]
fn a_conflict_at_a_file_the_commit_does_not_generate_stops_the_rewrite() {
    let sandbox = based("history-ungenerated-conflict", &[], false);
    let manifest = std::fs::read_to_string(sandbox.path("knowledge-architect.toml"))
        .expect("the manifest")
        .replace("components = []", "components = [\"lib\"]");
    sandbox.write("knowledge-architect.toml", &manifest);
    for (rel, text) in LIB {
        sandbox.write(rel, text);
    }
    commit_indexed(&sandbox, "lib");
    sandbox.write("lib/docs/open-issues/beta-two.md", &issue("Beta"));
    commit_indexed(&sandbox, "beta");
    sandbox.write("lib/docs/open-issues/gamma-three.md", &issue("Gamma"));
    let gamma = commit_indexed(&sandbox, "gamma");
    let (out, err, code) = plan_move(&sandbox, &gamma);
    assert_eq!(code, 1, "{out}{err}");
    assert!(
        out.contains("conflicts at lib/docs/open-issues/index.md"),
        "{out}"
    );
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
    let edited = commit_indexed(&sandbox, "edited");
    let (out, err, code) = plan_move(&sandbox, &edited);
    assert_eq!(code, 1, "{out}{err}");
    assert!(out.contains("as the rewrite would write it"), "{out}");
}

/// The claim (C16): a commit whose tree gives an incomplete model, here an index under a directory
/// the commit before it declares no register of, kept by hand and conflicted by the move, stops
/// the plan, exit 1. Mutation checked, in `generated_files_of_commit` of
/// `path@check@src/commands/history/tree.rs`: `.filter(|_| assembly.stopped.is_some())` made
/// `.filter(|_| false)`, which panics.
#[test]
fn a_commit_whose_model_is_incomplete_stops_the_rewrite() {
    let sandbox = based("history-incomplete-model", &[], false);
    for (rel, text) in LIB {
        sandbox.write(rel, text);
    }
    sandbox.write(
        "lib/docs/open-issues/index.md",
        "# The index of lib issues\n\nNone yet, kept by hand.\n",
    );
    sandbox.stage();
    sandbox.git(&["commit", "-q", "-m", "lib by hand"]);
    let manifest = std::fs::read_to_string(sandbox.path("knowledge-architect.toml"))
        .expect("the manifest")
        .replace("components = []", "components = [\"lib\"]");
    sandbox.write("knowledge-architect.toml", &manifest);
    commit_indexed(&sandbox, "lib declared");
    sandbox.write("lib/docs/open-issues/beta-two.md", &issue("Beta"));
    let beta = commit_indexed(&sandbox, "beta");
    let lib = stdout(&sandbox, &["rev-parse", "HEAD~2"]);
    let (out, err, code) = sandbox.run(&[
        "history",
        "move-commits",
        &beta,
        "--after",
        &lib,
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
    commit_indexed(&sandbox, "the manifest again");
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

/// The claim (C4 of the verification, with the hook `cli` builds): the patch-id that checks a
/// commit's change leaves out the generated files its regeneration wrote, so a commit that left the
/// root's issue index stale, moved after one that refreshes it, passes the verification although
/// its regenerated index changes more than its own commit did. Mutations checked, in
/// `path@history@src/replay.rs`: in `change_id`, `.filter(|p| generated.contains(p))` made
/// `.filter(|_| false)`; in `replay`, `.insert(named.clone(), regenerated.generated);` made
/// `.insert(named.clone(), Vec::new());`; each caught, the plan run refused by the verification.
#[test]
fn a_commit_whose_index_was_stale_passes_the_verification_once_regenerated() {
    let sandbox = based("history-stale-index", &[], false);
    sandbox.write("docs/open-issues/alpha-one.md", &issue("Alpha"));
    sandbox.stage();
    sandbox.git(&["commit", "-q", "-m", "alpha, index stale"]);
    sandbox.write("b.txt", "b\n");
    let b = commit_indexed(&sandbox, "b, index refreshed");
    let (out, err, code) = sandbox.run(&[
        "history",
        "move-commits",
        &b,
        "--after",
        "base",
        "--base",
        "base",
    ]);
    assert_eq!(code, 0, "{out}{err}");
    assert!(out.contains("--apply would succeed"), "{out}");
}
