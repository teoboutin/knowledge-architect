//! `split-by-path` and `prune-dead-paths`, called through [`run`] in small repositories. What is
//! expected comes from commits made by plain Git, not from the code under test. The tests cannot see
//! what is printed. `path@testing@tests/history_paths.rs` reads that.

mod support;

use knowledge_architect_git as git;
use knowledge_architect_history::{
    run, Command, KeptPaths, PathGroup, PruneDeadPathsArgs, SplitByPathArgs,
};
use std::path::Path;
use std::process::ExitCode;
use support::{commit, git_in, head, repository};

fn split(groups: &[(&str, &[&str])], commits: &[&str], apply: bool) -> Command {
    Command::SplitByPath(SplitByPathArgs {
        groups: groups
            .iter()
            .map(|(name, patterns)| PathGroup {
                name: name.to_string(),
                patterns: patterns.iter().map(ToString::to_string).collect(),
            })
            .collect(),
        commits: commits.iter().map(ToString::to_string).collect(),
        base: Some("main".to_string()),
        apply,
    })
}

fn prune(paths: &[&str], keep: Option<KeptPaths>, apply: bool) -> Command {
    Command::PruneDeadPaths(PruneDeadPathsArgs {
        paths: paths.iter().map(ToString::to_string).collect(),
        keep,
        base: Some("main".to_string()),
        apply,
    })
}

const RECORDS: &[(&str, &[&str])] = &[("records", &["*.md"])];

/// Each commit of the branch, oldest first, as its subject and the files it changes.
fn history(repo: &Path) -> Vec<String> {
    git_in(repo, &["rev-list", "--reverse", "main..HEAD"])
        .lines()
        .map(|id| {
            let subject = git_in(repo, &["show", "-s", "--format=%s", id]);
            let files = git_in(
                repo,
                &["show", "--format=", "--name-status", "--no-renames", id],
            );
            let files: Vec<String> = files.lines().map(|l| l.replace('\t', " ")).collect();
            format!("{subject}: {}", files.join(", "))
        })
        .collect()
}

/// Everything that a run without `--apply`, or a refused one, has to leave alone.
fn state(repo: &Path) -> String {
    format!(
        "{}\n{}",
        git_in(repo, &["for-each-ref"]),
        git_in(repo, &["status", "--porcelain"])
    )
}

fn delete(repo: &Path, path: &str) {
    std::fs::remove_file(repo.join(path)).expect("a removed file");
}

/// A branch `work` from `main`, which holds `a.rs`, `a.md` and `old.txt`.
fn branch() -> tempfile::TempDir {
    let scratch = repository("main");
    let repo = scratch.path();
    commit(
        repo,
        &[("a.rs", "0\n"), ("a.md", "0\n"), ("old.txt", "old\n")],
        "base",
    );
    git_in(repo, &["switch", "-q", "-c", "work"]);
    scratch
}

/// The whole message, the author and the dates go to both commits. The uncommitted edit, the staged
/// file and the untracked one are still there, since no file changes.
#[test]
fn a_split_divides_each_mixed_commit_and_leaves_the_rest_and_the_working_tree() {
    let scratch = branch();
    let repo = scratch.path();
    git_in(repo, &["config", "user.name", "someone else"]);
    commit(
        repo,
        &[("a.rs", "1\n"), ("docs/x/b.md", "1\n"), ("a.md", "1\n")],
        "Read dates\n\n# kept\nbody\n",
    );
    commit(repo, &[("a.rs", "2\n")], "code alone");
    delete(repo, "docs/x/b.md");
    commit(repo, &[("c.rs", "3\n")], "Drop a page");
    let author = git_in(repo, &["log", "-1", "--format=%an %ad %cd", "HEAD~2"]);
    std::fs::write(repo.join("a.rs"), "edited\n").expect("an edit");
    std::fs::write(repo.join("staged.md"), "s\n").expect("a file");
    git_in(repo, &["add", "staged.md"]);
    std::fs::write(repo.join("new.txt"), "n\n").expect("a file");
    let tree = git_in(repo, &["rev-parse", "HEAD^{tree}"]);
    let before = state(repo);
    let status = git_in(repo, &["status", "--porcelain"]);

    let code = run(repo, &split(RECORDS, &[], false), None, None).expect("ran");
    assert_eq!(code, ExitCode::SUCCESS);
    assert_eq!(state(repo), before);

    let code = run(repo, &split(RECORDS, &[], true), None, None).expect("ran");
    assert_eq!(code, ExitCode::SUCCESS);
    assert_eq!(
        history(repo),
        [
            "Read dates: M a.rs",
            "Read dates (records): M a.md, A docs/x/b.md",
            "code alone: M a.rs",
            "Drop a page: A c.rs",
            "Drop a page (records): D docs/x/b.md",
        ]
    );
    assert_eq!(git_in(repo, &["rev-parse", "HEAD^{tree}"]), tree);
    assert_eq!(git_in(repo, &["status", "--porcelain"]), status);
    for (at, subject) in [("HEAD~4", "Read dates"), ("HEAD~3", "Read dates (records)")] {
        assert_eq!(
            git_in(repo, &["log", "-1", "--format=%an %ad %cd", at]),
            author
        );
        assert_eq!(
            git_in(repo, &["log", "-1", "--format=%B", at]),
            format!("{subject}\n\n# kept\nbody")
        );
    }
    let after = state(repo);
    let code = run(repo, &split(RECORDS, &[], true), None, None).expect("ran");
    assert_eq!(code, ExitCode::SUCCESS, "nothing is left to split");
    assert_eq!(state(repo), after);
}

