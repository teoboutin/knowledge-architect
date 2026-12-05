//! `run` under `GIT_INDEX_FILE`. A test binary of its own, since the test sets the variable and
//! `PATH` for its whole process, and a test running beside it in the same process would run git
//! under them.

/// The claim (C20, the library's entry): `run` refuses while `GIT_INDEX_FILE` is set, naming the
/// variable, before any git runs: a `git` first on `PATH` that logs each call is never called.
/// Mutation checked, in `run` of `path@history@src/lib.rs`: a read of the range whose answer is
/// dropped, `let _ = range::range(top, "HEAD");`, put before `refuse_index_file()?;`, which runs
/// git first and refuses all the same; caught.
#[cfg(unix)]
#[test]
fn run_refuses_git_index_file_before_any_git_runs() {
    use knowledge_architect_history::{run, Command, ListLargePathsArgs, DEFAULT_MIN_BYTES};
    use std::os::unix::fs::PermissionsExt;

    let scratch =
        tempfile::TempDir::with_prefix("klarch-history-index-file-").expect("a scratch directory");
    let bin = scratch.path().join("bin");
    std::fs::create_dir_all(&bin).expect("a directory");
    let log = scratch.path().join("git-calls.log");
    let git = bin.join("git");
    std::fs::write(
        &git,
        format!("#!/bin/sh\necho \"$*\" >> '{}'\nexit 1\n", log.display()),
    )
    .expect("the logging git");
    std::fs::set_permissions(&git, std::fs::Permissions::from_mode(0o755)).expect("executable");
    let path = std::env::var_os("PATH").unwrap_or_default();
    let mut paths = vec![bin];
    paths.extend(std::env::split_paths(&path));

    // The one test of this binary, so no other thread runs git while the variables are set.
    std::env::set_var("PATH", std::env::join_paths(paths).expect("a PATH"));
    std::env::set_var("GIT_INDEX_FILE", scratch.path().join("index"));
    let refused = run(
        scratch.path(),
        &Command::ListLargePaths(ListLargePathsArgs {
            base: Some("HEAD".to_string()),
            min_bytes: DEFAULT_MIN_BYTES,
        }),
        None,
    );
    std::env::remove_var("GIT_INDEX_FILE");
    std::env::set_var("PATH", path);

    let refused = refused.expect_err("refused");
    assert!(refused.contains("GIT_INDEX_FILE is set"), "{refused}");
    assert!(
        !log.exists(),
        "git ran: {:?}",
        std::fs::read_to_string(&log)
    );
}
