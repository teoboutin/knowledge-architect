//! `klarch`, run as a caller runs it, with no extension registered. The tests here look at exit
//! codes, printed text, arguments and the environment. What a check finds or a command writes is
//! compared as values in `path@testing@tests/check_outcome.rs` and its modules, per
//! `design@testing@binary-tests-in-testing`.
//!
//! Some tests have a namesake there. The name covers both, so here it can promise more than the
//! test checks, for example that nothing was written.
//!
//! A test over a mock runs in a copy, which pins this binary's version. The binary refuses the
//! `"fixture"` of the mock itself, per `design@check@checked-sentinel-values`.

mod links;
mod support;

use links::{link_dir, link_file};
use std::path::Path;
use std::process::Command;
use support::fixtures::*;
use support::{
    a_tool_citing, core_with_a_part, klarch, project, refusal_in, refused_with_an_untouched_tree,
    run_in, run_with_env, worklist_issue, worklist_project, Sandbox,
};

/// Stdout, stderr and the exit code of one run in a fresh copy of the mock `name`.
fn run(name: &str, args: &[&str]) -> (String, String, i32) {
    let project = project(name);
    project.run(args)
}

/// One run in `dir` with `PATH` replaced, as on a machine without `git`.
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

/// The checker reads the strings of its own source as data. The line `checker source:` shows a
/// contributor which directories that covers, per
/// `design@check@checker-directories-are-compiled-in`.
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
    // The crates that `klarch::run` lists in `linked`, in its order. When you add one, add it here, to the
    // `cargo clean` line below and to a test of a tree that holds a linked crate.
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

/// A table that no extension reads fails the run in phase 1, with exit 1 and not 2.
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

/// An issue that declares `kind` twice. Its block is refused, so its row has no kind.
const TWO_KINDS: &str = "\
---
kind: defect
kind: task
---
# The entry that declares two kinds

Two values for one thing, and whichever reader looks first decides.
";

/// A heading register that every component carries. The built-in one, `goal`, belongs to the root
/// alone.
const RULE_REGISTER: &str =
    "\n[registers.rule]\nscope = \"component\"\nshape = \"heading\"\ndir = \"rules\"\nlevel = 3\n";

/// A copy of `dirhome` that declares [`RULE_REGISTER`] and holds it as the one file docs/rules.md.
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

#[test]
fn check_takes_no_selection() {
    // Every check runs on every run, in phases. A selection would cut across them.
    let (stdout, stderr, code) = run("planted", &["check", "--only", "references"]);
    assert!(stderr.contains("--only"), "{stderr}");
    assert!(stdout.is_empty(), "nothing was checked: {stdout}");
    assert_eq!(code, 2, "{stderr}");
}

#[test]
fn no_subcommand_is_not_success() {
    // Exit 0 from a run that did nothing would look like a passed check.
    let (_, stderr, code) = run("planted", &[]);
    assert_eq!(code, 2, "{stderr}");
}

/// A verdict counted apart from the printed findings could disagree with them and with the exit
/// code.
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

    // Each finding prints its repair after a `→` on a line of its own, so these lines count the
    // findings.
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

/// `list` prints one row per issue, and each filter keeps only what it names. The listing without
/// a filter comes first, since a mistake in a filter can also empty that one.
#[test]
fn list_prints_one_row_per_issue_and_each_filter_keeps_what_it_names() {
    let sandbox = Sandbox::new("list-issues", "minimal");
    // The mock's own entries go, so the rows below are this test's.
    std::fs::remove_file(sandbox.path("docs/open-issues/the-mock-has-one-issue.md"))
        .expect("the fixture's own entry");
    std::fs::remove_file(sandbox.path("notes/open-issues/the-notes-are-not-a-component.md"))
        .expect("the fixture's own entry");
    sandbox.write("docs/open-issues/the-first-thing.md", FIRST_ISSUE);
    sandbox.write("docs/open-issues/the-second-thing.md", SECOND_ISSUE);
    sandbox.write("notes/open-issues/two-kinds.md", TWO_KINDS);
    sandbox.stage();

    // By kind, whatever the component. A refused block has no kind, and says so.
    let two_kinds = "[missing kind]\n  issue@notes@two-kinds  The entry that declares two kinds\n";
    let first = "defect\n  issue@minimal@the-first-thing  The first thing outstanding\n";
    let second = "task\n  issue@minimal@the-second-thing  The second thing outstanding\n";
    let one = |rows: &str| format!("{rows}1 in all\n");
    let searches = [
        (&[][..], format!("{two_kinds}{first}{second}3 in all\n")),
        (&["--kind", "task"], one(second)),
        (
            &["--in", "notes"],
            format!("in notes/open-issues/\n{}", one(two_kinds)),
        ),
        // The words come in another order than in the title, and one is only in the identifier.
        (&["thing", "FIRST"], one(first)),
        (&["entry", "two-kinds"], one(two_kinds)),
    ];
    for (args, expected) in searches {
        let (out, stderr, code) = sandbox.run(&[&["list", "issue"], args].concat());
        assert_eq!(code, 0, "{args:?}: {stderr}");
        assert_eq!(out, expected, "{args:?}");
    }
    // One word that occurs does not make up for one that does not.
    let (none, _, code) = sandbox.run(&["list", "issue", "first", "nowhere"]);
    assert_eq!((none.as_str(), code), ("(no entry)\n", 1));
    // The name of a component is a word like any other, and the empty answer could pass for "nothing
    // is open there".
    let (none, stderr, code) = sandbox.run(&["list", "issue", "notes"]);
    assert_eq!((none.as_str(), code), ("(no entry)\n", 1));
    assert!(stderr.contains("`--in notes`"), "{stderr}");
    let (_, stderr, _) = sandbox.run(&["list", "issue", "notes", "--in", "notes"]);
    assert_eq!(stderr, "");

    // An empty list exits 0. A kind or a word makes it a search, which exits 1, per
    // `design@cli@exit-code-ladder`.
    for entry in [
        "docs/open-issues/the-first-thing.md",
        "docs/open-issues/the-second-thing.md",
        "notes/open-issues/two-kinds.md",
    ] {
        std::fs::remove_file(sandbox.path(entry)).expect("an entry");
    }
    sandbox.stage();
    for (args, expected) in [
        (&["list", "issue"][..], 0),
        (&["list", "issue", "--in", "notes"], 0),
        (&["list", "issue", "--kind", "task"], 1),
        (&["list", "issue", "anything", "--in", "notes"], 1),
    ] {
        let (none, stderr, code) = sandbox.run(args);
        assert_eq!(code, expected, "{args:?}: {none}{stderr}");
        assert!(none.contains("(no entry)"), "{none}");
    }

    // A name that does not exist, or a location without that register, exits 2. A typing mistake
    // would otherwise look like an answer.
    for (args, named) in [
        (
            &["list", "issues"][..],
            "the registers are goal, design, grounding, issue, work, note, reading\n",
        ),
        (
            &["list", "issue", "anything", "--in", "ntoes"],
            "there are minimal, notes\n",
        ),
        (
            &["list", "issue", "--kind", "defcet"],
            "defect, observation",
        ),
        (
            &["list", "issue", "--group", "housekeeping"],
            "no issue is in a group",
        ),
        (
            &["list", "design", "--in", "notes"],
            "notes has no register design, only issue",
        ),
        (
            &["partition", "design", "--anchor", "notes"],
            "notes has no register design, only issue",
        ),
    ] {
        let (out, stderr, code) = sandbox.run(args);
        assert_eq!(code, 2, "{args:?}: {out}{stderr}");
        assert!(out.is_empty() && stderr.contains(named), "{out}{stderr}");
    }
}

