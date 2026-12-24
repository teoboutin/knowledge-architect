//! The merge replay of `move-commits` and `squash-scattered`, driven through `run` over scratch
//! repositories, with no hook and with a hook of the test's own that writes `index.md` from the
//! names of the other files at the top, a generated file that is a function of the rest of the
//! tree, as `design@check@generated-files-are-pure` requires of a project's.

use knowledge_architect_git::{self as git, ObjectId, TreeChange};
use knowledge_architect_history::{
    run, Anchor, Command, Destination, FixError, GatherMessage, MoveCommitsArgs, Regenerated,
    Selection, SquashScatteredArgs, TreeFixer,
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
    fn regenerate(&self, root: &Path, commit: &ObjectId) -> Result<Regenerated, FixError> {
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
        let tree = git::write_tree(
            root,
            Some(&tree),
            &[TreeChange::Put {
                path: b"index.md".to_vec(),
                mode: "100644".to_string(),
                id: blob,
            }],
        )
        .map_err(failed)?;
        Ok(Regenerated {
            tree,
            generated: vec![b"index.md".to_vec()],
        })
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

/// A tool wrote a tracked file again with the same bytes, as restoring a mutated file does. The
/// rewrite once moved the branch and then failed to update that file.
#[test]
fn a_file_written_again_with_the_same_bytes_does_not_stop_the_update() {
    let scratch = repository("same-bytes");
    let repo = scratch.path();
    let base = commit(repo, &[("a.md", "a\n")], "base");
    git_in(repo, &["branch", "upstream"]);
    commit(repo, &[("b.md", "b\n")], "one");
    git_in(repo, &["checkout", "-q", "upstream"]);
    commit(repo, &[("a.md", "moved\n")], "upstream moved");
    git_in(repo, &["checkout", "-q", "main"]);
    // Another time than the index recorded, whatever the clock's resolution.
    let file = std::fs::File::options()
        .write(true)
        .open(repo.join("a.md"))
        .expect("the file");
    file.set_modified(std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1))
        .expect("another time");
    drop(file);
    let command = Command::MoveCommits(MoveCommitsArgs {
        commits: Vec::new(),
        destination: Destination::Onto("upstream".to_string()),
        base: Some(base.as_str().to_string()),
        apply: true,
    });
    let code = run(repo, &command, None, None).expect("ran");
    assert_eq!(code, ExitCode::SUCCESS);
    assert_eq!(
        std::fs::read_to_string(repo.join("a.md")).expect("a"),
        "moved\n"
    );
    assert_eq!(git_in(repo, &["status", "--porcelain=v2"]), "");
}

/// The claim (C3, C6): a conflict on a path the hook does not regenerate, and with no hook a
/// conflict in `index.md`, stops the run: exit 1 in the plan and with `--apply`, no ref moved, the
/// working tree untouched. A regression guard of the outcome, not of which refusal gives it: in
/// `path@history@src/replay.rs`, `.filter(|p| !generated.contains(p))` made `.filter(|_| false)`
/// in `unresolved`, and `else if !conflicted.is_empty()` made `else if false` in `replay`, each
/// survive here, since the verification then refuses the tree the merge left, and `run` prints the
/// reason to the process's stdout, which this test does not read. The first is caught by the
/// message `path@testing@tests/history_replay.rs` reads through the binary; the second by the message
/// `path@testing@tests/history.rs` reads through the binary in a repository with no manifest, where
/// it runs with no hook.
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
/// `path@history@src/replay.rs`: `.filter(|p| !generated.contains(p))` made `.filter(|_| true)`,
/// which stops at every conflict; caught.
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

/// Main moves the files of a directory to two places, and a commit of the branch adds a file to it.
/// Git reports a conflict and names no path for it, and `git rebase` stops. We once took that for a
/// clean merge. The generated file conflicts too, and settling it does not settle the other.
#[test]
fn a_file_added_to_a_directory_that_main_split_stops_the_run() {
    for index in ["\n", "a\nb\n"] {
        let scratch = repository("split");
        let repo = scratch.path();
        let files: Vec<(String, String)> = (0..4)
            .map(|i| (format!("d/f{i}"), format!("{i}\n").repeat(40)))
            .collect();
        let files: Vec<(&str, &str)> = files.iter().map(|(p, t)| (&**p, &**t)).collect();
        commit(repo, &files, "files");
        let base = commit(repo, &[("index.md", "\n")], "base");
        commit(repo, &[("d/added", "new\n"), ("index.md", "d\n")], "one");
        git_in(repo, &["checkout", "-q", "-b", "upstream", base.as_str()]);
        for dir in ["a", "b"] {
            std::fs::create_dir(repo.join(dir)).expect("a directory");
        }
        git_in(repo, &["mv", "d/f0", "d/f1", "a/"]);
        git_in(repo, &["mv", "d/f2", "d/f3", "b/"]);
        commit(repo, &[("index.md", index)], "split");
        git_in(repo, &["checkout", "-q", "main"]);
        let before = refs(repo);
        for apply in [false, true] {
            let command = Command::MoveCommits(MoveCommitsArgs {
                commits: Vec::new(),
                destination: Destination::Onto("upstream".to_string()),
                base: Some(base.as_str().to_string()),
                apply,
            });
            let code = run(repo, &command, None, Some(&Index)).expect("ran");
            assert_eq!(code, ExitCode::from(1));
            assert_eq!(refs(repo), before);
        }
    }
}

/// Two fixups of one commit, with another commit between them and their target. The first conflicts
/// in the generated file alone, so the hook has to run inside the fold as well.
#[test]
fn a_fold_settles_a_generated_file_at_a_step_inside_it() {
    let scratch = repository("inside");
    let repo = scratch.path();
    let base = commit(repo, &[("index.md", "\n")], "base");
    let mut index = String::new();
    for (name, subject) in [
        ("b.md", "one"),
        ("c.md", "two"),
        ("d.md", "fixup! one"),
        ("e.md", "fixup! one"),
    ] {
        index += &format!("{name}\n");
        commit(repo, &[(name, "x\n"), ("index.md", &index)], subject);
    }
    let code = run(repo, &fixups(&base, true), None, Some(&Index)).expect("ran");
    assert_eq!(code, ExitCode::SUCCESS);
    assert_eq!(subjects(repo, base.as_str()), ["one", "two"]);
    assert_eq!(
        git_in(repo, &["show", "HEAD~1:index.md"]),
        "b.md\nd.md\ne.md"
    );
}

/// Folding a repair into the commit that needed it is an ordinary use, and the generator cannot
/// read the commit before the repair joins it. It is asked for the folded commit alone, whether the
/// repair comes next or the fold has further steps after it.
#[test]
fn a_fixup_repairs_a_commit_the_hook_cannot_read() {
    let scratch = repository("repair");
    let repo = scratch.path();
    let base = commit(repo, &[("index.md", "\n")], "base");
    commit(repo, &[("refuse.md", "x\n"), ("b.md", "b\n")], "one");
    git_in(repo, &["rm", "-q", "refuse.md"]);
    commit(repo, &[("index.md", "b.md\n")], "fixup! one");
    commit(
        repo,
        &[("c.md", "c\n"), ("index.md", "b.md\nc.md\n")],
        "fixup! one",
    );
    let code = run(repo, &fixups(&base, true), None, Some(&Index)).expect("ran");
    assert_eq!(code, ExitCode::SUCCESS);
    assert_eq!(subjects(repo, base.as_str()), ["one"]);
    assert_eq!(git_in(repo, &["show", "HEAD:index.md"]), "b.md\nc.md");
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

/// The claim (C11, `design@knowledge-architect@a-tool-s-writes-lose-nothing-the-project-wrote`): where the new tip
/// tracks a path at which the working tree holds an ignored file, which the clean-tree check does
/// not see, the run is refused, exit 1 in the plan and with `--apply`, no ref moved and the file
/// kept. Mutation checked, in `run` of `path@history@src/replay.rs`: `if !lost.is_empty() {` made
/// `if false {`; caught.
#[test]
fn an_ignored_file_the_new_tip_would_overwrite_is_refused() {
    let scratch = repository("ignored");
    let repo = scratch.path();
    let base = commit(repo, &[("a.md", "a\n")], "base");
    git_in(repo, &["branch", "upstream"]);
    commit(repo, &[("b.md", "b\n")], "one");
    git_in(repo, &["checkout", "-q", "upstream"]);
    commit(
        repo,
        &[("local.md", "tracked\n")],
        "upstream tracks local.md",
    );
    git_in(repo, &["checkout", "-q", "main"]);
    std::fs::write(repo.join(".git").join("info").join("exclude"), "local.md\n").expect("excludes");
    std::fs::write(repo.join("local.md"), "mine\n").expect("an ignored file");
    let before = refs(repo);
    for apply in [false, true] {
        let command = Command::MoveCommits(MoveCommitsArgs {
            commits: Vec::new(),
            destination: Destination::Onto("upstream".to_string()),
            base: Some(base.as_str().to_string()),
            apply,
        });
        let code = run(repo, &command, None, None).expect("ran");
        assert_eq!(code, ExitCode::from(1));
        assert_eq!(refs(repo), before);
    }
    assert_eq!(
        std::fs::read_to_string(repo.join("local.md")).expect("kept"),
        "mine\n"
    );
}

/// The claim (C7, C17): `--fixups` folds each `fixup!`, `amend!` and `squash!` commit into its
/// target: the tree at HEAD unchanged, the branch the folded commits fewer, each commit that is no
/// target keeping its message, and each target taking the message of the mapping table, its `#`
/// lines kept. Mutation checked, in `fixups_rewrite` of `path@history@src/squash_scattered.rs`:
/// the folds `fixups` answers dropped for an empty list; caught.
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

/// With no commit to fold, `--fixups` exits 0 and moves no ref, in a plan as with `--apply`, even
/// where a rewrite would refuse the working tree. See `design@cli@exit-code-ladder`. A fixup without
/// a target is still refused, so a script does not take it for a clean branch.
#[test]
fn fixups_with_nothing_to_fold_succeed_and_move_nothing() {
    let scratch = repository("no-fixups");
    let repo = scratch.path();
    let base = commit(repo, &[("a.md", "a\n")], "base");
    commit(repo, &[("b.md", "b\n")], "Add b");
    std::fs::write(repo.join("b.md"), "an edit\n").expect("a dirty tree");
    let before = refs(repo);
    for apply in [false, true] {
        let code = run(repo, &fixups(&base, apply), None, None).expect("ran");
        assert_eq!(code, ExitCode::SUCCESS, "apply {apply}");
    }
    assert_eq!(refs(repo), before);
    assert_eq!(
        std::fs::read_to_string(repo.join("b.md")).expect("kept"),
        "an edit\n"
    );

    commit(repo, &[], "fixup! Add something else");
    let code = run(repo, &fixups(&base, false), None, None).expect("ran");
    assert_eq!(code, ExitCode::from(1));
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
/// with their messages joined oldest first; the tree at HEAD unchanged. Mutation checked, in
/// `named_rewrite` of `path@history@src/squash_scattered.rs`: `Anchor::Newest => Resolved::Newest,`
/// made `Anchor::Newest => Resolved::Oldest,`; caught.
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

/// The messages of `<base>..HEAD`, oldest first, each trimmed.
fn messages(repo: &Path, base: &ObjectId) -> Vec<String> {
    git_in(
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
    .collect()
}

/// A gather of `named` at `anchor` with `message`, applied.
fn gather(base: &ObjectId, named: &[&ObjectId], anchor: Anchor, message: GatherMessage) -> Command {
    Command::SquashScattered(SquashScatteredArgs {
        selection: Selection::Named {
            commits: named.iter().map(|c| c.as_str().to_string()).collect(),
            anchor,
            message,
        },
        base: Some(base.as_str().to_string()),
        apply: true,
    })
}

/// The claim (C14): a commit that changed no file before the rewrite stays as it is, and a gather
/// whose every commit together changes nothing is refused, whatever the anchor, even one that was
/// empty. Mutations checked, in `replay` and `was_empty` of `path@history@src/replay.rs`:
/// `!was_empty(&named, rewrite, &objects, &trees)` made `true`, which refuses the empty commit
/// moved; `std::iter::once(named).chain(fixups).all(` made `std::iter::once(named).all(`, which
/// writes the gather at the empty anchor.
#[test]
fn an_empty_commit_stays_and_a_gather_that_changes_nothing_is_refused() {
    let scratch = repository("empty-stays");
    let repo = scratch.path();
    let base = commit(repo, &[("a.md", "a\n")], "base");
    let added = commit(repo, &[("x.md", "x\n")], "Add x");
    std::fs::remove_file(repo.join("x.md")).expect("removed");
    let reverted = commit(repo, &[], "Revert x");
    let empty = commit(repo, &[], "Empty");
    let before = refs(repo);
    let code = run(
        repo,
        &gather(
            &base,
            &[&added, &reverted, &empty],
            Anchor::Commit(empty.as_str().to_string()),
            GatherMessage::Joined,
        ),
        None,
        None,
    )
    .expect("ran");
    assert_eq!(code, ExitCode::from(1));
    assert_eq!(refs(repo), before);

    let code = run(repo, &move_after(&[&empty], &base, &base, true), None, None).expect("ran");
    assert_eq!(code, ExitCode::SUCCESS);
    assert_eq!(
        subjects(repo, base.as_str()),
        ["Empty", "Add x", "Revert x"]
    );
}

/// The claim (C14): a fold is judged empty once, by its closing step, so a fixup that undoes its
/// target's change before another fixup changes it again is folded. Mutation checked, in `replay`
/// of `path@history@src/replay.rs`: `step.closes && tree == step.parent_tree` made
/// `tree == step.parent_tree`, which refuses it.
#[test]
fn a_fixup_that_undoes_its_target_before_another_changes_it_is_folded() {
    let scratch = repository("undo-then-change");
    let repo = scratch.path();
    let base = commit(repo, &[("a.md", "a\n")], "base");
    commit(repo, &[("t.md", "1\n")], "T");
    std::fs::remove_file(repo.join("t.md")).expect("removed");
    commit(repo, &[], "fixup! T");
    commit(repo, &[("t.md", "2\n")], "fixup! T");
    let code = run(repo, &fixups(&base, true), None, None).expect("ran");
    assert_eq!(code, ExitCode::SUCCESS);
    assert_eq!(subjects(repo, base.as_str()), ["T"]);
}

/// The claim (D7): a gather at a named anchor sits where that commit sat, `--keep-anchor-message`
/// keeps its message, and `--message-file` gives the gathered commit the file's bytes. Mutations
/// checked, in `named_rewrite` of `path@history@src/squash_scattered.rs`: the anchor named made the
/// oldest, the anchor's message made the oldest's, and the file's bytes made the joined messages;
/// each caught.
#[test]
fn a_gather_takes_the_anchor_named_and_the_message_asked() {
    let setup = |tag: &str| {
        let scratch = repository(tag);
        let repo = scratch.path();
        let base = commit(repo, &[("a.md", "a\n")], "base");
        let one = commit(repo, &[("x.md", "1\n")], "one");
        commit(repo, &[("b.md", "b\n")], "two");
        let three = commit(repo, &[("x.md", "3\n")], "three");
        (scratch, base, one, three)
    };
    let (scratch, base, one, three) = setup("gather-keep");
    let repo = scratch.path();
    let command = gather(
        &base,
        &[&one, &three],
        Anchor::Commit(three.as_str().to_string()),
        GatherMessage::KeepAnchor,
    );
    assert_eq!(
        run(repo, &command, None, None).expect("ran"),
        ExitCode::SUCCESS
    );
    assert_eq!(messages(repo, &base), ["two", "three"]);

    let (scratch, base, one, three) = setup("gather-file");
    let repo = scratch.path();
    let file = repo.join(".git").join("gathered-message");
    std::fs::write(&file, "gathered\n\nfrom a file\n").expect("a file");
    let command = gather(
        &base,
        &[&one, &three],
        Anchor::Oldest,
        GatherMessage::File(file),
    );
    assert_eq!(
        run(repo, &command, None, None).expect("ran"),
        ExitCode::SUCCESS
    );
    assert_eq!(messages(repo, &base), ["gathered\n\nfrom a file", "two"]);
}

/// The claim, `design@history@messages-in-another-encoding`: through `run`, with
/// `--apply`, a gather that would join UTF-8 text under an anchor's ISO-8859-1 header, a message
/// file for that anchor, a message file that is not UTF-8, and a `squash!` of UTF-8 text into that
/// target are each refused, exit 1, no ref moved; two commits that both declare ISO-8859-1 are
/// gathered, their bytes and the header kept. Mutation checked, in `Encoding::of` of
/// `path@history@src/encoding.rs`: `match object.header("encoding") {` made
/// `match None::<Vec<u8>> {`; caught.
#[test]
fn no_fold_writes_text_its_header_misreads() {
    let scratch = repository("encodings");
    let repo = scratch.path();
    let base = commit(repo, &[("a.md", "a\n")], "base");
    // A commit of ISO-8859-1 text under its header, adding `path`.
    let latin = |path: &str, message: &[u8]| {
        std::fs::write(repo.join(path), "x\n").expect("a file");
        git_in(repo, &["add", "-A"]);
        let file = repo.join(".git").join("latin-message");
        std::fs::write(&file, message).expect("a message");
        let file = file.to_str().expect("a UTF-8 path");
        let encoding = "i18n.commitEncoding=ISO-8859-1";
        git_in(repo, &["-c", encoding, "commit", "-q", "-F", file]);
        head(repo)
    };
    let one = latin("b.md", b"caf\xe9\n");
    let two = latin("c.md", b"th\xe9\n");
    let three = commit(repo, &[("d.md", "d\n")], "na\u{ef}ve");
    let file = |name: &str, bytes: &[u8]| {
        let file = repo.join(".git").join(name);
        std::fs::write(&file, bytes).expect("a message file");
        GatherMessage::File(file)
    };
    let before = refs(repo);
    for (named, message) in [
        ([&one, &three], GatherMessage::Joined),
        ([&one, &three], file("plain", b"plain\n")),
        ([&three, &one], file("invalid", b"caf\xe9\n")),
    ] {
        let anchor = Anchor::Commit(named[0].as_str().to_string());
        let code = run(repo, &gather(&base, &named, anchor, message), None, None).expect("ran");
        assert_eq!(code, ExitCode::from(1));
        assert_eq!(refs(repo), before);
    }

    let command = gather(&base, &[&one, &two], Anchor::Oldest, GatherMessage::Joined);
    let code = run(repo, &command, None, None).expect("ran");
    assert_eq!(code, ExitCode::SUCCESS);
    let gathered = ObjectId::from_hex(&git_in(repo, &["rev-parse", "HEAD~1"])).expect("an id");
    let object = git::read_commit_object(repo, &gathered).expect("read");
    assert_eq!(object.message(), b"caf\xe9\n\nth\xe9\n");
    assert_eq!(object.header("encoding"), Some(b"ISO-8859-1".to_vec()));

    latin("e.md", b"T\n");
    commit(repo, &[("f.md", "f\n")], "squash! T\n\nth\u{e9}");
    let before = refs(repo);
    let code = run(repo, &fixups(&base, true), None, None).expect("ran");
    assert_eq!(code, ExitCode::from(1));
    assert_eq!(refs(repo), before);
}

/// The claims: `move-commits` with the commits already in place, by `--onto` or `--after`, exits 0
/// and moves no ref, in a plan as with `--apply`, even where a rewrite would refuse the working tree,
/// per `design@cli@exit-code-ladder`; and an `amend!` commit that leaves its target an empty message
/// is refused. Mutation checked: in `fixups_rewrite` of `path@history@src/squash_scattered.rs`,
/// `if fold.message.iter().all(u8::is_ascii_whitespace) {` made `if false {`; each caught.
#[test]
fn a_move_in_place_does_nothing_and_an_empty_amend_is_refused() {
    let scratch = repository("onto-own-base");
    let repo = scratch.path();
    let base = commit(repo, &[("a.md", "a\n")], "base");
    let added = commit(repo, &[("b.md", "b\n")], "Add b");
    std::fs::write(repo.join("b.md"), "an edit\n").expect("a dirty tree");
    let before = refs(repo);
    for apply in [false, true] {
        for (commits, destination) in [
            (vec![], Destination::Onto(base.as_str().to_string())),
            (
                vec![added.as_str().to_string()],
                Destination::After(base.as_str().to_string()),
            ),
        ] {
            let command = Command::MoveCommits(MoveCommitsArgs {
                commits,
                destination,
                base: Some(base.as_str().to_string()),
                apply,
            });
            let code = run(repo, &command, None, None).expect("ran");
            assert_eq!(code, ExitCode::SUCCESS);
        }
    }
    assert_eq!(refs(repo), before);

    // Cases that only look in place are refused, or a script would carry on with a wrong branch:
    // a commit moved after itself, HEAD detached as in the middle of a rebase, and two commits that
    // a merge brings side by side.
    git_in(repo, &["checkout", "-q", "--", "b.md"]);
    let refused = |commits: Vec<&str>, destination: Destination| {
        let command = Command::MoveCommits(MoveCommitsArgs {
            commits: commits.into_iter().map(str::to_string).collect(),
            destination,
            base: Some(base.as_str().to_string()),
            apply: false,
        });
        let code = run(repo, &command, None, None).expect("ran");
        assert_eq!(code, ExitCode::from(1));
    };
    let after = |id: &ObjectId| Destination::After(id.as_str().to_string());
    refused(vec![added.as_str()], after(&added));
    git_in(repo, &["checkout", "-q", "--detach"]);
    refused(vec![], Destination::Onto(base.as_str().to_string()));
    git_in(repo, &["checkout", "-q", "-B", "side", base.as_str()]);
    let side = commit(repo, &[("c.md", "c\n")], "Add c");
    git_in(
        repo,
        &["merge", "-q", "--no-ff", "-m", "Merge b", added.as_str()],
    );
    let listed = git_in(
        repo,
        &["rev-list", "--topo-order", "--reverse", "HEAD~1..HEAD"],
    );
    assert!(listed.contains(added.as_str()), "{listed}");
    refused(vec![added.as_str()], after(&side));
    refused(vec![side.as_str()], after(&added));

    let scratch = repository("empty-amend");
    let repo = scratch.path();
    let base = commit(repo, &[("a.md", "a\n")], "base");
    commit(repo, &[("t.md", "t\n")], "T");
    commit(repo, &[("u.md", "u\n")], "amend! T");
    let before = refs(repo);
    assert_eq!(
        run(repo, &fixups(&base, true), None, None).expect("ran"),
        ExitCode::from(1)
    );
    assert_eq!(refs(repo), before);
}

/// The claim (C14): a commit that undoes an earlier one is no commit the rewrite empties, whether
/// the commit it undoes is kept as it was or written again: the step after either compares its tree
/// with the new tip's. Mutations checked, in `path@git@src/rewrite.rs`: in `Replay::step`, the line
/// `self.tip_tree = change.object.tree();` of a commit kept removed; in `Replay::write`, the line
/// `self.tip_tree = tree.clone();` removed; each caught, a false refusal.
#[test]
fn a_commit_that_undoes_another_is_no_commit_the_rewrite_empties() {
    let scratch = repository("revert-moved");
    let repo = scratch.path();
    let base = commit(repo, &[("a.md", "a\n")], "base");
    let added = commit(repo, &[("x.md", "x\n")], "Add x");
    commit(repo, &[("y.md", "y\n")], "Add y");
    std::fs::remove_file(repo.join("x.md")).expect("removed");
    let reverted = commit(repo, &[], "Revert x");
    let code = run(
        repo,
        &move_after(&[&reverted], &added, &base, true),
        None,
        None,
    )
    .expect("ran");
    assert_eq!(code, ExitCode::SUCCESS);
    assert_eq!(
        subjects(repo, base.as_str()),
        ["Add x", "Revert x", "Add y"]
    );

    let scratch = repository("revert-onto");
    let repo = scratch.path();
    let base = commit(repo, &[("a.md", "a\n")], "base");
    git_in(repo, &["branch", "upstream"]);
    commit(repo, &[("x.md", "x\n")], "Add x");
    std::fs::remove_file(repo.join("x.md")).expect("removed");
    commit(repo, &[], "Revert x");
    git_in(repo, &["checkout", "-q", "upstream"]);
    commit(repo, &[("u.md", "u\n")], "Add u upstream");
    git_in(repo, &["checkout", "-q", "main"]);
    let command = Command::MoveCommits(MoveCommitsArgs {
        commits: Vec::new(),
        destination: Destination::Onto("upstream".to_string()),
        base: Some(base.as_str().to_string()),
        apply: true,
    });
    assert_eq!(
        run(repo, &command, None, None).expect("ran"),
        ExitCode::SUCCESS
    );
}

/// The claim: a gather that names a commit twice, under two revisions, and one whose anchor
/// is none of the commits named, is refused before any write, an error the binary prints before it
/// exits 2, no ref moved. Mutations checked, in `named_rewrite` of
/// `path@history@src/squash_scattered.rs`: `if named.contains(&id) {` made `if false {`;
/// `if !named.contains(&id) {` made `if false {`; each caught.
#[test]
fn a_gather_naming_a_commit_twice_or_an_anchor_outside_is_refused() {
    let scratch = repository("gather-refused");
    let repo = scratch.path();
    let base = commit(repo, &[("a.md", "a\n")], "base");
    let one = commit(repo, &[("b.md", "b\n")], "one");
    let two = commit(repo, &[("c.md", "c\n")], "two");
    let three = commit(repo, &[("d.md", "d\n")], "three");
    let before = refs(repo);
    let twice = Command::SquashScattered(SquashScatteredArgs {
        selection: Selection::Named {
            commits: vec![one.as_str().to_string(), "HEAD~2".to_string()],
            anchor: Anchor::Oldest,
            message: GatherMessage::Joined,
        },
        base: Some(base.as_str().to_string()),
        apply: true,
    });
    let error = run(repo, &twice, None, None).expect_err("refused");
    assert!(error.contains("is named twice"), "{error}");
    let outside = gather(
        &base,
        &[&one, &two],
        Anchor::Commit(three.as_str().to_string()),
        GatherMessage::Joined,
    );
    let error = run(repo, &outside, None, None).expect_err("refused");
    assert!(error.contains("is not one of the commits named"), "{error}");
    assert_eq!(refs(repo), before);
}
