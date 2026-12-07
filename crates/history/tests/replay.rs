//! The merge replay of `move-commits` and `squash-scattered`, driven through `run` over scratch
//! repositories, with no hook and with a hook of the test's own that writes `index.md` from the
//! names of the other files at the top, a generated file that is a function of the rest of the
//! tree, as `principle@generated-files-are-pure` requires of a project's.

use knowledge_architect_git::{self as git, ObjectId, TreeChange};
use knowledge_architect_history::{
    run, Anchor, Command, Destination, FixError, GatherMessage, MoveCommitsArgs, Selection,
    SquashScatteredArgs, TreeFixer,
};
use std::path::Path;
use std::process::ExitCode;

/// A repository on `main`, its identity, signing, hooks and line endings pinned, removed when
/// dropped.
fn repository(tag: &str) -> tempfile::TempDir {
    let scratch = tempfile::TempDir::with_prefix(format!("klarch-history-replay-{tag}-"))
        .expect("a scratch directory");
    let repo = scratch.path();
    let hooks = repo.join(".git").join("no-hooks");
    let hooks = hooks.to_str().expect("a UTF-8 path").to_string();
    for args in [
        vec!["init", "-q", "-b", "main"],
        vec!["config", "user.name", "fixture"],
        vec!["config", "user.email", "fixture@example.invalid"],
        vec!["config", "commit.gpgsign", "false"],
        vec!["config", "core.hooksPath", &hooks],
        vec!["config", "core.autocrlf", "false"],
    ] {
        git::git(repo).args(args).output().expect("a repository");
    }
    scratch
}

/// Run git with `args` in `repo`, its output trimmed.
fn git_in(repo: &Path, args: &[&str]) -> String {
    let out = git::git(repo).args(args).output().expect("git runs");
    String::from_utf8_lossy(&out).trim().to_string()
}

/// Write each file of `files`, path and text, then commit every change with `message`, and give
/// the commit.
fn commit(repo: &Path, files: &[(&str, &str)], message: &str) -> ObjectId {
    for (path, text) in files {
        let path = repo.join(path);
        std::fs::create_dir_all(path.parent().expect("a parent")).expect("a directory");
        std::fs::write(path, text).expect("a file");
    }
    git::git(repo).args(["add", "-A"]).output().expect("staged");
    git::git(repo)
        .args(["commit", "-q", "--allow-empty", "-m", message])
        .output()
        .expect("a commit");
    head(repo)
}

fn head(repo: &Path) -> ObjectId {
    ObjectId::from_hex(&git_in(repo, &["rev-parse", "HEAD"])).expect("an id")
}

/// Every ref and what it names, `git for-each-ref`, so a run that moved or created one shows.
fn refs(repo: &Path) -> String {
    git_in(repo, &["for-each-ref", "--format=%(refname) %(objectname)"])
}

/// The subjects of `<base>..HEAD`, oldest first.
fn subjects(repo: &Path, base: &str) -> Vec<String> {
    git_in(
        repo,
        &["log", "--reverse", "--format=%s", &format!("{base}..HEAD")],
    )
    .lines()
    .map(str::to_string)
    .collect()
}

/// The text of `index.md` for the top-level files of a tree, `index.md` excepted: their names,
/// sorted, one per line.
fn index_of(names: &[Vec<u8>]) -> String {
    let mut names: Vec<String> = names
        .iter()
        .filter(|n| n.as_slice() != b"index.md")
        .map(|n| String::from_utf8_lossy(n).into_owned())
        .collect();
    names.sort();
    names.iter().map(|n| format!("{n}\n")).collect()
}

/// The hook of these tests: `index.md` is generated, the names of the other top-level files; it
/// refuses a commit whose tree holds `refuse.md`.
struct Index;

impl TreeFixer for Index {
    fn is_generated(&self, path: &[u8]) -> bool {
        path == b"index.md"
    }

