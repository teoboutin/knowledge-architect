//! The surroundings of a run: the working directory, Git, the environment, and a repository inside
//! another project.

use std::path::Path;
use std::process::Command;

use crate::pin_copy_to;
use crate::support::fixtures::*;
use crate::support::{project, refusal_in, run_in, run_with_env, Sandbox};

/// One run in `dir` with `PATH` replaced, as on a machine without `git`.
fn run_with_path(dir: &Path, args: &[&str], path: &Path) -> (String, String, i32) {
    run_with_env(dir, args, &[("PATH", path)])
}

/// Without `git` on the path the run stops and says so. With an empty list of files, the project
/// would pass as one with nothing wrong.
#[test]
fn a_run_with_no_git_on_the_path_is_exit_two_naming_git() {
    let sandbox = project("minimal");
    let empty = sandbox.outside("empty");
    std::fs::create_dir_all(&empty).expect("a directory holding no git");
    let (stdout, stderr, code) = run_with_path(&sandbox.dir, &["check"], &empty);
    assert_eq!(code, 2, "{stdout}{stderr}");
    assert!(stderr.contains("git is not on the PATH"), "{stderr}");
    assert!(!stdout.contains("PASSED"), "{stdout}");
}

/// Outside a Git worktree the run stops with Git's own reason.
#[test]
fn a_project_outside_a_worktree_is_exit_two_carrying_gits_reason() {
    let sandbox = Sandbox::without_git("no-worktree", "minimal");
    let (stdout, stderr, code) = sandbox.run(&["check"]);
    assert_eq!(code, 2, "{stdout}{stderr}");
    assert!(
        stderr.to_lowercase().contains("not a git repository"),
        "{stderr}"
    );
    assert!(!stdout.contains("PASSED"), "{stdout}");
}

/// The `walk: n file(s)` count out of a summary block.
fn walked_count(stdout: &str) -> usize {
    let line = stdout
        .lines()
        .find(|l| l.starts_with("walk: "))
        .unwrap_or_else(|| panic!("the summary block names the walked-file count: {stdout}"));
    line.trim_start_matches("walk: ")
        .split(' ')
        .next()
        .and_then(|n| n.parse().ok())
        .unwrap_or_else(|| panic!("a number: {line}"))
}

/// A contributor's own ignore file is no part of the project. If it counted, an untracked document
/// would be checked on one machine and not on another. The run gets a home directory whose Git
/// configuration ignores one of the documents.
#[test]
fn a_per_user_ignore_file_does_not_decide_the_walk() {
    // The document is left untracked on purpose. Ignore rules do not touch a staged file, so with
    // one this test would pass whatever the checker does.
    let sandbox = Sandbox::new("global-ignore", "minimal");
    sandbox.write("notes/scratch.md", DANGLING);
    let home = sandbox.outside("home");
    std::fs::create_dir_all(home.join(".config/git")).expect("a fake home");
    std::fs::write(home.join(".config/git/ignore"), "scratch.md\n").expect("a global rule");
    std::fs::write(
        home.join(".gitconfig"),
        "[core]\n\texcludesFile = ~/.config/git/ignore\n",
    )
    .expect("a global configuration");

    let config = home.join(".config");
    let env: Vec<(&str, &Path)> = vec![("HOME", home.as_path()), ("XDG_CONFIG_HOME", &config)];
    let (out, stderr, code) = run_with_env(&sandbox.dir, &["check"], &env);
    assert_eq!(code, 1, "the document stays live: {out}{stderr}");
    assert!(out.contains("no-such-thing"), "{out}");

    // The same count without that home directory.
    let (plain, _, _) = sandbox.run(&["check"]);
    assert_eq!(walked_count(&out), walked_count(&plain));
}

