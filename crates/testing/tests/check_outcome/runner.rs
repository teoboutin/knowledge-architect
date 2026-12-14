//! The runs of the checker's commands over the library, as the binary's dispatch makes them: the
//! manifest found from a directory, configured with no extension, and the command given no
//! checker directory.

#![allow(dead_code)]

use std::path::Path;

use knowledge_architect_check::commands::{
    self, CheckMode, CheckOutcome, CommitsOutcome, IndexMode, IndexOutcome, InstallOutcome,
};
use knowledge_architect_check::extension::configure;
use knowledge_architect_check::Manifest;

/// The manifest of the project found from `dir`, configured as the binary configures it with no
/// extension.
pub fn manifest(dir: &Path) -> Manifest {
    let mut manifest = Manifest::find(dir).unwrap_or_else(|e| panic!("a manifest: {e}"));
    configure(&mut manifest, &mut []);
    manifest
}

/// `check` in `mode` over the project found from `dir`, or its could-not-run message.
pub fn check(dir: &Path, mode: CheckMode) -> Result<CheckOutcome, String> {
    commands::check(&manifest(dir), mode, &[], &mut [])
}

/// `commits <range>` over the project found from `dir`, or its could-not-run message.
pub fn commits(dir: &Path, range: &str) -> Result<CommitsOutcome, String> {
    commits_over(dir, Some(range), None)
}

/// `commits`, over `range` or HEAD alone, with `--base` where `base` is given, over the project
/// found from `dir`, or its could-not-run message.
pub fn commits_over(
    dir: &Path,
    range: Option<&str>,
    base: Option<&str>,
) -> Result<CommitsOutcome, String> {
    commands::commits(&manifest(dir), range, base, &[], &mut [])
}

/// `index` in `mode` over the project found from `dir`, or its could-not-run message.
pub fn index(dir: &Path, mode: IndexMode) -> Result<IndexOutcome, String> {
    commands::index(&manifest(dir), mode, &[], &mut [])
}

/// `install-agent-skills` over the project found from `dir`, or its could-not-run message.
pub fn install(dir: &Path) -> Result<InstallOutcome, String> {
    commands::install_agent_skills(&manifest(dir))
}