    fn regenerate(&self, root: &Path, commit: &ObjectId) -> Result<ObjectId, FixError> {
        let failed = |e: std::io::Error| FixError::Failed(e.to_string());
        let tree = git::read_commit_object(root, commit)
            .map_err(failed)?
            .tree();
        let names: Vec<Vec<u8>> = git::read_tree_entries(root, &tree)
            .map_err(failed)?
            .into_iter()
            .map(|e| e.name)
            .collect();
        if names.iter().any(|n| n == b"refuse.md") {
            return Err(FixError::Refused(
                "refuse.md holds a line the parse cannot read".into(),
            ));
        }
        let file = root.join(".git").join("klarch-index-blob");
        std::fs::write(&file, index_of(&names)).map_err(failed)?;
        let blob = git::git(root)
            .args(["hash-object", "-w"])
            .args([&file])
            .output()
            .map_err(failed)?;
        let blob = ObjectId::from_hex(String::from_utf8_lossy(&blob).trim())
            .ok_or_else(|| FixError::Failed("no blob".into()))?;
        git::write_tree(
            root,
            Some(&tree),
            &[TreeChange::Put {
                path: b"index.md".to_vec(),
                mode: "100644".to_string(),
                id: blob,
            }],
        )
        .map_err(failed)
    }
}

fn move_after(commits: &[&ObjectId], after: &ObjectId, base: &ObjectId, apply: bool) -> Command {
    Command::MoveCommits(MoveCommitsArgs {
        commits: commits.iter().map(|c| c.as_str().to_string()).collect(),
        destination: Destination::After(after.as_str().to_string()),
        base: Some(base.as_str().to_string()),
        apply,
    })
}

fn fixups(base: &ObjectId, apply: bool) -> Command {
    Command::SquashScattered(SquashScatteredArgs {
        selection: Selection::Fixups,
        base: Some(base.as_str().to_string()),
        apply,
    })
}

/// The claim (C13, C11): a plan run moves no ref, and `--apply` moves the branch, keeps a backup
/// ref of the old head, and leaves `git status` clean, the index and the working tree holding the
/// new tip's tree; the moved commit sits after the destination, every message kept, and the tree at
/// HEAD unchanged. Mutation checked, in `run` of `path@history@src/replay.rs`: `if !apply {` made
/// `if false {`, which applies the plan run; caught. A reorder leaves the tree at HEAD as it was, so the update of the working tree
/// is checked by the move onto a new base below.
#[test]
fn a_move_plans_with_no_ref_moved_and_applies_with_the_working_tree_brought_along() {
    let scratch = repository("move");
    let repo = scratch.path();
    let base = commit(repo, &[("a.md", "a\n")], "base");
    let one = commit(repo, &[("b.md", "b\n")], "one");
    let two = commit(repo, &[("c.md", "c\n")], "two");
    let three = commit(repo, &[("d.md", "d\n")], "three");
    let before = refs(repo);
    let tree = git_in(repo, &["rev-parse", "HEAD^{tree}"]);

    let code = run(repo, &move_after(&[&three], &one, &base, false), None, None).expect("ran");
    assert_eq!(code, ExitCode::SUCCESS);
    assert_eq!(refs(repo), before);

    let code = run(repo, &move_after(&[&three], &one, &base, true), None, None).expect("ran");
    assert_eq!(code, ExitCode::SUCCESS);
    assert_eq!(subjects(repo, base.as_str()), ["one", "three", "two"]);
    assert_eq!(git_in(repo, &["rev-parse", "HEAD^{tree}"]), tree);
    assert_eq!(git_in(repo, &["status", "--porcelain=v2"]), "");
    assert!(
        git_in(repo, &["for-each-ref", "refs/klarch-history/"]).contains(&format!("{three}")),
        "the backup ref holds the old head"
    );
    let _ = two;
}

