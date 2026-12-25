//! A crate whose Cargo.toml has no `include` ships every file of its directory, tests and design
//! documents too, and the other gates pass. See
//! `design@knowledge-architect@package-include-whitelist`.

use std::path::Path;

/// The crates come from the members of the workspace. A listing of crates/ would miss those in
/// directories below another crate.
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
