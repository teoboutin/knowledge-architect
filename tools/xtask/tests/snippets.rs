//! Every Rust file that `klarch` gives to a new project has to be compiled here, through an example
//! that includes it. `path@testing@tests/scaffold.rs` tries the generated project itself.

use std::path::Path;

// Ties this test to its checkout, per `design@knowledge-architect@a-build-is-tied-to-its-checkout`.
// This package has no library that would.
const _: Option<&str> = option_env!("KNOWLEDGE_ARCHITECT_CHECKOUT");

#[test]
fn every_rust_snippet_is_included_by_an_example() {
    let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let snippets = crate_dir.join("../../crates/cli/src/create/scaffold");
    let examples = crate_dir.join("examples");
    let mut included = String::new();
    for entry in std::fs::read_dir(&examples).expect("examples/ is readable") {
        let path = entry.expect("examples/ is readable").path();
        included.push_str(&std::fs::read_to_string(&path).expect("an example is readable"));
    }
    let mut missing = Vec::new();
    for entry in std::fs::read_dir(&snippets).expect("snippets/ is readable") {
        let name = entry.expect("snippets/ is readable").file_name();
        let name = name.to_str().expect("a UTF-8 file name");
        if !name.ends_with(".rs") {
            continue;
        }
        let line = format!("include!(\"../../../crates/cli/src/create/scaffold/{name}\");");
        if !included.lines().any(|l| l.trim() == line) {
            missing.push(name.to_owned());
        }
    }
    assert!(
        missing.is_empty(),
        "snippets no example of xtask includes: {missing:?}"
    );
}
