//! The small repositories that the tests of the rewriting commands work in.

use knowledge_architect_git::{self as git, ObjectId};
use std::path::Path;

/// An empty repository on `branch` that the settings of the machine cannot change. It is removed
/// when dropped.
pub fn repository(branch: &str) -> tempfile::TempDir {
    let scratch = tempfile::TempDir::with_prefix("klarch-history-").expect("a scratch directory");
    let repo = scratch.path();
    let hooks = repo.join(".git").join("no-hooks");
    let hooks = hooks.to_str().expect("a UTF-8 path").to_string();
    for args in [
        vec!["init", "-q", "-b", branch],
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

pub fn git_in(repo: &Path, args: &[&str]) -> String {
    let out = git::git(repo).args(args).output().expect("git runs");
    String::from_utf8_lossy(&out).trim().to_string()
}

pub fn head(repo: &Path) -> ObjectId {
    ObjectId::from_hex(&git_in(repo, &["rev-parse", "HEAD"])).expect("an id")
}

/// Write the files, commit every change with `message` unchanged and return the id. A commit
/// without a change is allowed.
pub fn commit(repo: &Path, files: &[(&str, &str)], message: &str) -> ObjectId {
    for (path, text) in files {
        let path = repo.join(path);
        std::fs::create_dir_all(path.parent().expect("a parent")).expect("a directory");
        std::fs::write(path, text).expect("a file");
    }
    git::git(repo).args(["add", "-A"]).output().expect("staged");
    git::git(repo)
        .args(["commit", "-q", "--allow-empty", "--cleanup=verbatim"])
        .args(["-m", message])
        .output()
        .expect("a commit");
    head(repo)
}