/// The claim (C8, C11): `--onto` moves every commit of the range onto the new base, each commit's
/// change kept, as `git range-diff` reads it, the base of the new range the new base, and the
/// working tree at the new tip, `git status` clean. Mutation checked, in `run` of
/// `path@history@src/replay.rs`: `git::update_worktree(top, &range.head, &new_head)` made
/// `Ok::<(), std::io::Error>(())`, which leaves the working tree at the old tip; caught.
#[test]
fn a_move_onto_a_new_base_carries_every_commit_and_brings_the_working_tree() {
    let scratch = repository("onto");
    let repo = scratch.path();
    let base = commit(repo, &[("a.md", "a\n")], "base");
    git_in(repo, &["branch", "upstream"]);
    commit(repo, &[("b.md", "b\n")], "one");
    commit(repo, &[("c.md", "c\n")], "two");
    git_in(repo, &["checkout", "-q", "upstream"]);
    let moved = commit(repo, &[("z.md", "z\n")], "upstream moved");
    git_in(repo, &["checkout", "-q", "main"]);
    let old = head(repo);
    let command = Command::MoveCommits(MoveCommitsArgs {
        commits: Vec::new(),
        destination: Destination::Onto("upstream".to_string()),
        base: Some(base.as_str().to_string()),
        apply: true,
    });
    let code = run(repo, &command, None, None).expect("ran");
    assert_eq!(code, ExitCode::SUCCESS);
    assert_eq!(
        git_in(repo, &["merge-base", "HEAD", "upstream"]),
        moved.as_str()
    );
    assert_eq!(subjects(repo, moved.as_str()), ["one", "two"]);
    let carried = git_in(
        repo,
        &[
            "range-diff",
            "--no-color",
            &format!("{base}..{old}"),
            &format!("{moved}..HEAD"),
        ],
    );
    assert_eq!(carried.lines().count(), 2, "{carried}");
    assert!(carried.lines().all(|l| l.contains(" = ")), "{carried}");
    assert_eq!(git_in(repo, &["status", "--porcelain=v2"]), "");
    assert!(repo.join("z.md").exists() && repo.join("c.md").exists());
}

/// The claim (C3, C6): a conflict on a path the hook does not regenerate, and with no hook a
/// conflict in `index.md`, stops the run: exit 1 in the plan and with `--apply`, no ref moved, the
/// working tree untouched. Mutation checked, in `unresolved` of `path@history@src/replay.rs`:
/// `.filter(|p| !hook.is_some_and(|h| h.is_generated(p)))` made `.filter(|_| false)`, which goes
/// on past every conflict; caught.
#[test]
fn a_conflict_no_regeneration_resolves_stops_the_run_with_nothing_moved() {
    let scratch = repository("conflict");
    let repo = scratch.path();
    let base = commit(repo, &[("a.md", "a\n")], "base");
    let one = commit(repo, &[("a.md", "one\n")], "one");
    let two = commit(repo, &[("a.md", "two\n")], "two");
    let before = refs(repo);
    for hook in [None, Some(&Index as &dyn TreeFixer)] {
        for apply in [false, true] {
            let code =
                run(repo, &move_after(&[&two], &base, &base, apply), None, hook).expect("ran");
            assert_eq!(code, ExitCode::from(1));
            assert_eq!(refs(repo), before);
            assert_eq!(git_in(repo, &["status", "--porcelain=v2"]), "");
        }
    }
    let _ = one;

    let scratch = repository("conflict-index");
    let repo = scratch.path();
    let base = commit(repo, &[("index.md", "\n")], "base");
    commit(repo, &[("b.md", "b\n"), ("index.md", "b.md\n")], "one");
    let two = commit(
        repo,
        &[("c.md", "c\n"), ("index.md", "b.md\nc.md\n")],
        "two",
    );
    let before = refs(repo);
    let code = run(repo, &move_after(&[&two], &base, &base, true), None, None).expect("ran");
    assert_eq!(code, ExitCode::from(1));
    assert_eq!(refs(repo), before);
}

