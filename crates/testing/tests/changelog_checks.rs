//! The checks of the changelogs and the writers of the assembled file, run through the binary. The
//! project is a copy of `core` with two crates of the same version, the root's package and the
//! component `lib`. Each test needs a state that no committed mock holds.

mod support;

use support::Sandbox;

/// The `[changelog]` table of this project.
const TABLE: &str = "\n[changelog]\nassembled = \"ALL-CHANGES.md\"\ncategories = [\"Migration\", \"New features\"]\n";

/// The preamble that [`TABLE`] and the two crates prescribe for `package`.
fn preamble(package: &str) -> String {
    format!(
        "# Changelog of {package}\n\nThis file holds the entries of this crate only. The changelog \
         of the whole project is ALL-CHANGES.md in its repository.\n\nCategories, in order: \
         Migration, New features."
    )
}

/// A changelog of `package` holding `body` below its preamble.
fn changelog(package: &str, body: &str) -> String {
    format!("{}\n\n{body}", preamble(package))
}

const ROOT_BODY: &str = "## Next release\n\n- Migration, minor: the root moves.\n\n## 0.1.0\n\n- New features, minor: the root's first.\n";
const LIB_BODY: &str = "## Next release\n\n- New features, patch: the library adds\n  over two lines.\n\n## 0.1.0\n\n- Migration, minor: the library's first.\n";

/// The project of two crates, with `table` in its manifest, staged. Its assembled file is not
/// written.
fn project(tag: &str, table: &str) -> Sandbox {
    let sandbox = Sandbox::new(tag, "core");
    let manifest =
        std::fs::read_to_string(sandbox.path("knowledge-architect.toml")).expect("the manifest");
    assert_eq!(manifest.matches("components = []").count(), 1, "{manifest}");
    sandbox.write(
        "knowledge-architect.toml",
        &format!(
            "{}{table}",
            manifest.replace(
                "components = []",
                "components = [{ path = \"lib\", description = \"Test lib records\" }]"
            )
        ),
    );
    for (rel, text) in [
        ("lib/README.md", "# lib\n\nThe library crate.\n"),
        ("lib/docs/design/README.md", "# lib — design\n\nNo decision recorded yet.\n"),
        ("lib/docs/open-issues/README.md", "# Open issues — lib\n\nNothing outstanding.\n"),
        (
            "Cargo.toml",
            "[package]\nname = \"core-root\"\nversion.workspace = true\n\n[workspace]\nmembers = [\"lib\"]\n\n\
             [workspace.package]\nversion = \"0.1.0\"\n",
        ),
        (
            "lib/Cargo.toml",
            "[package]\nname = \"core-lib\"\nversion.workspace = true\ninclude = [\"/src/**\", \"/CHANGELOG.md\"]\n",
        ),
    ] {
        sandbox.write(rel, text);
    }
    sandbox.write("CHANGELOG.md", &changelog("core-root", ROOT_BODY));
    sandbox.write("lib/CHANGELOG.md", &changelog("core-lib", LIB_BODY));
    sandbox.stage();
    sandbox
}

/// The project with its assembled file written by `generate` and staged. `check` passes over it.
fn current(tag: &str) -> Sandbox {
    let sandbox = project(tag, TABLE);
    let (out, err, code) = sandbox.run(&["generate"]);
    assert_eq!(code, 0, "{out}{err}");
    sandbox.stage();
    let (out, err, code) = sandbox.run(&["check"]);
    assert_eq!(code, 0, "the project passes: {out}{err}");
    sandbox
}

fn read(sandbox: &Sandbox, rel: &str) -> String {
    std::fs::read_to_string(sandbox.path(rel)).expect("a file of the project")
}

