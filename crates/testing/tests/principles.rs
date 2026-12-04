//! The register `principle`, run through `klarch` as a caller runs it: carried by the project's
//! root alone, cited with no anchor, each entry carrying a `**Constrains:**` list, and counted as a
//! design entry is by the orphan check of the `rejected` entries.
//!
//! Each test runs in a copy of the mock `core`, with a Component `part` beside the root where the
//! claim needs one.

mod support;

use support::{core_with_a_part, source, Sandbox};

/// The finding whose line holds `what`, with the repair on the line after it.
fn finding(out: &str, what: &str) -> String {
    let lines: Vec<&str> = out.lines().collect();
    let at = lines
        .iter()
        .position(|l| l.contains(what))
        .unwrap_or_else(|| panic!("a finding holding {what}: {out}"));
    lines[at..(at + 2).min(lines.len())].join("\n")
}

/// A principles home of the root holding one principle, `a-rule`, that constrains `part`.
const ROOT_PRINCIPLES: &str = "# Principles — core-mock\n\n\
     ### Every part follows one rule `##a-rule`\n\n\
     Its argument.\n\n\
     **Constrains:**\n\n\
     - `part`\n";

/// The claim: the built-in register `principle` is carried by the root alone and cited with no
/// anchor. A principle and its home are cited `principle@<id>` and `register@principle`, and pass;
/// a principles home in another Component is refused in phase 2, with the repair that moves each
/// principle through the decision-recording skill; an anchored `principle` span is malformed, its
/// repair the form with no anchor. Mutation checked: in `Registers::built_in` of
/// `path@model@src/manifest/registers.rs`, the principle's `scope: Scope::Root,` made
/// `scope: Scope::Component,`, a register declared with a Component scope; caught.
#[test]
fn the_principle_register_is_the_root_s_alone_and_cited_with_no_anchor() {
    let cited = core_with_a_part(
        "principle-forms-ok",
        &[
            ("docs/principles.md", ROOT_PRINCIPLES),
            (
                "part/docs/design.md",
                "# part — design\n\nIt follows `principle@a-rule`, in `register@principle`.\n",
            ),
        ],
    );
    let (out, err, code) = cited.run(&["check"]);
    assert_eq!(code, 0, "{out}{err}");

    let foreign = core_with_a_part(
        "principle-home-in-a-part",
        &[
            ("docs/principles.md", ROOT_PRINCIPLES),
            (
                "part/docs/principles.md",
                "# Principles — part\n\n### A rule of the part `##part-rule`\n\nIt.\n",
            ),
        ],
    );
    let (out, err, code) = foreign.run(&["check"]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(
        out.contains(
            "`part/docs/principles.md` is a home of the principle register in the component `part`"
        ),
        "{out}"
    );
    assert!(
        out.contains("a principle through the project's decision-recording"),
        "{out}"
    );

    let anchored = core_with_a_part(
        "principle-forms-anchored",
        &[
            ("docs/principles.md", ROOT_PRINCIPLES),
            (
                "part/docs/design.md",
                "# part — design\n\nIt follows `principle@core-mock@a-rule`.\n",
            ),
        ],
    );
    let (out, err, code) = anchored.run(&["check"]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(
        out.contains("`principle@core-mock@a-rule` is malformed")
            && out.contains("write `<kind>@<id>` with no anchor"),
        "{out}"
    );
}

/// The claim: a location that declares the register `principle` is refused, as one declaring
/// `goal` is, and the run stops at phase 1. Mutation checked: the principle's
/// `scope: Scope::Root,` in `Registers::built_in` of `path@model@src/manifest/registers.rs` made
/// `scope: Scope::Component,`; caught.
#[test]
fn a_location_that_declares_the_principle_register_is_refused() {
    let manifest = std::fs::read_to_string(source("core").join("knowledge-architect.toml"))
        .expect("the core manifest");
    let manifest =
        format!("{manifest}\n[locations.notes]\npath = \"notes\"\nregisters = [\"principle\"]\n");
    let sandbox = Sandbox::seeded(
        "principle-location",
        "core",
        &[
            ("knowledge-architect.toml", &manifest),
            ("notes/principles.md", "# Principles — notes\n\nNo entry.\n"),
        ],
    );
    let (out, err, code) = sandbox.run(&["check"]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(
        out.contains(
            "[locations.notes] carries `principle`, which the project's root alone carries"
        ),
        "{out}"
    );
}

/// The claim: a principle with no `**Constrains:**` list, with a list holding no item, or with an
/// item naming no Component is a finding, each at its line; `*` and a Component's name, each in
/// backticks, are admitted. Mutations checked, each caught: in `run` of
/// `path@check@src/check/mod.rs`, `findings.extend(lists::check(model, manifest, inputs));`
/// removed, the check removed; and in `check_under` of `path@check@src/check/lists.rs`,
/// `name == "*" ||` removed, which refuses `*`.
#[test]
fn a_principle_owes_a_constrains_list_of_components_or_the_star() {
    let principles = "# Principles — core-mock\n\n\
         ### A rule with no list `##rule-with-no-list`\n\n\
         Its argument.\n\n\
         ### A rule with an empty list `##rule-with-an-empty-list`\n\n\
         **Constrains:**\n\n\
         Prose where a bullet is owed.\n\n\
         ### A rule naming no Component `##rule-naming-no-component`\n\n\
         **Constrains:**\n\n\
         - `nowhere`\n\
         - part, not in backticks\n\n\
         ### A rule for every Component `##rule-for-every-component`\n\n\
         **Constrains:**\n\n\
         - `*`\n\n\
         ### A rule for two Components `##rule-for-two-components`\n\n\
         **Constrains:**\n\n\
         - `core-mock`\n\
         - `part`\n";
    let sandbox = core_with_a_part("principle-lists", &[("docs/principles.md", principles)]);
    let (out, err, code) = sandbox.run(&["check"]);
    assert_eq!(code, 1, "{out}{err}");
    for expected in [
        "docs/principles.md:3  the principle `rule-with-no-list` carries no `**Constrains:**` list",
        "docs/principles.md:9  the `**Constrains:**` list of the principle \
         `rule-with-an-empty-list` holds no item",
        "docs/principles.md:17  the `**Constrains:**` list of the principle \
         `rule-naming-no-component` holds an item that names no Component: `nowhere`",
        "docs/principles.md:18  the `**Constrains:**` list of the principle \
         `rule-naming-no-component` holds an item that names no Component: part, not in backticks",
    ] {
        assert!(out.contains(expected), "{expected}\n{out}");
    }
    assert!(out.contains("FAILED: 4 findings above"), "{out}");
}

/// The claim: a malformed `principle` span in the goals home gets no `principle@<id>` repair,
/// which the goals home refuses, but the goals home's own repair. Mutation checked: in
/// `names_a_goal_form` of `path@check@src/check/references.rs`, `head == GOAL_REGISTER` made
/// `root_register(head)`, the generic test of a root register; caught.
#[test]
fn a_malformed_principle_span_in_the_goals_home_gets_the_goals_home_repair() {
    let sandbox = core_with_a_part(
        "principle-in-goals-home",
        &[
            ("docs/principles.md", ROOT_PRINCIPLES),
            (
                "docs/goals.md",
                "# Goals — core-mock\n\nIt follows `principle@core-mock@a-rule`.\n",
            ),
        ],
    );
    let (out, err, code) = sandbox.run(&["check"]);
    assert_eq!(code, 1, "{out}{err}");
    let line = finding(&out, "`principle@core-mock@a-rule` is malformed");
    assert!(
        line.contains("cite a goal or a register's home of the root"),
        "{line}"
    );
    assert!(
        !line.contains("write `<kind>@<id>` with no anchor"),
        "{line}"
    );
}

/// The claim: a malformed `register@<anchor>@principle` in the goals home still gets the repair
/// that names the principles home with no anchor, which the goals home admits. Mutation checked:
/// in `names_a_goal_form` of `path@check@src/check/references.rs`, the second branch narrowed as
/// the first, `.is_some_and(|(_, id)| root_register(id)))` made
/// `.is_some_and(|(_, id)| id == GOAL_REGISTER))`; caught.
#[test]
fn a_malformed_principles_home_span_in_the_goals_home_keeps_its_repair() {
    let sandbox = core_with_a_part(
        "principles-home-in-goals-home",
        &[
            ("docs/principles.md", ROOT_PRINCIPLES),
            (
                "docs/goals.md",
                "# Goals — core-mock\n\nIts rules are in `register@core-mock@principle`.\n",
            ),
        ],
    );
    let (out, err, code) = sandbox.run(&["check"]);
    assert_eq!(code, 1, "{out}{err}");
    let line = finding(&out, "`register@core-mock@principle` is malformed");
    assert!(
        line.contains("write `register@<register>` with no anchor"),
        "{line}"
    );
}

/// The claim: a `rejected` entry whose one citing entry is a principle is no orphan, as one cited
/// by a design entry is not. Mutation checked: in `orphans` of
/// `path@check@src/check/references.rs`, the second `cited_within` read over
/// `&Kind::new(PRINCIPLE_REGISTER),` made `&Kind::new("design"),`, the old `orphans`; caught.
#[test]
fn a_rejected_entry_cited_by_a_principle_alone_is_no_orphan() {
    let principles = "# Principles — core-mock\n\n\
         ### Every part follows one rule `##a-rule`\n\n\
         Its argument defeats `rejected@core-mock@a-design-not-kept`.\n\n\
         **Constrains:**\n\n\
         - `*`\n";
    let sandbox = core_with_a_part(
        "principle-cites-rejected",
        &[
            ("docs/principles.md", principles),
            (
                "docs/rejected.md",
                "# Rejected designs — core-mock\n\n### Deciding the other way `##other-way`\n\n\
                 `live`. The fixture's rejected design.\n\n\
                 ### A design not kept `##a-design-not-kept`\n\n\
                 `live`. It lost to a rule.\n",
            ),
        ],
    );
    let (out, err, code) = sandbox.run(&["check"]);
    assert_eq!(code, 0, "{out}{err}");
}