/// `list` serves every register. In a register of subjects, here one that the project declares, a
/// search also finds a heading inside a subject, and prints it because the title does not show why
/// the subject was found.
#[test]
fn list_searches_every_register_and_the_headings_inside_its_subjects() {
    let sandbox = game_sandbox("list-registers");
    let sword = "game-design@gdd@sword-swing  A sword swing takes 400 ms\n";
    let arrow = "game-design@gdd@arrow-drop  Arrows drop with gravity\n";
    let stamina = "game-design@gdd@stamina-is-a-currency  Stamina is spent like a currency\n";
    for (words, expected) in [
        // Areas are not among the entries.
        (&[][..], format!("{sword}{arrow}{stamina}3 in all\n")),
        (&["swing"], format!("{sword}1 in all\n")),
        (
            &["cost", "sword"],
            format!("{sword}    under it: Cost\n1 in all\n"),
        ),
    ] {
        let (out, stderr, code) = sandbox.run(&[&["list", "game-design"], words].concat());
        assert_eq!(code, 0, "{words:?}: {stderr}");
        assert_eq!(out, expected, "{words:?}");
    }
    // A heading has to have every word that the title lacks.
    let (none, _, code) = sandbox.run(&["list", "game-design", "sword", "cost", "nowhere"]);
    assert_eq!((none.as_str(), code), ("(no entry)\n", 1));
    for (project, args, row) in [
        ("dirhome", ["list", "goal"], "goal@"),
        ("dirhome", ["list", "work"], "work@a-spec  "),
    ] {
        let (out, stderr, code) = run(project, &args);
        assert_eq!(code, 0, "{stderr}");
        assert!(out.lines().any(|l| l.starts_with(row)), "{out}");
    }
}

/// `list` alone prints each component and location with the number of its entries, and a path only
/// for a register that is not at the same place in every component. The mock `planted` also has
/// working documents, which are entries of `work`.
#[test]
fn list_alone_prints_every_component_and_location_with_its_counts() {
    let (out, stderr, code) = run("planted", &["list"]);
    assert_eq!(code, 0, "{out}{stderr}");
    let line = |name: &str| {
        let start = format!("{name}  ");
        out.lines()
            .find(|l| l.starts_with(&start))
            .unwrap_or_else(|| panic!("no line for {name}:\n{out}"))
    };
    let (work, _, _) = run("planted", &["list", "work"]);
    let documents = work.lines().last().and_then(|l| l.strip_suffix(" in all"));
    let documents = documents.expect("a count");
    assert!(documents.parse::<usize>().is_ok_and(|n| n > 1), "{work}");
    assert!(work.contains("work@m-one  ") && work.contains("work@a-spec  "));
    let root = line("planted");
    assert!(root.starts_with("planted  .  goal "), "{root}");
    assert!(root.contains(" in docs/goals.md, "), "{root}");
    let work = format!(", work {documents} in docs/work/");
    assert!(root.ends_with(&work), "{root}");
    assert!(line("widget").starts_with("widget  parts/widget  design "));
    assert!(line("agent-config").contains(" in agent-config/open-issues/"));
    assert!(!out.contains("m-one") && !out.contains("a-spec"), "{out}");
    let places = "Places inside a component: design docs/design/, ";
    assert!(out.contains(places) && out.contains(", issue docs/open-issues/"));
    // Only the root carries `work`, so its place holds for no other component.
    assert!(!out.contains(", work docs/work/"), "{out}");
}

/// A reader finds an item of a working document, and who cites it, in whichever file of the
/// document's directory it is written: its deliberation.md, that of a nested document, or the title
/// of a nested document.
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
                .any(|l| l.contains(&format!("  {citer}"))),
            "{reference}: {out}"
        );
    }
}

/// The first line of `list <register> --in <component>`, which says where the entries are kept.
fn home_line(sandbox: &Sandbox, register: &str, component: &str) -> String {
    let (out, stderr, code) = sandbox.run(&["list", register, "--in", component]);
    assert_eq!(code, 0, "{out}{stderr}");
    out.lines().next().expect("a line").to_string()
}

