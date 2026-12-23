//! `run` under `GIT_INDEX_FILE`. A test binary of its own, since the test sets the variable and
//! `PATH` for its whole process, and a test running beside it in the same process would run git
//! under them.

/// The claim (C20, the library's entry): `run` refuses while `GIT_INDEX_FILE` is set, naming the
/// variable, before any git runs, for every command, `list-large-paths`, `reword --apply`,
/// `backups --apply`, `move-commits --apply` and `squash-scattered --apply`: a `git` first on
/// `PATH` that logs each call is never called.
/// Mutation checked, in `run` of `path@history@src/lib.rs`: a read of the range whose answer is
/// dropped, `let _ = range::range(top, "HEAD");`, put before `refuse_index_file()?;`, which runs
/// git first and refuses all the same; and `refuse_index_file()?;` made
/// `if !matches!(command, Command::Reword(_)) { refuse_index_file()?; }`, which runs `reword`
/// under the variable; each caught. For C15 of slice 2, `refuse_index_file()?;` made
/// `if !matches!(command, Command::MoveCommits(_)) { refuse_index_file()?; }`, and the same for
/// `Command::SquashScattered(_)`; each caught.
#[cfg(unix)]
#[test]
fn run_refuses_git_index_file_before_any_git_runs() {
    use knowledge_architect_history::{
        run, BackupsArgs, Command, Destination, ListLargePathsArgs, MoveCommitsArgs, RewordArgs,
        Selection, SquashScatteredArgs, DEFAULT_MIN_BYTES,
    };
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
    let commands = [
        Command::ListLargePaths(ListLargePathsArgs {
            base: Some("HEAD".to_string()),
            min_bytes: DEFAULT_MIN_BYTES,
        }),
        Command::Reword(RewordArgs {
            messages: vec![("HEAD".to_string(), scratch.path().join("message"))],
            base: Some("HEAD~1".to_string()),
            apply: true,
        }),
        Command::Backups(BackupsArgs {
            older_than_days: Some(0),
            drop: Vec::new(),
            apply: true,
        }),
        Command::MoveCommits(MoveCommitsArgs {
            commits: Vec::new(),
            destination: Destination::Onto("HEAD".to_string()),
            base: Some("HEAD~1".to_string()),
            apply: true,
        }),
        Command::SquashScattered(SquashScatteredArgs {
            selection: Selection::Fixups,
            base: Some("HEAD~1".to_string()),
            apply: true,
        }),
    ];
    let refused: Vec<_> = commands
        .iter()
        .map(|command| run(scratch.path(), command, None, None))
        .collect();
    std::env::remove_var("GIT_INDEX_FILE");
    std::env::set_var("PATH", path);

    for (command, refused) in commands.iter().zip(refused) {
        let refused = refused.expect_err("refused");
        assert!(
            refused.contains("GIT_INDEX_FILE is set"),
            "{command:?}: {refused}"
        );
    }
    assert!(
        !log.exists(),
        "git ran: {:?}",
        std::fs::read_to_string(&log)
    );
}
