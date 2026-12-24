//! `klarch`, run as a caller runs it, with no extension registered, per
//! `design@cli@the-commands-are-a-library-module`.
//!
//! The commands' mock projects sit under `path@testing@tests/projects/`, and a test runs in a copy of
//! one, since `"fixture"` is refused here: `klarch` links nothing of this crate, per
//! `design@check@checked-sentinel-values`.

mod links;
mod support;

use links::{link_dir, link_file};
use std::path::Path;
use std::process::Command;
use support::fixtures::*;
use support::{
    a_tool_citing, core_with_a_part, klarch, project, refused_with_an_untouched_tree, run_in,
    run_with_env, worklist_issue, worklist_project, Sandbox,
};

/// Stdout, stderr and the exit code of one run in one mock project.
fn run(name: &str, args: &[&str]) -> (String, String, i32) {
    let project = project(name);
    project.run(args)
}

/// The same, with `PATH` replaced, which is how the missing-`git` case is stated.
fn run_with_path(dir: &Path, args: &[&str], path: &Path) -> (String, String, i32) {
    run_with_env(dir, args, &[("PATH", path)])
}

fn check(dir: &Path) -> (i32, String) {
    let (stdout, _, code) = run_in(dir, &["check"]);
    (code, stdout)
}

#[test]
fn the_binary_passes_over_a_project_that_declares_only_what_it_reads() {
    // The smallest conformant mock, which declares no table but the built-in ones.
    let mock = project("core");
    let (code, out) = check(&mock.dir);
    assert_eq!(code, 0, "{out}");
    assert!(
        out.contains("checked: agents, generated, registers, lists, references\n"),
        "{out}"
    );
    assert!(out.ends_with("PASSED: no findings\n"), "{out}");
}

/// `klarch` compiles in the directory of each Component whose library it links and whose
/// source is the checker's, so their string literals are read as data,
/// per `design@check@checker-directories-are-compiled-in`. Over this checkout the summary names each
/// directory and counts their walked Rust files, whatever the run finds.
#[test]
fn the_binary_names_the_checker_s_directories_and_counts_the_files_under_them() {
    let checkout = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("crates/testing sits two levels below the root");
    let (code, out) = check(checkout);
    assert_ne!(code, 2, "the check ran: {out}");
    let line = out
        .lines()
        .find(|l| l.starts_with("checker source: "))
        .unwrap_or_else(|| panic!("no checker-source line in {out}"));
    let listing = Command::new("git")
        .args(["ls-files", "--cached", "--others", "--exclude-standard"])
        .current_dir(checkout)
        .output()
        .expect("git lists the checkout");
    let listing = String::from_utf8_lossy(&listing.stdout).into_owned();
    let count = |dir: &str| {
        listing
            .lines()
            .filter(|l| l.starts_with(dir) && l.ends_with(".rs") && !l.contains("/tests/projects/"))
            .count()
    };
    let dirs = [
        "crates/cli",
        "crates/knowledge/check",
        "crates/version-control/git",
        "crates/cargo-reader",
        "crates/knowledge/model",
        "crates/knowledge/query",
        "crates/transcript",
        "crates/version-control/worktree-pool",
        "crates/version-control/history",
        "crates/mutate",
        "crates/knowledge/methodology",
    ];
    let counts = dirs.map(|dir| count(&format!("{dir}/")));
    assert!(counts.iter().all(|n| *n > 0), "{counts:?}");
    assert_eq!(
        line,
        format!(
            "checker source: {}, {} file(s) with string literals read as data",
            dirs.join(", "),
            counts.iter().sum::<usize>()
        )
    );
}

/// The claim: a table no extension of the binary reads fails the run at phase 1, with exit 1. The
/// finding, its key and its phase are `the_binary_refuses_a_table_no_extension_of_it_claims` of
/// `path@testing@tests/check_outcome/check_phases.rs`.
#[test]
fn the_binary_refuses_a_table_no_extension_of_it_claims() {
    let sandbox = project("core");
    let manifest = sandbox.path("knowledge-architect.toml");
    let mut text = std::fs::read_to_string(&manifest).expect("the mock manifest");
    text.push_str(
        "\n[rules]\ndir = \"r\"\ntext = \"t\"\nbody-starts-at = 0\nversion = \"v\"\n\
         past = \"p\"\nmanifest = \"m\"\n",
    );
    std::fs::write(&manifest, text).expect("the manifest written");
    sandbox.stage();
    let (code, out) = check(&sandbox.dir);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("phase 1: 1 finding(s)"), "{out}");
}

const FIRST_ISSUE: &str = "\
---
kind: defect
---
# The first thing outstanding

## Summary

A body, so the entry is an entry.
";

const SECOND_ISSUE: &str = "\
---
kind: task
---
# The second thing outstanding

It explains itself here.

## Context

Another body, and a reference nothing defines: `design@minimal@no-such-decision`.
";

/// PLANTED: one entry declaring `kind` twice, so the block is refused and the row has no kind.
const TWO_KINDS: &str = "\
---
kind: defect
kind: task
---
# The entry that declares two kinds

Two values for one thing, and whichever reader looks first decides.
";

/// A register of headings that every component carries, declared by the project: the built-in one of
/// that shape, `goal`, sits at the root alone.
const RULE_REGISTER: &str =
    "\n[registers.rule]\nscope = \"component\"\nshape = \"heading\"\ndir = \"rules\"\nlevel = 3\n";

/// A copy of `dirhome` that declares `RULE_REGISTER`, its home the one file docs/rules.md.
fn with_rules(tag: &str) -> Sandbox {
    let sandbox = Sandbox::new(tag, "dirhome");
    let manifest =
        std::fs::read_to_string(sandbox.path("knowledge-architect.toml")).expect("the manifest");
    sandbox.write(
        "knowledge-architect.toml",
        &format!("{manifest}{RULE_REGISTER}"),
    );
    sandbox.write("docs/rules.md", "# Rules\n");
    sandbox.stage();
    sandbox
}

/// The `walk: n file(s)` count out of a summary block.
fn walked_count(stdout: &str) -> usize {
    let line = stdout
        .lines()
        .find(|l| l.starts_with("walk: "))
        .unwrap_or_else(|| panic!("the summary block names the walked-file count: {stdout}"));
    line.trim_start_matches("walk: ")
        .split(' ')
        .next()
        .and_then(|n| n.parse().ok())
        .unwrap_or_else(|| panic!("a number: {line}"))
}

// ---------------------------------------------------------------------------------------
// Commit messages: `commits`
// ---------------------------------------------------------------------------------------

#[test]
fn check_takes_no_selection() {
    // Every check runs on every run, in the phases; a selection would cut across them.
    let (stdout, stderr, code) = run("planted", &["check", "--only", "references"]);
    assert!(stderr.contains("--only"), "{stderr}");
    assert!(stdout.is_empty(), "nothing was checked: {stdout}");
    assert_eq!(code, 2, "{stderr}");
}

#[test]
fn no_subcommand_is_not_success() {
    // A tool whose default is to exit 0 having done nothing is the silent false negative
    // every check here exists to prevent.
    let (_, stderr, code) = run("planted", &[]);
    assert_eq!(code, 2, "{stderr}");
}

/// The verdict counts what was printed, and the count is the exit code's own predicate.
///
/// A count tracked beside the findings could disagree with the list and with the exit code.
/// This reads both off the same run and compares them, so a second source of truth for
/// "did it fail" cannot be introduced without failing here.
#[test]
fn the_verdict_counts_the_findings_it_printed() {
    let (stdout, _, code) = run("planted", &["check"]);
    let last = stdout.lines().rfind(|l| !l.is_empty()).unwrap();
    let claimed: usize = last
        .trim_start_matches("FAILED: ")
        .trim_end_matches(" findings above")
        .trim_end_matches(" finding above")
        .parse()
        .unwrap_or_else(|_| panic!("the verdict names a count: {last:?}"));

    // A finding is two lines: the finding, then its indented `→` action. Counting the actions
    // counts the findings without parsing the finding lines themselves.
    let printed = stdout
        .lines()
        .filter(|l| l.trim_start().starts_with('→'))
        .count();
    assert_eq!(
        claimed, printed,
        "the verdict counts what was printed: {stdout}"
    );
    assert!(
        claimed > 0 && code == 1,
        "a nonzero count means failure: {stdout}"
    );
}

/// The claim: `issues` prints one row per issue entry with the four columns in order, and each
/// filter keeps only what it names.
///
/// Recorded mutation, `cargo mutate run` over `path@check@src/commands/mod.rs`: turning the `--kind`
/// filter's `is_none_or` into `is_some_and` empties every unfiltered listing, and turning the
/// row's `metadata` cell into a constant makes every kind read alike. Both are caught here.
#[test]
fn issues_lists_one_row_per_entry_and_each_filter_keeps_what_it_names() {
    let sandbox = Sandbox::new("issues", "minimal");
    // The fixture's own entries are replaced, so the rows below are this test's.
    std::fs::remove_file(sandbox.path("docs/open-issues/the-mock-has-one-issue.md"))
        .expect("the fixture's own entry");
    std::fs::remove_file(sandbox.path("notes/open-issues/the-notes-are-not-a-component.md"))
        .expect("the fixture's own entry");
    sandbox.write("docs/open-issues/the-first-thing.md", FIRST_ISSUE);
    sandbox.write("docs/open-issues/the-second-thing.md", SECOND_ISSUE);
    sandbox.write("notes/open-issues/two-kinds.md", TWO_KINDS);
    sandbox.stage();

    let (all, stderr, code) = sandbox.run(&["issues"]);
    assert_eq!(code, 0, "{stderr}");
    let rows: Vec<&str> = all.lines().collect();
    assert_eq!(
        rows[0].split_whitespace().collect::<Vec<_>>(),
        vec!["kind", "anchor", "id", "title"],
        "{all}"
    );
    // Sorted by kind then id, so `-` (the refused block) comes before `defect` before `task`.
    assert_eq!(rows.len(), 5, "{all}");
    assert_eq!(rows[4], "3 in all");
    assert!(rows[1].starts_with("-  "), "{all}");
    assert!(rows[1].contains("two-kinds"), "{all}");
    // The long columns are not padded, or the longest title would widen every row.
    assert!(!rows[1].contains("two-kinds   "), "{all}");
    assert!(rows[2].starts_with("defect"), "{all}");
    assert!(rows[3].starts_with("task"), "{all}");
    // The anchor column tells the two instances apart.
    assert!(rows[1].contains("notes"), "{all}");
    assert!(rows[2].contains("minimal"), "{all}");
    // No goal is an issue.
    assert!(!all.contains("mock-goal"), "{all}");

    let (one_kind, _, code) = sandbox.run(&["issues", "--kind", "task"]);
    assert_eq!(code, 0, "{one_kind}");
    assert_eq!(one_kind.lines().count(), 3, "{one_kind}");
    assert!(one_kind.contains("the-second-thing"), "{one_kind}");

    let (one_anchor, _, code) = sandbox.run(&["issues", "notes"]);
    assert_eq!(code, 0, "{one_anchor}");
    assert_eq!(one_anchor.lines().count(), 3, "{one_anchor}");
    assert!(one_anchor.contains("two-kinds"), "{one_anchor}");

    let (searched, _, code) = sandbox.run(&["issues", "second"]);
    assert_eq!(code, 0, "{searched}");
    assert_eq!(searched.lines().count(), 3, "{searched}");
    assert!(searched.contains("the-second-thing"), "{searched}");

    // A search without a row is a negative answer, and the header still says what was looked for.
    let (none, _, code) = sandbox.run(&["issues", "nothing-matches-this"]);
    assert_eq!(code, 1, "{none}");
    assert!(
        none.contains("kind") && none.contains("(no entry)"),
        "{none}"
    );

    // An empty list exits 0, whole or of one anchor, per `design@cli@exit-code-ladder`. A kind or a
    // text makes it a search. A name that does not exist is refused, as is an anchor without issues.
    for entry in [
        "docs/open-issues/the-first-thing.md",
        "docs/open-issues/the-second-thing.md",
        "notes/open-issues/two-kinds.md",
    ] {
        std::fs::remove_file(sandbox.path(entry)).expect("an entry");
    }
    sandbox.stage();
    for (args, expected) in [
        (&["issues"][..], 0),
        (&["issues", "notes"], 0),
        (&["issues", "--kind", "task"], 1),
        (&["issues", "notes", "anything"], 1),
    ] {
        let (none, stderr, code) = sandbox.run(args);
        assert_eq!(code, expected, "{args:?}: {none}{stderr}");
        assert!(none.contains("(no entry)"), "{none}");
    }

    for (args, named) in [
        (&["issues", "--kind", "defcet"][..], "defect, observation"),
        (
            &["issues", "--group", "housekeeping"],
            "no issue is in a group",
        ),
        (
            &["partition", "design", "--anchor", "notes"],
            "no such register",
        ),
    ] {
        let (out, stderr, code) = sandbox.run(args);
        assert_eq!(code, 2, "{args:?}: {out}{stderr}");
        assert!(out.is_empty() && stderr.contains(named), "{out}{stderr}");
    }

    // An issue whose file name is no identifier gets no row. The list is then not empty, and an
    // exit 0 would hide the issue.
    let nameless = sandbox.path("docs/open-issues/nameless.md");
    for content in [FIRST_ISSUE.as_bytes(), b"# Not UTF-8 \xff\n"] {
        std::fs::write(&nameless, content).expect("an issue");
        sandbox.stage();
        let (out, stderr, code) = sandbox.run(&["issues"]);
        assert_eq!(code, 2, "{out}{stderr}");
        assert!(out.is_empty(), "{out}");
        assert!(stderr.contains("docs/open-issues/nameless.md"), "{stderr}");
    }
}

/// `anchors` prints every anchor a project has, of every kind, each register a declared anchor
/// carries with its home, and exits 0 when every home it prints exists. `planted` is clean
/// through phase 2 and holds every kind: two Components, a location and two working
/// documents.
#[test]
fn anchors_lists_every_anchor_kind_with_its_homes() {
    let (out, stderr, code) = run("planted", &["anchors"]);
    assert_eq!(code, 0, "{out}{stderr}");
    for (name, kind) in [
        ("planted", "component"),
        ("widget", "component"),
        ("agent-config", "location"),
        ("m-one", "working"),
        ("a-spec", "working"),
    ] {
        assert!(
            out.lines()
                .any(|l| l.split_whitespace().take(2).eq([name, kind])),
            "no line for the {kind} `{name}`:\n{out}"
        );
    }
    // A register line names its home as the tree holds it.
    assert!(
        out.lines().any(|l| l
            .split_whitespace()
            .eq(["issue", "agent-config/open-issues/"])),
        "{out}"
    );
    assert!(!out.contains("missing"), "{out}");
    // The root Component's path is `.`, and it lists the directory of working documents. A
    // working document lists no register, since its headings live in its own files.
    assert!(out.lines().any(|l| l == "planted  component  ."), "{out}");
    let after = |head: &str| {
        out.split('\n')
            .skip_while(|l| !l.starts_with(head))
            .skip(1)
            .take_while(|l| l.starts_with("  "))
            .map(str::trim)
            .collect::<Vec<_>>()
    };
    assert!(after("planted ").contains(&"work  docs/work/"), "{out}");
    assert!(after("m-one ").is_empty(), "{out}");
    assert!(after("a-spec ").is_empty(), "{out}");
    // Each is listed at its directory. A nested file
    // and anything under material/ is no anchor, so no line names it.
    assert!(
        out.lines()
            .any(|l| l == "a-spec  working document  docs/work/a-spec"),
        "{out}"
    );
    assert!(
        out.lines()
            .any(|l| l == "m-one  working document  docs/work/m-one"),
        "{out}"
    );
    assert!(
        !out.contains("a-step") && !out.contains("a-landed-step"),
        "{out}"
    );
}

