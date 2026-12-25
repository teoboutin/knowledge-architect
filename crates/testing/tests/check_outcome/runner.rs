//! Runs the checker's commands from the library as `klarch` does, with no extension. They get no
//! directory of checker source either, so no file counts as the checker's own.

#![allow(dead_code)]

use std::path::Path;

use knowledge_architect_check::commands::{
    self, CheckMode, CheckOutcome, CommitsOutcome, IndexMode, IndexOutcome,
};
use knowledge_architect_check::extension::configure;
use knowledge_architect_check::Manifest;

/// The manifest of the project at or above `dir`, as the binary configures it without an extension.
pub fn manifest(dir: &Path) -> Manifest {
    let mut manifest = Manifest::find(dir).unwrap_or_else(|e| panic!("a manifest: {e}"));
    configure(&mut manifest, &mut []);
    manifest
}

/// `check` in `mode`. The error says why it could not run.
pub fn check(dir: &Path, mode: CheckMode) -> Result<CheckOutcome, String> {
    commands::check(&manifest(dir), mode, &[], &mut [])
}

/// `commits <range>`. The error says why it could not run.
pub fn commits(dir: &Path, range: &str) -> Result<CommitsOutcome, String> {
    commits_over(dir, Some(range), None)
}

/// `commits` over `range`, or over HEAD alone, with `--base` if `base` is given. The error says why
/// it could not run.
pub fn commits_over(
    dir: &Path,
    range: Option<&str>,
    base: Option<&str>,
) -> Result<CommitsOutcome, String> {
    commands::commits(&manifest(dir), range, base, &[], &mut [])
}

/// `generate`, with `--staged` if `mode` says so. The error says why it could not run.
pub fn index(dir: &Path, mode: IndexMode) -> Result<IndexOutcome, String> {
    commands::index(&manifest(dir), mode, &[], &mut [])
}