/// A project that publishes crates and keeps changelogs of another shape, without a `[changelog]`
/// table, hears nothing of these checks and gets no assembled file. See
/// `design@check@changelog-opt-in`.
#[test]
fn a_project_that_declares_no_changelog_is_asked_nothing() {
    let sandbox = project("changelog-opt-in", "");
    let other = "# Changes\n\n### Migration\n\n* Something of another shape.\n";
    sandbox.write("CHANGELOG.md", other);
    sandbox.write("lib/CHANGELOG.md", other);
    sandbox.stage();
    let (out, err, code) = sandbox.run(&["check"]);
    assert_eq!(code, 0, "{out}{err}");
    let checked = out
        .lines()
        .find(|l| l.starts_with("checked:"))
        .expect("the line");
    assert!(!checked.contains("changelog"), "{checked}");
    let (out, err, code) = sandbox.run(&["generate"]);
    assert_eq!(code, 0, "{out}{err}");
    assert!(!sandbox.path("ALL-CHANGES.md").exists(), "{out}");
    assert_eq!(read(&sandbox, "CHANGELOG.md"), other);
}

/// A missing assembled file and a stale one are both findings. `check --fix` writes the file, which
/// is tried here on the missing one.
#[test]
fn a_missing_or_stale_assembled_file_is_a_finding_and_check_fix_writes_it() {
    let sandbox = project("changelog-assembled", TABLE);
    let (out, _, code) = sandbox.run(&["check"]);
    assert_eq!(code, 1, "{out}");
    assert!(
        out.contains("ALL-CHANGES.md  the generated file is missing"),
        "{out}"
    );
    let (out, err, code) = sandbox.run(&["check", "--fix"]);
    assert_eq!(code, 0, "{out}{err}");
    assert!(
        out.contains("fixed: wrote ALL-CHANGES.md (regenerated)"),
        "{out}"
    );
    let assembled = read(&sandbox, "ALL-CHANGES.md");
    assert_eq!(
        assembled,
        "**Generated — do not edit.** `klarch generate`\n\
         \n## Next release\n\
         \n### Migration\n\n#### core-root\n\n- minor: the root moves.\n\
         \n### New features\n\n#### core-lib\n\n- patch: the library adds\n  over two lines.\n\
         \n## 0.1.0\n\
         \n### Migration\n\n#### core-lib\n\n- minor: the library's first.\n\
         \n### New features\n\n#### core-root\n\n- minor: the root's first.\n"
    );
    sandbox.write(
        "lib/CHANGELOG.md",
        &changelog(
            "core-lib",
            &LIB_BODY.replace("the library adds", "the library adds more"),
        ),
    );
    sandbox.stage();
    let (out, _, code) = sandbox.run(&["check"]);
    assert_eq!(code, 1, "{out}");
    assert!(
        out.contains("ALL-CHANGES.md:15  the generated file is out of date"),
        "{out}"
    );
}

/// With one changelog crate nothing is assembled, though the table names a path. See
/// `design@model@assembled-changelog-from-two-crates`.
#[test]
fn with_one_changelog_crate_nothing_is_assembled() {
    let sandbox = project(
        "changelog-one-crate",
        &format!("{TABLE}components = [\"lib\"]\n"),
    );
    sandbox.write(
        "lib/CHANGELOG.md",
        &format!(
            "# Changelog of core-lib\n\nThis file holds the entries of this crate only.\n\n\
             Categories, in order: Migration, New features.\n\n{LIB_BODY}"
        ),
    );
    sandbox.stage();
    let (out, err, code) = sandbox.run(&["check"]);
    assert_eq!(code, 0, "{out}{err}");
    let (out, err, code) = sandbox.run(&["generate"]);
    assert_eq!(code, 0, "{out}{err}");
    assert!(!sandbox.path("ALL-CHANGES.md").exists(), "{out}");
}

/// A misspelt category or a line that is no entry must not stop the run early, which would hide the
/// other findings of the last phase. That phase reports each line, and `id` still answers.
#[test]
fn a_malformed_changelog_stops_no_phase() {
    let sandbox = current("changelog-malformed");
    sandbox.write(
        "lib/CHANGELOG.md",
        &changelog(
            "core-lib",
            "## Next release\n\n- Migraton, minor: a misspelt category.\nA line of no grammar.\n\n\
             ## 0.1.0\n\n- Migration, minor: the library's first.\n",
        ),
    );
    sandbox.stage();
    let (out, _, code) = sandbox.run(&["check"]);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("checked: "), "the last phase ran: {out}");
    assert!(
        out.contains("lib/CHANGELOG.md:9  `Migraton` is no category"),
        "{out}"
    );
    assert!(
        out.contains("lib/CHANGELOG.md:10  the line is no entry"),
        "{out}"
    );
    assert!(
        out.contains("write it as a version heading, `## Next release`"),
        "the repair the writers' refusal states too: {out}"
    );
    let ids = ["a-free-id".to_string()];
    let lookup = knowledge_architect_query::id(&sandbox.manifest(), &ids, &[]);
    assert!(lookup.expect("an answer").found.all_free());
}