/// The claim (C5, C4): a conflict confined to the generated `index.md` is resolved by the
/// regeneration, and the run goes on: each commit's `index.md` is the one its tree generates, and
/// every other path keeps each commit's change. Mutation checked, in `unresolved` of
/// `path@history@src/replay.rs`: `!hook.is_some_and(|h| h.is_generated(p))` made `true`, which
/// stops at every conflict; caught.
#[test]
fn a_conflict_confined_to_generated_files_is_resolved_by_the_regeneration() {
    let scratch = repository("regenerated");
    let repo = scratch.path();
    let base = commit(repo, &[("index.md", "\n")], "base");
    commit(repo, &[("b.md", "b\n"), ("index.md", "b.md\n")], "one");
    let two = commit(
        repo,
        &[("c.md", "c\n"), ("index.md", "b.md\nc.md\n")],
        "two",
    );
    let code = run(
        repo,
        &move_after(&[&two], &base, &base, true),
        None,
        Some(&Index),
    )
    .expect("ran");
    assert_eq!(code, ExitCode::SUCCESS);
    assert_eq!(subjects(repo, base.as_str()), ["two", "one"]);
    assert_eq!(git_in(repo, &["show", "HEAD~1:index.md"]), "c.md");
    assert_eq!(git_in(repo, &["show", "HEAD:index.md"]), "b.md\nc.md");
    assert_eq!(git_in(repo, &["status", "--porcelain=v2"]), "");
}

/// The claim (C16): a commit's tree the hook refuses stops the run, exit 1 in the plan and with
/// `--apply`, no ref moved. Mutation checked, in `replay` of `path@history@src/replay.rs`: the arm
/// of `FixError::Refused` made `Err(FixError::Refused(_)) => tree.clone(),`, which keeps the merged
/// tree; caught by the plan run, since with `--apply` the verification refuses the tree at HEAD
/// it changes.
#[test]
fn a_tree_the_hook_refuses_stops_the_run() {
    let scratch = repository("hook-refuses");
    let repo = scratch.path();
    let base = commit(repo, &[("index.md", "\n")], "base");
    let one = commit(
        repo,
        &[("refuse.md", "x\n"), ("index.md", "refuse.md\n")],
        "one",
    );
    let two = commit(
        repo,
        &[("c.md", "c\n"), ("index.md", "c.md\nrefuse.md\n")],
        "two",
    );
    let before = refs(repo);
    for apply in [false, true] {
        let code = run(
            repo,
            &move_after(&[&two], &base, &base, apply),
            None,
            Some(&Index),
        )
        .expect("ran");
        assert_eq!(code, ExitCode::from(1));
        assert_eq!(refs(repo), before);
    }
    let _ = one;
}

/// The claim (C12): a dirty tree is refused, an untracked file included, exit 1 in the plan and
/// with `--apply`, no ref moved. Mutation checked, in `run` of `path@history@src/replay.rs`:
/// `refusals.extend(dirty_refusal(&dirty));` removed; caught.
#[test]
fn a_dirty_tree_untracked_files_included_is_refused() {
    let scratch = repository("dirty");
    let repo = scratch.path();
    let base = commit(repo, &[("a.md", "a\n")], "base");
    let one = commit(repo, &[("b.md", "b\n")], "one");
    let two = commit(repo, &[("c.md", "c\n")], "two");
    std::fs::write(repo.join("untracked.md"), "u\n").expect("a file");
    let before = refs(repo);
    for apply in [false, true] {
        let code = run(repo, &move_after(&[&two], &base, &base, apply), None, None).expect("ran");
        assert_eq!(code, ExitCode::from(1));
        assert_eq!(refs(repo), before);
    }
    assert!(repo.join("untracked.md").exists());
    let _ = one;
}

/// The claim (C7, C17): `--fixups` folds each `fixup!`, `amend!` and `squash!` commit into its
/// target: the tree at HEAD unchanged, the branch the folded commits fewer, each commit that is no
/// target keeping its message, and each target taking the message of the mapping table, its `#`
/// lines kept.
#[test]
fn the_fixups_fold_into_their_targets_with_the_tree_at_head_unchanged() {
    let scratch = repository("fixups");
    let repo = scratch.path();
    let base = commit(repo, &[("a.md", "a\n")], "base");
    commit(repo, &[("b.md", "b\n")], "Add b");
    commit(repo, &[("c.md", "c\n")], "Add c");
    commit(repo, &[("b.md", "b fixed\n")], "fixup! Add b");
    commit(
        repo,
        &[("c.md", "c amended\n")],
        "amend! Add c\n\nAdd c, amended\n\n# kept",
    );
    let tree = git_in(repo, &["rev-parse", "HEAD^{tree}"]);
    let code = run(repo, &fixups(&base, true), None, None).expect("ran");
    assert_eq!(code, ExitCode::SUCCESS);
    assert_eq!(git_in(repo, &["rev-parse", "HEAD^{tree}"]), tree);
    assert_eq!(subjects(repo, base.as_str()), ["Add b", "Add c, amended"]);
    assert_eq!(
        git_in(repo, &["log", "-1", "--format=%B", "HEAD"]),
        "Add c, amended\n\n# kept"
    );
    assert_eq!(git_in(repo, &["show", "HEAD~1:b.md"]), "b fixed");
}