/// A home that is a directory is printed as that directory, for a subject register and for a
/// heading register.
#[test]
fn list_prints_a_register_s_directory_home() {
    let sandbox = Sandbox::new("list-directory-home", "dirhome");
    for (register, home) in [("design", "docs/design/"), ("goal", "docs/goals/")] {
        assert_eq!(
            home_line(&sandbox, register, "dirhome"),
            format!("in {home}")
        );
    }
}

/// One entry in a group makes the directory the home of a file register. It needs no README, no
/// register.toml and no entry directly in it.
#[test]
fn list_prints_a_file_register_s_home_holding_only_a_grouped_entry() {
    let sandbox = Sandbox::new("list-file-grouped-only", "dirhome");
    for file in ["README.md", "register.toml", "an-ungrouped-entry.md"] {
        std::fs::remove_file(sandbox.path(&format!("docs/open-issues/{file}")))
            .expect("the file is there");
    }
    sandbox.stage();
    let home = home_line(&sandbox, "issue", "dirhome");
    assert_eq!(home, "in docs/open-issues/");
}

/// Someone about to retire a working document finds in one lookup every other document that cites
/// it, as a whole or by one of its headings. The citations it makes of its own headings are left
/// out.
#[test]
fn show_of_a_working_document_lists_the_citations_of_its_headings() {
    let (out, stderr, code) = run("dirhome", &["show", "work@a-milestone"]);
    assert_eq!(code, 0, "{out}{stderr}");
    let sites = out.split("referenced at:").nth(1).expect("the sites");
    // Line 3 cites the whole document and line 4 one of its headings.
    let both = "work@a-spec  docs/work/a-spec/README.md:3, :4\n";
    assert!(sites.contains(both), "{sites}");
    assert!(
        !sites.contains("docs/work/a-milestone/README.md"),
        "{sites}"
    );
}

/// The directory docs/work/ is a home without its README too.
#[test]
fn list_prints_the_directory_of_working_documents_without_its_readme() {
    let sandbox = Sandbox::new("list-plans-no-readme", "dirhome");
    std::fs::remove_file(sandbox.path("docs/work/README.md")).expect("the file is there");
    sandbox.stage();
    assert_eq!(home_line(&sandbox, "work", "dirhome"), "in docs/work/");
}

/// A directory that holds only its README is a home, although the register has no entry.
#[test]
fn list_prints_a_home_holding_only_its_readme() {
    let sandbox = Sandbox::new("list-readme-only", "dirhome");
    for file in [
        "register.toml",
        "an-ungrouped-entry.md",
        "housekeeping/a-grouped-entry.md",
    ] {
        std::fs::remove_file(sandbox.path(&format!("docs/open-issues/{file}")))
            .expect("the file is there");
    }
    sandbox.stage();
    let home = home_line(&sandbox, "issue", "dirhome");
    assert_eq!(home, "in docs/open-issues/");
}

/// A directory whose name only begins with the home's name is not the home. The home of the issues
/// is renamed here. An empty file register may lack its directory, so the expected one is printed.
#[test]
fn list_does_not_take_a_sibling_with_the_home_s_prefix_for_the_home() {
    let sandbox = Sandbox::new("list-prefix-sibling", "dirhome");
    std::fs::rename(
        sandbox.path("docs/open-issues"),
        sandbox.path("docs/open-issues-old"),
    )
    .expect("the directory is there");
    sandbox.stage();
    let (out, stderr, code) = sandbox.run(&["list", "issue", "--in", "dirhome"]);
    assert_eq!(code, 0, "{out}{stderr}");
    assert_eq!(out, "in docs/open-issues/\n(no entry)\n");
}

/// `--group` keeps the rows of the group it names. The grouped entry is looked for too, since a
/// filter that dropped every row would also drop the ungrouped one.
#[test]
fn list_group_filter_keeps_the_entries_of_the_group_it_names() {
    let (all, stderr, code) = run("dirhome", &["list", "issue"]);
    assert_eq!(code, 0, "{stderr}");
    assert!(all.contains("a-grouped-entry"), "{all}");
    assert!(all.contains("an-ungrouped-entry"), "{all}");

    let (grouped, _, code) = run("dirhome", &["list", "issue", "--group", "housekeeping"]);
    assert_eq!(code, 0, "{grouped}");
    assert!(grouped.contains("a-grouped-entry"), "{grouped}");
    assert!(!grouped.contains("an-ungrouped-entry"), "{grouped}");

    // The message names the groups that exist.
    let (none, stderr, code) = run("dirhome", &["list", "issue", "--group", "no-such-group"]);
    assert_eq!(code, 2, "{none}");
    assert!(
        none.is_empty() && stderr.contains("housekeeping"),
        "{stderr}"
    );
}

