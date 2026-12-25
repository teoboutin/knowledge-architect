//! `klarch mutate` in a repository without a project, and with one below or around it.
use std::{fs, process::Command};

/// The command kills the run by a signal, which Windows does not have, per
/// `design@knowledge-architect@platform-skips`.
#[cfg(unix)]
#[test]
fn standalone_run_and_recovery() {
    let dir = tempfile::TempDir::with_prefix("klarch-mutate-").unwrap();
    let top = dir.path();
    assert!(Command::new("git")
        .current_dir(top)
        .args(["init", "-q"])
        .status()
        .unwrap()
        .success());
    let sub = top.join("nested");
    fs::create_dir(&sub).unwrap();
    let file = top.join("sample");
    fs::write(&file, "original\n").unwrap();
    let run = |cmd: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_klarch"))
            .current_dir(&sub)
            .args([
                "mutate",
                "run",
                "--file",
                "sample",
                "--replace",
                "original",
                "--with",
                "changed",
                "--",
            ])
            .args(cmd)
            .output()
            .unwrap()
    };
    let completed = run(&["grep", "original", "sample"]);
    assert!(completed.status.success(), "{completed:?}");
    assert!(String::from_utf8_lossy(&completed.stdout).contains("caught"));
    assert_eq!(fs::read_to_string(&file).unwrap(), "original\n");

    // Stop only this test's klarch parent, and only on the mutated tree.
    let stopped = run(&[
        "sh",
        "-c",
        "if grep -q changed sample; then kill -KILL \"$PPID\"; fi",
    ]);
    assert!(stopped.status.code().is_none(), "{stopped:?}");
    assert_eq!(fs::read_to_string(&file).unwrap(), "changed\n");
    let restore = || {
        Command::new(env!("CARGO_BIN_EXE_klarch"))
            .current_dir(&sub)
            .args(["mutate", "restore"])
            .output()
            .unwrap()
    };
    let record = knowledge_architect_mutate::record_dir(top)
        .unwrap()
        .join("root");
    let saved = fs::read(&record).unwrap();
    fs::write(&record, sub.as_os_str().as_encoded_bytes()).unwrap();
    let refused = restore();
    assert_eq!(refused.status.code(), Some(2));
    // The refusal says where to go.
    let said = String::from_utf8_lossy(&refused.stderr);
    assert!(said.contains(sub.to_str().unwrap()), "{said}");
    assert_eq!(fs::read_to_string(&file).unwrap(), "changed\n");
    fs::write(&record, saved).unwrap();
    assert!(restore().status.success());
    assert_eq!(fs::read_to_string(&file).unwrap(), "original\n");
}

/// A repository can hold a project in a subdirectory, with files of the same names as at its top.
#[test]
fn paths_start_at_the_project_as_in_a_maintenance_binary() {
    let dir = tempfile::TempDir::with_prefix("klarch-mutate-").unwrap();
    let top = dir.path();
    assert!(Command::new("git")
        .current_dir(top)
        .args(["init", "-q"])
        .status()
        .unwrap()
        .success());
    let project = top.join("project");
    let src = project.join("src");
    fs::create_dir_all(&src).unwrap();
    fs::write(project.join("knowledge-architect.toml"), "").unwrap();
    for file in [
        top.join("README.md"),
        project.join("README.md"),
        src.join("lib.rs"),
    ] {
        fs::write(file, "original\n").unwrap();
    }
    let run = |at: &std::path::Path, file: &str| {
        let out = Command::new(env!("CARGO_BIN_EXE_klarch"))
            .current_dir(at)
            .args(["mutate", "run", "--no-baseline", "--file", file])
            .args([
                "--replace",
                "original",
                "--with",
                "changed",
                "--",
                "sh",
                "-c",
            ])
            .arg("grep -H changed README.md src/lib.rs")
            .output()
            .unwrap();
        let text = [out.stdout, out.stderr].concat();
        (
            out.status.code(),
            String::from_utf8_lossy(&text).into_owned(),
        )
    };

    let (code, text) = run(&src, "README.md");
    assert_eq!(code, Some(0), "{text}");
    // Only the project has a README.md here that the mutation changed.
    assert!(text.contains("README.md:changed"), "{text}");
    let other = top.join("README.md").canonicalize().unwrap();
    let other = format!("{} is another file", other.display());
    assert!(text.contains(&other), "{text}");

    // A path completed by the shell starts at the working directory.
    let (code, text) = run(&src, "lib.rs");
    assert_eq!(code, Some(2), "{text}");
    let inside = std::path::Path::new("src").join("lib.rs");
    let inside = format!("pass --file {}", inside.display());
    assert!(text.contains(&inside), "{text}");
    let (code, text) = run(&src, "src/lib.rs");
    assert_eq!(code, Some(0), "{text}");
    assert!(!text.contains("note:"), "{text}");
}

/// A repository can lie inside a project, as a trial in its scratch directory does. The project
/// around it has files of the same names.
#[test]
fn a_project_around_the_repository_is_left_alone() {
    let dir = tempfile::TempDir::with_prefix("klarch-mutate-").unwrap();
    let outer = dir.path();
    let inner = outer.join("trial");
    fs::create_dir(&inner).unwrap();
    fs::write(outer.join("knowledge-architect.toml"), "").unwrap();
    for repository in [outer, &inner] {
        fs::write(repository.join("sample"), "original\n").unwrap();
        assert!(Command::new("git")
            .current_dir(repository)
            .args(["init", "-q"])
            .status()
            .unwrap()
            .success());
    }
    let out = Command::new(env!("CARGO_BIN_EXE_klarch"))
        .current_dir(&inner)
        .args(["mutate", "run", "--no-baseline", "--file", "sample"])
        .args(["--replace", "original", "--with", "changed"])
        .args(["--", "grep", "-q", "original", "../sample"])
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(text.contains("SURVIVED"), "{text}");
}