/// A file at the assembled path without the generated header is taken for somebody's own, per
/// `design@model@assembled-changelog-written-only-if-nothing-is-lost`. No writer replaces it or writes anything else,
/// and the finding says to move it away, which the writers then accept.
#[test]
fn every_writer_refuses_over_a_file_without_the_generated_header() {
    let sandbox = current("changelog-hand-written");
    let hand = "# Changes written by hand\n";
    sandbox.write("ALL-CHANGES.md", hand);
    // The refusal also leaves an old listing alone, one that nothing generates any more.
    let index = "lib/docs/open-issues/index.md";
    let stale = "stale\n".to_string();
    sandbox.write(index, &stale);
    sandbox.stage();
    for args in [
        &["check", "--fix"][..],
        &["generate"],
        &["generate", "--staged"],
    ] {
        let (out, err, code) = sandbox.run(args);
        assert_eq!(code, 2, "{args:?}: {out}{err}");
        assert!(
            err.contains("ALL-CHANGES.md: the file at the assembled changelog's path does not open with the generated header"),
            "{args:?}: {err}"
        );
        assert!(err.contains("Nothing was written."), "{args:?}: {err}");
        assert_eq!(read(&sandbox, "ALL-CHANGES.md"), hand, "{args:?}");
        assert_eq!(read(&sandbox, index), stale, "{args:?}");
    }
    // Nothing was staged either. The index holds the bytes written by hand.
    let staged = sandbox
        .git_command(&["show", ":ALL-CHANGES.md"])
        .output()
        .expect("git runs");
    assert_eq!(String::from_utf8_lossy(&staged.stdout), hand);
    for (args, then) in [
        (&["check"][..], "generate`"),
        (&["check", "--staged"], "generate --staged`"),
    ] {
        let (out, err, code) = sandbox.run(args);
        assert_eq!(code, 1, "{args:?}: {out}{err}");
        // The finding's repair may wrap onto the lines under it.
        let flat = out.split_whitespace().collect::<Vec<_>>().join(" ");
        let repair = format!(
            "move the file away, or set `[changelog] assembled` to another path, then run `klarch {then}"
        );
        assert!(flat.contains(&repair), "{args:?}: {out}");
    }
}

/// The assembled file has no room for a line that is no entry, or for an entry of a category the
/// manifest does not declare. Every writer refuses and names the line, or a reader of the assembled
/// file would miss it.
#[test]
fn every_writer_refuses_while_a_line_would_be_omitted() {
    for (tag, body, line) in [
        (
            "changelog-refuse-unread",
            "## Next release\n\n- Migration, minor: kept.\nA line of no grammar.\n",
            10,
        ),
        (
            "changelog-refuse-category",
            "## Next release\n\n- Migration, minor: kept.\n- Nonesuch, minor: no category.\n",
            10,
        ),
    ] {
        let sandbox = current(tag);
        let before = read(&sandbox, "ALL-CHANGES.md");
        sandbox.write("lib/CHANGELOG.md", &changelog("core-lib", body));
        sandbox.stage();
        for args in [
            &["check", "--fix"][..],
            &["generate"],
            &["generate", "--staged"],
        ] {
            let (out, err, code) = sandbox.run(args);
            assert_eq!(code, 2, "{tag} {args:?}: {out}{err}");
            assert!(
                err.contains(&format!("lib/CHANGELOG.md:{line}: ")),
                "{tag} {args:?}: {err}"
            );
            assert!(
                err.contains("the assembled changelog would omit it"),
                "{err}"
            );
            assert_eq!(read(&sandbox, "ALL-CHANGES.md"), before, "{tag} {args:?}");
        }
    }
}

