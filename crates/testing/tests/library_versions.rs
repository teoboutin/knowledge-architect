//! `check` compares the versions of our tools in the lock file with the pin in the manifest, per
//! `design@check@library-versions-compared`. An older gates library lacks some gates, and nothing
//! else would say so.

mod support;

use support::Sandbox;

const PINNED: &str = env!("CARGO_PKG_VERSION");
const OLD: &str = "0.0.1";

/// A lock file with our tools at the pinned version, except those in `old`, which have the old one.
/// The four suffixes stand again in two tests below. If `check` compares another tool, add it by
/// hand in all three places.
fn lock(old: &[&str]) -> String {
    let mut text = "version = 4\n\n[[package]]\nname = \"clap\"\nversion = \"4.5.0\"\n".to_string();
    for name in ["", "-gates", "-mutate", "-testing"] {
        let version = if old.contains(&name) { OLD } else { PINNED };
        text.push_str(&format!(
            "\n[[package]]\nname = \"knowledge-architect{name}\"\nversion = \"{version}\"\n"
        ));
    }
    text
}

fn project(tag: &str, file: &str, text: &str) -> Sandbox {
    Sandbox::seeded(tag, "core", &[(file, text)])
}

/// What a run prints, once it exited with `code`.
fn check(sandbox: &Sandbox, args: &[&str], code: i32) -> String {
    let (out, err, exit) = sandbox.run(args);
    assert_eq!(exit, code, "{out}{err}");
    out
}

#[test]
fn each_tool_left_at_another_version_is_a_finding() {
    let sandbox = project("left-behind", "Cargo.lock", &lock(&[]));
    let out = check(&sandbox, &["check"], 0);
    assert!(out.contains(", versions\n"), "{out}");
    for name in ["", "-gates", "-mutate", "-testing"] {
        sandbox.write("Cargo.lock", &lock(&[name]));
        let out = check(&sandbox, &["check"], 1);
        let tool = format!("knowledge-architect{name}");
        for text in [
            format!("Cargo.lock  `{tool}` is {OLD}, and checker-version"),
            format!("require version `={PINNED}`"),
            format!("`cargo tree -i {tool}@{OLD}`"),
            "1 finding above".to_string(),
        ] {
            assert!(out.contains(&text), "{text}: {out}");
        }
        assert!(!out.contains("delete it"), "{out}");
    }
}

/// Cargo ignores the lock file of a crate that joined a workspace, and `cargo fetch` leaves it as
/// it is, so the finding says what else to do.
#[test]
fn a_lock_file_below_the_root_may_be_a_leftover() {
    let sandbox = project("leftover", "xtask/Cargo.lock", &lock(&["-gates"]));
    let out = check(&sandbox, &["check"], 1);
    assert!(
        out.contains("does not use this lock file: delete it"),
        "{out}"
    );
}

/// The staged tree and a commit are judged by their own files and their own pin. So a commit made
/// before an upgrade, whose tools agree with each other, stays sound after it.
#[test]
fn a_tree_in_git_is_judged_by_what_it_holds() {
    let sandbox = project("in-git", "Cargo.lock", &lock(&["-gates"]));
    sandbox.git(&["commit", "-q", "-m", "[core-mock] Drift"]);
    sandbox.write("Cargo.lock", &lock(&[]));
    check(&sandbox, &["check"], 0);
    check(&sandbox, &["check", "--staged"], 1);
    check(&sandbox, &["commits", "HEAD"], 1);

    let manifest = sandbox.path("knowledge-architect.toml");
    let current = std::fs::read_to_string(&manifest).expect("the manifest");
    let key = |version: &str| format!("checker-version = \"{version}\"");
    std::fs::write(&manifest, current.replace(&key(PINNED), &key(OLD))).expect("the old pin");
    sandbox.write("Cargo.lock", &lock(&["", "-gates", "-mutate", "-testing"]));
    sandbox.stage();
    sandbox.git(&["commit", "-q", "-m", "[core-mock] Before the upgrade"]);
    std::fs::write(&manifest, &current).expect("the new pin");
    sandbox.write("Cargo.lock", &lock(&[]));
    check(&sandbox, &["commits", "HEAD~1..HEAD"], 0);
}

/// Nothing is said where nothing can be compared, or where the project keeps another version on
/// purpose and leaves the lock file out of the walk.
#[test]
fn a_project_with_nothing_to_compare_gets_no_finding() {
    let asks = format!("[dependencies]\nknowledge-architect-gates = \"={OLD}\"\n");
    let on_purpose = project("on-purpose", "Cargo.lock", &lock(&["-gates"]));
    let manifest =
        std::fs::read_to_string(on_purpose.path("knowledge-architect.toml")).expect("the manifest");
    let left_out = manifest.replacen("skip-files = [", "skip-files = [\"Cargo.lock\", ", 1);
    assert_ne!(left_out, manifest);
    on_purpose.write("knowledge-architect.toml", &left_out);
    for sandbox in [
        on_purpose,
        project("no-lock", "xtask/Cargo.toml", &asks),
        project("conflict", "Cargo.lock", "<<<<<<< HEAD\n"),
    ] {
        let out = check(&sandbox, &["check"], 0);
        assert!(!out.contains("versions"), "{out}");
    }
}
