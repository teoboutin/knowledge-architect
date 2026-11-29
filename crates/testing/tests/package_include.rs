//! What each published crate's package holds, read from its Cargo.toml: a crate that declares no
//! `include` ships every file of its directory, and passes every other gate.

use std::path::Path;

/// The claim of the first sentence of `design@knowledge-architect@package-include-whitelist`: each
/// crate under crates/ declares `include` in its Cargo.toml, a list that is not empty. Without it,
/// Cargo packages every file of the crate's directory, its test fixtures and design documents
/// included. The check named `changelog` does not hold this: it asks only that the package holds the
/// crate's CHANGELOG.md, which a crate with no `include` does.
#[test]
fn every_crate_under_crates_declares_include() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut seen = 0;
    for dir in std::fs::read_dir(&crates).expect("crates/ is readable") {
        let manifest = dir.expect("an entry of crates/").path().join("Cargo.toml");
        let Ok(text) = std::fs::read_to_string(&manifest) else {
            continue;
        };
        let manifest_toml: toml::Table = text.parse().expect("the crate's Cargo.toml is TOML");
        let include = manifest_toml["package"]
            .get("include")
            .and_then(|include| include.as_array());
        assert!(
            include.is_some_and(|include| !include.is_empty()),
            "{} declares no `include` list",
            manifest.display()
        );
        seen += 1;
    }
    // A walk that read no crate would pass the loop above with nothing judged.
    assert!(seen > 5, "{seen} crates read under {}", crates.display());
}