/// `## Next Release` with a capital R is no version heading, so its entries count as part of the
/// preamble. The assembled file would lose them, like any other extra line above the first heading.
/// Every writer refuses.
#[test]
fn every_writer_refuses_while_the_preamble_holds_a_line_the_manifest_s_lacks() {
    for (tag, text, line) in [
        (
            "changelog-refuse-misspelled",
            changelog(
                "core-lib",
                "## Next Release\n\n- New features, patch: lost.\n",
            ),
            7,
        ),
        (
            "changelog-refuse-preamble",
            changelog("core-lib", &format!("An extra paragraph.\n\n{LIB_BODY}")),
            7,
        ),
    ] {
        let sandbox = current(tag);
        let before = read(&sandbox, "ALL-CHANGES.md");
        sandbox.write("lib/CHANGELOG.md", &text);
        sandbox.stage();
        for args in [
            &["check", "--fix"][..],
            &["generate"],
            &["generate", "--staged"],
        ] {
            let (out, err, code) = sandbox.run(args);
            assert_eq!(code, 2, "{tag} {args:?}: {out}{err}");
            assert!(
                err.contains(&format!(
                    "lib/CHANGELOG.md:{line}: the line is above the first version heading"
                )),
                "{tag} {args:?}: {err}"
            );
            let flat = err.split_whitespace().collect::<Vec<_>>().join(" ");
            assert!(
                flat.contains("move the line below its version heading, as an entry, or remove it"),
                "{tag} {args:?}: {err}"
            );
            assert_eq!(read(&sandbox, "ALL-CHANGES.md"), before, "{tag} {args:?}");
            let staged = sandbox
                .git_command(&["show", ":ALL-CHANGES.md"])
                .output()
                .expect("git runs");
            assert_eq!(
                String::from_utf8_lossy(&staged.stdout),
                before,
                "{tag} {args:?}"
            );
        }
    }
}

/// If a `[walk]` row keeps a changelog out, the assembled file would lack all entries of that
/// crate. Every writer refuses and names the row.
#[test]
fn every_writer_refuses_while_a_changelog_is_kept_out() {
    let sandbox = current("changelog-refuse-kept-out");
    let before = read(&sandbox, "ALL-CHANGES.md");
    let manifest = read(&sandbox, "knowledge-architect.toml");
    sandbox.write(
        "knowledge-architect.toml",
        &manifest.replace("skip-files = []", "skip-files = [\"lib/CHANGELOG.md\"]"),
    );
    sandbox.stage();
    for args in [
        &["check", "--fix"][..],
        &["generate"],
        &["generate", "--staged"],
    ] {
        let (out, err, code) = sandbox.run(args);
        assert_eq!(code, 2, "{args:?}: {out}{err}");
        assert!(
            err.contains("lib/CHANGELOG.md: [walk] skip-files `lib/CHANGELOG.md` keeps it out"),
            "{args:?}: {err}"
        );
        assert_eq!(read(&sandbox, "ALL-CHANGES.md"), before, "{args:?}");
    }
}

/// Lines missing from a preamble cost the assembled file nothing, so `check --fix` does not refuse.
/// It leaves the changelog alone, and the finding gives the expected preamble whole.
#[test]
fn a_preamble_that_differs_is_a_finding_check_fix_does_not_repair() {
    let sandbox = current("changelog-preamble");
    let edited = format!("# Changelog of core-lib\n\n{LIB_BODY}");
    sandbox.write("lib/CHANGELOG.md", &edited);
    sandbox.stage();
    let (out, _, code) = sandbox.run(&["check", "--fix"]);
    assert_eq!(code, 1, "{out}");
    assert!(
        out.contains(
            "lib/CHANGELOG.md:1  the preamble, the lines above the first version heading, differs"
        ),
        "{out}"
    );
    let want = preamble("core-lib");
    assert!(
        out.contains(&want),
        "the repair gives the expected text whole: {out}"
    );
    assert_eq!(read(&sandbox, "lib/CHANGELOG.md"), edited);
}