/// A named commit is the only one split, and the groups follow each other as they were given.
#[test]
fn a_split_takes_the_commits_named_and_the_groups_in_their_order() {
    let scratch = branch();
    let repo = scratch.path();
    let files = [("a.rs", "1\n"), ("a.md", "1\n"), ("src/x.md", "1\n")];
    let one = commit(repo, &files, "one two three");
    commit(repo, &[("a.rs", "2\n"), ("a.md", "2\n")], "later");
    let groups: &[(&str, &[&str])] = &[
        ("source", &["src"]),
        ("records", &["*.md", ":(exclude)src"]),
    ];
    let code = run(repo, &split(groups, &[one.as_str()], true), None, None).expect("ran");
    assert_eq!(code, ExitCode::SUCCESS);
    assert_eq!(
        history(repo),
        [
            "one two three: M a.rs",
            "one two three (source): A src/x.md",
            "one two three (records): M a.md",
            "later: M a.md, M a.rs",
        ]
    );
}

/// The first of the two commits is built from single changes, so a mode could get lost there. A mixed
/// commit that nobody named is no reason to refuse, even if it could not be divided.
#[test]
fn a_split_keeps_modes_and_ignores_what_was_not_named() {
    let scratch = branch();
    let repo = scratch.path();
    commit(repo, &[("run.sh", "x\n"), ("a.md", "1\n")], "plain");
    git_in(repo, &["update-index", "--chmod=+x", "run.sh"]);
    let link = git_in(repo, &["rev-parse", "HEAD:run.sh"]);
    let entry = format!("120000,{link},link");
    git_in(repo, &["update-index", "--add", "--cacheinfo", &entry]);
    std::fs::write(repo.join("a.md"), "2\n").expect("a file");
    git_in(repo, &["add", "a.md"]);
    git_in(repo, &["commit", "-q", "-m", "modes"]);
    let modes = head(repo);
    git_in(repo, &["reset", "-q", "--hard"]);
    delete(repo, "old.txt");
    commit(
        repo,
        &[("old.txt/x.md", "1\n"), ("a.rs", "1\n")],
        "not divisible",
    );
    let code = run(repo, &split(RECORDS, &[modes.as_str()], true), None, None).expect("ran");
    assert_eq!(code, ExitCode::SUCCESS);
    let first = git_in(repo, &["ls-tree", "HEAD~2", "run.sh", "link"]);
    assert!(first.contains("100755 blob"), "{first}");
    assert!(first.contains("120000 blob"), "{first}");
}

/// A name that is a file in one commit and a directory in the next cannot be both in between. In one
/// group the change stays whole, and in two it is refused.
#[test]
fn a_split_handles_a_file_that_becomes_a_directory() {
    for (name, wanted) in [("x.rs", ExitCode::SUCCESS), ("x.md", ExitCode::from(1))] {
        let scratch = branch();
        let repo = scratch.path();
        delete(repo, "old.txt");
        let below = format!("old.txt/{name}");
        commit(repo, &[(&below, "1\n"), ("a.md", "1\n")], "to a directory");
        std::fs::remove_dir_all(repo.join("old.txt")).expect("removed");
        commit(repo, &[("old.txt", "2\n"), ("a.md", "2\n")], "and back");
        let tree = git_in(repo, &["rev-parse", "HEAD^{tree}"]);
        let before = state(repo);
        let code = run(repo, &split(RECORDS, &[], true), None, None).expect("ran");
        assert_eq!(code, wanted, "{name}");
        assert_eq!(git_in(repo, &["rev-parse", "HEAD^{tree}"]), tree);
        if name == "x.md" {
            assert_eq!(state(repo), before);
        } else {
            assert_eq!(
                history(repo),
                [
                    "to a directory: D old.txt, A old.txt/x.rs",
                    "to a directory (records): M a.md",
                    "and back: A old.txt, D old.txt/x.rs",
                    "and back (records): M a.md",
                ]
            );
        }
    }
}