/// The checker asks Git about the repository that the project's directory lies in, whatever
/// repository the caller's environment names. See `design@git@repository-variables-dropped`.
#[test]
fn a_git_dir_in_the_environment_does_not_redirect_the_walk() {
    let sandbox = Sandbox::new("git-dir-env", "dirhome");
    let other = sandbox.outside("other");
    std::fs::create_dir_all(&other).expect("the other directory");
    for args in [&["init", "-q"][..], &["add", "f"][..]] {
        if args[0] == "add" {
            std::fs::write(other.join("f"), "x\n").expect("a file of the other repository");
        }
        let out = Command::new("git")
            .args(args)
            .current_dir(&other)
            .output()
            .expect("git runs");
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
    let (out, stderr, code) = sandbox.run(&["check"]);
    assert_eq!(code, 0, "the project passes: {out}{stderr}");
    for variable in ["GIT_DIR", "GIT_COMMON_DIR"] {
        let (out, stderr, code) =
            run_with_env(&sandbox.dir, &["check"], &[(variable, &other.join(".git"))]);
        assert_eq!(
            code, 0,
            "{variable} names another repository: {out}{stderr}"
        );
    }
    let (out, stderr, code) = run_with_env(&sandbox.dir, &["check"], &[("GIT_WORK_TREE", &other)]);
    assert_eq!(code, 0, "GIT_WORK_TREE names another tree: {out}{stderr}");
}

/// If the working directory is gone, the error says that this is what could not be read. The test
/// is for Linux, where a program can start in a removed directory and then fails to ask for its
/// path, per `design@knowledge-architect@platform-skips`.
#[cfg(target_os = "linux")]
#[test]
fn a_working_directory_that_is_gone_is_exit_two_naming_it() {
    let scratch = tempfile::TempDir::with_prefix("klarch-gone-cwd-").expect("a scratch directory");
    let dir = scratch.path().join("gone");
    std::fs::create_dir(&dir).expect("the directory");
    // The shell enters the directory, removes it and starts the binary there.
    let out = Command::new("sh")
        .arg("-c")
        .arg("cd \"$1\" && rmdir \"$1\" && exec \"$2\" list")
        .arg("sh")
        .arg(&dir)
        .arg(crate::support::klarch())
        .output()
        .expect("the shell runs");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(2), "{stderr}");
    assert!(!dir.exists(), "the shell removed the directory");
    assert!(
        stderr.contains("error: cannot read the working directory: "),
        "{stderr}"
    );
}

/// These commands can write, and a test that runs one in its own process would otherwise change this
/// checkout. If one of them went back to the working directory, its refusal would name another
/// place. The files called Cargo.toml make `init` refuse in both.
#[test]
fn a_command_that_writes_starts_from_the_given_directory() {
    let outside = tempfile::TempDir::with_prefix("klarch-given-").unwrap();
    let dir = outside.path();
    std::fs::write(dir.join("Cargo.toml"), "").unwrap();
    for args in [
        &["history", "backups"][..],
        &["mutate", "restore"],
        &["init", "Cargo.toml", "--name", "demo"],
    ] {
        let why = refusal_in(dir, args);
        assert!(why.contains(dir.to_str().unwrap()), "{args:?}: {why}");
    }
    let sandbox = Sandbox::new("given", "core");
    let why = sandbox.refusal(&["new-component", ".git/part", "--description", "A part"]);
    assert!(why.contains("`.git/part` lies in a git directory"), "{why}");
    // Outside a project `history` runs without a manifest, and would not look at the pin.
    pin_copy_to(&sandbox, "0.0.1");
    let why = sandbox.refusal(&["history", "backups"]);
    assert!(why.contains("0.0.1"), "{why}");
}

/// Someone makes a trial repository inside a project, and the search for a manifest finds the
/// project around it. `check --fix` once wrote there, and `commits` said PASSED about the newest
/// commit of that project, per `design@cli@a-manifest-above-the-work-tree-is-another-repository-s`.
#[test]
fn no_command_acts_on_the_project_around_another_repository() {
    let sandbox = Sandbox::new("around", "core");
    sandbox.git(&["commit", "-qm", "the project"]);
    let trial = sandbox.path("trial");
    std::fs::create_dir(&trial).unwrap();
    sandbox.git(&["init", "-q", "trial"]);
    let before = tree_bytes(&sandbox.dir);
    for args in [
        &["check", "--fix"][..],
        &["commits"],
        &["generate"],
        &["setup", "--apply"],
        &["new-component", "part", "--description", "A part"],
        &["show", "register@goal"],
        &["worktree", "list"],
    ] {
        for dir in [&trial, &trial.join(".git")] {
            let (out, err, code) = run_in(dir, args);
            assert_eq!(code, 2, "{args:?} in {dir:?}: {out}{err}");
            assert!(err.contains("another Git work tree"), "{args:?}: {err}");
            assert_eq!(out, "", "{args:?}");
        }
    }
    assert_eq!(before, tree_bytes(&sandbox.dir));
    // A hook sets this variable, and Git is then not asked which repository this is.
    let (out, err, code) = run_with_env(
        &trial.join(".git"),
        &["check", "--fix"],
        &[("GIT_INDEX_FILE", Path::new("index"))],
    );
    assert_eq!(code, 2, "{out}{err}");
    assert_eq!(before, tree_bytes(&sandbox.dir));

    // The project's own `.git` directory belongs to no other repository. The trial goes first, since
    // no lookup answers while Git lists a repository whose files nobody reads.
    std::fs::remove_dir_all(&trial).unwrap();
    let (out, err, code) = run_in(&sandbox.path(".git"), &["show", "register@goal"]);
    assert_eq!(code, 0, "{out}{err}");
}