/// A changelog that a `[walk]` row keeps out is there, so the finding names the row. Only one that
/// is not there is reported missing.
#[test]
fn a_changelog_a_walk_row_keeps_out_is_named_by_the_row() {
    let sandbox = current("changelog-kept-out");
    let manifest = read(&sandbox, "knowledge-architect.toml");
    sandbox.write(
        "knowledge-architect.toml",
        &manifest.replace("skip-files = []", "skip-files = [\"lib/CHANGELOG.md\"]"),
    );
    sandbox.stage();
    let (out, _, code) = sandbox.run(&["check"]);
    assert_eq!(code, 1, "{out}");
    assert!(
        out.contains("lib/CHANGELOG.md  [walk] skip-files `lib/CHANGELOG.md` keeps out the changelog of `lib`"),
        "{out}"
    );
    assert!(!out.contains("holds no CHANGELOG.md"), "{out}");
    assert!(
        out.contains("a crate's changelog is read for its structure"),
        "the repair the writers' refusal states too: {out}"
    );

    let sandbox = current("changelog-missing");
    std::fs::remove_file(sandbox.path("lib/CHANGELOG.md")).expect("the changelog");
    sandbox.stage();
    let (out, _, code) = sandbox.run(&["check"]);
    assert_eq!(code, 1, "{out}");
    assert!(
        out.contains("lib/CHANGELOG.md  the changelog crate `lib` holds no CHANGELOG.md"),
        "{out}"
    );
}

/// A `Cargo.toml` that cannot be used is a finding of the last phase with the reason, so `id` still
/// answers. The finding also says that the crate counts as no changelog crate until then.
#[test]
fn a_cargo_toml_cargo_reader_refuses_is_a_finding_with_its_reason() {
    let sandbox = current("changelog-refused-cargo");
    sandbox.write("lib/Cargo.toml", "[package]\nname = 3\n");
    sandbox.stage();
    let (out, _, code) = sandbox.run(&["check"]);
    assert_eq!(code, 1, "{out}");
    assert!(
        out.contains("lib/Cargo.toml  the changelog checks cannot read `lib/Cargo.toml`: `package.name` is not a string"),
        "{out}"
    );
    assert!(
        out.contains(
            "repair the `Cargo.toml` as the reason says; until then its Component is judged no \
             changelog crate"
        ),
        "{out}"
    );
    let ids = ["a-free-id".to_string()];
    let lookup = knowledge_architect_query::id(&sandbox.manifest(), &ids, &[]);
    assert!(lookup.expect("an answer").found.all_free());
}

/// Stage the project and check it. The only finding is that `lib/Cargo.toml` cannot be used.
fn only_lib_cargo_toml(sandbox: &Sandbox) {
    sandbox.stage();
    let (out, _, code) = sandbox.run(&["check"]);
    assert_eq!(code, 1, "{out}");
    assert!(
        out.contains("lib/Cargo.toml  the changelog checks cannot read"),
        "{out}"
    );
    assert!(out.contains("FAILED: 1 finding above"), "{out}");
}

/// With one `Cargo.toml` broken, two crates look like one. The findings of a project with one crate
/// would then ask the user to delete the assembled file and to take it out of the root's preamble.
/// The root's entries do not explain 0.2.0 either, because the class is in the library's changelog.
/// The last case removes the crate from the project, so that the two findings are right.
#[test]
fn a_broken_cargo_toml_does_not_pass_for_a_project_of_fewer_crates() {
    let sandbox = project("changelog-broken-cargo", TABLE);
    for (rel, package, class) in [
        ("CHANGELOG.md", "core-root", "patch"),
        ("lib/CHANGELOG.md", "core-lib", "minor"),
    ] {
        sandbox.write(
            rel,
            &changelog(
                package,
                &format!(
                    "## Next release\n\n## 0.2.0\n\n- Migration, {class}: a change.\n\n\
                     ## 0.1.0\n\n- Migration, minor: the first.\n"
                ),
            ),
        );
    }
    let (out, err, code) = sandbox.run(&["generate"]);
    assert_eq!(code, 0, "{out}{err}");
    sandbox.stage();
    let (out, err, code) = sandbox.run(&["check"]);
    assert_eq!(code, 0, "{out}{err}");

    let cargo = read(&sandbox, "lib/Cargo.toml");
    let root = read(&sandbox, "CHANGELOG.md");
    sandbox.write("lib/Cargo.toml", "[package]\nname = 3\n");
    only_lib_cargo_toml(&sandbox);
    // The finding on a missing changelog would give the preamble of a project with one crate.
    std::fs::remove_file(sandbox.path("CHANGELOG.md")).expect("the changelog");
    only_lib_cargo_toml(&sandbox);

    sandbox.write("CHANGELOG.md", &root);
    sandbox.write("lib/Cargo.toml", &format!("{cargo}publish = false\n"));
    sandbox.stage();
    let (out, _, code) = sandbox.run(&["check"]);
    assert_eq!(code, 1, "{out}");
    for finding in [
        "CHANGELOG.md:1  the preamble",
        "ALL-CHANGES.md  the file opens with the generated header, and no changelog is assembled",
    ] {
        assert!(out.contains(finding), "{finding}: {out}");
    }
}