/// `show` prints an issue whole and a goal with the opening above it, then every place that cites
/// it. A reference to nothing exits 1, and an argument that is no reference exits 2.
#[test]
fn show_prints_the_entry_and_what_points_at_it() {
    let sandbox = Sandbox::new("show", "minimal");
    sandbox.write("docs/open-issues/the-second-thing.md", SECOND_ISSUE);

    let (entry, stderr, code) = sandbox.run(&["show", "issue@minimal@the-second-thing"]);
    assert_eq!(code, 0, "{stderr}");
    assert!(entry.contains("kind: task"), "{entry}");
    assert!(entry.contains("## Context"), "{entry}");
    assert!(
        entry.contains("docs/open-issues/the-second-thing.md:1"),
        "{entry}"
    );

    // The section of that heading, after the opening of its file.
    let (heading, _, code) = sandbox.run(&["show", "goal@mock-goal"]);
    assert_eq!(code, 0, "{heading}");
    assert!(heading.contains("`##mock-goal`"), "{heading}");
    assert!(
        heading.contains("(docs/goals.md:1)"),
        "the opening names its source: {heading}"
    );

    // The note notes/a.md cites this decision.
    let (inbound, _, code) = sandbox.run(&["show", "design@minimal@mock-anchor"]);
    assert_eq!(code, 0, "{inbound}");
    assert!(inbound.contains("referenced at:"), "{inbound}");
    assert!(inbound.contains("notes/a.md:"), "{inbound}");

    // An entry that nothing cites says so instead of printing an empty list.
    let (alone, _, code) = sandbox.run(&["show", "issue@minimal@the-second-thing"]);
    assert_eq!(code, 0, "{alone}");
    assert!(alone.contains("referenced by nothing"), "{alone}");

    let (gone, _, code) = sandbox.run(&["show", "issue@minimal@no-such-entry"]);
    assert_eq!(code, 1, "{gone}");
    assert!(gone.contains("resolves to nothing"), "{gone}");
    for shape in ["not-a-reference", "design@minimal", "design@minimal@a@b"] {
        let (_, err, code) = sandbox.run(&["show", shape]);
        assert_eq!(code, 2, "{shape}: {err}");
    }
}

/// An old citation often has the right identifier under a component that was renamed. The answer
/// stays negative, since the entry found can be about something else.
#[test]
fn show_says_where_a_missing_identifier_exists() {
    let sandbox = Sandbox::new("show-moved", "minimal");
    for (reference, answer) in [
        (
            "design@nope@mock-anchor",
            "design@nope@mock-anchor resolves to nothing: no component, location or working \
             document is named nope. This identifier exists as design@minimal@mock-anchor\n",
        ),
        (
            "issue@minimal@mock-anchor",
            "issue@minimal@mock-anchor resolves to nothing. This identifier exists as \
             design@minimal@mock-anchor\n",
        ),
        (
            "design@minimal@no-such-entry",
            "design@minimal@no-such-entry resolves to nothing\n",
        ),
    ] {
        let (out, stderr, code) = sandbox.run(&["show", reference]);
        assert_eq!(code, 1, "{stderr}");
        assert_eq!(out, answer);
    }
}

/// Each answer is the one the reference gets alone, so a reader can trust it as much. The absent
/// one stands between two others, since the exit code must survive the answer after it.
#[test]
fn show_answers_several_references_in_order() {
    let sandbox = Sandbox::new("show-several", "minimal");
    let goal = "goal@mock-goal";
    let absent = "issue@minimal@no-such-entry";
    let design = "design@minimal@mock-anchor";
    let alone = |reference| sandbox.run(&["show", reference]).0;

    let (both, stderr, code) = sandbox.run(&["show", design, goal]);
    assert_eq!(code, 0, "{stderr}");
    assert_eq!(both, format!("{}\n{}", alone(design), alone(goal)));

    let (partial, stderr, code) = sandbox.run(&["show", goal, absent, design]);
    assert_eq!(code, 1, "{stderr}");
    assert_eq!(
        partial,
        format!("{}\n{}\n{}", alone(goal), alone(absent), alone(design))
    );

    // The second of each pair is refused for the reference, then for the tag.
    let register = "register@minimal@design";
    for refused in [
        &["show", goal, "design@minimal"][..],
        &["show", "--tag", "warning", register, goal],
    ] {
        let (out, stderr, code) = sandbox.run(refused);
        assert_eq!(code, 2, "{refused:?}: {stderr}");
        assert_eq!(out, "", "{refused:?}");
    }
}

/// A subject or an area comes with the introductions above it, never with the navigation of a map
/// or the body of a neighbour.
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

/// A reader of one goal receives the opening and the introduction of its group, never the condition
/// of another group. The listing shows each condition above the goals it governs, and points to the
/// file since it gives only titles.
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

/// A file cited through `*` has readers who never wrote its component's name. Someone moving it has
/// to find them, and the generic citation has to lead to the files it speaks about.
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

/// Someone checking what the project says about a file of another one has to find the passages. The
/// third path is in this project, where the check refuses the citation.
#[test]
fn show_lists_who_cites_a_path_elsewhere() {
    let sandbox = Sandbox::new("show-elsewhere", "minimal");
    sandbox.write(
        "docs/notes.md",
        "# Notes\n\nSee `path@elsewhere@other/a.rs`.\n",
    );
    sandbox.stage();
    for (path, code, answer) in [
        ("other/a.rs", 0, "docs/notes.md:3"),
        ("other/b.rs", 1, "referenced by nothing"),
        ("code/lib.rs", 1, "write `path@minimal@code/lib.rs`"),
    ] {
        let (out, stderr, exit) = sandbox.run(&["show", &format!("path@elsewhere@{path}")]);
        assert_eq!(exit, code, "{path}: {out}{stderr}");
        assert!(out.contains(answer), "{out}");
    }
}

/// Nothing reports a comment of a workflow that went stale, so whoever changes the entry has to be
/// told of it. A longer identifier is another entry. Old material would drown the places that
/// somebody has to update.
#[test]
fn show_lists_the_citations_in_files_that_no_check_reads() {
    let sandbox = Sandbox::new("show-unread", "dirhome");
    sandbox.write(
        ".github/workflows/ci.yml",
        "# Why, per `design@dirhome@dir-anchor`.\n\
         # Another is `design@dirhome@dir-anchor-two`.\n\
         on: push # see design@dirhome@dir-anchor.\n\
         # As `path@elsewhere@other/ci.yml` does.\n\
         # Reads every `register@*@design`.\n",
    );
    sandbox.write(
        "docs/work/a-spec/material/run.txt",
        "`design@dirhome@dir-anchor`\n",
    );
    sandbox.stage();
    let (out, stderr, code) = sandbox.run(&["show", "design@dirhome@dir-anchor"]);
    assert_eq!(code, 0, "{out}{stderr}");
    assert!(
        out.ends_with(
            "\n\nIn files whose citations no check resolves:\n  \
             .github/workflows/ci.yml:1\n  .github/workflows/ci.yml:3\n"
        ),
        "{out}"
    );
    let (out, stderr, code) = sandbox.run(&["show", "path@elsewhere@other/ci.yml"]);
    assert_eq!(code, 0, "{out}{stderr}");
    assert!(out.contains(".github/workflows/ci.yml:4"), "{out}");
    assert!(!out.contains("referenced by nothing"), "{out}");
    let (out, stderr, code) = sandbox.run(&["show", "register@dirhome@design"]);
    assert_eq!(code, 0, "{out}{stderr}");
    assert!(out.contains(".github/workflows/ci.yml:5"), "{out}");
}