/// The manifest around a trial repository can be one this version cannot read. It is another
/// repository's, so it stops nothing here and its errors are not the reader's to repair.
#[test]
fn an_unreadable_manifest_around_another_repository_does_not_matter_there() {
    let sandbox = Sandbox::new("around-unreadable", "core");
    std::fs::write(sandbox.path("knowledge-architect.toml"), "[project\n").unwrap();
    std::fs::create_dir(sandbox.path("trial")).unwrap();
    sandbox.git(&["init", "-q", "trial"]);
    let trial = sandbox.path("trial");
    let (out, err, code) = run_in(&trial, &["history", "backups"]);
    assert_eq!(code, 0, "{out}{err}");
    let (out, err, code) = run_in(&trial, &["check"]);
    assert_eq!(code, 2, "{out}{err}");
    assert!(err.contains("another Git work tree"), "{err}");
    // In the project itself the manifest is what has to be repaired.
    let (out, err, code) = sandbox.run(&["history", "backups"]);
    assert_eq!(code, 2, "{out}{err}");
    assert!(err.contains("TOML parse error"), "{err}");
}

/// Set when [`locate_refuses_the_project_around_another_repository`] starts this test executable.
const LOCATE_CHILD: &str = "KNOWLEDGE_ARCHITECT_BINARY_TEST_LOCATE_CHILD";

/// Not a test of its own. [`locate_refuses_the_project_around_another_repository`] starts it.
#[test]
fn locate_child_entry() {
    if std::env::var_os(LOCATE_CHILD).is_some() {
        match knowledge_architect::cli::locate() {
            Ok(manifest) => println!("located {}", manifest.root().display()),
            Err(why) => println!("refused {why}"),
        }
    }
}

/// A project's own command finds its project with `cli::locate`. It would otherwise work on the
/// project around a trial repository. `locate` reads the working directory of its process, so it
/// runs in one of its own.
#[test]
fn locate_refuses_the_project_around_another_repository() {
    let sandbox = Sandbox::new("locate-around", "core");
    std::fs::create_dir(sandbox.path("trial")).unwrap();
    sandbox.git(&["init", "-q", "trial"]);
    let located = |dir: &Path| {
        let out = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "environment::locate_child_entry", "--nocapture"])
            .env(LOCATE_CHILD, "1")
            .current_dir(dir)
            .output()
            .unwrap();
        String::from_utf8_lossy(&out.stdout).into_owned()
    };
    let project = located(&sandbox.path("docs"));
    assert!(project.contains("located "), "{project}");
    let trial = located(&sandbox.path("trial"));
    assert!(trial.contains("refused the nearest project is"), "{trial}");
    assert!(trial.contains("another Git work tree"), "{trial}");
}

/// A commit made through `Sandbox::git` carries the sandbox's identity, so no test depends on the
/// machine having one.
#[test]
fn a_sandbox_commit_carries_the_sandbox_identity() {
    let sandbox = Sandbox::new("sandbox-identity", "core");
    sandbox.git(&["commit", "-qm", "identity"]);
    let out = Command::new("git")
        .args(["log", "-1", "--format=%an <%ae> %cn <%ce>"])
        .current_dir(&sandbox.dir)
        .output()
        .expect("git runs");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "fixture <fixture@example.invalid> fixture <fixture@example.invalid>"
    );
}
