//! The refusal of an extension that cannot prepare a commit's tree for the hook of a rewrite that
//! changes trees. A file of its own, since `cli::run` reads the history of the repository the
//! working directory is in, and the test sets the working directory of its process.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use knowledge_architect::cli::{self, HistoryArgs, HistoryMoveCommitsArgs, HistoryVerb};
use knowledge_architect::extension::{DumpRow, Extension, Prepared, Purpose, Resolution, Tree};
use knowledge_architect::{Manifest, Model};

/// An extension that prepares no tree, with its own reason.
struct NeverPrepares;

impl Extension for NeverPrepares {
    fn tables(&self) -> &'static [&'static str] {
        &[]
    }

    fn resolve(&mut self, _: &Manifest) -> Resolution {
        Resolution::default()
    }

    fn checks(&self) -> &'static [&'static str] {
        &[]
    }

    fn dump(&self, _: &Model) -> Vec<DumpRow> {
        Vec::new()
    }

    fn prepare(
        &mut self,
        _: &Manifest,
        _: &Model,
        _: Tree<'_>,
        _: Purpose,
    ) -> Result<Box<dyn Prepared>, String> {
        Err("the extension's own reason".into())
    }
}

/// Copy `from` into `to`, recursively.
fn copy_tree(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("the destination");
    for entry in std::fs::read_dir(from).expect("a readable directory") {
        let entry = entry.expect("an entry");
        let target = to.join(entry.file_name());
        if entry.path().is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), &target).expect("a copy");
        }
    }
}

/// Run git in `dir` with a fixed identity, the per-user ignore file pinned away, and the
/// variables that would point it at another repository removed; its trimmed stdout.
fn git(dir: &Path, args: &[&str]) -> String {
    let out = std::process::Command::new("git")
        .args(["-c", "core.excludesFile=/dev/null"])
        .args([
            "-c",
            "user.name=Sandbox",
            "-c",
            "user.email=sandbox@example.invalid",
        ])
        .args([
            "-c",
            "commit.gpgSign=false",
            "-c",
            "init.defaultBranch=main",
        ])
        .args(args)
        .env_remove("GIT_DIR")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_WORK_TREE")
        .current_dir(dir)
        .output()
        .expect("git runs");
    assert!(out.status.success(), "git {args:?}: {out:?}");
    String::from_utf8(out.stdout)
        .expect("utf-8")
        .trim()
        .to_string()
}

/// The claim (C16, its second half): an extension of the binary that refuses to prepare the tree
/// of a replayed commit, which the hook prepares with `Purpose::Index`, stops the rewrite, exit 1,
/// and no ref moves. Mutation checked, in `generated_files_of_commit` of
/// `path@check@src/commands/history/tree.rs`: the `generated_list(` call's `.map_err(|r| {` arm
/// made to answer an empty list; caught.
#[test]
fn an_extension_that_cannot_prepare_a_commit_s_tree_stops_the_rewrite() {
    let scratch =
        tempfile::TempDir::with_prefix("klarch-history-extension-").expect("a scratch directory");
    let root = scratch.path();
    copy_tree(
        &PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/projects/core"),
        root,
    );
    git(root, &["init", "-q"]);
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", "base"]);
    git(root, &["switch", "-q", "-c", "topic"]);
    for name in ["b", "c"] {
        std::fs::write(root.join(format!("{name}.md")), format!("# {name}\n")).expect("a file");
        git(root, &["add", "-A"]);
        git(root, &["commit", "-q", "-m", name]);
    }
    let old = git(root, &["rev-parse", "HEAD"]);
    std::env::set_current_dir(root).expect("the sandbox as the working directory");
    let manifest = Manifest::load(root).expect("the copy's manifest");
    for apply in [false, true] {
        let command = cli::Command::History(HistoryArgs {
            verb: HistoryVerb::MoveCommits(HistoryMoveCommitsArgs {
                commits: vec![old.clone()],
                after: Some("main".to_string()),
                onto: None,
                base: Some("main".to_string()),
                apply,
            }),
        });
        let mut extensions: Vec<Box<dyn Extension>> = vec![Box::new(NeverPrepares)];
        let code = cli::run(command, &manifest, &[], &mut extensions).expect("the run answers");
        assert_eq!(code, ExitCode::from(1), "apply: {apply}");
        assert_eq!(git(root, &["rev-parse", "HEAD"]), old, "apply: {apply}");
    }
}