/// The claim: `show` prints an item wherever its authored document sits in the working document's
/// directory, with every reference to it: one of a working document's deliberation.md, cited from
/// its README.md; one of a nested document's deliberation.md, cited from a sibling nested document;
/// and one on a nested document's title, cited from the working document's README.md.
#[test]
fn show_prints_an_item_of_any_file_of_a_plan_s_directory_with_its_citers() {
    for (reference, site, citer) in [
        (
            "work@a-spec@one-thing",
            "docs/work/a-spec/deliberation.md:5",
            "docs/work/a-spec/README.md:",
        ),
        (
            "work@a-milestone@second-slice",
            "docs/work/a-milestone/b-step/deliberation.md:5",
            "docs/work/a-milestone/a-step/README.md:",
        ),
        (
            "work@a-milestone@a-step",
            "docs/work/a-milestone/a-step/README.md:1",
            "docs/work/a-milestone/README.md:",
        ),
    ] {
        let (out, stderr, code) = run("dirhome", &["show", reference]);
        assert_eq!(code, 0, "{reference}: {out}{stderr}");
        assert!(
            out.lines().next() == Some(&format!("{reference}  {site}")),
            "{reference}: {out}"
        );
        assert!(
            out.lines()
                .skip_while(|l| *l != "referenced at:")
                .any(|l| l.trim_start().starts_with(citer)),
            "{reference}: {out}"
        );
    }
}

/// A home that is a directory is printed as the directory, for a subject register and for a
/// heading register in its directory shape, and a conformant project exits 0.
#[test]
fn anchors_prints_a_register_s_directory_home() {
    let (out, stderr, code) = run("dirhome", &["anchors"]);
    assert_eq!(code, 0, "{out}{stderr}");
    for (register, home) in [("design", "docs/design/"), ("goal", "docs/goals/")] {
        assert!(
            out.lines()
                .any(|l| l.split_whitespace().eq([register, home])),
            "{out}"
        );
    }
}

/// A directory with no README is still its register's home, as `check` judges it: the absent
/// README is a finding of its own, not a missing home. Tried on a subject register, whose README
/// is its map, and on a heading register.
#[test]
fn anchors_prints_a_directory_home_without_its_readme() {
    for (register, home) in [("design", "docs/design/"), ("goal", "docs/goals/")] {
        let sandbox = Sandbox::new("anchors-no-readme", "dirhome");
        std::fs::remove_file(sandbox.path(&format!("{home}README.md")))
            .expect("the README is there");
        sandbox.stage();
        let (out, stderr, code) = sandbox.run(&["anchors"]);
        assert_eq!(code, 0, "{out}{stderr}");
        assert!(
            out.lines()
                .any(|l| l.split_whitespace().eq([register, home])),
            "{out}"
        );
    }
}

/// A file register's directory is its home when it holds an entry and nothing else, the entry in
/// a group: the directory is what `check` judges, not its optional README, its register.toml or
/// a top-level file.
#[test]
fn anchors_prints_a_file_register_s_home_holding_only_a_grouped_entry() {
    let sandbox = Sandbox::new("anchors-file-grouped-only", "dirhome");
    for file in ["README.md", "register.toml", "an-ungrouped-entry.md"] {
        std::fs::remove_file(sandbox.path(&format!("docs/open-issues/{file}")))
            .expect("the file is there");
    }
    sandbox.stage();
    let (out, stderr, code) = sandbox.run(&["anchors"]);
    assert_eq!(code, 0, "{out}{stderr}");
    assert!(
        out.lines()
            .any(|l| l.split_whitespace().eq(["issue", "docs/open-issues/"])),
        "{out}"
    );
}

/// The claim: someone about to retire a working document finds in one lookup every other document that
/// cites it, whole or by one of its headings, without the citations it makes of its own headings.
#[test]
fn show_of_a_working_document_lists_the_citations_of_its_headings() {
    let (out, stderr, code) = run("dirhome", &["show", "work@a-milestone"]);
    assert_eq!(code, 0, "{out}{stderr}");
    let sites = out.split("referenced at:").nth(1).expect("the sites");
    for whole_and_heading in [
        "docs/work/a-spec/README.md:3",
        "docs/work/a-spec/README.md:4",
    ] {
        assert!(sites.contains(whole_and_heading), "{sites}");
    }
    assert!(
        !sites.contains("docs/work/a-milestone/README.md"),
        "{sites}"
    );
}

/// The directory docs/work/ with no README is still its home, as for a file register's.
#[test]
fn anchors_prints_the_directory_of_working_documents_without_its_readme() {
    let sandbox = Sandbox::new("anchors-plans-no-readme", "dirhome");
    std::fs::remove_file(sandbox.path("docs/work/README.md")).expect("the file is there");
    sandbox.stage();
    let (out, stderr, code) = sandbox.run(&["anchors"]);
    assert_eq!(code, 0, "{out}{stderr}");
    assert!(
        out.lines()
            .any(|l| l.split_whitespace().eq(["work", "docs/work/"])),
        "{out}"
    );
}

/// A home directory that holds its README alone is held: the README is a file under it.
#[test]
fn anchors_prints_a_home_holding_only_its_readme() {
    let sandbox = Sandbox::new("anchors-readme-only", "dirhome");
    for file in [
        "register.toml",
        "an-ungrouped-entry.md",
        "housekeeping/a-grouped-entry.md",
    ] {
        std::fs::remove_file(sandbox.path(&format!("docs/open-issues/{file}")))
            .expect("the file is there");
    }
    sandbox.stage();
    let (out, stderr, code) = sandbox.run(&["anchors"]);
    assert_eq!(code, 0, "{out}{stderr}");
    assert!(
        out.lines()
            .any(|l| l.split_whitespace().eq(["issue", "docs/open-issues/"])),
        "{out}"
    );
}

/// A sibling directory whose name only begins with the home's name is not the home: with the issue
/// directory renamed with a suffix, the home is the declared destination, which an empty file
/// register may lack, and never the sibling.
#[test]
fn anchors_does_not_take_a_sibling_with_the_home_s_prefix_for_the_home() {
    let sandbox = Sandbox::new("anchors-prefix-sibling", "dirhome");
    std::fs::rename(
        sandbox.path("docs/open-issues"),
        sandbox.path("docs/open-issues-old"),
    )
    .expect("the directory is there");
    sandbox.stage();
    let (out, stderr, code) = sandbox.run(&["anchors"]);
    assert_eq!(code, 0, "{out}{stderr}");
    assert!(
        out.lines()
            .any(|l| l.split_whitespace().eq(["issue", "docs/open-issues/"])),
        "{out}"
    );
    assert!(!out.contains("docs/open-issues-old"), "{out}");
}

/// A heading register held in both shapes prints both, as `check` reports the pair.
#[test]
fn anchors_prints_both_shapes_of_a_heading_home() {
    let sandbox = Sandbox::new("anchors-both", "dirhome");
    sandbox.write("docs/goals.md", "# Goals\n");
    sandbox.stage();
    let (out, stderr, code) = sandbox.run(&["anchors"]);
    assert_eq!(code, 0, "{out}{stderr}");
    assert!(
        out.lines().any(|l| l
            .split_whitespace()
            .eq(["goal", "docs/goals.md", "docs/goals/"])),
        "{out}"
    );
}

/// A heading home the tree does not hold is printed `missing`, and the run is a negative answer,
/// exit 1, per `design@cli@exit-code-ladder`. `unsound` plants a location whose issue directory is
/// not there: an empty file register may lack its directory, so its line names the destination the
/// first entry creates.
#[test]
fn anchors_marks_a_missing_home_and_exits_one() {
    let (out, stderr, code) = run("unsound", &["anchors"]);
    assert_eq!(code, 1, "{out}{stderr}");
    let location = out
        .split("\n")
        .skip_while(|l| !l.starts_with("agent-config "))
        .nth(1)
        .unwrap_or_default();
    assert_eq!(
        location.split_whitespace().collect::<Vec<_>>(),
        ["issue", "agent-config/open-issues/"],
        "{out}"
    );
    // A heading register's missing home: the location lacks the home of its declared `note`.
    assert!(
        out.lines()
            .any(|l| l.split_whitespace().eq(["note", "missing"])),
        "{out}"
    );
}

/// The claim: `--group` keeps the rows whose entry sits in the group it names, and drops the
/// ungrouped ones.
///
/// The only grouped ISSUE instance in any mock is `dirhome`'s, and it is read in a copy
/// of it. Both directions are asserted, because a filter that
/// dropped every row would satisfy a test that only checked the grouped entry was gone.
#[test]
fn issues_group_filter_keeps_the_entries_of_the_group_it_names() {
    let (all, stderr, code) = run("dirhome", &["issues"]);
    assert_eq!(code, 0, "{stderr}");
    assert!(all.contains("a-grouped-entry"), "{all}");
    assert!(all.contains("an-ungrouped-entry"), "{all}");

    let (grouped, _, code) = run("dirhome", &["issues", "--group", "housekeeping"]);
    assert_eq!(code, 0, "{grouped}");
    assert!(grouped.contains("a-grouped-entry"), "{grouped}");
    assert!(!grouped.contains("an-ungrouped-entry"), "{grouped}");

    // A group that no issue is in is a mistake, and the message names those that exist.
    let (none, stderr, code) = run("planted", &["issues", "m-one"]);
    assert_eq!(code, 2, "a working document never holds issues: {none}");
    assert!(stderr.contains("no such register"), "{stderr}");
    let (none, stderr, code) = run("dirhome", &["issues", "--group", "no-such-group"]);
    assert_eq!(code, 2, "{none}");
    assert!(
        none.is_empty() && stderr.contains("housekeeping"),
        "{stderr}"
    );
}

/// The claim: `show` prints a file entry whole and a heading entry's section, lists every inbound
/// reference as `file:line`, exits 1 on a reference that resolves to nothing and 2 on an argument
/// that is not reference-shaped.
#[test]
fn show_prints_the_entry_and_what_points_at_it() {
    let sandbox = Sandbox::new("show", "minimal");
    sandbox.write("docs/open-issues/the-second-thing.md", SECOND_ISSUE);

    // A file entry: the file whole, frontmatter included.
    let (entry, stderr, code) = sandbox.run(&["show", "issue@minimal@the-second-thing"]);
    assert_eq!(code, 0, "{stderr}");
    assert!(entry.contains("kind: task"), "{entry}");
    assert!(entry.contains("## Context"), "{entry}");
    assert!(
        entry.contains("docs/open-issues/the-second-thing.md:1"),
        "{entry}"
    );

    // A heading entry: that heading's section after the opening it shares, and not the whole file.
    let (heading, _, code) = sandbox.run(&["show", "goal@mock-goal"]);
    assert_eq!(code, 0, "{heading}");
    assert!(heading.contains("`##mock-goal`"), "{heading}");
    assert!(
        heading.contains("(docs/goals.md:1)"),
        "the opening names its source: {heading}"
    );

    // The inbound half: a note names a decision, and that decision's `show` finds it.
    let (inbound, _, code) = sandbox.run(&["show", "design@minimal@mock-anchor"]);
    assert_eq!(code, 0, "{inbound}");
    assert!(inbound.contains("referenced at:"), "{inbound}");
    assert!(inbound.contains("notes/a.md:"), "{inbound}");

    // An entry nothing points at says so, rather than printing an empty list.
    let (alone, _, code) = sandbox.run(&["show", "issue@minimal@the-second-thing"]);
    assert_eq!(code, 0, "{alone}");
    assert!(alone.contains("referenced by nothing"), "{alone}");

    // The two failures are different questions and different codes.
    let (gone, _, code) = sandbox.run(&["show", "issue@minimal@no-such-entry"]);
    assert_eq!(code, 1, "{gone}");
    assert!(gone.contains("resolves to nothing"), "{gone}");
    for shape in ["not-a-reference", "design@minimal", "design@minimal@a@b"] {
        let (_, err, code) = sandbox.run(&["show", shape]);
        assert_eq!(code, 2, "{shape}: {err}");
    }
}

/// The scope of the request determines which opening text accompanies
/// the answer, independently of the size of any particular register.
/// A subject or an area comes with the introductions above it, never
/// with the navigation of a map or the body of a neighbour.
#[test]
fn show_design_context_tracks_the_requested_scope() {
    let sandbox = Sandbox::new("design-context", "dirhome");
    let long = "A premise shared across the area. ".repeat(100);
    let subject = |title: &str, id: &str| {
        format!("\n## {title} `subject:{id}`\n\n### Why\n\n{title} body.\n")
    };
    sandbox.write(
        "docs/design/README.md",
        "# Reader guide\n\nRegister premise.\n\n\
         - `design-area@dirhome@one-subject` — navigation detail\n\
         - `design-area@dirhome@team` — navigation detail\n",
    );
    sandbox.write(
        "docs/design/one-subject.md",
        &format!(
            "# Other area\n\nUnrelated premise.\n{}",
            subject("Early", "early-one")
        ),
    );
    sandbox.write(
        "docs/design/team/README.md",
        "# Team\n\nTeam premise.\n\n- `design-area@dirhome@team/area` — navigation detail\n",
    );
    sandbox.write(
        "docs/design/team/area.md",
        &format!(
            "# Area title\n\n{long}End of area premise.\n{}{}",
            subject("Nearby", "nearby-one"),
            subject("Selected", "selected-one")
        ),
    );
    sandbox.stage();
    let show = |reference: &str| {
        let (answer, err, code) = sandbox.run(&["show", reference]);
        assert_eq!(code, 0, "{err} {answer}");
        assert!(answer.contains("docs/design/README.md"), "{answer}");
        assert!(!answer.contains("navigation detail"), "{answer}");
        answer
    };
    // Each part once, in this order.
    let in_order = |answer: &str, parts: &[&str]| {
        let mut rest = answer;
        for part in parts {
            assert_eq!(answer.matches(part).count(), 1, "{part}: {answer}");
            rest = rest
                .split_once(part)
                .unwrap_or_else(|| panic!("{part} out of order: {answer}"))
                .1;
        }
    };

    let outline = show("register@dirhome@design");
    in_order(
        &outline,
        &[
            "Register premise.",
            "`design@dirhome@early-one`",
            "`design-area@dirhome@team/area`",
            "`design@dirhome@selected-one`",
        ],
    );
    assert!(!outline.contains("Selected body.") && !outline.contains("Team premise."));

    let selected = show("design@dirhome@selected-one");
    in_order(
        &selected,
        &[
            "# Reader guide",
            "Register premise.",
            "# Team",
            "Team premise.",
            "# Area title",
            "End of area premise.",
            "Selected body.",
        ],
    );
    assert!(!selected.contains("Nearby body.") && !selected.contains("Unrelated premise."));

    let early = show("design@dirhome@early-one");
    in_order(
        &early,
        &["Register premise.", "Unrelated premise.", "Early body."],
    );
    assert!(!early.contains("Team premise.") && !early.contains("End of area premise."));

    let area = show("design-area@dirhome@team/area");
    in_order(
        &area,
        &[
            "Register premise.",
            "Team premise.",
            "# Area title",
            "End of area premise.",
            "Nearby body.",
            "Selected body.",
        ],
    );
    assert!(!area.contains("Unrelated premise."));
}

