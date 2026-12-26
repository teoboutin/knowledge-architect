//! A program built from another checkout, and a project that pins another version. See
//! `design@check@a-foreign-build-is-refused` and `design@check@installed-binary-version-check`.

use crate::support::fixtures::*;
use crate::support::Sandbox;
use crate::{linked_crates, pin_copy_to};

/// A binary built from another checkout would judge this tree with that checkout's rules, and write
/// that checkout's texts into it. Someone who only reads can use the binary at hand. See
/// `design@check@a-foreign-build-is-refused`.
///
/// The sandbox stands for the second checkout. It holds a crate with the binary's package name at
/// the place that `cli` has in this repository.
#[test]
fn a_tree_holding_the_tool_at_another_path_than_the_binarys_is_refused() {
    let sandbox = Sandbox::seeded(
        "foreign-build",
        "minimal",
        &[(
            "crates/cli/Cargo.toml",
            "[package]\nname = \"knowledge-architect\"\n",
        )],
    );
    let move_commits = [
        "history",
        "move-commits",
        "--onto",
        "HEAD",
        "--base",
        "HEAD",
    ];
    // These commands judge by the rules of the build or write its texts. Those below read, or work
    // on what belongs to no checkout. Nothing asks for a new command here, so add it to one of the
    // two lists.
    for command in [
        &["check"][..],
        &["check", "--fix"],
        &["check", "--staged"],
        &["commits"],
        &["model"],
        &["generate"],
        &["setup", "--apply"],
        &["migration", "registers"],
        &["new-component", "part", "--description", "A part"],
        &move_commits,
        &["history", "squash-scattered", "--fixups", "--base", "HEAD"],
    ] {
        let (out, stderr, code) = sandbox.run(command);
        assert_eq!(code, 2, "{command:?}: {out}{stderr}");
        assert!(stderr.contains("built from another checkout"), "{stderr}");
        // The binary has the profile of this test.
        let clean = if cfg!(debug_assertions) {
            "`cargo clean -p "
        } else {
            "`cargo clean --release -p "
        };
        assert!(stderr.contains(clean), "{stderr}");
        for (package, _) in linked_crates() {
            assert!(
                stderr.contains(&format!(" -p {package} "))
                    || stderr.contains(&format!(" -p {package}`")),
                "{package}: {stderr}"
            );
        }
        assert!(out.is_empty(), "nothing ran: {out}");
    }
    // Our own repository pins `"self"`, which no build of another checkout satisfies.
    for pin in [knowledge_architect::CHECKER_VERSION, "self"] {
        pin_copy_to(&sandbox, pin);
        for command in [
            &["list", "issue"][..],
            &["show", "register@goal"],
            &["id", "a-free-id"],
            &["list"],
            &["search", "goal"],
            &["partition", "design"],
            &["worktree", "list"],
            &["history", "backups"],
        ] {
            let (out, stderr, code) = sandbox.run(command);
            assert!(
                code != 2 && stderr.is_empty(),
                "{pin} {command:?}: {code} {out}{stderr}"
            );
        }
    }
}

/// Any other linked crate gives another checkout away as well.
#[test]
fn a_tree_holding_a_linked_library_at_another_path_than_the_binarys_is_refused() {
    for (package, directory) in linked_crates() {
        let manifest = format!("[package]\nname = \"{package}\"\n");
        let path = format!("{directory}/Cargo.toml");
        let sandbox = Sandbox::seeded(&package, "minimal", &[(&path, &manifest)]);
        let why = sandbox.refusal(&["check"]);
        assert!(
            why.contains(&format!("its `{package}` was compiled at")),
            "{why}"
        );
    }
}

/// Each reason to refuse a pin has a message of its own, per
/// `design@check@installed-binary-version-check`.
#[test]
fn a_copy_whose_pin_this_binary_does_not_satisfy_refuses_the_run() {
    let version = env!("CARGO_PKG_VERSION");
    let sandbox = Sandbox::new("pin-refusal", "minimal");
    let (out, err, code) = sandbox.run(&["check"]);
    assert_eq!(code, 0, "the pinned copy passes: {out}{err}");
    for (value, opening) in [
        (
            "99.0.0".to_string(),
            format!("this binary runs knowledge-architect {version}, older than the 99.0.0 the manifest pins"),
        ),
        (
            "0.0.1".to_string(),
            format!("this binary runs knowledge-architect {version}, newer than the 0.0.1 the manifest pins"),
        ),
        (
            "fixture".to_string(),
            "\"fixture\" is only valid for a mock project inside a library this binary links".to_string(),
        ),
        (
            "self".to_string(),
            "\"self\" is only valid where the checker is built from this tree".to_string(),
        ),
    ] {
        let copy = Sandbox::new(&format!("pin-refusal-{value}"), "minimal");
        pin_copy_to(&copy, &value);
        let (out, err, code) = copy.run(&["check"]);
        assert_eq!(code, 2, "{value}: {out}{err}");
        assert!(err.contains(&opening), "{value}: {err}");
    }
}

/// A command that only reads complains about the missing key too, and not `check` alone.
#[test]
fn a_manifest_without_the_key_refuses_every_command() {
    let sandbox = Sandbox::new("pin-absent", "minimal");
    pin_copy_to(&sandbox, "");
    for args in [
        &["check"][..],
        &["show", "design@minimal@nothing"],
        &["model"],
    ] {
        let err = sandbox.refusal(args);
        assert!(
            err.contains("[project] checker-version is absent"),
            "{args:?}: {err}"
        );
    }
}

/// `setup` over a project that pins another version refuses before it writes anything.
#[test]
fn setup_refuses_another_version_and_writes_nothing() {
    let sandbox = Sandbox::new("pin-install", "minimal");
    pin_copy_to(&sandbox, "0.0.1");
    let before = tree_bytes(&sandbox.dir);
    let (out, err, code) = sandbox.run(&["setup", "--apply"]);
    assert_eq!(code, 2, "{out}{err}");
    assert!(
        err.contains("newer than the 0.0.1 the manifest pins"),
        "{err}"
    );
    assert_eq!(before, tree_bytes(&sandbox.dir));
}

/// Over a second checkout that also pins another version, the message names the checkout and not
/// the version.
#[test]
fn a_foreign_build_is_refused_before_its_pin_is_read() {
    let sandbox = Sandbox::seeded(
        "foreign-before-pin",
        "minimal",
        &[(
            "crates/cli/Cargo.toml",
            "[package]\nname = \"knowledge-architect\"\n",
        )],
    );
    pin_copy_to(&sandbox, "0.0.1");
    let why = sandbox.refusal(&["check"]);
    assert!(why.contains("built from another checkout"), "{why}");
    assert!(!why.contains("the manifest pins"), "{why}");
}

/// A manifest written for a later version can hold a key this one does not know. The reader has to
/// learn that the program is too old, and not only that a field is wrong.
#[test]
fn a_manifest_of_a_later_version_is_refused_by_its_version_first() {
    let sandbox = Sandbox::new("pin-later", "minimal");
    let manifest = std::fs::read_to_string(sandbox.path("knowledge-architect.toml")).unwrap();
    sandbox.write(
        "knowledge-architect.toml",
        &manifest.replacen("[project]\n", "[project]\nfrom-the-future = true\n", 1),
    );
    pin_copy_to(&sandbox, "99.0.0");
    let err = sandbox.refusal(&["check"]);
    let version = err.find("older than the 99.0.0 the manifest pins");
    let field = err.find("unknown field `from-the-future`");
    assert!(version.is_some() && version < field, "{err}");
}
