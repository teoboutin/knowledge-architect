//! Coordinate independent investigations and reviews.
#![warn(unreachable_pub)]

const _: Option<&str> = option_env!("KNOWLEDGE_ARCHITECT_CHECKOUT");

/// The Component directory supplied to the checker under
/// `design@check@checker-directories-are-compiled-in`.
pub fn component_dir() -> std::path::PathBuf {
    std::path::PathBuf::from(CRATE_DIR)
}

/// The crate directory at build time, used to detect a different checkout
/// under `design@check@a-foreign-build-is-refused`.
pub const CRATE_DIR: &str = env!("CARGO_MANIFEST_DIR");

/// The package name declared by this crate.
pub const PACKAGE: &str = env!("CARGO_PKG_NAME");

mod legacy;
pub use legacy::outstanding_workers;

pub mod investigations;

#[cfg(test)]
fn repository() -> tempfile::TempDir {
    use knowledge_architect_git::git;
    use tempfile::TempDir;
    let temp = TempDir::with_prefix("klarch-operation-").unwrap();
    let root = temp.path();
    std::fs::write(
        root.join(".gitignore"),
        "/.knowledge-architect/state/\n/.knowledge-architect/worktrees/\n/target/\n",
    )
    .unwrap();
    for args in [
        &["init", "-q"][..],
        &["add", ".gitignore"],
        &[
            "-c",
            "user.name=test",
            "-c",
            "user.email=test@example.invalid",
            "-c",
            "commit.gpgsign=false",
            "-c",
            "core.hooksPath=.git/no-hooks",
            "commit",
            "-qm",
            "fixture",
        ],
    ] {
        git(root).args(args).output().unwrap();
    }
    temp
}