/// A reader of one goal receives the opening and the group around it, never the condition of
/// another group. The register shows both groups where they apply and says that it lists titles.
#[test]
fn a_goal_comes_with_the_commitments_it_shares() {
    let sandbox = Sandbox::seeded(
        "goal-context",
        "minimal",
        &[(
            "docs/goals.md",
            "# Goals\n\nSafety before speed.\n\n### Ungrouped `##mock-goal`\n\nIt stands alone.\n\n\
             ## Tools\n\nEach works without the others.\n\n### Cut `##cut-things`\n\nIt cuts.\n\n\
             ## Service\n\nOnly while online.\n\n### Sync `##sync-things`\n\nIt syncs.\n",
        )],
    );
    let show = |reference: &str| {
        let (out, err, code) = sandbox.run(&["show", reference]);
        assert_eq!(code, 0, "{out}{err}");
        out
    };
    let holds = |out: &str, parts: &[&str], absent: &[&str]| {
        let mut rest = out;
        for part in parts {
            rest = rest
                .split_once(part)
                .unwrap_or_else(|| panic!("{part} is missing or out of order in {out}"))
                .1;
        }
        for part in absent {
            assert!(!out.contains(part), "{part} in {out}");
        }
    };
    holds(
        &show("goal@cut-things"),
        &["Safety before speed.", "## Tools", "Each works", "It cuts."],
        &["Only while online.", "It syncs.", "It stands alone."],
    );
    holds(
        &show("goal@mock-goal"),
        &["Safety before speed.", "It stands alone."],
        &["Each works", "Only while online."],
    );
    holds(
        &show("register@goal"),
        &[
            "Read docs/goals.md",
            "Safety before speed.",
            "goal@mock-goal",
            "Each works",
            "goal@cut-things",
            "Only while online.",
            "goal@sync-things",
        ],
        &["It cuts."],
    );
}

/// A file cited through `*` has readers who never wrote its component's name. Someone moving it
/// has to find them, and the generic citation has to lead to the files it speaks about.
#[test]
fn show_connects_a_path_of_every_component_with_each_copy() {
    let sandbox = with_rules("show-every-path");
    sandbox.write("docs/notes.md", "# Notes\n\nSee `path@*@README.md`.\n");
    sandbox.stage();
    let (copy, err, code) = sandbox.run(&["show", "path@dirhome@README.md"]);
    assert_eq!(code, 0, "{copy}{err}");
    assert!(copy.contains("docs/notes.md:3"), "{copy}");
    let (every, err, code) = sandbox.run(&["show", "path@*@README.md"]);
    assert_eq!(code, 0, "{every}{err}");
    assert!(every.contains("path@dirhome@README.md"), "{every}");
    assert!(every.contains("docs/notes.md:3"), "{every}");
    // The check refuses a path no component has, and so does the lookup.
    let (none, err, code) = sandbox.run(&["show", "path@*@nowhere.md"]);
    assert_eq!(code, 1, "{none}{err}");
    assert!(none.contains("resolves in no component"), "{none}");
}

/// The claim, per `design@query@show-prints-whole-unless-asked-without-supplement`: `show` prints an
/// issue entry whole, its supplement included, and `show --without-supplement` prints it up to its
/// `## Supplement`, then one line giving the words below the heading, each reference they hold,
/// listed apart, or none, and the command that prints the entry whole, then what points at it; an
/// entry with no supplement prints whole either way. Mutations checked with `cargo x mutate`, each
/// caught: in `show`, `let body = if without_supplement {` made `let body = if false {`; in
/// `supplement_line`, `below.split_whitespace().count()` made `below.split_whitespace().count() + 2`,
/// the separator `", "` made `" "`, and the empty case's `String::new()` made
/// `", citing".to_string()`.
#[test]
fn show_without_supplement_cuts_an_issue_at_its_supplement_and_names_what_it_omits() {
    let sandbox = Sandbox::new("show-supplement", "minimal");
    sandbox.write(
        "docs/open-issues/a-long-thing.md",
        "---\nkind: task\n---\n# A long thing\n\nIt is long.\n\n## Progress\n\nThe material moved.\n\n## Supplement\n\n\
         Five words of the runs, then `design@minimal@mock-anchor`.\n",
    );
    let (whole, stderr, code) = sandbox.run(&["show", "issue@minimal@a-long-thing"]);
    assert_eq!(code, 0, "{stderr}");
    assert!(whole.contains("Five words of the runs"), "{whole}");

    let (cut, stderr, code) =
        sandbox.run(&["show", "--without-supplement", "issue@minimal@a-long-thing"]);
    assert_eq!(code, 0, "{stderr}");
    assert!(
        cut.contains(
            "The material moved.\n\n(`## Supplement` omitted: 7 words, citing \
         `design@minimal@mock-anchor`; `klarch show issue@minimal@a-long-thing` prints the entry \
         whole)\n\nreferenced by nothing"
        ),
        "{cut}"
    );
    assert!(!cut.contains("Five words of the runs"), "{cut}");

    // Two references, listed apart; and a supplement with no word and no reference.
    sandbox.write(
        "docs/open-issues/two-references.md",
        "---\nkind: task\n---\n# Two references\n\nC.\n\n\
         ## Supplement\n\n`design@minimal@mock-anchor` then `issue@minimal@the-mock-has-one-issue`.\n",
    );
    sandbox.write(
        "docs/open-issues/an-empty-supplement.md",
        "---\nkind: task\n---\n# An empty supplement\n\nC.\n\n\
         ## Supplement\n",
    );
    let (two, stderr, code) = sandbox.run(&[
        "show",
        "--without-supplement",
        "issue@minimal@two-references",
    ]);
    assert_eq!(code, 0, "{stderr}");
    assert!(
        two.contains(
            "(`## Supplement` omitted: 3 words, citing `design@minimal@mock-anchor`, \
             `issue@minimal@the-mock-has-one-issue`; `klarch show issue@minimal@two-references` \
             prints the entry whole)"
        ),
        "{two}"
    );
    let (empty, stderr, code) = sandbox.run(&[
        "show",
        "--without-supplement",
        "issue@minimal@an-empty-supplement",
    ]);
    assert_eq!(code, 0, "{stderr}");
    assert!(
        empty.contains(
            "C.\n\n(`## Supplement` omitted: 0 words; `klarch show \
             issue@minimal@an-empty-supplement` prints the entry whole)"
        ),
        "{empty}"
    );

    let (plain, stderr, code) = sandbox.run(&[
        "show",
        "--without-supplement",
        "issue@minimal@the-mock-has-one-issue",
    ]);
    assert_eq!(code, 0, "{stderr}");
    let (whole, _, _) = sandbox.run(&["show", "issue@minimal@the-mock-has-one-issue"]);
    assert_eq!(plain, whole);
}

/// The claim, per `design@model@register-home-reference`: `show` on a `register` reference prints
/// the home the tree holds, a file for a heading home in one file and a directory for one split
/// into a directory, with the register's shape, then every site that cites it; one the check
/// refuses resolves to nothing with the check's finding, its statement then its repair. Mutations
/// checked, and caught: the `listed(&file)` branch disabled; the two texts of the cause swapped in
/// the register arm of `show`.
#[test]
fn show_of_a_register_reference_prints_the_home_the_tree_holds() {
    let sandbox = with_rules("show-register");
    sandbox.write(
        "docs/notes.md",
        "# Notes\n\nNone yet; the rules sit in `register@dirhome@rule`.\n\n\
         Every component's sit in `register@*@rule`.\n",
    );

    let (file, stderr, code) = sandbox.run(&["show", "register@dirhome@rule"]);
    assert_eq!(code, 0, "{stderr}");
    assert!(file.contains("dirhome: docs/rules.md"), "{file}");
    assert!(file.contains("Heading"), "{file}");
    assert!(file.contains("docs/notes.md:3"), "{file}");
    // A citation through `*` names this component's home too.
    assert!(file.contains("docs/notes.md:5"), "{file}");
    // One line per home of the anchor named, and under `*` one per component: never a
    // location's or a working document's.
    assert!(!file.contains("a-spec:"), "{file}");
    let (every, stderr, code) = sandbox.run(&["show", "register@*@design"]);
    assert_eq!(code, 0, "{stderr}");
    assert!(
        every.contains("dirhome: docs/design/  (1 entry)"),
        "{every}"
    );
    assert!(!every.contains("design@dirhome@dir-anchor"), "{every}");
    assert!(!every.contains("a-spec:"), "{every}");

    let (dir, stderr, code) = sandbox.run(&["show", "register@dirhome@design"]);
    assert_eq!(code, 0, "{stderr}");
    assert!(dir.contains("dirhome: docs/design/"), "{dir}");
    assert!(dir.contains("design@dirhome@dir-anchor"), "{dir}");
    assert!(
        dir.contains("A decision recorded in a subdocument"),
        "{dir}"
    );

    let (work, stderr, code) = sandbox.run(&["show", "register@work"]);
    assert_eq!(code, 0, "{stderr}");
    assert!(work.contains("(2 entries)"), "{work}");
    assert!(work.contains("work@a-spec"), "{work}");
    assert!(work.contains("work@a-milestone"), "{work}");
    assert!(dir.contains("referenced by nothing"), "{dir}");

    let (refused, _, code) = sandbox.run(&["show", "register@a-spec@rule"]);
    assert_eq!(code, 1, "{refused}");
    assert!(refused.contains("resolves to nothing"), "{refused}");
    assert!(
        refused.contains("`a-spec`, which carries no register"),
        "{refused}"
    );
    // The statement follows "resolves to nothing:", and the repair follows the arrow.
    assert!(
        refused.contains("resolves to nothing: `register@a-spec@rule` names"),
        "{refused}"
    );
    assert!(
        refused.contains("→ cite it whole as `work@a-spec`"),
        "{refused}"
    );
}

/// The claim, per `design@model@register-home-reference`: `show` prints only a home the tree
/// holds in one of its two shapes, as `anchors` and `check` read it, so a file at the path of a
/// heading home's directory, and a directory at the path of its file, hold neither shape.
/// Mutations checked, in `show` of `path@query@src/show.rs`: `.any(|l| l == p)` of `listed` made
/// `.any(|l| l == p || l.starts_with(p))`, which prints `docs/rules.md` for the directory
/// planted there; and `l.starts_with(p) && l != p` of `holds_dir` made `l.starts_with(p)`, which
/// prints `docs/rules/` for the file planted there; each caught.
#[test]
fn show_of_a_register_reference_takes_no_path_of_the_other_shape_for_the_home() {
    let sandbox = with_rules("show-register-other-shape");
    std::fs::remove_file(sandbox.path("docs/rules.md")).expect("the home of rules is there");
    sandbox.write("docs/rules", "not the home of rules\n");
    sandbox.write("docs/rules.md/inside.txt", "not the home of rules either\n");
    sandbox.stage();
    let (out, stderr, code) = sandbox.run(&["show", "register@dirhome@rule"]);
    assert_eq!(code, 0, "{out}{stderr}");
    assert!(
        out.contains("dirhome: (the tree holds neither shape)"),
        "{out}"
    );
}

/// The claim, per `design@model@planned-path-form`: `show` on a planned reference resolves whether
/// or not the target exists, says which, and lists the working documents that cite it, which are
/// the sites a conversion edits; one the check refuses resolves to nothing with the check's
/// finding, its statement then its repair. Mutation checked, and caught: the two texts of the cause
/// swapped in the planned arm of `show`.
#[test]
fn show_of_a_planned_path_lists_its_citations_and_says_whether_it_exists() {
    let sandbox = Sandbox::new("show-planned", "minimal");
    sandbox.write(
        "docs/work/README.md",
        "# Plan documents\n\nThe mock's plans directory: each plan a directory directly \
         under it.\n\nIt creates `planned@minimal@code/new.rs` beside \
         `planned@minimal@code/lib.rs`.\n\nThe same target, slashed: `planned@minimal@code/new.rs/`.\n",
    );
    let (absent, stderr, code) = sandbox.run(&["show", "planned@minimal@code/new.rs"]);
    assert_eq!(code, 0, "{stderr}");
    assert!(absent.contains("does not hold the target"), "{absent}");
    assert!(absent.contains("docs/work/README.md:5"), "{absent}");
    // The slash is a kind claim, not another target: both citations are listed.
    assert!(absent.contains("docs/work/README.md:7"), "{absent}");

    // The path the planned form converts to lists the planned citations: the sites to edit.
    let (path, _, code) = sandbox.run(&["show", "path@minimal@code/lib.rs"]);
    assert_eq!(code, 0, "{path}");
    assert!(
        path.starts_with("path@minimal@code/lib.rs  code/lib.rs\n"),
        "{path}"
    );
    assert!(path.contains("docs/work/README.md:5"), "{path}");

    // A reference the check refuses resolves to nothing here too.
    let (refused, _, code) = sandbox.run(&["show", "planned@minimal@../x.rs"]);
    assert_eq!(code, 1, "{refused}");
    assert!(
        refused.contains("resolves to nothing: `planned@minimal@../x.rs` is refused"),
        "{refused}"
    );
    assert!(refused.contains("→ anchor at the anchor"), "{refused}");

    let (present, stderr, code) = sandbox.run(&["show", "planned@minimal@code/lib.rs"]);
    assert_eq!(code, 0, "{stderr}");
    assert!(present.contains("now exists"), "{present}");
    assert!(
        !present.contains("A doc comment pointing"),
        "no body is printed: {present}"
    );
    assert!(present.contains("docs/work/README.md:5"), "{present}");
}

