//! What each published crate's package holds, read from its Cargo.toml: a crate that declares no
//! `include` ships every file of its directory, and passes every other gate.

use std::path::Path;

/// The claim of the first sentence of `design@knowledge-architect@package-include-whitelist`: each
/// crate under crates/ declares `include` in its Cargo.toml, a list that is not empty. Without it,
/// Cargo packages every file of the crate's directory, its test fixtures and design documents
/// included. The check named `changelog` does not hold this: it asks only that the package holds the
/// crate's CHANGELOG.md, which a crate with no `include` does.
///
/// The crates are the workspace's members, since a component can hold other crates in directories
/// below its own. A listing of crates/ alone misses those.
#[test]
fn every_crate_under_crates_declares_include() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let table = |path: &Path| -> toml::Table {
        std::fs::read_to_string(path)
            .expect("the Cargo.toml is readable")
            .parse()
            .expect("the Cargo.toml is TOML")
    };
    let workspace = table(&root.join("Cargo.toml"));
    let members = workspace["workspace"]["members"]
        .as_array()
        .expect("the workspace lists its members");
    let mut nested = 0;
    for member in members {
        let member = member.as_str().expect("a member is a path");
        let Some(below) = member.strip_prefix("crates/") else {
            continue;
        };
        let manifest = table(&root.join(member).join("Cargo.toml"));
        let include = manifest["package"]
            .get("include")
            .and_then(|include| include.as_array());
        assert!(
            include.is_some_and(|include| !include.is_empty()),
            "{member} declares no `include` list"
        );
        nested += usize::from(below.contains('/'));
    }
    assert!(nested > 0, "no crate was read below another directory");
}
