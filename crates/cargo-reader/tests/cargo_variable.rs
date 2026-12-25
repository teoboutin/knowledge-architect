//! Keep this test alone in its binary. It sets `CARGO` for the whole process, and a test beside it
//! would run the Cargo named here.

use knowledge_architect_cargo_reader::{run_metadata, MetadataError};

/// The error has to name the program that `CARGO` names, or a reader would look at the wrong Cargo.
#[test]
fn the_cargo_named_by_the_variable_runs_and_a_failure_names_it() {
    let dir = tempfile::TempDir::with_prefix("klarch-cargo-reader-variable-")
        .expect("a scratch directory");
    let missing = dir.path().join("no-such-cargo");
    std::env::set_var("CARGO", &missing);
    let why = run_metadata(dir.path(), &["--offline"]).expect_err("no such program");
    let MetadataError::Spawn { command, .. } = &why else {
        panic!("not a failure to start: {why}");
    };
    assert_eq!(
        command,
        &format!(
            "{} metadata --format-version 1 --offline",
            missing.display()
        )
    );
}