/// The claim (C14): a commit the rewrite would empty is refused, naming it: a target whose fixup
/// undoes its change, and with `--onto` a commit whose change the new base holds. Mutation
/// checked, in `replay` of `path@history@src/replay.rs`: `if step.closes && tree ==
/// step.parent_tree {` made `if false {`; caught.
#[test]
fn a_commit_the_rewrite_would_empty_is_refused() {
    let scratch = repository("empties");
    let repo = scratch.path();
    let base = commit(repo, &[("a.md", "a\n")], "base");
    commit(repo, &[("b.md", "b\n")], "Add b");
    commit(repo, &[("c.md", "c\n")], "Add c");
    std::fs::remove_file(repo.join("b.md")).expect("removed");
    commit(repo, &[], "fixup! Add b");
    let before = refs(repo);
    let code = run(repo, &fixups(&base, true), None, None).expect("ran");
    assert_eq!(code, ExitCode::from(1));
    assert_eq!(refs(repo), before);

    let scratch = repository("empties-onto");
    let repo = scratch.path();
    let base = commit(repo, &[("a.md", "a\n")], "base");
    git_in(repo, &["branch", "upstream"]);
    commit(repo, &[("b.md", "b\n")], "Add b");
    git_in(repo, &["checkout", "-q", "upstream"]);
    commit(repo, &[("b.md", "b\n")], "Add b upstream");
    git_in(repo, &["checkout", "-q", "main"]);
    let before = refs(repo);
    let command = Command::MoveCommits(MoveCommitsArgs {
        commits: Vec::new(),
        destination: Destination::Onto("upstream".to_string()),
        base: Some(base.as_str().to_string()),
        apply: true,
    });
    let code = run(repo, &command, None, None).expect("ran");
    assert_eq!(code, ExitCode::from(1));
    assert_eq!(refs(repo), before);
}

/// The claim (D7): the commits named gather at the anchor, oldest by default, newest on asking,
/// with their messages joined oldest first; the tree at HEAD unchanged.
#[test]
fn the_commits_named_gather_at_the_anchor_with_their_messages_joined() {
    for (anchor, expected) in [
        (Anchor::Oldest, ["one\n\nthree", "two"]),
        (Anchor::Newest, ["two", "one\n\nthree"]),
    ] {
        let scratch = repository("gather");
        let repo = scratch.path();
        let base = commit(repo, &[("a.md", "a\n")], "base");
        let one = commit(repo, &[("x.md", "1\n")], "one");
        commit(repo, &[("b.md", "b\n")], "two");
        let three = commit(repo, &[("x.md", "3\n")], "three");
        let tree = git_in(repo, &["rev-parse", "HEAD^{tree}"]);
        let command = Command::SquashScattered(SquashScatteredArgs {
            selection: Selection::Named {
                commits: vec![one.as_str().to_string(), three.as_str().to_string()],
                anchor,
                message: GatherMessage::Joined,
            },
            base: Some(base.as_str().to_string()),
            apply: true,
        });
        let code = run(repo, &command, None, None).expect("ran");
        assert_eq!(code, ExitCode::SUCCESS);
        assert_eq!(git_in(repo, &["rev-parse", "HEAD^{tree}"]), tree);
        let messages: Vec<String> = git_in(
            repo,
            &[
                "log",
                "--reverse",
                "--format=%B%x00",
                &format!("{base}..HEAD"),
            ],
        )
        .split('\0')
        .map(|m| m.trim().to_string())
        .filter(|m| !m.is_empty())
        .collect();
        assert_eq!(messages, expected);
    }
}