/// Nothing moves in any of these.
#[test]
fn a_split_refuses_what_it_cannot_decide() {
    let scratch = branch();
    let repo = scratch.path();
    commit(repo, &[("a.rs", "1\n"), ("a.md", "1\n")], "one");
    let before = state(repo);
    let twice: &[(&str, &[&str])] = &[("records", &["*.md"]), ("a", &["a.*"])];
    let code = run(repo, &split(twice, &[], true), None, None).expect("ran");
    assert_eq!(code, ExitCode::from(1), "two groups match a.md");
    let code = run(repo, &split(RECORDS, &["main"], true), None, None).expect("ran");
    assert_eq!(code, ExitCode::from(1), "outside the range");
    let unusable: [&[(&str, &[&str])]; 5] = [
        &[],
        &[("", &["*.md"])],
        &[("two\nlines", &["*.md"])],
        &[("a", &["*.md"]), ("a", &["*.rs"])],
        &[("a", &[""])],
    ];
    for groups in unusable {
        run(repo, &split(groups, &[], true), None, None).expect_err("unusable");
    }
    assert_eq!(state(repo), before);
    git_in(repo, &["switch", "-q", "--detach"]);
    let code = run(repo, &split(RECORDS, &[], true), None, None).expect("ran");
    assert_eq!(code, ExitCode::from(1), "a detached HEAD");
}

/// The branch that remains is the one that somebody would have made without the file. The commits
/// that only added and deleted it are gone, and the one that was empty from the start is not.
#[test]
fn a_prune_leaves_the_branch_that_never_had_the_file() {
    let build = |with_file: bool| {
        let scratch = branch();
        let repo = scratch.path();
        if with_file {
            commit(repo, &[("tmp/big.bin", "big\n")], "Add the big file");
        }
        commit(repo, &[], "always empty");
        if with_file {
            commit(repo, &[("tmp/big.bin", "2\n"), ("a.rs", "1\n")], "both");
        } else {
            commit(repo, &[("a.rs", "1\n")], "both");
        }
        commit(repo, &[("a.rs", "2\n")], "between");
        if with_file {
            delete(repo, "tmp/big.bin");
            commit(repo, &[], "Remove the big file");
        }
        delete(repo, "old.txt");
        commit(repo, &[("a.md", "1\n")], "last");
        scratch
    };
    let (dirty, clean) = (build(true), build(false));
    let repo = dirty.path();
    let before = state(repo);
    let code = run(repo, &prune(&[], None, false), None, None).expect("ran");
    assert_eq!(code, ExitCode::SUCCESS);
    assert_eq!(state(repo), before);
    std::fs::write(repo.join("a.rs"), "edited\n").expect("an edit");

    let code = run(repo, &prune(&[], None, true), None, None).expect("ran");
    assert_eq!(code, ExitCode::SUCCESS);
    let trees = |repo: &Path| git_in(repo, &["log", "--format=%T %s", "main..HEAD"]);
    assert_eq!(trees(repo), trees(clean.path()));
    assert_eq!(git_in(repo, &["status", "--porcelain"]), "M a.rs");
    assert!(git_in(
        repo,
        &["for-each-ref", "refs/klarch-history/prune-dead-paths/"]
    )
    .contains("work"));
}

/// `gone.txt` and `kept/x.txt` are dead, and `first.txt` became `last.txt` by two moves. The project
/// keeps `kept`. Naming a file is stronger than either reason to keep it, and naming its directory is
/// not.
#[test]
fn a_prune_keeps_what_the_project_asks_and_what_a_file_at_head_came_from() {
    let long: String = (0..40).map(|n| format!("line {n}\n")).collect();
    for (paths, gone) in [
        (&[][..], &["gone.txt"][..]),
        (&["*.txt", ":(exclude)gone.txt"], &[]),
        (&[":(exclude)kept"], &["gone.txt"]),
        (&["kept", "gone.txt"], &["gone.txt"]),
        (&["kept/x.txt"], &["kept/x.txt"]),
        (&["first.txt"], &["first.txt"]),
        (&["k*"], &[]),
    ] {
        let scratch = branch();
        let repo = scratch.path();
        commit(
            repo,
            &[
                ("gone.txt", "g\n"),
                ("kept/x.txt", "k\n"),
                ("first.txt", &long),
            ],
            "add",
        );
        git_in(repo, &["mv", "first.txt", "second.txt"]);
        commit(repo, &[], "move once");
        git_in(repo, &["mv", "second.txt", "last.txt"]);
        delete(repo, "gone.txt");
        delete(repo, "kept/x.txt");
        commit(repo, &[], "move again");
        let keep = KeptPaths {
            dir: repo.to_path_buf(),
            patterns: vec!["kept/".to_string()],
        };
        let code = run(repo, &prune(paths, Some(keep), true), None, None).expect("ran");
        assert_eq!(code, ExitCode::SUCCESS, "{paths:?}");
        let touched = git_in(
            repo,
            &[
                "log",
                "--format=",
                "--name-only",
                "--no-renames",
                "main..HEAD",
            ],
        );
        for path in ["gone.txt", "kept/x.txt", "first.txt"] {
            assert_eq!(
                !touched.lines().any(|l| l == path),
                gone.contains(&path),
                "{paths:?} {path}"
            );
        }
    }
}