/// A binary built from another checkout would judge this tree with that checkout's rules, and write
/// that checkout's texts into it. Someone who only reads can use the binary at hand. See
/// `design@check@a-foreign-build-is-refused`.
///
/// The copy stands for the second checkout: a crate declaring the binary's package name at the
/// path relative to the tree `cli` has in this repository.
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
        assert!(
            // The profile of the clean is the binary's, which is this test's.
            stderr.contains(&format!(
                "cargo clean{} -p knowledge-architect -p knowledge-architect-check -p knowledge-architect-git -p knowledge-architect-cargo-reader -p knowledge-architect-model -p knowledge-architect-query -p knowledge-architect-transcript -p knowledge-architect-worktree-pool -p knowledge-architect-history -p knowledge-architect-mutate -p knowledge-architect-methodology`",
                if cfg!(debug_assertions) {
                    ""
                } else {
                    " --release"
                }
            )),
            "{stderr}"
        );
        assert!(out.is_empty(), "nothing ran: {out}");
    }
    // Our own repository pins `"self"`, which no build of another checkout satisfies.
    for pin in [knowledge_architect::CHECKER_VERSION, "self"] {
        pin_copy_to(&sandbox, pin);
        for command in [
            &["issues"][..],
            &["show", "register@goal"],
            &["id", "a-free-id"],
            &["anchors"],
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

/// The claim: the refusal covers every library the binary links, the git crate's included, so a
/// tree holding the git crate at another path than the binary was built from is refused too.
#[test]
fn a_tree_holding_the_git_crate_at_another_path_than_the_binarys_is_refused() {
    let sandbox = Sandbox::seeded(
        "foreign-git",
        "minimal",
        &[(
            "crates/version-control/git/Cargo.toml",
            "[package]\nname = \"knowledge-architect-git\"\n",
        )],
    );
    let (out, stderr, code) = sandbox.run(&["check"]);
    assert_eq!(code, 2, "{out}{stderr}");
    assert!(
        stderr.contains("its `knowledge-architect-git` was compiled at"),
        "{stderr}"
    );
    assert!(out.is_empty(), "nothing ran: {out}");
}

/// The claim: the refusal covers each crate that holds a command's logic, so a tree holding one at
/// another path than the binary was built from is refused.
#[test]
fn a_tree_holding_a_command_s_crate_at_another_path_than_the_binarys_is_refused() {
    for (directory, name) in [
        ("knowledge/query", "query"),
        ("transcript", "transcript"),
        ("version-control/history", "history"),
    ] {
        let package = format!("knowledge-architect-{name}");
        let manifest = format!("[package]\nname = \"{package}\"\n");
        let path = format!("crates/{directory}/Cargo.toml");
        let sandbox = Sandbox::seeded(
            &format!("foreign-{name}"),
            "minimal",
            &[(path.as_str(), manifest.as_str())],
        );
        let (out, stderr, code) = sandbox.run(&["check"]);
        assert_eq!(code, 2, "{name}: {out}{stderr}");
        assert!(
            stderr.contains(&format!("its `{package}` was compiled at")),
            "{stderr}"
        );
        assert!(out.is_empty(), "nothing ran: {out}");
    }
}

/// The claim: the refusal covers each library a command's crate links that no other test of the
/// refusal seeds, so a tree holding one at another path than the binary was built from is refused.
/// Mutation checks, in `main`'s list `linked`: the crate directory of the row of `history` made
/// `knowledge_architect_worktree_pool::CRATE_DIR`, and those of `cargo-reader` and `worktree-pool`
/// each made `knowledge_architect_model::CRATE_DIR`, are each caught.
#[test]
fn a_tree_holding_a_linked_library_at_another_path_than_the_binarys_is_refused() {
    for (directory, name) in [
        ("cargo-reader", "cargo-reader"),
        ("version-control/worktree-pool", "worktree-pool"),
        ("version-control/history", "history"),
        ("mutate", "mutate"),
        ("knowledge/methodology", "methodology"),
    ] {
        let package = format!("knowledge-architect-{name}");
        let manifest = format!("[package]\nname = \"{package}\"\n");
        let path = format!("crates/{directory}/Cargo.toml");
        let sandbox = Sandbox::seeded(
            &format!("foreign-{name}"),
            "minimal",
            &[(path.as_str(), manifest.as_str())],
        );
        let (out, stderr, code) = sandbox.run(&["check"]);
        assert_eq!(code, 2, "{name}: {out}{stderr}");
        assert!(
            stderr.contains(&format!("its `{package}` was compiled at")),
            "{stderr}"
        );
        assert!(out.is_empty(), "nothing ran: {out}");
    }
}

/// The claim: the refusal covers the model crate too, so a tree holding it at another path than the
/// binary was built from is refused.
#[test]
fn a_tree_holding_the_model_crate_at_another_path_than_the_binarys_is_refused() {
    let sandbox = Sandbox::seeded(
        "foreign-model",
        "minimal",
        &[(
            "crates/knowledge/model/Cargo.toml",
            "[package]\nname = \"knowledge-architect-model\"\n",
        )],
    );
    let (out, stderr, code) = sandbox.run(&["check"]);
    assert_eq!(code, 2, "{out}{stderr}");
    assert!(
        stderr.contains("its `knowledge-architect-model` was compiled at"),
        "{stderr}"
    );
    assert!(out.is_empty(), "nothing ran: {out}");
}

/// The claim: no `git` on the path is exit 2 naming git, never an empty walk.
///
/// An empty walk is the dangerous answer: a project with no document is reported as one with
/// nothing wrong, which is the failure class this tool exists to prevent.
#[test]
fn a_run_with_no_git_on_the_path_is_exit_two_naming_git() {
    let sandbox = project("minimal");
    let empty = sandbox.outside("empty");
    std::fs::create_dir_all(&empty).expect("a directory holding no git");
    let (stdout, stderr, code) = run_with_path(&sandbox.dir, &["check"], &empty);
    assert_eq!(code, 2, "{stdout}{stderr}");
    assert!(stderr.contains("git is not on the PATH"), "{stderr}");
    assert!(!stdout.contains("PASSED"), "{stdout}");
}

/// The claim: a project directory outside any git worktree is exit 2 carrying git's own reason.
#[test]
fn a_project_outside_a_worktree_is_exit_two_carrying_gits_reason() {
    let sandbox = Sandbox::without_git("no-worktree", "minimal");
    let (stdout, stderr, code) = sandbox.run(&["check"]);
    assert_eq!(code, 2, "{stdout}{stderr}");
    assert!(
        stderr.to_lowercase().contains("not a git repository"),
        "{stderr}"
    );
    assert!(!stdout.contains("PASSED"), "{stdout}");
}

/// The claim: the developer's own global ignore file does not decide what is walked.
///
/// `core.excludesFile` lives in the home directory and is no part of any project, so a line in
/// it would take an untracked live document out of every check on one clone and not on another.
/// The run is pinned against it, and this states the pin by giving the run a home directory
/// whose git configuration ignores one of the fixture's files.
#[test]
fn a_per_user_ignore_file_does_not_decide_the_walk() {
    // The document is left UNTRACKED on purpose: the ignore rules act on untracked files
    // alone, so a staged one would be listed whatever any ignore file said and the test would
    // pass over the pin without touching it.
    let sandbox = Sandbox::new("global-ignore", "minimal");
    sandbox.write("notes/scratch.md", DANGLING);
    let home = sandbox.outside("home");
    std::fs::create_dir_all(home.join(".config/git")).expect("a fake home");
    std::fs::write(home.join(".config/git/ignore"), "scratch.md\n").expect("a global rule");
    std::fs::write(
        home.join(".gitconfig"),
        "[core]\n\texcludesFile = ~/.config/git/ignore\n",
    )
    .expect("a global configuration");

    let config = home.join(".config");
    let env: Vec<(&str, &Path)> = vec![("HOME", home.as_path()), ("XDG_CONFIG_HOME", &config)];
    let (out, stderr, code) = run_with_env(&sandbox.dir, &["check"], &env);
    assert_eq!(code, 1, "the document stays live: {out}{stderr}");
    assert!(out.contains("no-such-thing"), "{out}");

    // The same run without the fake home, so the count is the same either way.
    let (plain, _, _) = sandbox.run(&["check"]);
    assert_eq!(walked_count(&out), walked_count(&plain));
}

/// The claim: a project written this way has nothing wrong with it, so a commit over it is
/// judged and contributes no finding of its tree.
///
/// Every test below reads a planted finding out of a run whose other findings are none. With
/// a tree that failed, every commit would carry its tree's findings and each test's counts
/// would be counts of the fixture.
#[test]
fn the_fixture_project_is_one_the_checks_find_nothing_wrong_with() {
    let history = History::new("commit-clean");
    tiny_project(&history, false);
    history.commit("The project is created\n");
    let (stdout, stderr, code) = history.run(&["check"]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    assert!(stdout.contains("PASSED: no findings"), "{stdout}");
}

/// The claim: `--help` opens with the binary's own description, not with the doc comment the
/// library writes for a binary's author about the command enum.
#[test]
fn help_opens_with_the_binarys_description() {
    let description = |flag: &str| {
        let out = Command::new(klarch())
            .arg(flag)
            .output()
            .expect("the binary runs");
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert!(out.status.success(), "{stdout}");
        let (intro, _) = stdout
            .split_once("Usage:")
            .expect("usage after the introduction");
        assert!(
            !intro.trim().is_empty() && !intro.contains("flattens this enum"),
            "{stdout}"
        );
        intro.trim().to_owned()
    };
    assert_eq!(description("-h"), description("--help"));
}

/// The claim: the count line of `commits` counts a commit whose message alone carries findings
/// as failed, beside the commit before it that passed, and alone in a range of its own. Its verdict
/// and its findings are
/// `path@testing@tests/check_outcome/commits_messages.rs`'s test of the same name.
#[test]
fn a_commit_failing_on_its_message_alone_is_counted_failed() {
    let history = History::new("commit-message-fails");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    let clean = history.commit("A subject line\n\nIt argues from `design@tiny@tiny-anchor`.\n");
    history.commit("A subject line\n\nIt names `design@tiny@nothing` and `design@tiny@none`.\n");
    let (stdout, stderr, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    assert!(stdout.contains("2 commits, 1 passed, 1 failed"), "{stdout}");
    let (stdout, stderr, _) = history.run(&["commits", &format!("{clean}..HEAD")]);
    assert!(
        stdout.contains("1 commit, 0 passed, 1 failed"),
        "{stdout}{stderr}"
    );
}

/// The claim: a range whose one commit's message holds a span git refuses to be asked about,
/// one beyond a symbolic link, is judged and exits 1, its count line counting that commit failed,
/// rather than stopping with exit 2. Its verdict and its finding are
/// `path@testing@tests/check_outcome/commits_messages.rs`'s test of
/// the same name.
#[test]
fn a_message_span_git_refuses_to_ask_about_fails_its_commit_alone() {
    let history = History::new("commit-message-beyond-link");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    history.commit("A subject line\n\nIt is not `path@tiny@link/goals.md`.\n");
    link_dir("docs", history.dir.join("link"));
    let (stdout, stderr, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    assert!(stdout.contains("1 commit, 0 passed, 1 failed"), "{stdout}");
}

/// The claim: a message's ignore batch that git refuses fails the run, though nothing else is wrong
/// with the commit: the count line counts the commit failed, the verdict line counts the refusal,
/// and the run exits 1. The commit's tree holds the target as a file under a directory, so the span
/// resolves; the working tree then holds that directory as a symbolic link, which git refuses to
/// be asked through. The finding and its repair are
/// `path@testing@tests/check_outcome/commits_messages.rs`'s test of the same name.
#[test]
fn a_refused_message_ignore_batch_fails_a_commit_that_has_nothing_else_wrong() {
    let history = History::new("commit-message-refused-alone");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    history.write("link/data.txt", "data\n");
    history.commit("A subject line\n\nIt adds `path@tiny@link/data.txt`.\n");
    std::fs::remove_dir_all(history.dir.join("link")).expect("the directory");
    link_dir("docs", history.dir.join("link"));
    let (stdout, stderr, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    assert!(stdout.contains("1 commit, 0 passed, 1 failed"), "{stdout}");
    assert_eq!(
        stdout.trim_end().lines().last(),
        Some("FAILED: 1 finding above"),
        "{stdout}"
    );
}

/// The claim, per `issue@model@a-path-git-reads-as-a-pathspec-stops-the-run-or-misreads`: a branch
/// whose later commit replaces a directory by a symbolic link exits 1 under `commits`, its count
/// line counting failed the earlier commit whose message names a path under that directory and
/// passed the later one. That the tip passes `check`, the finding and its repair, which names no
/// reword, are
/// `path@testing@tests/check_outcome/commits_messages.rs`'s test of the same name.
#[test]
fn a_span_correct_in_its_commit_and_refused_through_the_tip_s_link_names_no_reword() {
    let history = History::new("commit-message-tip-link");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    history.write("link/data.txt", "data\n");
    history.commit("A file is added\n\nIt adds `path@tiny@link/data.txt`.\n");
    std::fs::remove_dir_all(history.dir.join("link")).expect("the directory");
    link_dir("docs", history.dir.join("link"));
    let manifest = history.dir.join("knowledge-architect.toml");
    let text = std::fs::read_to_string(&manifest).expect("the manifest");
    std::fs::write(
        &manifest,
        text.replace("skip-files = []", "skip-files = [\"link\"]"),
    )
    .expect("the manifest is rewritten");
    history.commit("The directory becomes a link\n");
    let (stdout, stderr, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    assert!(stdout.contains("2 commits, 1 passed, 1 failed"), "{stdout}");
}

/// The claim: a commit whose manifest does not load fails the run with exit 1, its count line
/// counting it failed and the commit after it passed, and the verdict line says `FAILED`. Which
/// commit failed, and the finding with its repair, are
/// `path@testing@tests/check_outcome/commits_trees.rs`'s, in its test of the same name.
///
/// A run that passed over it would take the message out of the regime with exit 0.
#[test]
fn a_commit_whose_manifest_does_not_load_fails_the_run_and_the_next_one_is_judged() {
    let history = History::new("commit-premigration");
    tiny_project(&history, true);
    let base = history.commit("The project is created\n");
    history.commit("A commit from before the manifest was migrated\n");
    tiny_project(&history, false);
    history.commit("The manifest is migrated\n\nIt records `design@tiny@tiny-anchor`.\n");
    let (stdout, stderr, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    assert!(stdout.contains("2 commits, 1 passed, 1 failed"), "{stdout}");
    let last = stdout.trim_end().lines().last().expect("a verdict line");
    assert!(last.starts_with("FAILED"), "{last}");
}

/// The claim: `check --staged` over an index that holds no manifest refuses with the cause and,
/// on the line under it, the repair that fits it: staging the manifest.
#[test]
fn check_staged_names_the_repair_of_a_manifest_the_index_lacks() {
    let history = History::new("staged-no-manifest");
    tiny_project(&history, false);
    history.commit("The project is created\n");
    history.git(&["rm", "-q", "--cached", "knowledge-architect.toml"]);
    let (stdout, stderr, code) = history.run(&["check", "--staged"]);
    assert_eq!(code, 2, "{stdout}{stderr}");
    assert!(
        stderr.contains(
            "the staged tree cannot be judged: its tree holds no knowledge-architect.toml\n       \
             stage knowledge-architect.toml"
        ),
        "{stderr}"
    );
}

/// The claim: a commit whose tree carries a finding fails the run with exit 1, its count line
/// counting it failed and the commit after it passed. The findings of its tree and of its message
/// are printed, which no other test of this file would notice. Their variants
/// are `path@testing@tests/check_outcome/commits_trees.rs`'s, in its test of the same name.
#[test]
fn a_failing_tree_is_a_finding_and_its_message_is_still_judged() {
    let history = History::new("commit-middle-fails");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    history.write(
        "docs/note.md",
        "# A note\n\nIt names `design@tiny@no-such-decision`.\n",
    );
    history.commit("A note is added\n\nIt names `design@tiny@no-such-message-ref`.\n");
    history.remove("docs/note.md");
    history.commit("The note leaves\n");
    let (stdout, stderr, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    for cited in ["no-such-decision", "no-such-message-ref"] {
        assert!(
            stdout.contains(&format!("`design@tiny@{cited}`")),
            "{stdout}"
        );
    }
    assert!(stdout.contains("2 commits, 1 passed, 1 failed"), "{stdout}");
}

/// The claim: a last commit whose tree stops before the last phase fails the run like any other
/// commit, with exit 1 and the verdict line `FAILED`. Its verdict, which says its message was
/// judged against nothing, and its one finding are
/// `path@testing@tests/check_outcome/commits_trees.rs`'s, in its test of the same name.
#[test]
fn a_last_commit_whose_tree_stops_before_the_last_phase_fails_and_its_message_is_unjudged() {
    let history = History::new("commit-stopped-last");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    // The new decision is defined in a file the walk cannot read, so against the table the
    // reference would dangle; the message is right, and the tree is what is wrong.
    history.write_bytes(
        "docs/new.md",
        b"# New\n\n## A new decision `subject:new-one`\n\ncaf\xe9\n",
    );
    history.commit("Adds `design@tiny@new-one`\n");
    let (stdout, stderr, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    let last = stdout.trim_end().lines().last().expect("a verdict line");
    assert!(last.starts_with("FAILED"), "{last}");
}

/// The claim: the range's last commit is judged like every other: its failing tree fails the run
/// with exit 1 and the verdict line `FAILED`. The finding naming the commit is
/// `path@testing@tests/check_outcome/commits_trees.rs`'s, in its test of the same name.
#[test]
fn a_last_commit_whose_tree_fails_is_a_finding_of_the_run() {
    let history = History::new("commit-head-fails");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    // A live document naming a decision nothing defines: one `references` finding, in the
    // tree rather than in the message.
    history.write(
        "docs/note.md",
        "# A note\n\nIt names `design@tiny@no-such-decision`.\n",
    );
    history.commit("A note is added\n");
    let (stdout, stderr, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    let last = stdout.trim_end().lines().last().expect("a verdict line");
    assert!(last.starts_with("FAILED"), "{last}");
}

/// The claim: where HEAD sits changes nothing. A HEAD checked out inside the range is judged
/// like any other commit: its failing tree fails the run with exit 1 and the verdict line
/// `FAILED`. The finding naming it is `path@testing@tests/check_outcome/commits_trees.rs`'s, in
/// its test of the same name.
#[test]
fn a_head_inside_the_range_is_judged_like_any_other_commit() {
    let history = History::new("commit-head-inside");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    history.write(
        "docs/note.md",
        "# A note\n\nIt names `design@tiny@no-such-decision`.\n",
    );
    let planted = history.commit("A note is added\n");
    history.remove("docs/note.md");
    let last = history.commit("The note is removed\n");
    history.git(&["checkout", "-q", "--detach", &planted]);
    let (stdout, stderr, code) = history.run(&["commits", &format!("{base}..{last}")]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    let verdict = stdout.trim_end().lines().last().expect("a verdict line");
    assert!(verdict.starts_with("FAILED"), "{verdict}");
}

/// The claim: a last commit whose tree cannot be assembled at all fails the run like any other
/// commit's, with exit 1 and the verdict line `FAILED`. The verdicts of it and of the commit
/// before it are `path@testing@tests/check_outcome/commits_trees.rs`'s, in its test of the same
/// name.
#[test]
fn a_last_commit_whose_manifest_does_not_load_is_a_finding_of_the_run() {
    let history = History::new("commit-last-unloadable");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    history.commit("A subject line\n\nIt records `design@tiny@tiny-anchor`.\n");
    tiny_project(&history, true);
    history.commit("The manifest goes back to a shape this tool refuses\n");
    // The working tree gets a manifest again: the binary locates its project by reading one,
    // so a tree whose manifest does not load refuses before any range is walked. What is under
    // test is the last commit's tree, which keeps it.
    tiny_project(&history, false);

    let (stdout, stderr, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    let last = stdout.trim_end().lines().last().expect("a verdict line");
    assert!(last.starts_with("FAILED"), "{last}");
}

#[test]
fn an_empty_range_is_a_pass_that_says_it_judged_nothing() {
    let history = History::new("commit-empty");
    tiny_project(&history, false);
    history.commit("The project is created\n");
    let (stdout, stderr, code) = history.run(&["commits", "HEAD..HEAD"]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    assert!(stdout.contains("no commit is in range"), "{stdout}");
    assert!(stdout.contains("PASSED: no findings"), "{stdout}");
}

#[test]
fn a_range_that_does_not_resolve_could_not_run() {
    let history = History::new("commit-bad-range");
    tiny_project(&history, false);
    history.commit("The project is created\n");
    let (stdout, stderr, code) = history.run(&["commits", "origin/nowhere..HEAD"]);
    assert_eq!(code, 2, "{stdout}{stderr}");
    assert!(stderr.contains("does not resolve"), "{stderr}");
    assert!(
        stderr.contains("fetch each revision the range names, or correct the name"),
        "{stderr}"
    );
}

/// A reader that closes the pipe early ends the run quietly with exit 2, never with a panic
/// on stderr: `cargo klarch model | head` is how a citation is located, and the panic the
/// standard print macros raise on a broken pipe made that idiom print a backtrace hint.
#[test]
fn a_closed_stdout_ends_the_run_quietly_with_exit_2() {
    let project = project("planted");
    let (reader, writer) = std::io::pipe().expect("a pipe");
    drop(reader);
    let out = Command::new(klarch())
        .args(["model"])
        .current_dir(&project.dir)
        .stdout(writer)
        .output()
        .expect("the binary runs");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(2), "stderr: {stderr}");
    assert!(
        !stderr.contains("panicked") && !stderr.contains("Broken pipe"),
        "the closed pipe must not be reported: {stderr}"
    );
}

/// The claim: `check`, whose renderer prints a failing report, ends with exit 2 on a closed stdout
/// and not with the report's 1, per `design@cli@exit-code-ladder`: the renderer's writer ends the
/// run before it returns a verdict. Mutation checked: `std::process::exit(2)` made
/// `std::process::exit(1)` on a broken pipe in `path@check@src/commands/output.rs`; caught.
#[test]
fn a_closed_stdout_ends_a_failing_check_with_exit_2() {
    let project = project("planted");
    let (reader, writer) = std::io::pipe().expect("a pipe");
    drop(reader);
    let out = Command::new(klarch())
        .args(["check"])
        .current_dir(&project.dir)
        .stdout(writer)
        .output()
        .expect("the binary runs");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(2), "stderr: {stderr}");
    assert!(
        stderr.is_empty(),
        "the closed pipe is not reported: {stderr}"
    );
}

/// The claim: a command of `query`, which holds a copy of the writer, ends the same way, per
/// `design@cli@exit-code-ladder`. Mutation checked: exit 0 in that copy.
#[test]
fn a_closed_stdout_ends_a_command_over_the_record_with_exit_2() {
    let project = project("planted");
    let (reader, writer) = std::io::pipe().expect("a pipe");
    drop(reader);
    let out = Command::new(klarch())
        .args(["anchors"])
        .current_dir(&project.dir)
        .stdout(writer)
        .output()
        .expect("the binary runs");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(2), "stderr: {stderr}");
    assert!(
        stderr.is_empty(),
        "the closed pipe is not reported: {stderr}"
    );
}

/// The claim: a writer refuses over an incomplete model. `generate` over `unsound`, which stops at
/// phase 2, exits 2 and says why. That it writes nothing is the test of the same name in
/// `path@testing@tests/check_outcome/generated.rs`.
#[test]
fn index_over_an_incomplete_model_refuses_and_writes_nothing() {
    let sandbox = Sandbox::new("index-refuses", "unsound");
    let (out, err, code) = sandbox.run(&["generate"]);
    assert_eq!(code, 2, "stdout:\n{out}\nstderr:\n{err}");
    assert!(err.contains("the model is incomplete"), "{err}");
    assert!(err.contains("Nothing was written."), "{err}");
}

/// The claim: `--version` answers from any directory, project or not, with the version of the
/// package the binary was built from, so a session can ask which checker ran rather than read the
/// project's pin. Shown to fail before the flag existed: clap refused the argument and exited 2.
#[test]
fn the_binary_reports_its_version_from_anywhere() {
    let nowhere = tempfile::TempDir::with_prefix("klarch-version-").expect("a scratch directory");
    let (out, err, code) = run_in(nowhere.path(), &["--version"]);
    assert_eq!(code, 0, "{err}");
    assert_eq!(
        out.trim(),
        format!("klarch {}", env!("CARGO_PKG_VERSION")),
        "{out}"
    );
}

/// The claim: with nothing to fix, `check --fix` prints exactly what `check` prints and exits as
/// it does. Mutation checked: an install run whenever the project serves a harness is still
/// silent here, but printing a header before the report fails the comparison.
#[test]
fn check_fix_with_nothing_to_fix_is_a_plain_check() {
    let sandbox = Sandbox::new("fix-nothing", "minimal");
    let plain = sandbox.run(&["check"]);
    let fixed = sandbox.run(&["check", "--fix"]);
    assert_eq!(plain.2, 0, "{}{}", plain.0, plain.1);
    assert_eq!(fixed, plain);
}

/// The claim: `--fix` belongs to `check` alone; `commits` judges history and refuses it, which
/// clap answers with exit 2.
#[test]
fn commits_takes_no_fix() {
    let (_, err, code) = run("minimal", &["commits", "--fix", "HEAD"]);
    assert_eq!(code, 2, "{err}");
}

/// The claim: a `--fix` run that refuses a symlinked destination, with nothing written, exits 2 and
/// names the symlink. Mutation checked: exiting 1 whatever was written fails the code. That nothing
/// is written through the link is the test of the same name in
/// `path@testing@tests/check_outcome/generated.rs`.
#[test]
fn check_fix_refuses_a_symlinked_destination_and_writes_nothing() {
    let sandbox = stale_page("fix-symlink");
    let outside = sandbox.outside("outside.md");
    std::fs::write(&outside, "outside the project\n").expect("a file outside the project");
    let manifest =
        std::fs::read_to_string(sandbox.path("knowledge-architect.toml")).expect("the manifest");
    sandbox.write(
        "knowledge-architect.toml",
        &manifest.replace(
            "skip-files = [\"notes/generated.md\"]",
            &format!("skip-files = [\"notes/generated.md\", \"{FIX_PAGE}\"]"),
        ),
    );
    // After the manifest, whose write publishes the page again.
    std::fs::remove_file(sandbox.path(FIX_PAGE)).expect("the page is removed");
    link_file(&outside, sandbox.path(FIX_PAGE));
    sandbox.stage();
    let (out, err, code) = sandbox.run(&["check", "--fix"]);
    assert_eq!(code, 2, "{out}{err}");
    assert!(err.contains("symlink"), "{err}");
}

/// The claim: a finding in a file git does not track is followed by one note naming the file
/// as untracked, above the verdict, and naming the findings' own repairs for a file that belongs
/// to the project, since the walk reads it whether or not it is committed; a finding in a tracked
/// file brings no note. The untracked set the note names is
/// `a_finding_in_an_untracked_file_is_followed_by_a_note_naming_it` of
/// `path@testing@tests/check_outcome/check_phases.rs`.
#[test]
fn a_finding_in_an_untracked_file_is_followed_by_a_note_naming_it() {
    // Each finding is an unanchored path into `docs/`, a directory the mock holds.
    let sandbox = Sandbox::seeded("untracked-note", "core", &[("tracked.md", "`docs/a`\n")]);
    let (out, stderr, code) = sandbox.run(&["check"]);
    assert_eq!(code, 1, "{out}{stderr}");
    assert!(!out.contains("untracked:"), "{out}");

    // Written after the copy was staged, so git does not track it.
    sandbox.write("scratch.md", "`docs/c`\n");
    let (out, stderr, code) = sandbox.run(&["check"]);
    assert_eq!(code, 1, "{out}{stderr}");
    let lines: Vec<&str> = out.lines().collect();
    let note = lines
        .iter()
        .position(|l| l.contains("untracked:"))
        .expect("a note naming the untracked file");
    assert_eq!(
        lines[note], "1 file above is untracked: scratch.md",
        "{out}"
    );
    assert!(
        lines[note + 1].contains("repair a file that belongs to the project as its findings say"),
        "{out}"
    );
    assert!(
        lines.last().expect("a verdict").starts_with("FAILED:"),
        "{out}"
    );

    // Two findings in one file name it once, and a second file makes the count plural.
    sandbox.write("scratch.md", "`docs/c`\n`docs/e`\n");
    sandbox.write("other.md", "`docs/g`\n");
    let (out, stderr, code) = sandbox.run(&["check"]);
    assert_eq!(code, 1, "{out}{stderr}");
    assert!(
        out.lines()
            .any(|l| l == "2 files above are untracked: other.md, scratch.md"),
        "{out}"
    );
}

/// The claim: a finding with no line, from a run stopped at phase 2, is noted like any other,
/// and a line break in the untracked name is escaped, so the note stays one line. The phase and
/// the untracked set are `the_untracked_note_covers_a_phase_two_stop_and_escapes_the_name` of
/// `path@testing@tests/check_outcome/check_phases.rs`.
#[test]
fn the_untracked_note_covers_a_phase_two_stop_and_escapes_the_name() {
    let mut cases = vec![(
        "bytes",
        "bytes.md",
        &b"\xff\xfe\n"[..],
        "1 file above is untracked: bytes.md",
    )];
    // Windows refuses a name that holds a line break, per `design@knowledge-architect@platform-skips`.
    if cfg!(unix) {
        cases.push((
            "name",
            "nl\nname.md",
            b"text\n",
            "1 file above is untracked: nl\\nname.md",
        ));
    }
    for (tag, file, bytes, note) in cases {
        let sandbox = Sandbox::new(&format!("untracked-note-phase-two-{tag}"), "core");
        std::fs::write(sandbox.path(file), bytes).expect("an untracked file");
        let (out, stderr, code) = sandbox.run(&["check"]);
        assert_eq!(code, 1, "{out}{stderr}");
        assert!(out.lines().any(|l| l == note), "{out}");
    }
}

/// Write a copy's manifest with `[project] checker-version` set to `value` exactly, bypassing
/// the pinning every other write of a manifest goes through.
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

/// The claim: over a copy of a mock, a pin the binary does not satisfy refuses the run with exit
/// 2 and a message opening with the case: the binary older or newer than the pin, `"fixture"`
/// outside a library, `"self"` where the checker is not built; the pin equal to the binary's
/// version passes. Per `design@check@installed-binary-version-check`.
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

/// The claim: with no key, every command refuses with the key's complaint, a command that reads
/// nothing included.
#[test]
fn a_manifest_without_the_key_refuses_every_command() {
    let sandbox = Sandbox::new("pin-absent", "minimal");
    pin_copy_to(&sandbox, "");
    for args in [
        &["check"][..],
        &["show", "design@minimal@nothing"],
        &["model"],
    ] {
        let (out, err, code) = sandbox.run(args);
        assert_eq!(code, 2, "{args:?}: {out}{err}");
        assert!(
            err.contains("[project] checker-version is absent"),
            "{args:?}: {err}"
        );
    }
}

/// The claim: setup over a project pinning another version refuses, and writes nothing.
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

/// The claim: the foreign-build refusal comes before the pin's, so over a second checkout whose
/// manifest pins another version, the message names the checkout, not the version.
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
    let (out, stderr, code) = sandbox.run(&["check"]);
    assert_eq!(code, 2, "{out}{stderr}");
    assert!(stderr.contains("built from another checkout"), "{stderr}");
    assert!(!stderr.contains("the manifest pins"), "{stderr}");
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
    let (out, err, code) = sandbox.run(&["check"]);
    assert_eq!(code, 2, "{out}{err}");
    let version = err.find("older than the 99.0.0 the manifest pins");
    let field = err.find("unknown field `from-the-future`");
    assert!(version.is_some() && version < field, "{err}");
}

/// Someone tries something in a repository of its own inside a project. The search for a manifest
/// finds the project around it. `check --fix` once wrote there, and `commits` said PASSED about the
/// newest commit of that project, per
/// `design@cli@a-manifest-above-the-work-tree-is-another-repository-s`.
#[test]
fn no_command_acts_on_the_project_around_another_repository() {
    let sandbox = Sandbox::new("around", "core");
    sandbox.git(&["commit", "-qm", "the project"]);
    let trial = sandbox.path("trial");
    std::fs::create_dir(&trial).unwrap();
    sandbox.git(&["init", "-q", "trial"]);
    let before = tree_bytes(&sandbox.dir);
    for args in [
        &["check", "--fix"][..],
        &["commits"],
        &["generate"],
        &["setup", "--apply"],
        &["new-component", "part", "--description", "A part"],
        &["show", "register@goal"],
        &["transcript", "list"],
        &["worktree", "list"],
    ] {
        for dir in [&trial, &trial.join(".git")] {
            let (out, err, code) = run_in(dir, args);
            assert_eq!(code, 2, "{args:?} in {dir:?}: {out}{err}");
            assert!(err.contains("another Git work tree"), "{args:?}: {err}");
            assert_eq!(out, "", "{args:?}");
        }
    }
    assert_eq!(before, tree_bytes(&sandbox.dir));
    // The project's own `.git` directory is no other repository.
    let (out, err, code) = run_in(&sandbox.path(".git"), &["show", "register@goal"]);
    assert_eq!(code, 0, "{out}{err}");

    // A hook sets this variable, and Git is then not asked which repository this is.
    let (out, err, code) = run_with_env(
        &trial.join(".git"),
        &["check", "--fix"],
        &[("GIT_INDEX_FILE", Path::new("index"))],
    );
    assert_eq!(code, 2, "{out}{err}");
    assert_eq!(before, tree_bytes(&sandbox.dir));
}

/// The manifest around a trial repository can be one this version cannot read. It is another
/// repository's, so it stops nothing here and its errors are not the reader's to repair.
#[test]
fn an_unreadable_manifest_around_another_repository_does_not_matter_there() {
    let sandbox = Sandbox::new("around-unreadable", "core");
    std::fs::write(sandbox.path("knowledge-architect.toml"), "[project\n").unwrap();
    std::fs::create_dir(sandbox.path("trial")).unwrap();
    sandbox.git(&["init", "-q", "trial"]);
    let trial = sandbox.path("trial");
    let (out, err, code) = run_in(&trial, &["history", "backups"]);
    assert_eq!(code, 0, "{out}{err}");
    let (out, err, code) = run_in(&trial, &["check"]);
    assert_eq!(code, 2, "{out}{err}");
    assert!(err.contains("another Git work tree"), "{err}");
    // In the project itself the manifest is what has to be repaired.
    let (out, err, code) = sandbox.run(&["history", "backups"]);
    assert_eq!(code, 2, "{out}{err}");
    assert!(err.contains("TOML parse error"), "{err}");
}

/// The variable that tells this test executable to answer as a program of a project would.
const LOCATE_CHILD: &str = "KNOWLEDGE_ARCHITECT_BINARY_TEST_LOCATE_CHILD";

/// Not a test of its own: [`locate_refuses_the_project_around_another_repository`] starts it.
#[test]
fn locate_child_entry() {
    if std::env::var_os(LOCATE_CHILD).is_some() {
        match knowledge_architect::cli::locate() {
            Ok(manifest) => println!("located {}", manifest.root().display()),
            Err(why) => println!("refused {why}"),
        }
    }
}

/// A project's own command finds its project with `cli::locate`. It would otherwise work on the
/// project around a trial repository. `locate` reads the working directory of its process, so it
/// runs in one of its own.
#[test]
fn locate_refuses_the_project_around_another_repository() {
    let sandbox = Sandbox::new("locate-around", "core");
    std::fs::create_dir(sandbox.path("trial")).unwrap();
    sandbox.git(&["init", "-q", "trial"]);
    let located = |dir: &Path| {
        let out = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "locate_child_entry", "--nocapture"])
            .env(LOCATE_CHILD, "1")
            .current_dir(dir)
            .output()
            .unwrap();
        String::from_utf8_lossy(&out.stdout).into_owned()
    };
    let project = located(&sandbox.path("docs"));
    assert!(project.contains("located "), "{project}");
    let trial = located(&sandbox.path("trial"));
    assert!(trial.contains("refused the nearest project is"), "{trial}");
    assert!(trial.contains("another Git work tree"), "{trial}");
}

/// The claim: a commit made through `Sandbox::git` carries the sandbox's identity, not the
/// machine's, so no test's git command depends on the identity of the machine it runs on.
#[test]
fn a_sandbox_commit_carries_the_sandbox_identity() {
    let sandbox = Sandbox::new("sandbox-identity", "core");
    sandbox.git(&["commit", "-qm", "identity"]);
    let out = Command::new("git")
        .args(["log", "-1", "--format=%an <%ae> %cn <%ce>"])
        .current_dir(&sandbox.dir)
        .output()
        .expect("git runs");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "fixture <fixture@example.invalid> fixture <fixture@example.invalid>"
    );
}

/// The claim: `check --staged` run as a pre-commit hook judges the index the commit records, which
/// git names by `GIT_INDEX_FILE`: `.git/index` for a commit of what is staged, a lock file of its
/// own for `commit -a` and for `commit <paths>`, which leave `.git/index` holding what was staged
/// before; and the same in a linked worktree, whose hook git also gives `GIT_DIR`. Per
/// `design@git@index-file-variable-kept`; the forms of `git commit` a hook is covered for are those
/// this test runs.
#[test]
fn check_staged_as_a_pre_commit_hook_judges_the_index_the_commit_records() {
    let sandbox = Sandbox::new("staged-hook", "dirhome");
    commit_all(&sandbox, "the base");
    let hooks = sandbox.path("hooks");
    std::fs::create_dir_all(&hooks).expect("the hooks directory");
    let hook = hooks.join("pre-commit");
    std::fs::write(
        &hook,
        format!("#!/bin/sh\nexec '{}' check --staged\n", klarch().display()),
    )
    .expect("the hook");
    // Windows has no Unix mode bits, per `design@knowledge-architect@platform-skips`, and git runs a script there without one.
    let make_executable = |_script: &Path| {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(_script, std::fs::Permissions::from_mode(0o755))
                .expect("executable");
        }
    };
    make_executable(&hook);
    // The hooks directory is named on the command line, so a machine's own `core.hooksPath`
    // decides nothing here. It lies outside the walk only once ignored; it is ignored before
    // the hook runs, as an untracked file the walk would read.
    std::fs::write(sandbox.path(".git/info/exclude"), "hooks/\n").expect("the exclude file");
    let hooks_path = format!("core.hooksPath={}", hooks.display());
    let commit_in = |dir: &Path, args: &[&str]| {
        let mut all = vec!["-c", hooks_path.as_str(), "commit", "-q"];
        all.extend_from_slice(args);
        let out = sandbox
            .git_command(&all)
            .current_dir(dir)
            .output()
            .expect("git runs");
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        (out.status.success(), text)
    };
    let commit = |args: &[&str]| commit_in(&sandbox.dir, args);
    let readme = std::fs::read_to_string(sandbox.path("README.md")).expect("the README");
    let dangling = format!("{readme}\nIt leans on `design@dirhome@no-such-entry` too.\n");

    // A plain commit of a staged dangling reference: the hook reads `.git/index`.
    sandbox.write("README.md", &dangling);
    sandbox.git(&["add", "README.md"]);
    let (passed, out) = commit(&["-m", "staged"]);
    assert!(!passed, "the hook refuses the staged tree: {out}");
    assert!(out.contains("no-such-entry"), "{out}");

    // `commit -a` of a sound working tree over that index: the hook reads the lock file, which
    // holds the working tree's README, so the commit is made.
    sandbox.write("README.md", &format!("{readme}\nOne more sentence.\n"));
    let (passed, out) = commit(&["-a", "-m", "sound"]);
    assert!(
        passed,
        "the hook passes the tree `commit -a` records: {out}"
    );

    // `commit -a` of a dangling reference over a sound index: `.git/index` passes, and the hook
    // must refuse the tree the commit records all the same.
    sandbox.write("README.md", &dangling);
    let (passed, out) = commit(&["-a", "-m", "unstaged"]);
    assert!(
        !passed,
        "the hook refuses the tree `commit -a` records: {out}"
    );
    assert!(out.contains("no-such-entry"), "{out}");

    // `commit <paths>` reads a lock file of its own too: the dangling README named, refused;
    // a sound one named, over the same index, passed.
    let (passed, out) = commit(&["-m", "named", "README.md"]);
    assert!(
        !passed,
        "the hook refuses the tree `commit <paths>` records: {out}"
    );
    assert!(out.contains("no-such-entry"), "{out}");
    sandbox.write("README.md", &format!("{readme}\nA named sentence.\n"));
    let (passed, out) = commit(&["-m", "named", "README.md"]);
    assert!(
        passed,
        "the hook passes the tree `commit <paths>` records: {out}"
    );

    // A plain commit of a sound staged README passes.
    sandbox.write("README.md", &format!("{readme}\nA staged sentence.\n"));
    sandbox.git(&["add", "README.md"]);
    let (passed, out) = commit(&["-m", "staged, sound"]);
    assert!(passed, "the hook passes the staged tree: {out}");

    // The variants the goal admits beside `-m` and `-q`: a message from `-F`, one from the
    // editor, a run without `-q`, and `--` before the paths, each refused over a failing tree
    // and passed over a sound one.
    let message = hooks.join("message.txt");
    std::fs::write(&message, "from a file\n").expect("the message file");
    let editor = hooks.join("editor.sh");
    std::fs::write(&editor, "#!/bin/sh\necho 'from the editor' > \"$1\"\n").expect("the editor");
    make_executable(&editor);
    // Git runs the editor through a shell, which reads a `\` as an escape, on Windows too.
    let editor = editor
        .to_string_lossy()
        .replace(std::path::MAIN_SEPARATOR, "/");
    let loud = |args: &[&str]| {
        let mut all = vec!["-c", hooks_path.as_str(), "commit"];
        all.extend_from_slice(args);
        let out = sandbox
            .git_command(&all)
            .env("GIT_EDITOR", &editor)
            .output()
            .expect("git runs");
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        (out.status.success(), text)
    };
    let message_path = message.to_string_lossy().into_owned();
    let variants: [&[&str]; 4] = [
        &["-F", &message_path],
        &[],
        &["-m", "loud"],
        &["-m", "separated", "--", "README.md"],
    ];
    for (n, variant) in variants.iter().enumerate() {
        let named = variant.contains(&"--");
        sandbox.write("README.md", &dangling);
        if !named {
            sandbox.git(&["add", "README.md"]);
        }
        let (passed, out) = loud(variant);
        assert!(!passed, "{variant:?} refuses a failing tree: {out}");
        assert!(out.contains("no-such-entry"), "{out}");
        sandbox.write("README.md", &format!("{readme}\nVariant sentence {n}.\n"));
        if !named {
            sandbox.git(&["add", "README.md"]);
        }
        let (passed, out) = loud(variant);
        assert!(passed, "{variant:?} passes a sound tree: {out}");
    }

    // A linked worktree, whose hook git also gives `GIT_DIR`: each form refuses a failing tree
    // and passes a sound one.
    let linked = sandbox.outside("linked");
    sandbox.git(&[
        "worktree",
        "add",
        "-q",
        "--detach",
        &linked.to_string_lossy(),
    ]);
    let readme_at = linked.join("README.md");
    let stage = |dir: &Path| {
        let out = sandbox
            .git_command(&["add", "README.md"])
            .current_dir(dir)
            .output()
            .expect("git runs");
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    };
    for (n, form) in [&["-a"][..], &["--", "README.md"][..], &[][..]]
        .iter()
        .enumerate()
    {
        let run = |subject: &str| {
            let mut args = vec!["-m", subject];
            args.extend_from_slice(form);
            commit_in(&linked, &args)
        };
        std::fs::write(&readme_at, &dangling).expect("the linked README");
        if form.is_empty() {
            stage(&linked);
        }
        let (passed, out) = run("linked, failing");
        assert!(!passed, "{form:?} in a linked worktree refuses: {out}");
        assert!(out.contains("no-such-entry"), "{out}");
        std::fs::write(&readme_at, format!("{readme}\nLinked sentence {n}.\n"))
            .expect("the linked README");
        if form.is_empty() {
            stage(&linked);
        }
        let (passed, out) = run("linked, sound");
        assert!(passed, "{form:?} in a linked worktree passes: {out}");
    }
}

/// The claim: a `GIT_DIR` naming another repository in the caller's environment changes nothing:
/// the checker asks git about the repository the project's directory lies in. Per
/// `design@git@repository-variables-dropped`.
#[test]
fn a_git_dir_in_the_environment_does_not_redirect_the_walk() {
    let sandbox = Sandbox::new("git-dir-env", "dirhome");
    let other = sandbox.outside("other");
    std::fs::create_dir_all(&other).expect("the other directory");
    for args in [&["init", "-q"][..], &["add", "f"][..]] {
        if args[0] == "add" {
            std::fs::write(other.join("f"), "x\n").expect("a file of the other repository");
        }
        let out = Command::new("git")
            .args(args)
            .current_dir(&other)
            .output()
            .expect("git runs");
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
    let (out, stderr, code) = sandbox.run(&["check"]);
    assert_eq!(code, 0, "the project passes: {out}{stderr}");
    for variable in ["GIT_DIR", "GIT_COMMON_DIR"] {
        let (out, stderr, code) =
            run_with_env(&sandbox.dir, &["check"], &[(variable, &other.join(".git"))]);
        assert_eq!(
            code, 0,
            "{variable} names another repository: {out}{stderr}"
        );
    }
    let (out, stderr, code) = run_with_env(&sandbox.dir, &["check"], &[("GIT_WORK_TREE", &other)]);
    assert_eq!(code, 0, "GIT_WORK_TREE names another tree: {out}{stderr}");
}

/// The claim: an index holding an unmerged path is refused with exit 2, naming the path once.
#[test]
fn check_staged_refuses_an_unmerged_index() {
    let sandbox = Sandbox::new("staged-unmerged", "dirhome");
    commit_all(&sandbox, "the base");
    let readme = std::fs::read_to_string(sandbox.path("README.md")).expect("the README");
    let base = Command::new("git")
        .args(["rev-parse", "--abbrev-ref", "HEAD"])
        .current_dir(sandbox.path(""))
        .output()
        .expect("git runs");
    let base = String::from_utf8_lossy(&base.stdout).trim().to_string();
    sandbox.git(&["checkout", "-qb", "side"]);
    sandbox.write("README.md", &format!("{readme}\nSide.\n"));
    commit_all(&sandbox, "side");
    sandbox.git(&["checkout", "-q", &base]);
    sandbox.write("README.md", &format!("{readme}\nMain.\n"));
    commit_all(&sandbox, "main");
    // The merge conflicts and exits 1; the index it leaves is the subject. It runs through
    // `git_command`, which gives it the sandbox's identity, and its output is kept for the
    // assertion below.
    let merge = sandbox
        .git_command(&["merge", "-q", "side"])
        .output()
        .expect("git runs");
    let unmerged = Command::new("git")
        .args(["ls-files", "-u"])
        .current_dir(sandbox.path(""))
        .output()
        .expect("git runs");
    assert!(
        !unmerged.stdout.is_empty(),
        "the merge left no unmerged path: exit {:?}, {}{}",
        merge.status.code(),
        String::from_utf8_lossy(&merge.stdout),
        String::from_utf8_lossy(&merge.stderr)
    );
    let (out, stderr, code) = sandbox.run(&["check", "--staged"]);
    assert_eq!(code, 2, "{out}{stderr}");
    assert!(
        stderr.contains("the index holds unmerged paths: README.md\n")
            || stderr
                .trim_end()
                .ends_with("the index holds unmerged paths: README.md"),
        "{stderr}"
    );
}

/// `design@check@index-staged-write`: `generate --staged` exits 2 when git's index lock is held, saying
/// that nothing was staged, and when phases 1 to 3 of the staged tree find anything. That git's
/// index is unchanged is the test of the same name in
/// `path@testing@tests/check_outcome/generated.rs`.
#[test]
fn index_staged_refuses_with_the_index_unchanged() {
    let sandbox = handbook_project("index-staged-refused");
    commit_all(&sandbox, "the base");
    sandbox.write(FIX_SOURCE, "# Measure, staged\n");
    sandbox.git(&["add", FIX_SOURCE]);

    let lock = sandbox.path(".git/index.lock");
    std::fs::write(&lock, "").expect("a held lock");
    let (out, stderr, code) = sandbox.run(&["generate", "--staged"]);
    assert_eq!(code, 2, "{out}{stderr}");
    assert!(
        stderr.contains("Nothing was staged.\n       repair what the reason names, and run again"),
        "{stderr}"
    );
    assert!(
        !stderr.contains(".."),
        "one period after git's reason: {stderr}"
    );
    std::fs::remove_file(&lock).expect("the lock released");

    // A gitlink staged in the index stops the staged tree in phase 2, per
    // `design@model@links-are-no-documents`.
    let head = Command::new("git")
        .args(["rev-parse", "HEAD"])
        .current_dir(sandbox.path(""))
        .output()
        .expect("git runs");
    let head = String::from_utf8_lossy(&head.stdout).trim().to_string();
    sandbox.git(&[
        "update-index",
        "--add",
        "--cacheinfo",
        &format!("160000,{head},docs/sub"),
    ]);
    let (out, stderr, code) = sandbox.run(&["generate", "--staged"]);
    assert_eq!(code, 2, "{out}{stderr}");
    assert!(
        stderr.contains("the staged model is incomplete"),
        "{stderr}"
    );
}

/// The claim: `check --fix` exits 2 where the index differs from HEAD and the two trees need
/// different generated files, and prints the refusal naming each file and both repairs. That
/// nothing is written is the test of the same name in
/// `path@testing@tests/check_outcome/generated.rs`.
#[test]
fn fix_refuses_where_the_two_trees_need_different_generated_files() {
    let sandbox = handbook_project("fix-differs");
    commit_all(&sandbox, "the base");
    sandbox.write(FIX_SOURCE, "# Measure, staged\n");
    sandbox.git(&["add", FIX_SOURCE]);
    sandbox.write(FIX_SOURCE, "# Measure, staged, then edited again\n");
    let (out, stderr, code) = sandbox.run(&["check", "--fix"]);
    assert_eq!(code, 2, "{out}{stderr}");
    assert!(
        stderr.contains(&format!(
            "these generated files would differ between the working tree and the staged tree: \
             {FIX_PAGE}\n"
        )),
        "{stderr}"
    );
    assert!(stderr.contains("generate --staged, then"), "{stderr}");
    assert!(
        stderr.contains("to fix the working tree as a whole"),
        "{stderr}"
    );
}

/// The claim: `--fix` with `--staged` is refused with exit 2 before anything is read: run where no
/// project is, it is clap that answers.
#[test]
fn fix_with_staged_is_refused_before_anything_is_read() {
    let nowhere = tempfile::TempDir::with_prefix("klarch-nowhere-").expect("a scratch directory");
    let (out, stderr, code) = run_in(nowhere.path(), &["check", "--fix", "--staged"]);
    assert_eq!(code, 2, "{out}{stderr}");
    assert!(stderr.contains("cannot be used with"), "{stderr}");
}

/// The claim: `generate --staged` exits 2 on a generated path the index holds as a gitlink, a
/// symlink or a directory, naming which, though a walk row hides the path from the survey. A
/// directory at a handbook page stops the edition before anything is staged. That git's index is
/// unchanged is the test of the same name in `path@testing@tests/check_outcome/generated.rs`.
#[test]
fn index_staged_refuses_a_destination_staged_as_another_kind_of_entry() {
    let sandbox = handbook_project("index-staged-kinds");
    let manifest =
        std::fs::read_to_string(sandbox.path("knowledge-architect.toml")).expect("the manifest");
    sandbox.write(
        "knowledge-architect.toml",
        &manifest.replace(
            "skip-files = [\"notes/generated.md\"]",
            &format!("skip-files = [\"notes/generated.md\", \"{FIX_PAGE}\"]"),
        ),
    );
    commit_all(&sandbox, "the base");
    sandbox.write(FIX_SOURCE, "# Measure, staged\n");
    sandbox.git(&["add", FIX_SOURCE]);
    let head = Command::new("git")
        .args(["rev-parse", "HEAD"])
        .current_dir(sandbox.path(""))
        .output()
        .expect("git runs");
    let head = String::from_utf8_lossy(&head.stdout).trim().to_string();
    for mode in ["160000", "120000"] {
        sandbox.git(&[
            "update-index",
            "--cacheinfo",
            &format!("{mode},{head},{FIX_PAGE}"),
        ]);
        let (out, stderr, code) = sandbox.run(&["generate", "--staged"]);
        assert_eq!(code, 2, "mode {mode}: {out}{stderr}");
        assert!(
            stderr.contains("is staged as a symlink or a gitlink"),
            "{stderr}"
        );
    }

    // A directory in the index at the generated path.
    sandbox.git(&["rm", "-q", "-f", "--cached", FIX_PAGE]);
    let blob = Command::new("git")
        .args(["hash-object", "-w", "--stdin"])
        .current_dir(sandbox.path(""))
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .and_then(|mut child| {
            use std::io::Write;
            child
                .stdin
                .take()
                .expect("stdin")
                .write_all(b"a staged note\n")?;
            child.wait_with_output()
        })
        .expect("a blob");
    let blob = String::from_utf8_lossy(&blob.stdout).trim().to_string();
    sandbox.git(&[
        "update-index",
        "--add",
        "--cacheinfo",
        &format!("100644,{blob},{FIX_PAGE}/note.txt"),
    ]);
    let (out, stderr, code) = sandbox.run(&["generate", "--staged"]);
    assert_eq!(code, 2, "{out}{stderr}");
    assert!(stderr.contains(&format!("blocks {FIX_PAGE}")), "{stderr}");
}

/// The claim: an `opt-in` subject register at a location's own path keeps its areas and subjects
/// under that one anchor, which `anchors` lists with no anchor per area; `show` finds the citations
/// of a subject from another area and of an area as a whole, and lists the home's outline, one row
/// per area and per subject. That the check finds nothing and no listing is generated is the test
/// of the same name in `path@testing@tests/check_outcome/generated.rs`.
#[test]
fn a_subject_register_at_a_location_s_path_keeps_its_areas_under_one_anchor() {
    let sandbox = game_sandbox("subject-register");
    let (listing, stderr, code) = sandbox.run(&["show", "register@gdd@game-design"]);
    assert_eq!(code, 0, "{stderr}");
    assert!(listing.contains("(3 entries)"), "{listing}");
    for row in [
        "Combat — `game-design-area@gdd@close-combat`",
        "A sword swing takes 400 ms — `game-design@gdd@sword-swing`",
    ] {
        assert!(listing.contains(row), "no row `{row}`:\n{listing}");
    }
    let (out, stderr, code) = sandbox.run(&["anchors"]);
    assert_eq!(code, 0, "{out}{stderr}");
    for line in [
        "gdd  location  game-design  — Test gdd records",
        "  game-design  game-design/",
    ] {
        assert!(out.lines().any(|l| l == line), "no line `{line}`:\n{out}");
    }
    assert!(
        !out.contains("close-combat"),
        "an area is no anchor:\n{out}"
    );

    let (out, stderr, code) = sandbox.run(&["show", "game-design@gdd@stamina-is-a-currency"]);
    assert_eq!(code, 0, "{out}{stderr}");
    assert!(out.contains("game-design/close-combat/melee.md:7"), "{out}");
    let (out, stderr, code) = sandbox.run(&["show", "game-design-area@gdd@close-combat"]);
    assert_eq!(code, 0, "{out}{stderr}");
    assert!(
        out.contains("game-design/close-combat/ranged.md:7"),
        "{out}"
    );
}

/// The claim: an `opt-in` register the project attaches to a Component is carried by that
/// Component at its `docs/<dir>/`, so the same game design sits under the root's docs/ with no
/// location, its home listed by `anchors` under the root, and `show` finds an area's citations,
/// per `design@model@a-component-carries-what-a-project-attaches`. That the check finds nothing,
/// and reports a file standing at the home, is the test of the same name in
/// `path@testing@tests/check_outcome/generated.rs`.
#[test]
fn a_component_carries_the_register_a_project_attaches_to_it() {
    let sandbox = attached_game_sandbox("component-attached");
    let (out, stderr, code) = sandbox.run(&["anchors"]);
    assert_eq!(code, 0, "{out}{stderr}");
    let line = "  game-design  docs/game-design/";
    assert!(out.lines().any(|l| l == line), "no line `{line}`:\n{out}");
    let (out, stderr, code) = sandbox.run(&["show", "game-design-area@core-mock@close-combat"]);
    assert_eq!(code, 0, "{out}{stderr}");
    assert!(
        out.contains("docs/game-design/close-combat/ranged.md:7"),
        "{out}"
    );
}

/// The claim: each home of a subject register kept by two homes lists, through `show`, its own
/// subjects alone; and a component-scoped subject register has its home at the root's
/// `docs/<dir>/`, as `anchors` lists it. That the check finds nothing in either tree is the test of
/// the same name in `path@testing@tests/check_outcome/generated.rs`.
#[test]
fn each_home_of_a_subject_register_lists_its_own_subjects() {
    let sandbox = two_homes_sandbox("subject-two-homes");
    let (here, stderr, code) = sandbox.run(&["show", "register@gdd@game-design"]);
    assert_eq!(code, 0, "{here}{stderr}");
    assert!(
        here.contains("(3 entries)") && !here.contains("high-magic"),
        "{here}"
    );
    let (there, stderr, code) = sandbox.run(&["show", "register@zz@game-design"]);
    assert_eq!(code, 0, "{there}{stderr}");
    assert!(
        there.contains("(1 entry)")
            && there.contains("Magic — `game-design-area@zz@high-magic`")
            && there.contains("A fireball costs mana — `game-design@zz@fireball-cost`"),
        "{there}"
    );

    let sandbox = component_subject_sandbox("subject-component-scope");
    let (out, stderr, code) = sandbox.run(&["anchors"]);
    assert_eq!(code, 0, "{out}{stderr}");
    assert!(out.lines().any(|l| l == "  region  docs/regions/"), "{out}");
}

/// AC4 of the spec of the graded entries' assembly: `id` answers a free id with exit 0, lists
/// every entity defining an id with exit 1, reports an argument outside the grammar with exit 1,
/// and refuses an incomplete model with exit 2. Mutation checked: the call of
/// `complete_working_tree` in `id` deleted, which answers `free` over a tree missing a map.
#[test]
fn id_answers_free_defined_and_malformed_ids_and_refuses_an_incomplete_model() {
    let (sandbox, _) = worklist_project("id-lookup");
    // The design entry `first-head` of the root, and an issue of the same id in `widget`.
    sandbox.write(
        "widget/docs/open-issues/first-head.md",
        &worklist_issue("nothing"),
    );
    sandbox.stage();
    let (stdout, stderr, code) = sandbox.run(&["generate"]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    sandbox.stage();

    let (stdout, stderr, code) = sandbox.run(&["id", "no-such-thing"]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    assert_eq!(stdout, "no-such-thing  free\n");

    let (stdout, stderr, code) = sandbox.run(&["id", "no-such-thing", "first-head", "two"]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    assert!(stdout.contains("no-such-thing  free"), "{stdout}");
    assert!(
        stdout.contains("design@core-mock@first-head")
            && stdout.contains("issue@widget@first-head"),
        "{stdout}"
    );
    assert!(
        stdout.contains("two            not an id: an id matches [a-z0-9]+(-[a-z0-9]+)+"),
        "{stdout}"
    );

    // Each answer alone gives its own exit: a defined id, and a malformed one.
    let (stdout, _, code) = sandbox.run(&["id", "first-head"]);
    assert_eq!(code, 1, "{stdout}");
    let (stdout, _, code) = sandbox.run(&["id", "two"]);
    assert_eq!(code, 1, "{stdout}");

    // A phase-3 finding: the map of a design home that still holds an area, deleted and staged.
    std::fs::remove_file(sandbox.path("widget/docs/design/README.md")).expect("a map removed");
    sandbox.stage();
    let (stdout, stderr, code) = sandbox.run(&["id", "no-such-thing"]);
    assert_eq!(code, 2, "{stdout}{stderr}");
    assert!(!stdout.contains("free"), "{stdout}");
    assert!(
        stderr.contains("the model is incomplete: phase 3"),
        "{stderr}"
    );
    assert!(stderr.contains("No id is answered over it"), "{stderr}");
    assert!(!stderr.contains("Nothing was written"), "{stderr}");
}

/// `id` refuses an argument holding `@` with the repair of giving the id alone, beside the grammar,
/// a goal's reference included, and refuses a malformed id without `@` with the grammar alone; the
/// exit code stays 1. Mutation checked: in `not_an_id` of `id`, the condition
/// `candidate.contains('@')` replaced by `true`, which adds the repair to `two`; and by `false`,
/// which drops it from the references.
#[test]
fn id_names_the_repair_of_an_argument_given_as_a_reference() {
    let (sandbox, _) = worklist_project("id-reference");
    let (stdout, stderr, code) =
        sandbox.run(&["id", "design@core-mock@first-head", "goal@top-goal", "two"]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    let grammar = "not an id: an id matches [a-z0-9]+(-[a-z0-9]+)+";
    let repair = "; give the id alone, the part after the last `@`";
    assert_eq!(
        stdout,
        format!(
            "design@core-mock@first-head  {grammar}{repair}\n\
             goal@top-goal                {grammar}{repair}\n\
             two                          {grammar}\n"
        ),
        "{stdout}"
    );
}

/// The claim: `klarch` lists the checker's library among those it links, so a copy of it at another
/// path than the binary's is refused, and the refusal names its package.
#[test]
fn a_copy_of_the_checker_s_library_is_refused() {
    let sandbox = Sandbox::seeded(
        "foreign-check",
        "minimal",
        &[(
            "crates/knowledge/check/Cargo.toml",
            "[package]\nname = \"knowledge-architect-check\"\n",
        )],
    );
    let (out, stderr, code) = sandbox.run(&["check"]);
    assert_eq!(code, 2, "{out}{stderr}");
    assert!(
        stderr.contains("its `knowledge-architect-check` was compiled"),
        "{stderr}"
    );
}

#[test]
fn check_fix_with_staged_is_refused_in_a_tree_it_leaves_as_it_was() {
    let sandbox = Sandbox::new("refused-fix-staged", "minimal");
    refused_with_an_untouched_tree(&sandbox, &["check", "--fix", "--staged"]);
}

/// A command line of the shipped declaration, so the walk below names no command.
#[derive(clap::Parser)]
struct Declared {
    #[command(subcommand)]
    command: knowledge_architect::cli::Command,
}

/// Every leaf command of `command`, as the arguments that reach it.
fn leaves(command: &clap::Command, path: Vec<String>, out: &mut Vec<Vec<String>>) {
    let subcommands: Vec<&clap::Command> = command
        .get_subcommands()
        .filter(|c| c.get_name() != "help")
        .collect();
    if subcommands.is_empty() {
        out.push(path);
        return;
    }
    for sub in subcommands {
        let mut next = path.clone();
        next.push(sub.get_name().to_string());
        leaves(sub, next, out);
    }
}

/// The claim of `design@cli@arguments-parse-through-clap`, over every command the declaration
/// holds, a future one included: an argument the command does not declare is exit 2, and the
/// project is left as it was.
#[test]
fn every_command_refuses_an_argument_it_does_not_declare() {
    use clap::CommandFactory;
    let mut commands = Vec::new();
    leaves(&Declared::command(), Vec::new(), &mut commands);
    assert!(commands.len() > 1, "the walk found {commands:?}");
    let sandbox = Sandbox::new("refused-unknown", "minimal");
    for command in commands {
        let mut args: Vec<&str> = command.iter().map(String::as_str).collect();
        args.push("--no-such-argument");
        refused_with_an_untouched_tree(&sandbox, &args);
    }
}

#[test]
fn a_command_missing_a_required_argument_is_refused() {
    let sandbox = Sandbox::new("refused-missing", "minimal");
    refused_with_an_untouched_tree(&sandbox, &["show"]);
}

// --- the register `goal` is the root's alone, and is cited with no anchor ----------------------

/// The claim: `show` resolves a goal and the root's goals home in the forms with no anchor, as the
/// check does, and lists each citation; `id` prints a goal in that form; an anchored form is
/// refused by `show` as malformed. Mutation checked: `spelled` of `path@model@src/entity.rs`
/// spelling every reference with its anchor, `if anchor.is_empty() || root_register(kind) ||`
/// made `if anchor.is_empty() ||`, which makes `id` print `goal@core-mock@core-goal`; caught.
#[test]
fn show_and_id_answer_a_goal_in_the_form_with_no_anchor() {
    let sandbox = core_with_a_part(
        "goal-forms-show",
        &[
            (
                "docs/goals.md",
                "# Goals — core-mock\n\n### A goal of the root `##core-goal`\n\nIt.\n",
            ),
            (
                "part/docs/design/README.md",
                "# part — design\n\nIt serves `goal@core-goal`, in `register@goal`.\n",
            ),
        ],
    );
    let (out, err, code) = sandbox.run(&["show", "goal@core-goal"]);
    assert_eq!(code, 0, "{out}{err}");
    assert!(out.contains("part/docs/design/README.md:3"), "{out}");
    let (out, err, code) = sandbox.run(&["show", "register@goal"]);
    assert_eq!(code, 0, "{out}{err}");
    assert!(out.contains("docs/goals.md"), "{out}");
    for refused in [
        "goal@core-mock@core-goal",
        "register@core-mock@goal",
        "register@*@goal",
    ] {
        let (out, err, code) = sandbox.run(&["show", refused]);
        assert_eq!(code, 2, "{refused}: {out}{err}");
        assert!(err.contains("is malformed"), "{refused}: {err}");
    }
    let (out, err, code) = sandbox.run(&["id", "core-goal"]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(out.contains("goal@core-goal"), "{out}");
    assert!(!out.contains("goal@core-mock@"), "{out}");
}

/// The variable that tells this test executable it was started by [`show_in_a_child`]: the
/// project's directory, the checker directory or nothing, and the reference, separated by the unit
/// separator.
const SHOW_CHILD: &str = "KNOWLEDGE_ARCHITECT_BINARY_TEST_SHOW_CHILD";

/// Not a test of its own: does nothing unless started by [`show_in_a_child`]. Then it runs `show`
/// through `cli::run` with the checker directory it is given, and exits 0 where `show` returned
/// `ExitCode::SUCCESS` and 1 for any other code; an `Err` from `cli::run` panics, which fails the
/// child.
#[test]
fn show_child_entry() {
    let Ok(joined) = std::env::var(SHOW_CHILD) else {
        return;
    };
    let parts: Vec<&str> = joined.split('\u{1f}').collect();
    let [root, checker, reference] = parts[..] else {
        panic!("three parts in {joined:?}");
    };
    let manifest = knowledge_architect::Manifest::find(Path::new(root)).expect("the manifest");
    let dirs: Vec<&Path> = if checker.is_empty() {
        Vec::new()
    } else {
        vec![Path::new(checker)]
    };
    let command = knowledge_architect::cli::Command::Show(knowledge_architect::cli::ShowArgs {
        reference: reference.to_string(),
        without_supplement: false,
        tag: None,
        bodies: false,
    });
    let code =
        knowledge_architect::cli::run(command, &manifest, &dirs, &mut []).expect("show runs");
    std::process::exit(if code == std::process::ExitCode::SUCCESS {
        0
    } else {
        1
    });
}

/// The stdout of `show` run through `cli::run` over `root`, with `checker` as its checker
/// directory, in a child process of this test executable: `show` writes to the process's stdout,
/// which a test in process cannot read. This harness, [`SHOW_CHILD`] and [`show_child_entry`] exist
/// because a typed command prints rather than returning its data,
/// `issue@knowledge-architect@a-typed-command-prints-and-exits-rather-than-returning-data`.
fn show_in_a_child(root: &Path, checker: Option<&Path>, reference: &str) -> String {
    let checker = checker.map(|c| c.display().to_string()).unwrap_or_default();
    let out = Command::new(std::env::current_exe().expect("the test executable"))
        .args([
            "--exact",
            "show_child_entry",
            "--nocapture",
            "--test-threads=1",
        ])
        .env(
            SHOW_CHILD,
            format!("{}\u{1f}{checker}\u{1f}{reference}", root.display()),
        )
        .output()
        .expect("the child runs");
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(
        out.status.success(),
        "{stdout}{}",
        String::from_utf8_lossy(&out.stderr)
    );
    stdout
}

/// The claim: `cli::run` hands `show` the checker directories it is given, so a reference in an
/// unbound string literal under one of them is not listed among the entry's citations, per
/// `design@check@checker-source-literals-are-data`; with none, it is. The binary's own
/// directories lie outside every sandbox, so this calls `cli::run`, in a child process whose
/// stdout it reads. Mutation checked: in `run` of `path@cli@src/cli/mod.rs`,
/// `query::show(manifest, &args.reference, checker)` made
/// `query::show(manifest, &args.reference, &[])`; caught.
#[test]
fn run_hands_show_the_checker_directories() {
    let sandbox = Sandbox::new("run-checker-show", "minimal");
    sandbox.write(
        "tool/src/lib.rs",
        &a_tool_citing("design@minimal@mock-anchor"),
    );
    sandbox.stage();
    let tool = sandbox.path("tool");
    let covered = show_in_a_child(&sandbox.dir, Some(&tool), "design@minimal@mock-anchor");
    assert!(covered.contains("referenced at:"), "{covered}");
    assert!(!covered.contains("tool/src/lib.rs"), "{covered}");
    let live = show_in_a_child(&sandbox.dir, None, "design@minimal@mock-anchor");
    assert!(live.contains("tool/src/lib.rs:2"), "{live}");
}

/// The claim: a working directory that no longer exists is exit 2, naming the working directory
/// as what could not be read. Mutation checked: in `locate` of `path@cli@src/cli/mod.rs`,
/// `format!("cannot read the working directory: {e}")` made `{ let _ = e; String::new() }`,
/// which prints `error: ` alone; caught. For Linux alone, where a program can start in a working directory
/// that is removed and asking for its path fails, per `design@knowledge-architect@platform-skips`.
#[cfg(target_os = "linux")]
#[test]
fn a_working_directory_that_is_gone_is_exit_two_naming_it() {
    let scratch = tempfile::TempDir::with_prefix("klarch-gone-cwd-").expect("a scratch directory");
    let dir = scratch.path().join("gone");
    std::fs::create_dir(&dir).expect("the directory");
    // The shell enters the directory and removes it, so the binary starts in a working directory
    // that is gone, which `current_dir` cannot read.
    let out = Command::new("sh")
        .arg("-c")
        .arg("cd \"$1\" && rmdir \"$1\" && exec \"$2\" anchors")
        .arg("sh")
        .arg(&dir)
        .arg(klarch())
        .output()
        .expect("the shell runs");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(2), "{stderr}");
    assert!(!dir.exists(), "the shell removed the directory");
    assert!(
        stderr.contains("error: cannot read the working directory: "),
        "{stderr}"
    );
}

/// The claim: a file at the path of a home's other shape is no home: a file beside a file
/// register's directory, or beside docs/work/, named as a heading home's file would be,
/// and a file at a heading register's directory path.
#[test]
fn anchors_takes_no_file_at_a_home_s_other_path_for_the_home() {
    let sandbox = with_rules("anchors-other-shape");
    sandbox.write("docs/open-issues.md", "# Not the issue home\n");
    sandbox.write("docs/work.md", "# Not the working documents\n");
    sandbox.write("docs/rules", "not the home of rules\n");
    sandbox.stage();
    let (out, stderr, code) = sandbox.run(&["anchors"]);
    assert_eq!(code, 0, "{out}{stderr}");
    assert!(
        out.lines()
            .any(|l| l.split_whitespace().eq(["issue", "docs/open-issues/"])),
        "{out}"
    );
    assert!(
        out.lines()
            .any(|l| l.split_whitespace().eq(["work", "docs/work/"])),
        "{out}"
    );
    assert!(
        out.lines()
            .any(|l| l.split_whitespace().eq(["rule", "docs/rules.md"])),
        "{out}"
    );
}

/// The claim: `show` takes a reference in backticks, as one is written in a document; a path
/// reference naming no anchor is a negative answer, exit 1, naming the anchors; and the citations
/// of a Component's home of a register, named and through `*`, are listed in the order of their
/// sites, by file then by line. Mutations checked, in `path@query@src/show.rs`: in `show`,
/// `let reference = reference.trim_matches('`');` made `let reference: &str = reference;`, which
/// refuses the reference as not one; the `no anchor is named` arm's `ExitCode::FAILURE` made
/// `ExitCode::SUCCESS`; in `cited_at` of `path@query@src/reverse.rs`, the `sort_by` of the sites removed, which lists the named
/// citation before the one through `*` above it; and
/// `sites.sort_by(|a, b| (&a.file, a.line).cmp(&(&b.file, b.line)));` made
/// `sites.sort_by(|a, b| a.line.cmp(&b.line));`, which lists `docs/notes.md:3` before
/// `README.md:6`; each caught.
#[test]
fn show_takes_backticks_answers_no_anchor_with_one_and_orders_its_citations() {
    let sandbox = with_rules("show-forms");
    sandbox.write(
        "docs/notes.md",
        "# Notes\n\nEvery component's rules sit in `register@*@rule`.\n\n\
         This one's sit in `register@dirhome@rule`.\n",
    );
    // A later line in a file whose path sorts first: the order is by file before line.
    let readme = std::fs::read_to_string(sandbox.path("README.md")).expect("the README");
    assert_eq!(readme.lines().count(), 4, "{readme}");
    sandbox.write(
        "README.md",
        &format!("{readme}\nIts rules sit in `register@dirhome@rule`.\n"),
    );
    sandbox.stage();
    let (out, err, code) = sandbox.run(&["show", "`register@dirhome@rule`"]);
    assert_eq!(code, 0, "{out}{err}");
    let first = out.find("README.md:6").expect("the README's citation");
    let star = out
        .find("docs/notes.md:3")
        .expect("the citation through `*`");
    let named = out.find("docs/notes.md:5").expect("the named citation");
    assert!(first < star && star < named, "{out}");

    let (out, err, code) = sandbox.run(&["show", "path@no-such-anchor@README.md"]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(
        out.contains("no anchor is named no-such-anchor; the anchors are"),
        "{out}"
    );
}

/// A listing must still let the reader locate both definitions during a
/// repair, including one in an undeclared group without a title.
#[test]
fn show_register_keeps_incomplete_and_duplicate_entries() {
    let manifest = GAME_MANIFEST.replace(
        "[walk]",
        r#"
[registers.note]
scope = "component"
shape = "file"
dir = "notes"
[registers.note.metadata.status]
values = ["open", "closed"]
[registers.note.metadata.priority]
values = ["high", "low"]
[walk]"#,
    );
    let sandbox = Sandbox::seeded(
        "inventory",
        "core",
        &[
            ("knowledge-architect.toml", &manifest),
            (
                "docs/notes/first-note.md",
                "---\nstatus: open\npriority: high\n---\n# First observation\n",
            ),
            (
                "docs/notes/drafts/first-note.md",
                "---\npriority: low\n---\nUnfinished\n",
            ),
            (
                "docs/goals.md",
                "# Goals\n\n### A new idea\n\n### Second idea `##second-idea`\n",
            ),
        ],
    );
    let (rows, err, code) = sandbox.run(&["show", "register@core-mock@note"]);
    assert_eq!(code, 0, "{rows}{err}");
    assert_eq!(
        rows.matches("note@core-mock@first-note").count(),
        2,
        "{rows}"
    );
    for expected in [
        "First observation",
        "priority=\"high\"",
        "status=\"open\"",
        "group \"drafts\"",
        "priority=\"low\"",
        "status=[missing]",
        "[missing title]",
        "docs/notes/drafts/first-note.md",
    ] {
        assert!(rows.contains(expected), "{expected} in {rows}");
    }
    let (headings, err, code) = sandbox.run(&["show", "register@goal"]);
    assert_eq!(code, 0, "{headings}{err}");
    assert!(
        headings.contains("A new idea — [missing slug]"),
        "{headings}"
    );
    assert!(
        headings.contains("Second idea — goal@second-idea"),
        "{headings}"
    );
}