/// With three crates a file is still assembled from the other two. It lacks the entries of the
/// broken one, so the committed file differs from it. The usual advice would be to run `generate`,
/// which refuses.
#[test]
fn a_broken_cargo_toml_does_not_make_the_assembled_file_out_of_date() {
    let sandbox = project("changelog-broken-cargo-of-three", TABLE);
    let manifest = read(&sandbox, "knowledge-architect.toml");
    let lib = "{ path = \"lib\", description = \"Test lib records\" }";
    assert_eq!(manifest.matches(lib).count(), 1, "{manifest}");
    sandbox.write(
        "knowledge-architect.toml",
        &manifest.replace(
            lib,
            &format!("{lib}, {{ path = \"extra\", description = \"Test extra records\" }}"),
        ),
    );
    for rel in [
        "README.md",
        "docs/design/README.md",
        "docs/open-issues/README.md",
        "Cargo.toml",
        "CHANGELOG.md",
    ] {
        let text = read(&sandbox, &format!("lib/{rel}"));
        sandbox.write(
            &format!("extra/{rel}"),
            &text
                .replace("core-lib", "core-extra")
                .replace("# lib", "# extra")
                .replace("— lib", "— extra"),
        );
    }
    let (out, err, code) = sandbox.run(&["generate"]);
    assert_eq!(code, 0, "{out}{err}");
    sandbox.stage();
    let (out, err, code) = sandbox.run(&["check"]);
    assert_eq!(code, 0, "{out}{err}");

    sandbox.write("lib/Cargo.toml", "[package]\nname = 3\n");
    only_lib_cargo_toml(&sandbox);
}

/// The index holds a line that the assembled file would omit, and the working tree has repaired it.
/// `check --fix` refuses only if it has a generated file to write, and then says that staging the
/// repair is a way out.
#[test]
fn check_fix_over_a_staged_defect_the_working_tree_repaired() {
    let sandbox = current("changelog-fix-staged-defect");
    let clean = read(&sandbox, "lib/CHANGELOG.md");
    sandbox.write(
        "lib/CHANGELOG.md",
        &changelog(
            "core-lib",
            &LIB_BODY.replacen("## 0.1.0", "A line of no grammar.\n\n## 0.1.0", 1),
        ),
    );
    sandbox.stage();
    sandbox.write("lib/CHANGELOG.md", &clean);
    let (out, err, code) = sandbox.run(&["check", "--fix"]);
    assert_eq!(
        code, 0,
        "nothing to write, and the working tree passes: {out}{err}"
    );

    let repaired = clean.replace("the library adds", "the library adds more");
    sandbox.write("lib/CHANGELOG.md", &repaired);
    let before = read(&sandbox, "ALL-CHANGES.md");
    let (out, err, code) = sandbox.run(&["check", "--fix"]);
    assert_eq!(code, 2, "{out}{err}");
    let flat = err.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        flat.contains("where the working tree already holds the repair: stage it, and run again"),
        "{err}"
    );
    assert_eq!(read(&sandbox, "ALL-CHANGES.md"), before);
}
