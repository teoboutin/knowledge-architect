//! The `history` entries of `cli` under `GIT_INDEX_FILE`, run in process. A test binary of its
//! own, since the test sets the variable and `PATH` for its whole process, and a test running
//! beside it in the same process would run git under them.

/// The claim (C20, `cli`'s two entries): `cli::history` and the `history` arm of `cli::run` each
/// refuse while `GIT_INDEX_FILE` is set, naming the variable, before any git runs, the top level
/// of the work tree included: a `git` first on `PATH` that logs each call is never called.
/// Mutations checked, in `path@cli@src/cli/mod.rs`: in `history`, and separately in the
/// `Command::History` arm of `run`, the line
/// `knowledge_architect_history::refuse_index_file()?;` removed, which asks git for the top level
/// before the history crate refuses; each caught.
#[cfg(unix)]
#[test]
fn cli_s_history_entries_refuse_git_index_file_before_any_git_runs() {
    use knowledge_architect::cli::{self, HistoryArgs, HistoryListLargePathsArgs, HistoryVerb};
    use knowledge_architect::Manifest;
    use std::os::unix::fs::PermissionsExt;
    use std::path::Path;

    let manifest =
        Manifest::find_typed(&Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/projects/minimal"))
            .expect("the mock's manifest");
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
    let args = || HistoryArgs {
        verb: HistoryVerb::ListLargePaths(HistoryListLargePathsArgs {
            min_bytes: 1024,
            base: Some("HEAD".to_string()),
        }),
    };

    // The one test of this binary, so no other thread runs git while the variables are set.
    std::env::set_var("PATH", std::env::join_paths(paths).expect("a PATH"));
    std::env::set_var("GIT_INDEX_FILE", scratch.path().join("index"));
    let handed = cli::history(args(), &[], &[]);
    let dispatched = cli::run(cli::Command::History(args()), &manifest, &[], &mut []);
    std::env::remove_var("GIT_INDEX_FILE");
    std::env::set_var("PATH", path);

    for (entry, refused) in [("cli::history", handed), ("cli::run", dispatched)] {
        let refused = refused.expect_err(entry);
        assert!(
            refused.contains("GIT_INDEX_FILE is set"),
            "{entry}: {refused}"
        );
    }
    assert!(
        !log.exists(),
        "git ran: {:?}",
        std::fs::read_to_string(&log)
    );
}
