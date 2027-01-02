//! `klarch` over a project inside the directory of a library it links, per
//! `design@check@self-and-fixture-pins-are-confirmed-by-the-build`.
//!
//! This has to stay in `cli`. The mock projects of `testing` lie in no library that `klarch` links, so
//! their tests cannot see whether the program passes on the list of its own source.

use std::path::Path;
use std::process::Command;

/// `"fixture"` is accepted for a project inside a library that `klarch` links.
#[test]
fn a_project_inside_a_linked_library_passes_the_pin_with_fixture() {
    // Git ignores this directory, so a run that is killed leaves nothing for a check of this tree to
    // read.
    let target = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    std::fs::create_dir_all(&target).expect("the ignored directory");
    let scratch = tempfile::TempDir::with_prefix_in("klarch-fixture-pin-", &target)
        .expect("a scratch project");
    std::fs::write(
        scratch.path().join("knowledge-architect.toml"),
        "[project]\nchecker-version = \"fixture\"\nname = \"pin-mock\"\ncomponents = []\n\n[walk]\nskip-dirs = []\nskip-files = []\n\n[agents]\nharness = []\n",
    )
    .expect("a manifest");
    let init = Command::new("git")
        .args(["init", "-q"])
        .env_remove("GIT_DIR")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_WORK_TREE")
        .current_dir(scratch.path())
        .status()
        .expect("git runs");
    assert!(init.success());
    let out = Command::new(env!("CARGO_BIN_EXE_klarch"))
        .arg("model")
        .current_dir(scratch.path())
        .output()
        .expect("the binary runs");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(!err.contains("checker-version"), "{err}");
    // `model` runs over a project without documents too. A refusal is 2.
    assert_eq!(out.status.code(), Some(0), "{err}");
}