/// `show --without-supplement` stops at `## Supplement` and says how much it left out and what that
/// part cites, since such a citation may be why the issue came up in a search. See
/// `design@query@show-prints-whole-unless-asked-without-supplement`.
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

    // An issue whose supplement holds two references, then one whose supplement is empty.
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

/// `show` on a register reference prints the home that the tree holds, with
/// every place that cites it, per `design@model@register-home-reference`. For a reference that
/// the check refuses it prints the check's finding.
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
    assert!(file.contains("docs/notes.md:3"), "{file}");
    // A citation through `*` includes this component's home.
    assert!(file.contains("docs/notes.md:5"), "{file}");
    // Only the home at the named anchor. Under `*` there is one line per component and none for a
    // working document.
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
    // What is wrong comes first, and the repair follows the arrow. They are two texts that could be
    // swapped.
    assert!(
        refused.contains("resolves to nothing: `register@a-spec@rule` names"),
        "{refused}"
    );
    assert!(
        refused.contains("→ cite it whole as `work@a-spec`"),
        "{refused}"
    );
}

/// `show` on a planned path says whether the target exists now and lists the working documents that
/// cite it, which are the places to edit once it does. See `design@model@planned-path-form`.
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
    // The slash says that the target is a directory. It is still the same target.
    assert!(absent.contains("docs/work/README.md:7"), "{absent}");

    // The path that a planned reference will turn into lists the planned citations, since those are
    // to be edited.
    let (path, _, code) = sandbox.run(&["show", "path@minimal@code/lib.rs"]);
    assert_eq!(code, 0, "{path}");
    assert!(
        path.starts_with("path@minimal@code/lib.rs  code/lib.rs\n"),
        "{path}"
    );
    assert!(path.contains("docs/work/README.md:5"), "{path}");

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
        assert!(
            // The binary has the profile of this test.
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
            &["list", "issue"][..],
            &["show", "register@goal"],
            &["id", "a-free-id"],
            &["list"],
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

/// Any crate that the binary links gives another checkout away, here the git crate.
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

/// The same for crates that hold the logic of a command.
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

/// The same for the other linked libraries. A row of `linked` in `klarch::run` pairs a crate
/// directory with a package by hand, and these tests notice a wrong pair.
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

/// The same for the model crate.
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

/// Without `git` on the path the run stops and says so. With an empty list of files, the project
/// would pass as one with nothing wrong.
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

/// Outside a Git worktree the run stops with Git's own reason.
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

/// A contributor's own ignore file is no part of the project. If it counted, an untracked document
/// would be checked on one machine and not on another. The run gets a home directory whose Git
/// configuration ignores one of the documents.
#[test]
fn a_per_user_ignore_file_does_not_decide_the_walk() {
    // The document is left untracked on purpose. Ignore rules do not touch a staged file, so with
    // one this test would pass whatever the checker does.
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

    // The same count without that home directory.
    let (plain, _, _) = sandbox.run(&["check"]);
    assert_eq!(walked_count(&out), walked_count(&plain));
}

/// The tests of `commits` below read the findings they planted out of a run. This project must
/// therefore have none of its own.
#[test]
fn the_fixture_project_is_one_the_checks_find_nothing_wrong_with() {
    let history = History::new("commit-clean");
    tiny_project(&history, false);
    history.commit("The project is created\n");
    let (stdout, stderr, code) = history.run(&["check"]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    assert!(stdout.contains("PASSED: no findings"), "{stdout}");
}

/// `--help` opens with the description of the binary. The library's doc comment on the command enum
/// is written for authors of other binaries.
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

/// A commit whose message alone has findings counts as failed, beside one that passes and in a
/// range of its own.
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

/// Git refuses to answer about a path beyond a symbolic link. The one commit fails with exit 1, and
/// the run does not stop with 2.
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

/// Git's refusal to say whether a path is ignored fails the run even if nothing else is wrong. The
/// commit holds `link/` as a directory, so its reference resolves. The working tree then has a link
/// in its place, and Git refuses to look through it.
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

/// The reference is right in its own commit and is refused because a later commit made the
/// directory a link. See `issue@model@a-path-git-reads-as-a-pathspec-stops-the-run-or-misreads`.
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

/// A commit whose manifest does not load fails the run, and the next commit is still judged. A run
/// that passed over it would leave its message unread and exit 0.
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

/// An index without a manifest is refused with the repair that fits, staging it.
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

/// The findings of a commit's tree and of its message are printed, which no other test of this file
/// would notice. The commit after it passes.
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

/// A last commit whose tree stops the run before the last phase fails like any other.
#[test]
fn a_last_commit_whose_tree_stops_before_the_last_phase_fails_and_its_message_is_unjudged() {
    let history = History::new("commit-stopped-last");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    // The decision is defined in a file that is not UTF-8, so its reference in the message would
    // dangle. The message is right, and the tree is what is wrong.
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

/// The last commit of the range is judged like every other.
#[test]
fn a_last_commit_whose_tree_fails_is_a_finding_of_the_run() {
    let history = History::new("commit-head-fails");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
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

/// A HEAD checked out inside the range is judged like any other commit.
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

/// A last commit whose manifest does not load fails the run like any other.
#[test]
fn a_last_commit_whose_manifest_does_not_load_is_a_finding_of_the_run() {
    let history = History::new("commit-last-unloadable");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    history.commit("A subject line\n\nIt records `design@tiny@tiny-anchor`.\n");
    tiny_project(&history, true);
    history.commit("The manifest goes back to a shape this tool refuses\n");
    // The working tree gets a manifest that loads, since the binary finds its project by reading
    // one. The last commit keeps the bad one.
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

/// `cargo klarch model | head` is how one looks for a citation. When `head` closes the pipe the run
/// must end without a panic, per `design@knowledge-architect@output-nobody-reads`.
///
/// Several crates hold a copy of the function that writes, and each copy needs such a test. This
/// one and the next cover the copy of `check`.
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

/// A failing `check` whose report nobody received exits 2 and not 1, per
/// `design@cli@exit-code-ladder`.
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

/// This covers the copy of `query`.
#[test]
fn a_closed_stdout_ends_a_command_over_the_record_with_exit_2() {
    let project = project("planted");
    let (reader, writer) = std::io::pipe().expect("a pipe");
    drop(reader);
    let out = Command::new(klarch())
        .args(["list"])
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

/// `generate` refuses over an incomplete model, here of a project that stops in phase 2.
#[test]
fn index_over_an_incomplete_model_refuses_and_writes_nothing() {
    let sandbox = Sandbox::new("index-refuses", "unsound");
    let (out, err, code) = sandbox.run(&["generate"]);
    assert_eq!(code, 2, "stdout:\n{out}\nstderr:\n{err}");
    assert!(err.contains("the model is incomplete"), "{err}");
    assert!(err.contains("Nothing was answered or written."), "{err}");
}

/// `--version` answers outside a project too, so a session can ask which checker ran without
/// reading the project's pin.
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

/// With nothing to fix, `check --fix` prints exactly what `check` prints, without a header of its
/// own.
#[test]
fn check_fix_with_nothing_to_fix_is_a_plain_check() {
    let sandbox = Sandbox::new("fix-nothing", "minimal");
    let plain = sandbox.run(&["check"]);
    let fixed = sandbox.run(&["check", "--fix"]);
    assert_eq!(plain.2, 0, "{}{}", plain.0, plain.1);
    assert_eq!(fixed, plain);
}

/// `commits` judges history, so it takes no `--fix`.
#[test]
fn commits_takes_no_fix() {
    let (_, err, code) = run("minimal", &["commits", "--fix", "HEAD"]);
    assert_eq!(code, 2, "{err}");
}

/// `check --fix` refuses to write through a symbolic link, which here leads out of the project.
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
    // After the manifest, since writing one publishes the page again.
    std::fs::remove_file(sandbox.path(FIX_PAGE)).expect("the page is removed");
    link_file(&outside, sandbox.path(FIX_PAGE));
    sandbox.stage();
    let (out, err, code) = sandbox.run(&["check", "--fix"]);
    assert_eq!(code, 2, "{out}{err}");
    assert!(err.contains("symlink"), "{err}");
}

/// The walk reads a file whether or not it is committed. So a note above the verdict names the
/// files with findings that Git does not track, and says to repair one that belongs to the project.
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

/// A finding without a line, from a run stopped in phase 2, gets the note too. A line break in the
/// name is escaped, so the note stays one line.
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

/// These commands can write, and a test that runs one in its own process would otherwise change this
/// checkout. If one of them went back to the working directory, its refusal would name another
/// place. The files called Cargo.toml make `init` refuse in both.
#[test]
fn a_command_that_writes_starts_from_the_given_directory() {
    let outside = tempfile::TempDir::with_prefix("klarch-given-").unwrap();
    let dir = outside.path();
    std::fs::write(dir.join("Cargo.toml"), "").unwrap();
    for args in [
        &["history", "backups"][..],
        &["mutate", "restore"],
        &["init", "Cargo.toml", "--name", "demo"],
    ] {
        let why = refusal_in(dir, args);
        assert!(why.contains(dir.to_str().unwrap()), "{args:?}: {why}");
    }
    let sandbox = Sandbox::new("given", "core");
    let why = sandbox.refusal(&["new-component", ".git/part", "--description", "A part"]);
    assert!(why.contains("`.git/part` lies in a git directory"), "{why}");
    // Outside a project `history` runs without a manifest, and would not look at the pin.
    pin_copy_to(&sandbox, "0.0.1");
    let why = sandbox.refusal(&["history", "backups"]);
    assert!(why.contains("0.0.1"), "{why}");
}

/// Someone makes a trial repository inside a project, and the search for a manifest finds the
/// project around it. `check --fix` once wrote there, and `commits` said PASSED about the newest
/// commit of that project, per `design@cli@a-manifest-above-the-work-tree-is-another-repository-s`.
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
    // A hook sets this variable, and Git is then not asked which repository this is.
    let (out, err, code) = run_with_env(
        &trial.join(".git"),
        &["check", "--fix"],
        &[("GIT_INDEX_FILE", Path::new("index"))],
    );
    assert_eq!(code, 2, "{out}{err}");
    assert_eq!(before, tree_bytes(&sandbox.dir));

    // The project's own `.git` directory belongs to no other repository. The trial goes first, since
    // no lookup answers while Git lists a repository whose files nobody reads.
    std::fs::remove_dir_all(&trial).unwrap();
    let (out, err, code) = run_in(&sandbox.path(".git"), &["show", "register@goal"]);
    assert_eq!(code, 0, "{out}{err}");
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

/// Set when [`locate_refuses_the_project_around_another_repository`] starts this test executable.
const LOCATE_CHILD: &str = "KNOWLEDGE_ARCHITECT_BINARY_TEST_LOCATE_CHILD";

/// Not a test of its own. [`locate_refuses_the_project_around_another_repository`] starts it.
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

/// A commit made through `Sandbox::git` carries the sandbox's identity, so no test depends on the
/// machine having one.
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

/// As a pre-commit hook, `check --staged` has to judge the index that the commit records. Git names
/// it in `GIT_INDEX_FILE`. It is `.git/index` for a commit of what is staged, and a lock file for
/// `commit -a` and `commit <paths>`, which leave `.git/index` with what was staged before. In a
/// linked worktree Git gives the hook `GIT_DIR` too.
///
/// The forms of `git commit` that this test runs are those we cover. See
/// `design@git@index-file-variable-kept`.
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
    // Windows has no Unix mode bits, per `design@knowledge-architect@platform-skips`, and Git runs
    // a script there without one.
    let make_executable = |_script: &Path| {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(_script, std::fs::Permissions::from_mode(0o755))
                .expect("executable");
        }
    };
    make_executable(&hook);
    // The hooks directory is named on the command line, so a machine's own `core.hooksPath` decides
    // nothing here. It lies inside the project, so it is ignored before the hook runs. The walk
    // would read an untracked file.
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

    // `commit` of a staged dangling reference. The hook reads `.git/index`.
    sandbox.write("README.md", &dangling);
    sandbox.git(&["add", "README.md"]);
    let (passed, out) = commit(&["-m", "staged"]);
    assert!(!passed, "the hook refuses the staged tree: {out}");
    assert!(out.contains("no-such-entry"), "{out}");

    // `commit -a` of a sound working tree over that index. The hook reads the lock file, so the
    // commit is made.
    sandbox.write("README.md", &format!("{readme}\nOne more sentence.\n"));
    let (passed, out) = commit(&["-a", "-m", "sound"]);
    assert!(
        passed,
        "the hook passes the tree `commit -a` records: {out}"
    );

    // `commit -a` of a dangling reference over a sound index. A hook that read `.git/index` would
    // pass it.
    sandbox.write("README.md", &dangling);
    let (passed, out) = commit(&["-a", "-m", "unstaged"]);
    assert!(
        !passed,
        "the hook refuses the tree `commit -a` records: {out}"
    );
    assert!(out.contains("no-such-entry"), "{out}");

    // `commit <paths>` has a lock file of its own too.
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

    sandbox.write("README.md", &format!("{readme}\nA staged sentence.\n"));
    sandbox.git(&["add", "README.md"]);
    let (passed, out) = commit(&["-m", "staged, sound"]);
    assert!(passed, "the hook passes the staged tree: {out}");

    // The same with a message from `-F` or from the editor, without `-q`, and with `--` before the
    // paths.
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

    // A linked worktree, where Git also gives the hook `GIT_DIR`.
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

/// The checker asks Git about the repository that the project's directory lies in, whatever
/// repository the caller's environment names. See `design@git@repository-variables-dropped`.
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

/// An index with an unmerged path is refused, and the message names the path once.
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
    // The merge has to conflict, so `git_command` runs it, which does not require success. It also
    // gives the sandbox's identity, without which the merge would not start.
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

/// `generate --staged` stages nothing if the index is locked or the staged tree has a finding in
/// phases 1 to 3, per `design@check@index-staged-write`.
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

    // A staged submodule stops the staged tree in phase 2, per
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

/// `check --fix` refuses if the index differs from HEAD and the working tree and the staged tree
/// need different generated files. It names each file and both repairs.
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

/// clap refuses `--fix` with `--staged`, even where there is no project.
#[test]
fn fix_with_staged_is_refused_before_anything_is_read() {
    let nowhere = tempfile::TempDir::with_prefix("klarch-nowhere-").expect("a scratch directory");
    let (out, stderr, code) = run_in(nowhere.path(), &["check", "--fix", "--staged"]);
    assert_eq!(code, 2, "{out}{stderr}");
    assert!(stderr.contains("cannot be used with"), "{stderr}");
}

/// A `[walk]` row hides this page, so no finding tells that something else is staged in its place.
/// `generate --staged` has to notice a submodule, a symbolic link or a directory by itself.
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

/// An `opt-in` subject register can sit at a location's own path. Its areas and subjects are cited
/// under that one anchor, and an area is no anchor of its own.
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
    let (out, stderr, code) = sandbox.run(&["list"]);
    assert_eq!(code, 0, "{out}{stderr}");
    let line = "gdd  game-design  game-design 3 in game-design/  — Test gdd records";
    assert!(out.lines().any(|l| l == line), "no line `{line}`:\n{out}");
    assert!(
        !out.contains("close-combat"),
        "an area is no location:\n{out}"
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

/// The same register attached to a component sits in the component's docs/, with no location. See
/// `design@model@a-component-carries-what-a-project-attaches`.
#[test]
fn a_component_carries_the_register_a_project_attaches_to_it() {
    let sandbox = attached_game_sandbox("component-attached");
    let home = home_line(&sandbox, "game-design", "core-mock");
    assert_eq!(home, "in docs/game-design/");
    let (out, stderr, code) = sandbox.run(&["show", "game-design-area@core-mock@close-combat"]);
    assert_eq!(code, 0, "{out}{stderr}");
    assert!(
        out.contains("docs/game-design/close-combat/ranged.md:7"),
        "{out}"
    );
}

/// When one register has two homes, `show` lists for each only its own subjects. A component-scoped
/// subject register has its home in the root's docs/.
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
    let home = home_line(&sandbox, "region", "core-mock");
    assert_eq!(home, "in docs/regions/");
}

/// `id` answers `free` with exit 0, and 1 if an id is defined or is no identifier. Over an
/// incomplete model it must refuse, since the id may be defined where the model does not show it.
#[test]
fn id_answers_free_defined_and_malformed_ids_and_refuses_an_incomplete_model() {
    let (sandbox, _) = worklist_project("id-lookup");
    // The root has a design subject `first-head`, and `widget` gets an issue with the same id.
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

    // Each of the other two answers alone: a defined id, then one that is no identifier.
    let (stdout, _, code) = sandbox.run(&["id", "first-head"]);
    assert_eq!(code, 1, "{stdout}");
    let (stdout, _, code) = sandbox.run(&["id", "two"]);
    assert_eq!(code, 1, "{stdout}");

    // A design home that still holds an area loses its map, which is a finding of phase 3.
    std::fs::remove_file(sandbox.path("widget/docs/design/README.md")).expect("a map removed");
    sandbox.stage();
    let (stdout, stderr, code) = sandbox.run(&["id", "no-such-thing"]);
    assert_eq!(code, 2, "{stdout}{stderr}");
    assert!(!stdout.contains("free"), "{stdout}");
    assert!(
        stderr.contains("the model is incomplete: phase 3"),
        "{stderr}"
    );
}

/// For an argument with an `@`, a goal's reference included, the message adds that the id has to be
/// given alone. A malformed id without one gets the grammar only.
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

/// The same refusal as for the other linked crates, for the checker's own library.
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

/// The shipped commands, so the walk below needs no list of them.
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

/// Covers every command that the binary declares, a new one included. An argument it does not know
/// is refused and the project stays as it was, per `design@cli@arguments-parse-through-clap`.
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

/// Only the root has goals, so a goal is cited without an anchor. `show` and `id` use that form,
/// and `show` refuses the forms with an anchor.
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

/// Set when [`show_in_a_child`] starts this test executable. It holds the project's directory, the
/// checker directory or nothing, and the reference, separated by U+001F.
const SHOW_CHILD: &str = "KNOWLEDGE_ARCHITECT_BINARY_TEST_SHOW_CHILD";

/// Not a test of its own. [`show_in_a_child`] starts it. The child exits 0 where `show` returned
/// `ExitCode::SUCCESS` and 1 for any other code.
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
        references: vec![reference.to_string()],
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

/// What `show` prints when it is run through `cli::run` with `checker` as the checker directory. It
/// prints to the stdout of the process, which a test cannot read from inside, so it runs in a
/// child. See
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

/// `cli::run` has to pass the checker directories on to `show`. A reference in a string there is
/// data and not a citation, per `design@check@checker-source-literals-are-data`. The binary's own
/// directories lie outside every sandbox, so this calls the library.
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

/// If the working directory is gone, the error says that this is what could not be read. The test
/// is for Linux, where a program can start in a removed directory and then fails to ask for its
/// path, per `design@knowledge-architect@platform-skips`.
#[cfg(target_os = "linux")]
#[test]
fn a_working_directory_that_is_gone_is_exit_two_naming_it() {
    let scratch = tempfile::TempDir::with_prefix("klarch-gone-cwd-").expect("a scratch directory");
    let dir = scratch.path().join("gone");
    std::fs::create_dir(&dir).expect("the directory");
    // The shell enters the directory, removes it and starts the binary there.
    let out = Command::new("sh")
        .arg("-c")
        .arg("cd \"$1\" && rmdir \"$1\" && exec \"$2\" list")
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

/// A file at the path of a home's other shape is no home: docs/work.md for a register kept in a
/// directory, and a file docs/rules for one kept in docs/rules.md.
#[test]
fn list_takes_no_file_at_a_home_s_other_path_for_the_home() {
    let sandbox = with_rules("list-other-shape");
    sandbox.write("docs/work.md", "# Not the working documents\n");
    sandbox.write("docs/rules", "not the home of rules\n");
    sandbox.stage();
    for (register, home) in [("work", "docs/work/"), ("rule", "docs/rules.md")] {
        assert_eq!(
            home_line(&sandbox, register, "dirhome"),
            format!("in {home}")
        );
    }
}

/// A reference can be pasted with its backticks. The citations of a register are listed by file and
/// then by line, those through `*` among them. A path under an unknown anchor exits 1 and names the
/// anchors that exist.
#[test]
fn show_takes_backticks_answers_no_anchor_with_one_and_orders_its_citations() {
    let sandbox = with_rules("show-forms");
    sandbox.write(
        "docs/notes.md",
        "# Notes\n\nEvery component's rules sit in `register@*@rule`.\n\n\
         This one's sit in `register@dirhome@rule`.\n",
    );
    // README.md sorts first and is cited on a later line, so an order by line alone would show.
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
        out.contains("which is no anchor of this project\n  → anchor at one of dirhome"),
        "{out}"
    );
}

/// Without the marks, a missing title or value could pass for the author's choice.
#[test]
fn show_register_marks_what_an_entry_lacks() {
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
                "docs/notes/drafts/second-note.md",
                "---\npriority: low\n---\nUnfinished\n",
            ),
            (
                "docs/goals.md",
                "# Goals\n\n### Second idea `##second-idea`\n\n### Third idea `##third-idea`\n",
            ),
        ],
    );
    let (rows, err, code) = sandbox.run(&["show", "register@core-mock@note"]);
    assert_eq!(code, 0, "{rows}{err}");
    for expected in [
        "First observation",
        "priority=\"high\"",
        "status=\"open\"",
        "group \"drafts\"",
        "priority=\"low\"",
        "status=[missing]",
        "[missing title]",
        "docs/notes/drafts/second-note.md",
    ] {
        assert!(rows.contains(expected), "{expected} in {rows}");
    }
    let (headings, err, code) = sandbox.run(&["show", "register@goal"]);
    assert_eq!(code, 0, "{headings}{err}");
    assert!(
        headings.contains("Second idea — goal@second-idea"),
        "{headings}"
    );
    // The line above has the path of the same file.
    assert!(
        headings.contains("Third idea — goal@third-idea :5\n"),
        "{headings}"
    );
}
