//! The root register `assumption` beside `principle`, run through `klarch` as a caller runs it:
//! carried by the project's root alone in a file or a directory home, cited with no anchor,
//! reserved against declarations, each entry carrying one `**Applies to:**` list, and both kinds
//! standing on either side of `**Relies on:**` with designs.
//!
//! Each test runs in a copy of the mock `core` with a Component `part`, and with both root homes
//! written, so a missing home is the test's own case and never the mock's.

mod support;

use support::{core_with_a_part, run_in, source, Sandbox};

/// The empty homes every sandbox here starts from, before the test's own files.
const HOMES: [(&str, &str); 2] = [
    (
        "docs/principles.md",
        "# Principles — core-mock\n\nNo principle.\n",
    ),
    (
        "docs/assumptions.md",
        "# Assumptions — core-mock\n\nNo assumption.\n",
    ),
];

/// `core_with_a_part` holding both root homes, then `extra`, which overrides them.
fn sandbox(tag: &str, extra: &[(&str, &str)]) -> Sandbox {
    let mut files: Vec<(&str, &str)> = HOMES.to_vec();
    files.extend_from_slice(extra);
    core_with_a_part(tag, &files)
}

/// The line of `out` reporting at `site`, which is `<file>:<line>`, that holds every fragment.
fn reported(out: &str, site: &str, fragments: &[&str]) -> bool {
    let prefix = format!("{site}  ");
    out.lines()
        .any(|l| l.starts_with(&prefix) && fragments.iter().all(|f| l.contains(f)))
}

/// The line that follows the finding at `site` holding `fragment`: its repair.
fn repair_of<'a>(out: &'a str, site: &str, fragment: &str) -> &'a str {
    let prefix = format!("{site}  ");
    let mut lines = out.lines();
    while let Some(line) = lines.next() {
        if line.starts_with(&prefix) && line.contains(fragment) {
            return lines.next().unwrap_or("");
        }
    }
    panic!("no finding at {site} holding {fragment}\n{out}")
}

/// An assumption `id` applying to every Component, its body `body`.
fn assumption(title: &str, id: &str, body: &str) -> String {
    format!("### {title} `##{id}`\n\n{body}\n\n**Applies to:**\n\n- `*`\n")
}

