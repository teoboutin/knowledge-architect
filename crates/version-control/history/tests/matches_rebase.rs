//! The merge replay against a scripted `git rebase -i` with the same todo, over the four histories
//! of the reference's `squash-scattered` tests, rebuilt here from their description, and a fifth
//! of its own, `chained`, a gather of a change that builds on an older one of the group: `scattered`,
//! commits that do not interact; `contested`, commits that edit one file in turn; `reverted`, a
//! commit undone by the next; `crossed`, a gather that moves content across a third commit.
//!
//! This is the acceptance criterion `loop-matches-rebase` of the history milestone: each move or
//! gather either succeeds under both, with the same tree at every commit, or stops under both, the
//! rebase on a conflict or on a commit it empties, the replay with a refusal, but one case that
//! departs by design, which the test's own doc names.

use knowledge_architect_git::{self as git, Fold, Merged, ObjectId};
use knowledge_architect_history::{
    run, Anchor, Command, Destination, GatherMessage, MoveCommitsArgs, Selection,
    SquashScatteredArgs,
};
use std::path::Path;
use std::process::ExitCode;

/// A repository on `feature`, cut from `base`, its identity, signing, hooks and line endings
/// pinned, removed when dropped.
fn repository(tag: &str) -> tempfile::TempDir {
    let scratch = tempfile::TempDir::with_prefix(format!("klarch-history-rebase-{tag}-"))
        .expect("a scratch directory");
    let repo = scratch.path();
    let hooks = repo.join(".git").join("no-hooks");
    let hooks = hooks.to_str().expect("a UTF-8 path").to_string();
    for args in [
        vec!["init", "-q", "-b", "feature"],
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

fn git_in(repo: &Path, args: &[&str]) -> String {
    let out = git::git(repo).args(args).output().expect("git runs");
    String::from_utf8_lossy(&out).trim().to_string()
}

/// Write each file, commit every change with `message`, and give the commit.
fn commit(repo: &Path, files: &[(&str, &str)], message: &str) -> ObjectId {
    for (path, text) in files {
        let path = repo.join(path);
        std::fs::create_dir_all(path.parent().expect("a parent")).expect("a directory");
        std::fs::write(path, text).expect("a file");
    }
    git::git(repo).args(["add", "-A"]).output().expect("staged");
    git::git(repo)
        .args(["commit", "-q", "-m", message])
        .output()
        .expect("a commit");
    ObjectId::from_hex(&git_in(repo, &["rev-parse", "HEAD"])).expect("an id")
}

/// A history: its base commit, tagged `base`, then its commits on `feature`, oldest first.
fn history(
    repo: &Path,
    base: &[(&str, &str)],
    commits: &[(&[(&str, &str)], &str)],
) -> Vec<ObjectId> {
    commit(repo, base, "base");
    git_in(repo, &["tag", "base"]);
    commits
        .iter()
        .map(|(files, message)| commit(repo, files, message))
        .collect()
}

/// The trees of `base..<tip>`, oldest first.
fn trees(repo: &Path, tip: &str) -> Vec<String> {
    git_in(
        repo,
        &["log", "--reverse", "--format=%T", &format!("base..{tip}")],
    )
    .lines()
    .map(str::to_string)
    .collect()
}

/// What one side gave: the trees of its new range, or that it stopped.
#[derive(Debug, PartialEq, Eq)]
enum Outcome {
    Trees(Vec<String>),
    Stopped,
}

/// The scripted rebase of `feature` onto `base` with `todo`, on a branch of its own, `scripted`,
/// which stops on a conflict and on a commit it empties; `feature` is checked out again after.
fn rebased(repo: &Path, todo: &str) -> Outcome {
    git_in(repo, &["checkout", "-q", "-B", "scripted", "feature"]);
    let file = repo.join(".git").join("klarch-todo");
    std::fs::write(&file, todo).expect("the todo");
    let editor = format!("cp '{}'", file.display());
    let ran = git::git(repo)
        .args(["-c", &format!("sequence.editor={editor}")])
        // `ask`, which git 2.43.0 accepts and 2.53.0 reads as `stop` with a deprecation warning on
        // stderr; 2.43.0 refuses `stop`, measured on both.
        .args(["rebase", "-q", "-i", "--empty=ask", "base"])
        .output();
    let outcome = if ran.is_ok() {
        Outcome::Trees(trees(repo, "scripted"))
    } else {
        git::git(repo)
            .args(["rebase", "--abort"])
            .output()
            .expect("the rebase aborted");
        Outcome::Stopped
    };
    git_in(repo, &["checkout", "-q", "feature"]);
    outcome
}

/// The replay of `command`, with `--apply`, over `feature`.
fn replayed(repo: &Path, command: &Command) -> Outcome {
    match run(repo, command, Some("base"), None).expect("the run answers") {
        code if code == ExitCode::SUCCESS => Outcome::Trees(trees(repo, "feature")),
        code => {
            assert_eq!(code, ExitCode::from(1), "a refusal");
            Outcome::Stopped
        }
    }
}

fn gather(commits: &[&ObjectId], anchor: Anchor) -> Command {
    Command::SquashScattered(SquashScatteredArgs {
        selection: Selection::Named {
            commits: commits.iter().map(|c| c.to_string()).collect(),
            anchor,
            message: GatherMessage::Joined,
        },
        base: None,
        apply: true,
    })
}

fn moved(commits: &[&ObjectId], after: &str) -> Command {
    Command::MoveCommits(MoveCommitsArgs {
        commits: commits.iter().map(|c| c.to_string()).collect(),
        destination: Destination::After(after.to_string()),
        base: None,
        apply: true,
    })
}

/// The todo of `lines`, each `pick` or `fixup` with a commit.
fn todo(lines: &[(&str, &ObjectId)]) -> String {
    lines
        .iter()
        .map(|(verb, c)| format!("{verb} {c}\n"))
        .collect()
}

/// What a case must give.
enum Expect {
    /// Both give the same trees.
    Same,
    /// Both stop.
    Stops,
    /// The rebase completes with another tree at HEAD, which the replay's verification refuses,
    /// since a gather keeps the tree at HEAD: the plan run and `--apply` must each refuse, and the loop the gather runs, the fold of `git` with the target and the fixups given
    /// by their indices in the history, must give the rebase's trees.
    HeadTreeChanged { target: usize, fixups: Vec<usize> },
}

/// The trees of the fold of `git` over `commits` onto `base`, `fold` applied, or a stop at its
/// first conflict.
fn folded(repo: &Path, commits: &[ObjectId], fold: Fold) -> Outcome {
    let onto = ObjectId::from_hex(&git_in(repo, &["rev-parse", "base"])).expect("an id");
    let mut replay = git::fold(repo, &onto, commits, &[fold]).expect("a fold");
    while let Some(step) = replay.step() {
        match step.expect("a step").merged {
            Merged::Clean(tree) => {
                replay.write(&tree).expect("a commit");
            }
            Merged::Conflicted { .. } => return Outcome::Stopped,
        }
    }
    Outcome::Trees(trees(repo, replay.finish().head.as_str()))
}

/// Run one case over a fresh copy of a history, built by `build`: the scripted rebase first, on
/// its own branch, then the replay, which must give what `expect` says.
fn case(
    tag: &str,
    build: impl Fn(&Path) -> Vec<ObjectId>,
    plan: impl Fn(&[ObjectId]) -> (String, Command),
    expect: Expect,
) {
    let scratch = repository(tag);
    let repo = scratch.path();
    let commits = build(repo);
    let (todo, command) = plan(&commits);
    let scripted = rebased(repo, &todo);
    match expect {
        Expect::Same | Expect::Stops => {
            let stops = matches!(expect, Expect::Stops);
            let replay = replayed(repo, &command);
            assert_eq!(
                replay, scripted,
                "{tag}: the replay and the scripted rebase"
            );
            assert_eq!(scripted == Outcome::Stopped, stops, "{tag}: {scripted:?}");
        }
        Expect::HeadTreeChanged { target, fixups } => {
            let old = git_in(repo, &["rev-parse", "feature^{tree}"]);
            let Outcome::Trees(rebased_trees) = &scripted else {
                panic!("{tag}: the scripted rebase stopped");
            };
            assert_ne!(
                rebased_trees.last(),
                Some(&old),
                "{tag}: the rebase keeps the tree"
            );
            let mut plan_run = command.clone();
            if let Command::SquashScattered(args) = &mut plan_run {
                args.apply = false;
            }
            let code = run(repo, &plan_run, Some("base"), None).expect("the run answers");
            assert_eq!(
                code,
                ExitCode::from(1),
                "{tag}: the plan's verification refuses"
            );
            assert_eq!(replayed(repo, &command), Outcome::Stopped, "{tag}: --apply");
            let fold = Fold {
                target: commits[target].clone(),
                fixups: fixups.iter().map(|i| commits[*i].clone()).collect(),
                message: b"gathered\n".to_vec(),
            };
            assert_eq!(
                folded(repo, &commits, fold),
                scripted,
                "{tag}: the loop's trees"
            );
        }
    }
}

fn scattered(repo: &Path) -> Vec<ObjectId> {
    let trailer = "\n\nCo-Authored-By: Claude Code";
    history(
        repo,
        &[("base.txt", "base\n")],
        &[
            (&[("docs/a.md", "a\n")], &format!("[docs] add a{trailer}")),
            (
                &[("src/a.cpp", "int a(void) { return 0; }\n")],
                "[IJK] add a.cpp",
            ),
            (&[("docs/b.md", "b\n")], &format!("[docs] add b{trailer}")),
            (
                &[("src/b.cpp", "int b(void) { return 0; }\n")],
                "[IJK] add b.cpp",
            ),
            (&[("docs/c.md", "c\n")], "[docs] add c"),
        ],
    )
}

fn contested(repo: &Path) -> Vec<ObjectId> {
    history(
        repo,
        &[("base.txt", "base\n")],
        &[
            (&[("f.txt", "a\n")], "c: f.txt is a"),
            (&[("f.txt", "b\n")], "c: f.txt is b"),
            (&[("f.txt", "c\n")], "c: f.txt is c"),
        ],
    )
}

fn reverted(repo: &Path) -> Vec<ObjectId> {
    history(
        repo,
        &[("f.txt", "1\n")],
        &[
            (&[("f.txt", "2\n")], "c1: f.txt is 2"),
            (&[("f.txt", "1\n")], "c2: f.txt is 1 again"),
            (&[("h.txt", "h\n")], "c3: add h.txt"),
        ],
    )
}

fn crossed(repo: &Path) -> Vec<ObjectId> {
    history(
        repo,
        &[("f.txt", "a\n"), ("other.txt", "x\n")],
        &[
            (&[("f.txt", "b\n")], "c1: f=b"),
            (&[("other.txt", "y\n")], "c2: unrelated file"),
            (&[("f.txt", "c\n")], "c3: f=c"),
            (&[("f.txt", "b\n")], "c4: f=b again"),
        ],
    )
}

/// A file created, an unrelated commit, then the file edited: a gather of the two edits at the
/// newest applies the creation before the edit only in range order.
fn chained(repo: &Path) -> Vec<ObjectId> {
    history(
        repo,
        &[("base.txt", "base\n")],
        &[
            (&[("f.txt", "a\n")], "c1: add f.txt"),
            (&[("g.txt", "g\n")], "c2: unrelated file"),
            (&[("f.txt", "b\n")], "c3: f.txt is b"),
        ],
    )
}

/// The claim (acceptance `loop-matches-rebase`): over the four histories, each gather at the
/// oldest and at the newest commit named, and each move, gives under the replay what a scripted
/// `git rebase -i` with the same todo gives: the same tree at every commit, or a stop under both.
/// The cases that stop are `contested` and `crossed` at the newest, whose moved edit no longer
/// applies over the commit it crosses, a conflict, and `reverted` at the newest, whose undoing
/// commit the move empties. One case departs by design: `crossed` at the oldest, which the rebase
/// completes with another tree at HEAD; the replay's loop gives the rebase's trees, and its
/// verification refuses the run, since a gather keeps the tree at HEAD. The four histories are those
/// of the reference; a fifth, `chained`, gathers at the newest a change that builds on an older one
/// of the group. Mutation checked, in `fold` of `path@git@src/rewrite.rs`:
/// `group.sort_by_key(|(c, _, _)| at(c));` removed, which merges the target's change first at the
/// newest anchor, onto a tip that lacks the file; `chained-newest` then stops where the rebase does
/// not; caught.
#[test]
fn the_replay_gives_what_a_scripted_rebase_with_the_same_todo_gives() {
    let p = "pick";
    let f = "fixup";
    // scattered: the docs gathered at the oldest, then at the newest, and moved together.
    case(
        "scattered-oldest",
        scattered,
        |c| {
            (
                todo(&[(p, &c[0]), (f, &c[2]), (f, &c[4]), (p, &c[1]), (p, &c[3])]),
                gather(&[&c[0], &c[2], &c[4]], Anchor::Oldest),
            )
        },
        Expect::Same,
    );
    case(
        "scattered-newest",
        scattered,
        |c| {
            (
                todo(&[(p, &c[1]), (p, &c[3]), (p, &c[0]), (f, &c[2]), (f, &c[4])]),
                gather(&[&c[0], &c[2], &c[4]], Anchor::Newest),
            )
        },
        Expect::Same,
    );
    case(
        "scattered-moved",
        scattered,
        |c| {
            (
                todo(&[(p, &c[0]), (p, &c[2]), (p, &c[4]), (p, &c[1]), (p, &c[3])]),
                moved(&[&c[2], &c[4]], &c[0].to_string()),
            )
        },
        Expect::Same,
    );
    // contested: the third edit gathered into the first, or moved first, no longer applies.
    case(
        "contested-oldest",
        contested,
        |c| {
            (
                todo(&[(p, &c[0]), (f, &c[2]), (p, &c[1])]),
                gather(&[&c[0], &c[2]], Anchor::Oldest),
            )
        },
        Expect::Stops,
    );
    case(
        "contested-moved",
        contested,
        |c| {
            (
                todo(&[(p, &c[2]), (p, &c[0]), (p, &c[1])]),
                moved(&[&c[2]], "base"),
            )
        },
        Expect::Stops,
    );
    // reverted: at the oldest the undoing commit lands on the change it undoes; at the newest it
    // is replayed first, where it empties.
    case(
        "reverted-oldest",
        reverted,
        |c| {
            (
                todo(&[(p, &c[0]), (f, &c[2]), (p, &c[1])]),
                gather(&[&c[0], &c[2]], Anchor::Oldest),
            )
        },
        Expect::Same,
    );
    case(
        "reverted-newest",
        reverted,
        |c| {
            (
                todo(&[(p, &c[1]), (p, &c[0]), (f, &c[2])]),
                gather(&[&c[0], &c[2]], Anchor::Newest),
            )
        },
        Expect::Stops,
    );
    // crossed: at the oldest, the last edit gathered into the first crosses the third cleanly, and
    // the third's edit then leaves f.txt at c where HEAD had b; at the newest, the first edit moved
    // after the third leaves the third's edit no base to apply to, a conflict.
    case(
        "crossed-oldest",
        crossed,
        |c| {
            (
                todo(&[(p, &c[0]), (f, &c[3]), (p, &c[1]), (p, &c[2])]),
                gather(&[&c[0], &c[3]], Anchor::Oldest),
            )
        },
        Expect::HeadTreeChanged {
            target: 0,
            fixups: vec![3],
        },
    );
    case(
        "crossed-newest",
        crossed,
        |c| {
            (
                todo(&[(p, &c[1]), (p, &c[2]), (p, &c[0]), (f, &c[3])]),
                gather(&[&c[0], &c[3]], Anchor::Newest),
            )
        },
        Expect::Stops,
    );
    // chained: the creation and the edit gathered at the newest, past the unrelated commit.
    case(
        "chained-newest",
        chained,
        |c| {
            (
                todo(&[(p, &c[1]), (p, &c[0]), (f, &c[2])]),
                gather(&[&c[0], &c[2]], Anchor::Newest),
            )
        },
        Expect::Same,
    );
}

/// A branch carried onto a base that renamed a file it edits, or that already holds a part of one
/// of its changes, and an edit moved before the rename it followed. `git rebase` does all three. A
/// check that compared each change with the one the old commit made refused them, since the paths or
/// the lines differ although nothing is lost.
#[test]
fn a_rename_and_a_change_partly_upstream_are_carried_as_a_rebase_carries_them() {
    let text = |lines: &[(usize, &str)]| -> String {
        (1..=30)
            .map(|n| {
                let line = lines.iter().find(|(at, _)| *at == n);
                line.map_or_else(|| format!("line {n}\n"), |(_, l)| format!("{l}\n"))
            })
            .collect()
    };
    let scratch = repository("onto-rename");
    let repo = scratch.path();
    history(
        repo,
        &[("old.md", &text(&[]))],
        &[
            (&[("old.md", &text(&[(5, "five")]))], "edit the old name"),
            (
                &[(
                    "old.md",
                    &text(&[(5, "five"), (15, "fifteen"), (25, "both")]),
                )],
                "a change partly upstream",
            ),
        ],
    );
    git_in(repo, &["checkout", "-q", "-b", "upstream", "base"]);
    git_in(repo, &["mv", "old.md", "new.md"]);
    commit(repo, &[("new.md", &text(&[(25, "both")]))], "rename");
    git_in(repo, &["checkout", "-q", "-B", "scripted", "feature"]);
    git::git(repo)
        .args(["rebase", "-q", "upstream"])
        .output()
        .expect("git rebases it");
    git_in(repo, &["checkout", "-q", "feature"]);
    let onto = Command::MoveCommits(MoveCommitsArgs {
        commits: Vec::new(),
        destination: Destination::Onto("upstream".to_string()),
        base: None,
        apply: true,
    });
    assert_eq!(
        replayed(repo, &onto),
        Outcome::Trees(trees(repo, "scripted"))
    );
    assert!(repo.join("new.md").exists() && !repo.join("old.md").exists());

    let scratch = repository("reorder-rename");
    let repo = scratch.path();
    commit(repo, &[("old.md", &text(&[]))], "base");
    git_in(repo, &["tag", "base"]);
    git_in(repo, &["mv", "old.md", "new.md"]);
    let rename = commit(repo, &[], "rename");
    let edit = commit(repo, &[("new.md", &text(&[(5, "five")]))], "edit");
    let expected = rebased(repo, &format!("pick {edit}\npick {rename}\n"));
    assert!(matches!(&expected, Outcome::Trees(t) if t.len() == 2));
    let reorder = Command::MoveCommits(MoveCommitsArgs {
        commits: vec![edit.to_string()],
        destination: Destination::After("base".to_string()),
        base: None,
        apply: true,
    });
    assert_eq!(replayed(repo, &reorder), expected);
}