/// Somebody moved the code and left a pointer under the old name for a while. `git log --follow` goes
/// from the new file to the old one, so its past has to stay.
#[test]
fn a_prune_keeps_the_past_of_a_file_whose_old_name_lived_on() {
    let scratch = branch();
    let repo = scratch.path();
    let long: String = (0..40).map(|n| format!("line {n}\n")).collect();
    commit(repo, &[("old.rs", &long)], "write it");
    git_in(repo, &["mv", "old.rs", "new.rs"]);
    commit(repo, &[("old.rs", "see new.rs\n")], "move it");
    delete(repo, "old.rs");
    commit(repo, &[], "drop the pointer");
    let follow = |repo: &Path| git_in(repo, &["log", "--follow", "--format=%s", "--", "new.rs"]);
    assert_eq!(follow(repo), "move it\nwrite it");
    let code = run(repo, &prune(&[], None, true), None, None).expect("ran");
    assert_eq!(code, ExitCode::SUCCESS);
    assert_eq!(follow(repo), "move it\nwrite it");
}

/// The patterns of a project below the top of the repository start at the project.
#[test]
fn a_prune_reads_the_patterns_of_the_project_from_its_directory() {
    let scratch = branch();
    let repo = scratch.path();
    commit(
        repo,
        &[("sub/keep/x", "1\n"), ("keep/x", "1\n"), ("sub/p", "p\n")],
        "add",
    );
    delete(repo, "sub/keep/x");
    delete(repo, "keep/x");
    commit(repo, &[], "remove");
    let keep = KeptPaths {
        dir: repo.join("sub"),
        patterns: vec!["keep/".to_string()],
    };
    run(repo, &prune(&[], Some(keep), true), None, None).expect("ran");
    assert_eq!(
        history(repo),
        ["add: A sub/keep/x, A sub/p", "remove: D sub/keep/x"]
    );
}

/// A file at HEAD needs a commit that deletes it first. One from before the branch would come back.
#[test]
fn a_prune_refuses_a_file_that_is_not_dead() {
    let scratch = branch();
    let repo = scratch.path();
    delete(repo, "old.txt");
    commit(repo, &[("new.txt", "1\n")], "one");
    let before = state(repo);
    for path in ["new.txt", "old.txt"] {
        let code = run(repo, &prune(&[path], None, true), None, None).expect("ran");
        assert_eq!(code, ExitCode::from(1), "{path}");
    }
    for paths in [&[][..], &["a.*"], &["nowhere"]] {
        let code = run(repo, &prune(paths, None, true), None, None).expect("ran");
        assert_eq!(code, ExitCode::SUCCESS, "{paths:?} has nothing to prune");
    }
    assert_eq!(state(repo), before);
}

/// The branch then holds no commit, which is right if all it did was to add the file and delete it.
#[test]
fn a_prune_can_empty_the_branch() {
    let scratch = branch();
    let repo = scratch.path();
    commit(repo, &[("x", "1\n")], "add");
    delete(repo, "x");
    commit(repo, &[], "remove");
    let code = run(repo, &prune(&[], None, true), None, None).expect("ran");
    assert_eq!(code, ExitCode::SUCCESS);
    assert_eq!(
        head(repo).as_str(),
        git_in(repo, &["rev-parse", "main"]).as_str()
    );
}

/// A merge has two parents, and either command would lose the side it does not follow.
#[test]
fn both_refuse_a_range_with_a_merge() {
    let scratch = branch();
    let repo = scratch.path();
    git_in(repo, &["switch", "-q", "-c", "side"]);
    commit(repo, &[("x.md", "1\n"), ("x.rs", "1\n")], "side");
    git_in(repo, &["switch", "-q", "work"]);
    commit(repo, &[("y.rs", "1\n")], "work");
    git::git(repo)
        .args(["merge", "-q", "--no-edit", "side"])
        .output()
        .expect("merged");
    let before = state(repo);
    for command in [split(RECORDS, &[], true), prune(&[], None, true)] {
        let code = run(repo, &command, None, None).expect("ran");
        assert_eq!(code, ExitCode::from(1));
    }
    assert_eq!(state(repo), before);
}
