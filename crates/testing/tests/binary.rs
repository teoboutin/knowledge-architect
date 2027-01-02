//! `klarch`, run as a caller runs it, with no extension registered. The tests here look at exit
//! codes, printed text, arguments and the environment. What a check finds or a command writes is
//! compared as values in `path@testing@tests/check_outcome.rs` and its modules, per
//! `design@testing@where-a-new-test-goes`, and what a lookup answers in
//! `path@testing@tests/lookups.rs`.
//!
//! Some tests have a namesake there. The name covers both, so here it can promise more than the
//! test checks, for example that nothing was written.
//!
//! A test over a mock runs in a copy, which pins this binary's version. The binary refuses the
//! `"fixture"` of the mock itself, per `design@check@self-and-fixture-pins-are-confirmed-by-the-build`.
//!
//! A file at the root of tests/ is a program of its own, so the modules under
//! `path@testing@tests/binary/` are named by their paths.

mod support;

#[path = "binary/environment.rs"]
mod environment;
#[path = "binary/output.rs"]
mod output;
#[path = "binary/refusals.rs"]
mod refusals;
#[path = "binary/staged.rs"]
mod staged;

use std::path::Path;
use support::Sandbox;

/// Every crate of ours that the program links, with its directory in this checkout. They are the
/// dependencies of `cli`, and `cli` itself. `klarch::run` holds the same list by hand, and the tests
/// that read this one fail if a crate is missing there or is paired with another directory.
fn linked_crates() -> Vec<(String, String)> {
    let manifest = std::fs::read_to_string(checkout().join("crates/cli/Cargo.toml")).unwrap();
    let manifest: toml::Table = manifest.parse().expect("the manifest of cli");
    let mut crates = vec![("knowledge-architect".to_string(), "crates/cli".to_string())];
    for (package, dependency) in manifest["dependencies"].as_table().expect("a table") {
        if let Some(path) = dependency.get("path").and_then(toml::Value::as_str) {
            let path = path.strip_prefix("../").expect("a crate beside cli");
            crates.push((package.clone(), format!("crates/{path}")));
        }
    }
    assert!(crates.len() > 1, "{crates:?}");
    crates
}

/// The root of this repository.
fn checkout() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("crates/testing sits two levels below the root")
}

/// Writes the copy's `checker-version` as `value`, or removes the line if `value` is empty.
/// `Sandbox::write` would pin this binary's version instead.
fn pin_copy_to(sandbox: &Sandbox, value: &str) {
    let path = sandbox.path("knowledge-architect.toml");
    let text = std::fs::read_to_string(&path).expect("the manifest");
    let line = format!("checker-version = \"{}\"", env!("CARGO_PKG_VERSION"));
    assert_eq!(text.matches(&line).count(), 1, "{text}");
    let replaced = if value.is_empty() {
        text.replace(&format!("{line}\n"), "")
    } else {
        text.replace(&line, &format!("checker-version = \"{value}\""))
    };
    std::fs::write(&path, replaced).expect("the manifest is rewritten");
}
