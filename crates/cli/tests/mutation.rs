//! Exercise the standard executable in a repository with no project manifest.
#![cfg(unix)]
use std::{fs, process::Command};

#[test]
fn standalone_run_and_recovery() {
    let dir = tempfile::tempdir().unwrap();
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
    assert_eq!(restore().status.code(), Some(2));
    assert_eq!(fs::read_to_string(&file).unwrap(), "changed\n");
    fs::write(&record, saved).unwrap();
    assert!(restore().status.success());
    assert_eq!(fs::read_to_string(&file).unwrap(), "original\n");
}
