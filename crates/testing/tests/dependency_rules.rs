//! Rules about our own dependencies. A dependency against one of them builds and passes every other
//! gate.

use std::path::Path;
use std::process::Command;

/// The packages that `package` needs, directly or not, as `cargo tree` prints them.
/// Dev-dependencies are left out, since no user of the crate builds them.
fn normal_tree(package: &str) -> String {
    let cargo = std::env::var_os("CARGO").expect("cargo sets CARGO for a test it runs");
    let out = Command::new(cargo)
        .args(["tree", "-e", "normal", "-p", package])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("cargo runs");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// The crates that read and query the record must build without the checker. See
/// `design@model@no-check-below-the-model` and `design@query@query-builds-without-the-checker`.
#[test]
fn no_crate_below_the_tools_depends_on_the_checks() {
    for package in ["knowledge-architect-model", "knowledge-architect-query"] {
        let tree = normal_tree(package);
        assert!(!tree.contains("knowledge-architect-check"), "{tree}");
    }
}

/// No other crate names this one, not even as a dev-dependency. The graph would have a cycle, or a
/// build would pull in our test crate. See `design@knowledge-architect@testing-crate`.
#[test]
fn no_crate_of_the_workspace_depends_on_this_one() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let text = std::fs::read_to_string(root.join("Cargo.toml")).expect("the workspace's manifest");
    let workspace: toml::Table = text.parse().expect("TOML");
    let members = workspace["workspace"]["members"]
        .as_array()
        .expect("members");
    assert!(members.len() > 5, "{members:?}");
    for member in members {
        let member = member.as_str().expect("a path");
        if member == "crates/testing" {
            continue;
        }
        let text =
            std::fs::read_to_string(root.join(member).join("Cargo.toml")).expect("a manifest");
        let manifest: toml::Table = text.parse().expect("TOML");
        for table in ["dependencies", "dev-dependencies", "build-dependencies"] {
            let names = manifest.get(table).and_then(|t| t.as_table());
            assert!(
                !names.is_some_and(|t| t.contains_key("knowledge-architect-testing")),
                "{member} names this crate in {table}"
            );
        }
    }
}