/// The claim: an assumptions home of the root, a Markdown file or an indexed directory of
/// subject files, passes; an assumption and its home are cited `assumption@<id>` and
/// `register@assumption`, and resolve beside a principle of the same slug; an anchored
/// `assumption` span is malformed, its repair the form with no anchor.
#[test]
fn the_assumption_register_is_the_root_s_in_either_home_shape() {
    let same_slug = "# Principles — core-mock\n\n### A shared slug `##shared-premise`\n\n\
         Its argument.\n\n**Applies to:**\n\n- `*`\n";
    let citing = "# part — design\n\n### A part decision `##part-decision`\n\n\
         It holds while `assumption@shared-premise`, in `register@assumption`, beside \
         `principle@shared-premise`.\n";
    let file = sandbox(
        "assumption-file-home",
        &[
            ("docs/principles.md", same_slug),
            (
                "docs/assumptions.md",
                &format!(
                    "# Assumptions — core-mock\n\n{}",
                    assumption("A shared slug", "shared-premise", "Its premise.")
                ),
            ),
            ("part/docs/design.md", citing),
        ],
    );
    let (out, err, code) = file.run(&["check"]);
    assert_eq!(code, 0, "{out}{err}");

    let directory = sandbox(
        "assumption-directory-home",
        &[
            ("docs/principles.md", same_slug),
            ("docs/assumptions.md", ""),
            (
                "docs/assumptions/README.md",
                "# Assumptions — core-mock\n\n- [Operating](operating.md)\n",
            ),
            (
                "docs/assumptions/operating.md",
                &format!(
                    "# Operating\n\n{}",
                    assumption("A shared slug", "shared-premise", "Its premise.")
                ),
            ),
            ("part/docs/design.md", citing),
        ],
    );
    std::fs::remove_file(directory.path("docs/assumptions.md")).expect("the file home");
    directory.stage();
    let (out, err, code) = directory.run(&["check"]);
    assert_eq!(code, 0, "{out}{err}");

    let anchored = sandbox(
        "assumption-anchored",
        &[
            (
                "docs/assumptions.md",
                &format!(
                    "# Assumptions — core-mock\n\n{}",
                    assumption("A premise", "a-premise", "Its premise.")
                ),
            ),
            (
                "part/docs/design.md",
                "# part — design\n\nIt holds while `assumption@core-mock@a-premise`.\n",
            ),
        ],
    );
    let (out, err, code) = anchored.run(&["check"]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(
        out.contains("`assumption@core-mock@a-premise` is malformed")
            && out.contains("write `<kind>@<id>` with no anchor"),
        "{out}"
    );
}

/// The claim: a root with no assumptions home, or with both a file and a directory home, is a
/// phase-2 finding naming the register.
#[test]
fn a_missing_or_doubled_assumptions_home_is_a_finding() {
    let missing = sandbox("assumption-home-missing", &[]);
    std::fs::remove_file(missing.path("docs/assumptions.md")).expect("the home");
    missing.stage();
    let (out, err, code) = missing.run(&["check"]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(
        reported(
            &out,
            "docs/assumptions.md",
            &["the anchor `core-mock` carries no assumption home"]
        ),
        "{out}"
    );

    let doubled = sandbox(
        "assumption-home-doubled",
        &[(
            "docs/assumptions/README.md",
            "# Assumptions — core-mock\n\nOne file per subject.\n",
        )],
    );
    let (out, err, code) = doubled.run(&["check"]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(
        reported(
            &out,
            "docs/assumptions",
            &["carries both `docs/assumptions.md` and `docs/assumptions`"]
        ),
        "{out}"
    );
}

/// The claim: an assumptions home in a Component is refused, and its repair moves each entry
/// as an assumption, never through goal-setting.
#[test]
fn an_assumptions_home_in_a_component_is_refused_with_its_own_repair() {
    let foreign = sandbox(
        "assumption-home-in-a-part",
        &[(
            "part/docs/assumptions.md",
            "# Assumptions — part\n\n### A premise of the part `##part-premise`\n\nIt.\n",
        )],
    );
    let (out, err, code) = foreign.run(&["check"]);
    assert_eq!(code, 1, "{out}{err}");
    let what = "`part/docs/assumptions.md` is a home of the assumption register in the component \
                `part`";
    assert!(out.contains(what), "{out}");
    let repair = repair_of(&out, "part/docs/assumptions.md", what);
    assert!(
        repair.contains("assumption") && !repair.contains("goal-setting"),
        "{repair}"
    );
}

/// The claim: the name `assumption` is reserved: a location carrying it and a custom register
/// table declaring its storage are refused at phase 1, while a consumer-declared heading register
/// at the same level, holding the same slug, is the negative control that passes.
#[test]
fn the_assumption_name_is_reserved_against_declarations() {
    let manifest = std::fs::read_to_string(source("core").join("knowledge-architect.toml"))
        .expect("the core manifest");

    let location =
        format!("{manifest}\n[locations.notes]\ndescription = \"Test notes records\"\npath = \"notes\"\nregisters = [\"assumption\"]\n");
    let carried = sandbox(
        "assumption-location",
        &[
            ("knowledge-architect.toml", &location),
            (
                "notes/assumptions.md",
                "# Assumptions — notes\n\nNo entry.\n",
            ),
        ],
    );
    let (out, err, code) = carried.run(&["check"]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(
        out.contains(
            "[locations.notes] carries `assumption`, which the project's root alone carries"
        ),
        "{out}"
    );

    let custom = format!(
        "{manifest}\n[registers.assumption]\nscope = \"root\"\nshape = \"heading\"\n\
         dir = \"assumptions\"\nlevel = 3\n"
    );
    let declared = sandbox(
        "assumption-custom-register",
        &[("knowledge-architect.toml", &custom)],
    );
    let (out, err, code) = declared.run(&["check"]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(
        out.contains("[registers.assumption] sets") && out.contains("on a built-in register"),
        "{out}"
    );

    let control = format!(
        "{manifest}\n[locations.notes]\ndescription = \"Test notes records\"\npath = \"notes\"\nregisters = [\"note\"]\n\n\
         [registers.note]\nscope = \"opt-in\"\nshape = \"heading\"\ndir = \"notes\"\nlevel = 3\n"
    );
    let declared = sandbox(
        "assumption-control-register",
        &[
            ("knowledge-architect.toml", &control),
            (
                "notes/notes.md",
                "# Notes\n\n### A shared slug `##shared-premise`\n\nNo list owed.\n",
            ),
            (
                "docs/assumptions.md",
                &format!(
                    "# Assumptions — core-mock\n\n{}",
                    assumption("A shared slug", "shared-premise", "Its premise.")
                ),
            ),
        ],
    );
    let (out, err, code) = declared.run(&["check"]);
    assert_eq!(code, 0, "{out}{err}");
}

/// The claim: the goals home cites the assumptions home and no individual assumption.
#[test]
fn a_goal_cites_the_assumptions_home_and_no_assumption() {
    let cases = sandbox(
        "assumption-goal-citations",
        &[
            (
                "docs/assumptions.md",
                &format!(
                    "# Assumptions — core-mock\n\n{}",
                    assumption("A premise", "a-premise", "Its premise.")
                ),
            ),
            (
                "docs/goals.md",
                "# Goals — core-mock\n\n### A goal `##a-goal-here`\n\n\
                 It is read beside `register@assumption`.\n\n\
                 It rests on `assumption@a-premise`.\n",
            ),
        ],
    );
    let (out, err, code) = cases.run(&["check"]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(
        reported(
            &out,
            "docs/goals.md:7",
            &["`assumption@a-premise` is cited in the goals home of `core-mock`"]
        ),
        "{out}"
    );
    assert!(!out.contains("docs/goals.md:5  "), "{out}");
    assert!(out.contains("FAILED: 1 finding above"), "{out}");
}

/// The reference to the entry `id` of `kind` in this project.
fn cite(kind: &str, id: &str) -> String {
    if kind == "design" {
        format!("`design@core-mock@{id}`")
    } else {
        format!("`{kind}@{id}`")
    }
}

/// A home of `kind` holding its base entry and one entry standing on the base of each kind.
fn reliance_home(kind: &str, head: &str) -> String {
    let scope = if kind == "design" {
        String::new()
    } else {
        "**Applies to:**\n\n- `*`\n\n".to_string()
    };
    let mut out = format!("{head}\n\n### The {kind} base `##{kind}-base`\n\nA base.\n\n{scope}");
    for target in ["design", "principle", "assumption"] {
        let named = cite(target, &format!("{target}-base"));
        out.push_str(&format!(
            "### A {kind} on a {target} `##{kind}-on-{target}`\n\n\
             This depends on the base.\n\n{scope}**Relies on:**\n\n- {named}\n\n"
        ));
    }
    out
}

/// The claim: designs, principles and assumptions stand on either side of `**Relies on:**`,
/// each of the nine ordered pairs passing with the citation in the list alone.
#[test]
fn every_ordered_pair_of_foundation_kinds_may_rely() {
    let design = reliance_home("design", "# Design — core-mock");
    let design = design.replace(
        "A base.",
        "A base. The design it did not keep is `rejected@core-mock@other-way`.",
    );
    let pairs = sandbox(
        "reliance-pairs",
        &[
            ("docs/design.md", &design),
            (
                "docs/principles.md",
                &reliance_home("principle", "# Principles — core-mock"),
            ),
            (
                "docs/assumptions.md",
                &reliance_home("assumption", "# Assumptions — core-mock"),
            ),
        ],
    );
    let (out, err, code) = pairs.run(&["check"]);
    assert_eq!(code, 0, "{out}{err}");
}

/// The assumptions home of the reliance failures, each at a line the test names.
const BROKEN_RELIANCE: &str = "# Assumptions — core-mock\n\n\
### A premise base `##premise-base`\n\nA base.\n\n**Applies to:**\n\n- `*`\n\n\
### A list-only premise `##listed-premise`\n\nIts argument cites nothing.\n\n\
**Applies to:**\n\n- `*`\n\n**Relies on:**\n\n- `design@core-mock@one-decision`\n\n\
### An unknown premise `##unknown-premise`\n\nThe premise is missing.\n\n\
**Applies to:**\n\n- `*`\n\n**Relies on:**\n\n- `assumption@no-such-premise`\n\n\
### A repeated premise `##repeated-premise`\n\nIt stands on `assumption@premise-base`.\n\n\
**Applies to:**\n\n- `*`\n\n**Relies on:**\n\n- `assumption@premise-base`\n\
- `assumption@premise-base`\n\n\
### A premise on itself `##premise-on-itself`\n\nIt restates `assumption@premise-on-itself`.\n\n\
**Applies to:**\n\n- `*`\n\n**Relies on:**\n\n- `assumption@premise-on-itself`\n\n\
### A premise with prose after `##premise-with-prose`\n\n\
It stands on `assumption@premise-base`.\n\n\
**Applies to:**\n\n- `*`\n\n**Relies on:**\n\n- `assumption@premise-base`\n\n\
Prose after the list.\n";

/// The claim: an assumption's `**Relies on:**` list keeps every requirement of a design's:
/// a resolved target, each item once, no self-edge, the last block; and a goal
/// carries no such list. Each finding names the assumption and stands at its own line.
#[test]
fn an_assumption_s_reliance_keeps_every_requirement() {
    let broken = sandbox(
        "reliance-broken",
        &[
            ("docs/assumptions.md", BROKEN_RELIANCE),
            (
                "docs/goals.md",
                "# Goals — core-mock\n\n### A goal `##a-goal-here`\n\n\
                 It is read beside `register@assumption`.\n\n\
                 **Relies on:**\n\n- `register@assumption`\n",
            ),
        ],
    );
    let (out, err, code) = broken.run(&["check"]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(!reported(&out, "docs/assumptions.md:21", &[]), "{out}");
    for (site, fragments) in [
        (
            "docs/assumptions.md:33",
            &["`assumption@no-such-premise`"][..],
        ),
        (
            "docs/assumptions.md:46",
            &[
                "`assumption@repeated-premise`",
                "`assumption@premise-base` a second time",
            ][..],
        ),
        (
            "docs/assumptions.md:58",
            &["`assumption@premise-on-itself`", "names the entry itself"][..],
        ),
        (
            "docs/assumptions.md:68",
            &["`assumption@premise-with-prose`", "is not the last block"][..],
        ),
        ("docs/goals.md:7", &["goal", "`**Relies on:**`"][..]),
    ] {
        assert!(
            reported(&out, site, fragments),
            "{site} {fragments:?}\n{out}"
        );
    }
    for valid in ["docs/assumptions.md:45  ", "docs/assumptions.md:70  "] {
        assert!(!out.contains(valid), "{valid}\n{out}");
    }
}

/// The issue that takes over the assumption's citation of the rejected entry.
const CITING_ISSUE: &str = "---\nkind: observation\n---\n# An issue citing the lost design\n\n\
## Summary\n\nIt names `rejected@core-mock@other-way`.\n\n## Details\n\n### What\n\nIt.\n\n\
### Why it matters\n\nIt.\n\n### What would close it\n\nIt.\n";

/// The claim: a `rejected` entry that an assumption alone cites is no orphan; once the citation
/// moves into an issue, it is.
#[test]
fn a_rejected_entry_an_assumption_alone_cites_is_no_orphan() {
    let design = "# Design — core-mock\n\n### One decision `##one-decision`\n\nA decision.\n";
    let cited = sandbox(
        "rejected-cited-by-an-assumption",
        &[
            ("docs/design.md", design),
            (
                "docs/assumptions.md",
                &format!(
                    "# Assumptions — core-mock\n\n{}",
                    assumption(
                        "A premise",
                        "a-premise",
                        "It holds, so `rejected@core-mock@other-way` lost."
                    )
                ),
            ),
        ],
    );
    let (out, err, code) = cited.run(&["check"]);
    assert_eq!(code, 0, "{out}{err}");

    let moved = sandbox(
        "rejected-cited-by-an-issue",
        &[
            ("docs/design.md", design),
            (
                "docs/assumptions.md",
                &format!(
                    "# Assumptions — core-mock\n\n{}",
                    assumption("A premise", "a-premise", "It holds.")
                ),
            ),
            ("docs/open-issues/an-issue-citing.md", CITING_ISSUE),
        ],
    );
    let (out, err, code) = moved.run(&["generate"]);
    assert_eq!(code, 0, "{out}{err}");
    moved.stage();
    let (out, err, code) = moved.run(&["check"]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(
        out.contains("the `rejected` entry `other-way` of `core-mock` is cited by no"),
        "{out}"
    );
}

/// A home of `kind` whose entries carry each applicability case at a fixed line.
fn scope_cases(head: &str) -> String {
    format!(
        "{head}\n\n\
### No list `##no-list-here`\n\nIts argument.\n\n\
### An empty list `##empty-list-here`\n\n**Applies to:**\n\nProse where a bullet is owed.\n\n\
### Two lists `##two-lists-here`\n\n**Applies to:**\n\n- `part`\n\n**Applies to:**\n\n\
- `core-mock`\n\n\
### A misspelled label `##misspelled-label-here`\n\n**Applies to**:\n\n- `part`\n\n\
### An unknown component `##unknown-component-here`\n\n**Applies to:**\n\n- `nowhere`\n\n\
### A wildcard with a name `##wildcard-with-name`\n\n**Applies to:**\n\n- `*`\n- `part`\n\n\
### A valid list beside the retired one `##retired-beside-valid`\n\n**Applies to:**\n\n- `*`\n\n\
**Constrains:**\n\n- `*`\n\n\
### Valid for two `##valid-for-two`\n\n**Applies to:**\n\n- `core-mock`\n- `part`\n"
    )
}

/// The claim: a principle and an assumption each owe exactly one `**Applies to:**` list of
/// Components or the wildcard alone. Missing, empty, repeated, misspelled, unknown and mixed
/// lists are findings at their lines naming the entry's kind; a retired `**Constrains:**` list
/// beside a valid declaration is still a finding with the migration repair; a list on a design
/// head or outside every entry is misplaced; a valid list for two Components raises nothing.
#[test]
fn both_scoped_kinds_owe_one_applies_to_list() {
    let design = "# Design — core-mock\n\n**Applies to:**\n\n- `*`\n\n\
         ### One decision `##one-decision`\n\n\
         A decision. The design it did not keep is `rejected@core-mock@other-way`.\n\n\
         **Applies to:**\n\n- `*`\n";
    let cases = sandbox(
        "applies-to-lists",
        &[
            (
                "docs/principles.md",
                &scope_cases("# Principles — core-mock"),
            ),
            (
                "docs/assumptions.md",
                &scope_cases("# Assumptions — core-mock"),
            ),
            ("docs/design.md", design),
        ],
    );
    let (out, err, code) = cases.run(&["check"]);
    assert_eq!(code, 1, "{out}{err}");
    for (file, kind) in [
        ("docs/principles.md", "principle"),
        ("docs/assumptions.md", "assumption"),
    ] {
        for (line, fragments) in [
            (3, &["no-list-here", "`**Applies to:**`"][..]),
            (9, &["empty-list-here", "holds no item"][..]),
            (19, &["two-lists-here", "line 15"][..]),
            (25, &["`**Applies to:**`"][..]),
            (33, &["unknown-component-here", "`nowhere`"][..]),
            (39, &["wildcard-with-name"][..]),
            (48, &["`**Constrains:**`"][..]),
        ] {
            let site = format!("{file}:{line}");
            assert!(
                reported(&out, &site, fragments),
                "{site} {fragments:?}\n{out}"
            );
        }
        for line in [3, 9, 19, 33, 39] {
            let site = format!("{file}:{line}");
            assert!(reported(&out, &site, &[kind]), "{site} names {kind}\n{out}");
        }
        let retired = repair_of(&out, &format!("{file}:48"), "`**Constrains:**`");
        assert!(retired.contains("`**Applies to:**`"), "{retired}");
        for line in 52..=57 {
            let quiet = format!("{file}:{line}  ");
            assert!(!out.contains(&quiet), "{quiet}\n{out}");
        }
    }
    assert!(
        reported(&out, "docs/design.md:3", &["outside every entry"]),
        "{out}"
    );
    assert!(
        reported(
            &out,
            "docs/design.md:11",
            &["design@core-mock@one-decision"]
        ),
        "{out}"
    );
}

/// The claim: `init` writes an empty assumptions home the checker accepts; a second `init`
/// refuses at the existing manifest and changes no byte; and a user's prose already at the
/// home's path is kept, the refused run included. The reserved word is refused as a project name.
#[test]
fn init_supplies_the_assumptions_home_and_keeps_what_exists() {
    let scratch = tempfile::TempDir::with_prefix("klarch-assumption-init-").expect("scratch");
    let dir = scratch.path().join("demo");
    let dir_arg = dir.to_string_lossy().into_owned();
    let (out, err, code) = run_in(scratch.path(), &["init", &dir_arg, "--name", "demo"]);
    assert_eq!(code, 0, "{out}{err}");
    assert!(!dir.join("docs/rejected.md").exists());
    assert!(!dir.join("docs/tripwires.md").exists());
    let home = std::fs::read_to_string(dir.join("docs/assumptions.md")).expect("the home");
    assert!(home.starts_with("# Assumptions"), "{home}");
    let before = support::fixtures::tree_bytes(&dir);
    let (out, err, code) = run_in(scratch.path(), &["init", &dir_arg, "--name", "demo"]);
    assert_ne!(code, 0, "{out}{err}");
    assert!(
        format!("{out}{err}").contains("knowledge-architect.toml"),
        "{out}{err}"
    );
    assert_eq!(support::fixtures::tree_bytes(&dir), before);

    let prose = "# Our premises\n\nWritten by hand.\n";
    let kept = scratch.path().join("kept");
    std::fs::create_dir_all(kept.join("docs")).expect("docs");
    std::fs::write(kept.join("docs/assumptions.md"), prose).expect("prose");
    let kept_arg = kept.to_string_lossy().into_owned();
    let _ = run_in(
        scratch.path(),
        &["init", &kept_arg, "--name", "kept", "--vcs", "none"],
    );
    assert_eq!(
        std::fs::read_to_string(kept.join("docs/assumptions.md")).expect("prose"),
        prose
    );

    let reserved = scratch.path().join("assumption");
    let reserved_arg = reserved.to_string_lossy().into_owned();
    let (out, err, code) = run_in(
        scratch.path(),
        &[
            "init",
            &reserved_arg,
            "--name",
            "assumption",
            "--vcs",
            "none",
        ],
    );
    assert_ne!(code, 0, "{out}{err}");
}

/// Optional groups are not entries. A goal includes its own subheadings and ends
/// before the next group, in either layout of the goal home.
#[test]
fn goal_lookup_stops_at_the_next_group() {
    let goals = concat!(
        "# Goals\n\n## Local\n\n### Read `##read-locally`\n\n",
        "#### Example\n\nOffline reading.\n\n",
        "## Sharing\n\n### Publish `##publish-online`\n\nOnline publication.\n",
    );
    let file = sandbox("grouped-goals", &[("docs/goals.md", goals)]);
    let directory = sandbox(
        "grouped-goal-directory",
        &[
            ("docs/goals/README.md", "# Goals\n\n- [Access](access.md)\n"),
            ("docs/goals/access.md", goals),
        ],
    );
    std::fs::remove_file(directory.path("docs/goals.md")).expect("file home");
    directory.stage();
    for project in [file, directory] {
        let (out, err, code) = project.run(&["check"]);
        assert_eq!(code, 0, "{out}{err}");
        let (out, err, code) = project.run(&["show", "goal@read-locally"]);
        assert_eq!(code, 0, "{out}{err}");
        assert!(out.contains("Offline reading."), "{out}");
        assert!(!out.contains("## Sharing"), "{out}");
        assert!(!out.contains("Online publication."), "{out}");
    }
}

/// A pre-upgrade parent can still supply an ordinary design entry. Each subsequent
/// tree owns its own migration flag, including the parent of the closing commit.
#[test]
fn record_compatibility_belongs_to_the_selected_tree() {
    use support::fixtures::commit_all;
    let project = Sandbox::new("migration", "core");
    let manifest = "knowledge-architect.toml";
    let old = std::fs::read_to_string(project.path(manifest)).unwrap();
    let strict = old.replace("legacy-records = true\n", "");
    let check = |args: &[&str], expected: i32| {
        let (out, err, code) = project.run(args);
        assert_eq!(code, expected, "{args:?}\n{out}{err}");
        out
    };
    project.write(manifest, &strict);
    project.write(
        "docs/design.md",
        "# Design\n\n### Old `##old-decision`\n\nOriginal.\n",
    );
    project.write(
        "docs/tripwires.md",
        "# Tripwires\n\n## Earlier `##former-risk`\n\nRisk.\n",
    );
    // An upgrade parent can still use the old layout. Reading unrelated
    // definitions there must not depend on accepting that layout today.
    project.write("docs/plans/specs/README.md", "# Specs\n");
    project.write("docs/plans/specs/an-old-plan/README.md", "# An old plan\n");
    project.write("docs/plans/milestones/README.md", "# Milestones\n");
    std::fs::remove_file(project.path("docs/plans/index.md")).unwrap();
    commit_all(&project, "Before transition");
    project.git(&["mv", "docs/plans/specs", "docs/plans/previous-plans"]);
    std::fs::create_dir(project.path("docs/plans/previous-plans/material")).unwrap();
    project.git(&[
        "mv",
        "docs/plans/previous-plans/an-old-plan",
        "docs/plans/previous-plans/material/previous",
    ]);
    project.git(&["rm", "docs/plans/milestones/README.md"]);
    project.write("docs/tripwires.md", "# Tripwires\n");

    project.write(manifest, &old);
    project.write(
        "docs/design.md",
        "# Design\n\n### New `##new-decision`\n\nSee `rejected@core-mock@other-way`.\n",
    );
    let historical = "# Notes\n\n`skill@former-skill@part-one` and `instructions@old-section`.\n";
    project.write("notes.md", historical);
    project.stage();
    check(&["migration", "registers", "--apply"], 0);
    check(&["generate"], 0);
    commit_all(
        &project,
        "Replace `design@core-mock@old-decision` and `tripwire@core-mock@former-risk`",
    );
    std::fs::remove_file(project.path("docs/tripwires.md")).unwrap();
    commit_all(&project, "Retire the empty home");
    project.write(manifest, &strict);
    check(&["check", "--staged"], 0);
    let out = check(&["check"], 1);
    assert!(
        out.contains("docs/rejected.md:3") && out.contains("defines nothing"),
        "{out}"
    );

    project.git(&["rm", "docs/design.md"]);
    project.write(
        "docs/design/README.md",
        "# Design\n\n- `design-area@core-mock@general`\n",
    );
    project.write(
        "docs/design/general.md",
        "# General\n\n### New `##new-decision`\n\n#### Why\n\nDecision.\n",
    );
    std::fs::remove_file(project.path("docs/rejected.md")).unwrap();
    std::fs::remove_file(project.path("notes.md")).unwrap();
    commit_all(&project, "Retire `rejected@core-mock@other-way`");
    check(&["commits", "HEAD~3..HEAD"], 0);
    project.write(
        "notes.md",
        &format!(
            "{historical}\n`tripwire@core-mock@old-alarm` and `rejected@core-mock@other-way`.\n"
        ),
    );
    project.stage();
    project.write(manifest, &old);
    let out = check(&["check", "--staged"], 1);
    assert_eq!(out.matches("this register has retired").count(), 2, "{out}");
    assert_eq!(
        out.matches("shared methodology is no longer").count(),
        2,
        "{out}"
    );
    let out = check(&["check"], 1);
    assert!(
        !out.contains("has retired") && !out.contains("shared methodology is no longer"),
        "{out}"
    );
    assert!(
        out.contains("old-alarm") && out.contains("other-way"),
        "{out}"
    );
}

/// An explicit opt-in can keep its own old home after the root has retired it.
#[test]
fn partial_migration_keeps_location_definitions_and_diagnostics() {
    let project = Sandbox::new("legacy-location", "core");
    let manifest = "knowledge-architect.toml";
    let text = std::fs::read_to_string(project.path(manifest)).unwrap();
    let declared = format!("{text}\n[locations.rules]\ndescription = \"Test rules records\"\npath = 'rules'\nregisters = ['tripwire']\n");
    project.write(manifest, &declared);
    std::fs::remove_file(project.path("docs/tripwires.md")).unwrap();
    let home = "rules/tripwires.md";
    let entry = "## Watch `##rules-alarm`\n\nCondition.\n";
    project.write(home, &format!("# Tripwires\n\n{entry}"));
    project.write("notes.md", "See `tripwire@rules@rules-alarm`.\n");
    project.stage();
    let (out, err, code) = project.run(&["check"]);
    assert_eq!(code, 0, "{out}{err}");
    project.write(home, &format!("# Tripwires\n\n{entry}\n{entry}"));
    let (out, err, code) = project.run(&["check"]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(
        out.contains("rules/tripwires.md:3") && out.contains("rules/tripwires.md:7"),
        "{out}"
    );
    project.write(
        manifest,
        &declared.replace("legacy-records = true", "legacy-records = false"),
    );
    let (out, err, code) = project.run(&["check"]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(
        out.contains("retired register `tripwire`") && out.contains("rules"),
        "{out}"
    );
}

#[test]
fn old_instruction_pointers_keep_their_grammar_and_file_restrictions() {
    let project = Sandbox::new("migration-instructions", "core");
    let manifest = "knowledge-architect.toml";
    let old = std::fs::read_to_string(project.path(manifest)).unwrap();
    project.write(
        manifest,
        &format!("{old}\n[walk.citation-free]\nall = ['manual.md']\nentries = ['public.md']\n"),
    );
    project.write("manual.md", "See `skill@an-old-skill`.\n");
    project.write("public.md", "See `instructions@a-section`.\n");
    project.write(
        "ordinary.md",
        "See `agent@@a-section`.\nSee `primer@a-section@bad`.\n",
    );
    project.stage();
    let (out, err, code) = project.run(&["check"]);
    assert_eq!(code, 1, "{out}{err}");
    for site in [
        "ordinary.md:1",
        "ordinary.md:2",
        "manual.md:1",
        "public.md:1",
    ] {
        assert!(reported(&out, site, &[]), "{site}\n{out}");
    }
}

#[test]
fn a_plan_owns_its_documents_and_links_to_unchecked_material() {
    let project = Sandbox::new("plan-material", "core");
    let run = |args: &[&str], expected: i32| {
        let (out, err, code) = project.run(args);
        assert_eq!(code, expected, "{args:?}\n{out}{err}");
        out
    };
    let steps = "docs/plans/worker-execution/steps/sequence.md";
    let survey = "docs/plans/worker-execution/material/survey.md";
    let body = "# Steps `##delivery-order`\n\n[Earlier survey](../material/survey.md)\n";
    project.write(
        "docs/plans/worker-execution/README.md",
        "# Workers\n\nSee `item@worker-execution@delivery-order`.\n",
    );
    project.write("docs/plans/second-plan/README.md",
        "# Review\n\nFollow `plan@plans@worker-execution` and `item@worker-execution@delivery-order`.\n");
    project.write(steps, body);
    let dangling = "`design@core-mock@missing-decision`";
    project.write(survey, &format!("# Old `##delivery-order`\n\n{dangling}\n"));
    project.stage();
    run(&["generate"], 0);
    project.stage();
    run(&["check"], 0);
    project.write(steps, &format!("{body}\n{dangling}\n"));
    let out = run(&["check"], 1);
    assert!(
        out.contains(steps) && out.contains("missing-decision") && !out.contains(survey),
        "{out}"
    );
    run(&["check", "--staged"], 0);
    project.write(steps, body);
    std::fs::remove_file(project.path(survey)).unwrap();
    project.stage();
    let out = run(&["check", "--staged"], 1);
    assert!(out.contains("survey.md") && out.contains(steps), "{out}");
}

/// The stdout of `klarch migration` with `args`, which succeeds and leaves the working files
/// and git's index as they were.
fn migration(project: &Sandbox, args: &[&str]) -> String {
    use support::fixtures::{index_lines, working_files};
    let files = working_files(project);
    let index = index_lines(project);
    let mut all = vec!["migration"];
    all.extend_from_slice(args);
    let (out, err, code) = project.run(&all);
    assert_eq!(code, 0, "{all:?}\n{out}{err}");
    assert_eq!(working_files(project), files, "{all:?} changed a file");
    assert_eq!(index_lines(project), index, "{all:?} changed the index");
    out
}

/// The claim: `migration --staged` reads the index and `migration` the working tree, so a
/// legacy home whose deletion is staged and whose file is back in the working tree is reported
/// by the second alone; the other legacy home is reported by both.
#[test]
fn migration_reads_the_staged_or_the_working_tree() {
    let project = Sandbox::new("migration-staged", "core");
    let home = "docs/tripwires.md";
    let text = std::fs::read_to_string(project.path(home)).unwrap();
    std::fs::remove_file(project.path(home)).unwrap();
    project.stage();
    project.write(home, &text);
    let staged = migration(&project, &["--staged"]);
    assert!(!staged.contains(home), "{staged}");
    assert!(staged.contains("docs/rejected.md"), "{staged}");
    let working = migration(&project, &[]);
    assert!(
        working.contains(home) && working.contains("docs/rejected.md"),
        "{working}"
    );
}

/// The claim: a location's explicit opt-in to a legacy register is reported even when its home
/// holds no entry.
#[test]
fn migration_reports_an_empty_location_opt_in() {
    let project = Sandbox::new("migration-location", "core");
    let manifest = "knowledge-architect.toml";
    let text = std::fs::read_to_string(project.path(manifest)).unwrap();
    project.write(
        manifest,
        &format!("{text}\n[locations.rules]\ndescription = \"Test rules records\"\npath = 'rules'\nregisters = ['tripwire']\n"),
    );
    std::fs::remove_file(project.path("docs/tripwires.md")).unwrap();
    project.write("rules/tripwires.md", "# Tripwires\n");
    project.stage();
    let out = migration(&project, &[]);
    assert!(
        out.lines()
            .any(|l| l.contains(manifest) && l.contains("rules") && l.contains("tripwire")),
        "{out}"
    );
    assert!(!out.contains("docs/tripwires.md"), "{out}");
}

/// The claim: old instruction references are grouped by target, each target named once with
/// the `file:line` of every use.
#[test]
fn migration_groups_old_instruction_references_by_target() {
    let project = Sandbox::new("migration-references", "core");
    project.write(
        "notes.md",
        "# Notes\n\nSee `skill@former-skill@part-one`.\nAnd `instructions@old-section`.\n",
    );
    project.write(
        "guide/usage.md",
        "# Usage\n\n`skill@former-skill@part-one` again.\n",
    );
    project.stage();
    let out = migration(&project, &[]);
    for target in ["skill@former-skill@part-one", "instructions@old-section"] {
        assert_eq!(out.matches(target).count(), 1, "{target}\n{out}");
    }
    for site in ["notes.md:3", "guide/usage.md:3", "notes.md:4"] {
        assert!(out.contains(site), "{site}\n{out}");
    }
}

/// The claim: an issue in the legacy Summary and Details shape is reported, and an issue in the
/// current shape beside it is not.
#[test]
fn migration_reports_a_legacy_issue_and_not_a_new_one() {
    let project = Sandbox::new("migration-issues", "core");
    project.write(
        "docs/open-issues/an-old-entry.md",
        support::fixtures::STAGED_ENTRY,
    );
    project.write(
        "docs/open-issues/a-new-entry.md",
        "---\nkind: task\n---\n# A new entry\n\nIt is current.\n",
    );
    project.stage();
    let out = migration(&project, &[]);
    assert!(out.contains("an-old-entry"), "{out}");
    assert!(!out.contains("a-new-entry"), "{out}");
}

/// An unreadable source can hide references. Preserve the rest of the report.
#[test]
fn migration_reports_incomplete_scans() {
    let project = Sandbox::new("migration-gap", "core");
    std::fs::write(project.path("broken.md"), [0xff]).unwrap();
    project.stage();
    for args in [vec!["migration"], vec!["migration", "--staged"]] {
        let (out, err, code) = project.run(&args);
        assert_eq!(code, 1, "{out}{err}");
        assert!(
            out.contains("Scan incomplete")
                && out.contains("broken.md")
                && out.contains("docs/rejected.md"),
            "{out}"
        );
    }
}

/// A caller of a retiring definition and a link that will break when its home
/// disappears are both useful to an adopter, for different reasons.
#[test]
fn migration_distinguishes_citations_and_navigation() {
    let project = Sandbox::new("migration-callers", "core");
    project.write(
        "README.md",
        "# Core\n\n[Alternatives](docs/rejected.md)\n\n`rejected@core-mock@other-way`\n",
    );
    let out = migration(&project, &[]);
    assert!(
        out.contains("docs/rejected.md:3  defines other-way"),
        "{out}"
    );
    assert!(
        out.contains("README.md:5  cites rejected@core-mock@other-way"),
        "{out}"
    );
    assert!(out.contains("README.md:3  docs/rejected.md"), "{out}");
}

/// Only clean committed listings of declared homes can leave. Staged content has its
/// own lifetime, even when a working copy has already been migrated.
#[test]
fn register_migration_leaves_unverified_and_archived_files_alone() {
    use support::fixtures::{index_lines, working_files};
    let project = Sandbox::new("retire-listings", "core");
    let issues = "docs/open-issues/index.md";
    let plans = "docs/plans/index.md";
    let archive = "docs/plans/example/material/index.md";
    let old = "**Generated — do not edit.** `klarch index`\n\n0 entries\n";
    project.write(issues, "A stale committed listing.\n");
    support::fixtures::commit_all(&project, "Keep a former listing");
    project.write(plans, &format!("{old}Owner notes\n"));
    project.stage();
    project.write(archive, old);
    project.write(plans, "Further edits\n");
    let staged = index_lines(&project);
    let mut files = working_files(&project);
    let (out, err, code) = project.run(&["migration", "registers"]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(out.contains(&format!("would remove  {issues}")), "{out}");
    assert!(out.contains(&format!("inspect  {plans}")), "{out}");
    assert!(!out.contains(archive), "{out}");
    assert_eq!(working_files(&project), files);
    let (_, _, code) = project.run(&["migration", "--staged", "registers", "--apply"]);
    assert_eq!(code, 2);
    assert_eq!(working_files(&project), files);
    let (out, err, code) = project.run(&["migration", "registers", "--apply"]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(out.contains(&format!("removed  {issues}")), "{out}");
    assert!(!project.path(issues).exists());
    assert_eq!(index_lines(&project), staged);
    assert!(migration(&project, &["--staged"]).contains(issues));
    let working = migration(&project, &[]);
    assert!(!working.contains(issues), "{working}");
    let (out, err, code) = project.run(&["migration", "registers", "--apply"]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(!out.contains(issues), "{out}");
    files.remove(std::path::Path::new(issues));
    assert_eq!(working_files(&project), files);
}

#[test]
fn empty_registers_survive_the_last_entry_and_accept_the_next_one() {
    use support::fixtures::commit_all;
    let project = Sandbox::new("empty-homes", "core");
    let run = |args: &[&str]| {
        let (out, err, code) = project.run(args);
        assert_eq!(code, 0, "{args:?} {out}{err}");
        out
    };
    for root in ["docs/open-issues", "docs/plans"] {
        std::fs::remove_dir_all(project.path(root)).unwrap();
    }
    let entry = "docs/plans/example-plan/README.md";
    project.write(entry, "# Example\n");
    commit_all(&project, "Start a plan");
    run(&["check"]);
    std::fs::remove_dir_all(project.path("docs/plans")).unwrap();
    commit_all(&project, "Finish the only plan");
    run(&["check"]);
    run(&["check", "--staged"]);
    run(&["commits", "HEAD"]);
    run(&["generate"]);
    let anchors = run(&["anchors"]);
    for (reference, root) in [
        ("register@plans@plan", "docs/plans"),
        ("register@core-mock@issue", "docs/open-issues"),
    ] {
        assert!(!project.path(root).exists());
        assert!(anchors.contains(root), "{anchors}");
        let listing = run(&["show", reference]);
        assert!(
            listing.contains(root) && listing.contains("0 entries"),
            "{listing}"
        );
    }
    project.write(entry, "# Reopened\n");
    run(&["check"]);
    assert!(run(&["show", "register@plans@plan"]).contains("Reopened"));
}

/// Changing entry titles before migration can leave a stale listing. Git
/// preserves that version, whereas an unstaged edit may exist nowhere else.
#[test]
fn register_retirement_uses_git_ownership_instead_of_the_former_format() {
    let project = Sandbox::new("register-status", "core");
    let issues = "docs/open-issues/index.md";
    let plans = "docs/plans/index.md";
    std::fs::remove_file(project.path(issues)).unwrap();
    project.write(plans, "Committed listing\n");
    support::fixtures::commit_all(&project, "Before migration");
    project.write(issues, "Untracked listing\n");
    project.write(plans, "Working change\n");
    let apply = || {
        let (out, err, code) = project.run(&["migration", "registers", "--apply"]);
        assert_eq!(code, 1, "{out}{err}");
        for path in [issues, plans] {
            assert!(out.contains(&format!("inspect  {path}")), "{out}");
            assert!(project.path(path).is_file());
        }
    };
    apply();
    project.stage();
    apply();
    support::fixtures::commit_all(&project, "Save local changes");
    let (out, err, code) = project.run(&["migration", "registers", "--apply"]);
    assert_eq!(code, 0, "{out}{err}");
    assert!(!project.path(issues).exists() && !project.path(plans).exists());
    let (out, err, code) = project.run(&["generate"]);
    assert_eq!(code, 0, "{out}{err}");
    assert!(!project.path(issues).exists() && !project.path(plans).exists());
}

#[test]
fn the_last_directory_entry_can_take_the_location_itself_with_it() {
    let project = support::fixtures::game_sandbox("empty-location");
    std::fs::remove_dir_all(project.path("game-design")).unwrap();
    project.stage();
    for args in [
        &["check"][..],
        &["check", "--staged"],
        &["anchors"],
        &["show", "register@gdd@subject"],
    ] {
        let (out, err, code) = project.run(args);
        assert_eq!(code, 0, "{args:?} {out}{err}");
        if args[0] == "show" {
            assert!(
                out.contains("game-design/") && out.contains("0 entries"),
                "{out}"
            );
        }
    }
    project.write("game-design", "Blocks the directory\n");
    let (out, err, code) = project.run(&["check"]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(out.contains("game-design"), "{out}");
}

#[test]
fn design_migration_preserves_subjects_and_reserves_all_existing_names() {
    use support::fixtures::{commit_all, index_lines, working_files};
    let project = Sandbox::new("design-convert", "core");
    let source = "docs/design.md";
    let body = "### A decision `##one-decision`\n\nReason.\n\n#### Risk `tag:warning`\nWatch this.";
    project.write(
        source,
        &format!(
            "# Context\n\n## General\n\n{body}\n\n## General `group:general-2`\n\n## General\n"
        ),
    );
    project.write("README.md", "[See the design](docs/design.md)\n");
    commit_all(&project, "Old single file");
    let before = working_files(&project);
    let staged = index_lines(&project);
    let (preview, err, code) = project.run(&["migration", "design"]);
    assert_eq!(code, 0, "{preview}{err}");
    assert!(preview.contains("group:general-3") && preview.contains("group:general-4"));
    assert!(preview.contains("README.md:1"));
    assert_eq!(before, working_files(&project));
    let apply = || project.run(&["migration", "design", "--apply"]);
    project.write(source, "Local work\n");
    assert_eq!(apply().2, 1);
    assert!(!project.path("docs/design").exists());
    project.write(
        source,
        &format!(
            "# Context\n\n## General\n\n{body}\n\n## General `group:general-2`\n\n## General\n"
        ),
    );
    let (out, err, code) = apply();
    assert_eq!(code, 0, "{out}{err}");
    assert_eq!(staged, index_lines(&project));
    assert!(!project.path(source).exists());
    let text = std::fs::read_to_string(project.path("docs/design/general.md")).unwrap();
    assert!(text.contains(body) && text.contains("General `group:general-2`"));
    let map = std::fs::read_to_string(project.path("docs/design/README.md")).unwrap();
    assert!(map.contains("`design-area@core-mock@general`"));
    let (out, err, code) = apply();
    assert_eq!(code, 0, "{out}{err}");
    assert!(out.contains("No design layout changes"));
}

#[test]
fn design_conversion_preserves_map_prose_and_handles_nested_areas() {
    let project = Sandbox::new("design-map", "dirhome");
    let map = "docs/design/README.md";
    project.write(
        map,
        "# Guide\n\n- [Second](nested/other.md) — start here\n- [First](one-subject.md)\n",
    );
    project.write(
        "docs/design/nested/other.md",
        "# Other\n\n## One subject\n\n### Topic `##new-topic`\n",
    );
    support::fixtures::commit_all(&project, "Existing map");
    let (out, err, code) = project.run(&["migration", "design", "--apply"]);
    assert_eq!(code, 0, "{out}{err}");
    assert_eq!(std::fs::read_to_string(project.path(map)).unwrap(),
        "# Guide\n\n- `design-area@dirhome@nested/other` — Second — start here\n- `design-area@dirhome@one-subject` — First\n");
    let (out, err, code) = project.run(&["show", "register@dirhome@design"]);
    assert_eq!(code, 0, "{out}{err}");
    assert!(
        out.find("design-area@dirhome@nested/other").unwrap()
            < out.find("design-area@dirhome@one-subject").unwrap()
    );
    assert!(out.contains("design-group@dirhome@one-subject-2"), "{out}");
}

#[test]
fn the_window_lists_the_same_design_repairs_the_strict_checker_requires() {
    let project = Sandbox::new("design-window", "core");
    let manifest = "knowledge-architect.toml";
    let old = std::fs::read_to_string(project.path(manifest)).unwrap();
    let strict = old.replace("legacy-records = true\n", "");
    project.git(&["rm", "-f", "docs/design.md"]);
    project.write("docs/design/README.md", "# Map\n- [One](one.md)\n");
    project.write(
        "docs/design/one.md",
        "# Area\n## Work\n### Topic `##one-decision`\n\n```\n#### Example\n```\n",
    );
    project.stage();
    let preview = migration(&project, &["--staged"]);
    project.write(manifest, &strict);
    for file in [
        "docs/tripwires.md",
        "docs/rejected.md",
        "docs/open-issues/index.md",
        "docs/plans/index.md",
    ] {
        if project.path(file).exists() {
            std::fs::remove_file(project.path(file)).unwrap();
        }
    }
    project.stage();
    let (out, err, code) = project.run(&["check"]);
    assert_eq!(code, 1, "{out}{err}");
    for message in [
        "design map is missing",
        "group has no identifier",
        "subject has no internal heading",
    ] {
        assert!(preview.contains(message), "{preview}");
        assert!(out.contains(message), "{out}{err}");
    }
    project.write(
        "docs/design/README.md",
        "# Map\n- Read `design-area@core-mock@one` first.\n```\n- `design-area@core-mock@one`\n```\n",
    );
    project.write(
        "docs/design/one.md",
        "# Area\n## Work `group:work`\n### Topic `##one-decision`\n#### A free title\nReason.\n",
    );
    let (out, err, code) = project.run(&["check"]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(out.contains("design map is missing"), "{out}");
    let row = "- `design-area@core-mock@one`";
    project.write("docs/design/README.md", &format!("# Map\n{row}\n{row}\n"));
    let (out, err, code) = project.run(&["check"]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(
        reported(
            &out,
            "docs/design/README.md:3",
            &["duplicate navigation", "line 2"]
        ),
        "{out}"
    );
    project.write(manifest, &old);
    assert!(migration(&project, &[]).contains("duplicate navigation"));
    project.write(manifest, &strict);
    project.write(
        "docs/design/README.md",
        &format!("# Map\n{row} — See also `design-area@core-mock@one`.\n"),
    );
    let (out, err, code) = project.run(&["check"]);
    assert_eq!(code, 0, "{out}{err}");
}

#[test]
fn conversion_leaves_a_heading_destination_for_manual_repair() {
    let project = Sandbox::new("design-fragment", "dirhome");
    let map = "docs/design/README.md";
    let original = "# Guide\n- [One](one-subject.md#specific)\n";
    project.write(map, original);
    support::fixtures::commit_all(&project, "Existing fragment");
    let (out, err, code) = project.run(&["migration", "design", "--apply"]);
    assert_ne!(code, 0, "{out}{err}");
    assert!(
        format!("{out}{err}").contains("one-subject.md#specific"),
        "{out}{err}"
    );
    assert_eq!(
        std::fs::read_to_string(project.path(map)).unwrap(),
        original
    );
}
