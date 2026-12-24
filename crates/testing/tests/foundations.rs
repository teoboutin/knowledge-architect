//! What design subjects, their embedded principles and assumptions, and the older record formats
//! ask of a project, run through `klarch` as a caller runs it: the structure of a design area, one
//! identity per declaration across the project, reliance declared where it is used, reading copies
//! that never replace authored text, and the migration window.
//!
//! Most tests run in a copy of the mock `core`, whose design map lists the area `choices`, with a
//! second area, `premises`, that the test writes.

mod support;

use support::{core_with_a_part, run_in, source, Sandbox};

/// The root's design map, listing the area of `core` and the one the tests write.
const MAP: (&str, &str) = (
    "docs/design/README.md",
    "# Design — core-mock\n\n- `design-area@core-mock@choices`\n\
     - `design-area@core-mock@premises`\n",
);

/// The area the tests write.
const PREMISES: &str = "docs/design/premises.md";

/// `core_with_a_part` whose root holds `area` as its second design area, then `extra`.
fn sandbox(tag: &str, area: &str, extra: &[(&str, &str)]) -> Sandbox {
    let mut files = vec![MAP, (PREMISES, area)];
    files.extend_from_slice(extra);
    core_with_a_part(tag, &files)
}

/// The stdout of a run that exits with `expected`.
fn run(project: &Sandbox, args: &[&str], expected: i32) -> String {
    let (out, err, code) = project.run(args);
    assert_eq!(code, expected, "{args:?}\n{out}{err}");
    out
}

/// Add `tables` to the manifest.
fn declare(project: &Sandbox, tables: &str) {
    let manifest = "knowledge-architect.toml";
    let text = std::fs::read_to_string(project.path(manifest)).unwrap();
    project.write(
        manifest,
        &text.replacen("[walk]", &format!("{tables}[walk]"), 1),
    );
    project.stage();
}

/// The line of `text` holding `needle`, counted from one, which is the only one that does.
fn line_in(text: &str, needle: &str) -> usize {
    let lines: Vec<_> = (1..)
        .zip(text.lines())
        .filter(|(_, line)| line.contains(needle))
        .map(|(number, _)| number)
        .collect();
    assert_eq!(lines.len(), 1, "{needle} in\n{text}");
    lines[0]
}

/// The line of `out` reporting at `site`, which is `<file>:<line>`, that holds every fragment.
fn reported(out: &str, site: &str, fragments: &[&str]) -> bool {
    let prefix = format!("{site}  ");
    out.lines()
        .any(|l| l.starts_with(&prefix) && fragments.iter().all(|f| l.contains(f)))
}

/// Whether a subject register is invalid at `site` for a reason holding `fragment`, which the
/// line after the finding gives.
fn invalid(out: &str, site: &str, fragment: &str) -> bool {
    let finding = format!("{site}  invalid subject register");
    let lines: Vec<_> = out.lines().collect();
    lines
        .windows(2)
        .any(|pair| pair[0] == finding && pair[1].contains(fragment))
}

/// The claim: a principle and an assumption may share an identifier with each other and with a
/// subject, since the kind distinguishes them. A second definition of one kind is a finding at
/// both sites, in one register or across components, and no collection picks a winner.
#[test]
fn a_declaration_has_one_definition_across_the_project() {
    let area = "# Premises\n\n## A topic `subject:shared-name`\n\n\
                ### A rule `principle:shared-name`\n\nIt.\n\n\
                ### A premise `assumption:shared-name`\n\nIt.\n";
    let distinct = sandbox("declaration-kinds", area, &[]);
    run(&distinct, &["generate"], 0);
    run(&distinct, &["check"], 0);

    let twice = format!("{area}\n### Another rule `principle:shared-name`\n\nIt.\n");
    let foreign = "# Rules\n\n## A part topic `subject:part-topic`\n\n\
                   ### A rival rule `principle:shared-name`\n\nIt.\n";
    let map = "# part — design\n\n- `design-area@part@rules`\n";
    let here = |text: &str, needle: &str| format!("{PREMISES}:{}", line_in(text, needle));
    for (tag, area, extra, second) in [
        (
            "declaration-twice",
            twice.as_str(),
            vec![],
            here(&twice, "### Another rule"),
        ),
        (
            "declaration-across",
            area,
            vec![
                ("part/docs/design/README.md", map),
                ("part/docs/design/rules.md", foreign),
            ],
            "part/docs/design/rules.md:5".to_string(),
        ),
    ] {
        let project = sandbox(tag, area, &extra);
        let first = here(area, "### A rule");
        let out = run(&project, &["check"], 1);
        for (site, other) in [(&first, &second), (&second, &first)] {
            assert!(
                reported(&out, site, &["`principle@shared-name`", other]),
                "{site} {other}\n{out}"
            );
        }
        assert!(!out.contains("assumption@shared-name"), "{out}");
        for reference in ["principles", "principle@shared-name"] {
            let (out, err, code) = project.run(&["show", reference]);
            assert_ne!(code, 0, "{out}{err}");
            assert!(!out.contains("### A rule"), "{out}");
        }
    }
}

/// The claim: an authored file, or a directory, where a reading copy goes is never replaced.
/// `check` reports it, `generate` and `check --fix` refuse and change no file, and once the
/// original is moved aside generation writes the copy.
#[test]
fn a_reading_copy_never_replaces_authored_text() {
    use support::fixtures::working_files;
    let prose = "# Our premises\n\nWritten by hand.\n";
    for copy in ["docs/principles.md", "docs/assumptions.md"] {
        for authored in [copy.to_string(), format!("{copy}/notes.md")] {
            let project = Sandbox::new("authored-copy", "core");
            std::fs::remove_file(project.path(copy)).expect("the reading copy");
            project.write(&authored, prose);
            project.stage();
            let before = working_files(&project);
            let out = run(&project, &["check"], 1);
            assert!(
                out.contains(&format!("{copy} is not a generated reading copy")),
                "{out}"
            );
            for args in [&["generate"][..], &["check", "--fix"]] {
                let (out, err, code) = project.run(args);
                assert_ne!(code, 0, "{args:?}\n{out}{err}");
                assert!(format!("{out}{err}").contains(copy), "{out}{err}");
                assert_eq!(working_files(&project), before, "{args:?}");
            }

            std::fs::rename(project.path(copy), project.path("aside")).expect("moved aside");
            project.stage();
            run(&project, &["generate"], 0);
            project.stage();
            run(&project, &["check"], 0);
            let written = std::fs::read_to_string(project.path(copy)).expect("the reading copy");
            assert!(!written.contains("Written by hand."), "{written}");
        }
    }
}

/// An existing original can fail to decode. Treating that as a missing
/// reading copy would silently replace the author's only text.
#[test]
fn generation_preserves_an_undecodable_original() {
    let project = Sandbox::new("undecodable-copy", "core");
    let path = project.path("docs/principles.md");
    let original = b"# R\xe8gles\n";
    std::fs::write(&path, original).unwrap();
    project.stage();
    for args in [
        &["generate"][..],
        &["check", "--fix"],
        &["generate", "--staged"],
    ] {
        let (out, err, code) = project.run(args);
        assert_ne!(code, 0, "{args:?}\n{out}{err}");
        assert!(
            format!("{out}{err}").contains("docs/principles.md"),
            "{out}{err}"
        );
        assert_eq!(std::fs::read(&path).unwrap(), original);
        let staged = project
            .git_command(&["show", ":docs/principles.md"])
            .output()
            .unwrap();
        assert_eq!(staged.stdout, original);
    }
}

/// The claim: a reading copy defines nothing. A declaration added to one is out of date, resolves
/// no citation, and goes when the copy is generated again.
#[test]
fn a_reading_copy_defines_nothing() {
    let project = Sandbox::new("edited-copy", "core");
    let copy = "docs/principles.md";
    let current = std::fs::read_to_string(project.path(copy)).expect("the reading copy");
    project.write(
        copy,
        &format!("{current}\n### Forged `principle:only-in-the-copy`\n\nIt.\n"),
    );
    project.write("notes.md", "See `principle@only-in-the-copy`.\n");
    let out = run(&project, &["check"], 1);
    assert!(out.contains("the generated file is out of date"), "{out}");
    assert!(
        reported(&out, "notes.md:1", &["`principle@only-in-the-copy`"]),
        "{out}"
    );
    run(&project, &["show", "principle@only-in-the-copy"], 1);
    run(&project, &["generate"], 0);
    assert_eq!(
        std::fs::read_to_string(project.path(copy)).expect("the reading copy"),
        current
    );
}

/// The claim: a project cannot declare a register named after an embedded kind, and the finding
/// names it, while a declared heading register holding the same identifier as a declaration is the
/// negative control that passes.
#[test]
fn the_embedded_kinds_are_reserved_against_declarations() {
    let manifest = std::fs::read_to_string(source("core").join("knowledge-architect.toml"))
        .expect("the core manifest");
    let declare = |kind: &str| {
        format!(
            "{manifest}\n[locations.notes]\ndescription = \"Test notes records\"\n\
             path = \"notes\"\nregisters = [\"{kind}\"]\n\n\
             [registers.{kind}]\nscope = \"opt-in\"\nshape = \"heading\"\ndir = \"notes\"\n\
             level = 3\n"
        )
    };
    for kind in ["principle", "assumption"] {
        let project = Sandbox::new("reserved-kind", "core");
        project.write("knowledge-architect.toml", &declare(kind));
        let out = run(&project, &["check"], 1);
        assert!(
            reported(
                &out,
                "knowledge-architect.toml",
                &[&format!("`{kind}`"), "reserved"]
            ),
            "{out}"
        );
    }

    let control = sandbox(
        "unreserved-kind",
        "# Premises\n\n## A topic `subject:a-topic`\n\n\
         ### A premise `assumption:shared-premise`\n\nIt.\n",
        &[
            ("knowledge-architect.toml", &declare("note")),
            (
                "notes/notes.md",
                "# Notes\n\n### A shared slug `##shared-premise`\n\nIt.\n",
            ),
        ],
    );
    run(&control, &["generate"], 0);
    run(&control, &["check"], 0);
}

/// The claim: the goals home cites no principle and no assumption, though both resolve.
#[test]
fn a_goal_cites_no_declaration() {
    let goals = "# Goals — core-mock\n\n### A goal `##a-goal-here`\n\n\
                 It is read beside `register@goal`.\n\n\
                 It rests on `assumption@a-premise`.\n\nIt follows `principle@a-rule`.\n";
    let project = sandbox(
        "goal-citations",
        "# Premises\n\n## A topic `subject:a-topic`\n\n\
         ### A premise `assumption:a-premise`\n\nIt.\n\n### A rule `principle:a-rule`\n\nIt.\n",
        &[("docs/goals.md", goals)],
    );
    run(&project, &["generate"], 0);
    let out = run(&project, &["check"], 1);
    for span in ["`assumption@a-premise`", "`principle@a-rule`"] {
        let site = format!("docs/goals.md:{}", line_in(goals, span));
        assert!(
            reported(&out, &site, &[span, "cited in the goals home"]),
            "{out}"
        );
    }
    assert!(out.contains("FAILED: 2 findings above"), "{out}");
}

/// The claim: subjects of design, of grounding and of a register the project declares, principles
/// and assumptions each stand on either side of a reliance. At each target the lookup names the innermost passage
/// making the claim and gives the line of each bullet exactly once.
#[test]
fn every_ordered_pair_of_kinds_may_rely() {
    let targets = [
        "design@core-mock@design-base",
        "grounding@core-mock@grounding-base",
        "methods@core-mock@methods-base",
        "principle@principle-base",
        "assumption@assumption-base",
    ];
    let reliances: String = targets
        .iter()
        .map(|target| format!("- `relies-on` `{target}`\n"))
        .collect();
    let design = format!(
        "# Premises\n\n## Design base `subject:design-base`\n\n\
         ### Principle base `principle:principle-base`\n\nIt.\n\n\
         ### Assumption base `assumption:assumption-base`\n\nIt.\n\n\
         ## Design source `subject:design-source`\n\n{reliances}\n\
         ### Principle source `principle:principle-source`\n\n{reliances}\n\
         ### Assumption source `assumption:assumption-source`\n\n{reliances}"
    );
    let grounding = format!(
        "# Runs\n\n## Grounding base `subject:grounding-base`\n\n### During calibration `tag:applicability`\n\nIt.\n\n\
         ## Grounding source `subject:grounding-source`\n\n### Seen\n\n{reliances}"
    );
    let methods = format!(
        "# Methods\n\n## Methods base `subject:methods-base`\n\n### Meaning\n\nIt.\n\n\
         ## Methods source `subject:methods-source`\n\n### Meaning\n\n{reliances}"
    );
    let project = sandbox(
        "reliance-pairs",
        &design,
        &[
            (
                "docs/grounding/README.md",
                "# Grounding\n\n- `grounding-area@core-mock@runs`\n",
            ),
            ("docs/grounding/runs.md", &grounding),
            (
                "docs/methods/README.md",
                "# Methods\n\n- `methods-area@core-mock@all`\n",
            ),
            ("docs/methods/all.md", &methods),
        ],
    );
    let methods_table = "[registers.methods]\nscope = \"opt-in\"\nshape = \"subject\"\n\
                         components = [\"core-mock\"]\n\n";
    declare(&project, methods_table);
    run(&project, &["generate"], 0);
    run(&project, &["check"], 0);
    for source in ["principle@principle-source", "assumption@assumption-source"] {
        let reading = run(&project, &["show", source], 0);
        let (_, details) = reading
            .split_once("Direct grounding premises")
            .expect("direct context");
        assert!(
            details.contains("Applicability — During calibration"),
            "{details}"
        );
        assert!(
            details.contains(&format!("Used by `{source}`\n")),
            "{details}"
        );
        assert!(!details.contains("Used by `design@"), "{details}");
    }
    for target in targets {
        let out = run(&project, &["show", target], 0);
        let bullet = format!("- `relies-on` `{target}`");
        let mut sites = 0;
        for (file, text) in [
            (PREMISES, &design),
            ("docs/grounding/runs.md", &grounding),
            ("docs/methods/all.md", &methods),
        ] {
            for (index, _) in text.lines().enumerate().filter(|(_, l)| *l == bullet) {
                let site = format!("{file}:{}", index + 1);
                assert!(
                    out.lines().filter(|l| l.trim() == site).count() == 1,
                    "{target} at {site}\n{out}"
                );
                sites += 1;
            }
        }
        assert_eq!(sites, 5, "{target}");
        let (_, uses) = out
            .split_once("**Declared applications**")
            .unwrap_or_else(|| panic!("no application of {target}\n{out}"));
        for source in [
            "- Design source `design@core-mock@design-source`\n",
            "- Grounding source `grounding@core-mock@grounding-source`\n",
            "- Methods source `methods@core-mock@methods-source`\n",
            "- Principle source `principle@principle-source` in Design source",
            "- Assumption source `assumption@assumption-source` in Design source",
        ] {
            assert_eq!(uses.matches(source).count(), 1, "{source}\n{out}");
        }
        assert!(!out.contains("referenced by nothing"), "{out}");
    }
}

/// The claim: a project that keeps its readings of a specification in a register of its own can
/// find what depends on one before changing it, and see from the inventory which need care. A
/// reading that goes away is missed where it was used.
#[test]
fn a_projects_own_readings_carry_warnings_and_support_designs() {
    let area = "# Premises\n\n\
        ## Ask for X `subject:ask-for-x`\n\n### The answer has a width\n\n\
        - `relies-on` `reading@rules@x-is-open`\n  We rely on the question staying open.\n\n\
        ## Another bound `subject:another-bound`\n\n### By analogy\n\n\
        Compare `reading@rules@x-is-open`.\n";
    let costs = "# Costs\n\n\
        ## What bounds X `subject:x-is-open`\n\n\
        ### Undecided. Code must not depend on either reading\n\nIt.\n\n\
        #### A rule that names the resources would settle it `tag:warning`\n\nIt.\n\n\
        ## A cost of zero `subject:zero-cost`\n\n### Chosen among two readings\n\nIt.\n";
    let file = "docs/rules/readings/costs.md";
    let project = sandbox(
        "own-readings",
        area,
        &[
            (
                "docs/rules/readings/README.md",
                "# Readings\n\nHow we read the rules.\n\n- `reading-area@rules@costs`\n",
            ),
            (file, costs),
            (
                "docs/rules/cases/one-case.md",
                "# One case\n\n## Text\n\nIt.\n",
            ),
        ],
    );
    declare(
        &project,
        "[locations.rules]\npath = \"docs/rules\"\ndescription = \"How we read the rules\"\n\
         registers = [\"reading\", \"case\"]\n\n\
         [registers.reading]\nscope = \"opt-in\"\nshape = \"subject\"\ndir = \"readings\"\n\n\
         [registers.case]\nscope = \"opt-in\"\nshape = \"file\"\ndir = \"cases\"\n\
         sections = [\"Text\"]\n\n",
    );
    run(&project, &["generate"], 0);
    run(&project, &["check"], 0);

    let inventory = run(&project, &["show", "register@rules@reading"], 0);
    let warning = "A rule that names the resources would settle it `tag:warning`";
    for expected in [
        "Undecided. Code must not depend on either reading",
        warning,
        "Chosen among two readings",
    ] {
        assert!(inventory.contains(expected), "{expected}\n{inventory}");
    }

    let reading = run(&project, &["show", "reading@rules@x-is-open"], 0);
    let (_, uses) = reading
        .split_once("**Declared applications**")
        .expect("the dependent design");
    let (uses, others) = uses.split_once("Other references").expect("the comparison");
    assert!(uses.contains("`design@core-mock@ask-for-x`"), "{uses}");
    assert!(
        uses.contains("We rely on the question staying open."),
        "{uses}"
    );
    assert_eq!(
        others.trim(),
        format!("{PREMISES}:{}", line_in(area, "Compare"))
    );
    let design = run(&project, &["show", "design@core-mock@ask-for-x"], 0);
    assert!(!design.contains("could not be read"), "{design}");

    for scope in ["register@rules@reading", "reading-area@rules@costs"] {
        let listed = run(&project, &["show", scope, "--tag", "warning"], 0);
        assert!(listed.contains(": 1, in 1 of 2 subjects"), "{listed}");
        assert!(listed.contains("`reading@rules@x-is-open`"), "{listed}");
        assert!(listed.contains(warning), "{listed}");
    }
    // The first can never hold the tag, so an empty answer would mislead.
    for (scope, tag) in [
        ("register@rules@reading", "implementation-gap"),
        ("register@rules@case", "warning"),
    ] {
        run(&project, &["show", scope, "--tag", tag], 2);
    }

    // An entry of a file register has no declared uses to follow.
    project.write(
        PREMISES,
        &area.replace(
            "reading@rules@x-is-open`\n  We",
            "case@rules@one-case`\n  We",
        ),
    );
    let out = run(&project, &["check"], 1);
    let claim = format!("{PREMISES}:{}", line_in(area, "relies-on"));
    assert!(invalid(&out, &claim, "rely on a subject"), "{out}");
    project.write(PREMISES, area);

    project.write(
        file,
        &costs.replace("`tag:warning`", "`tag:implementation-gap`"),
    );
    let out = run(&project, &["check"], 1);
    let heading = format!("{file}:{}", line_in(costs, "tag:warning"));
    assert!(
        invalid(&out, &heading, "Mark the gap in the design subject"),
        "{out}"
    );

    project.write(file, &costs.replace("x-is-open", "x-is-bounded"));
    let out = run(&project, &["check"], 1);
    assert!(
        reported(
            &out,
            &claim,
            &["`reading@rules@x-is-open`", "is referenced"]
        ),
        "{out}"
    );
    let design = run(&project, &["show", "design@core-mock@ask-for-x"], 0);
    let (_, missing) = design
        .split_once("Direct premises that could not be read")
        .expect("the lost premise");
    assert!(missing.contains("`reading@rules@x-is-open`"), "{design}");
    assert!(!design.contains("Implementation gaps"), "{design}");
}

/// A related example beside a dependency remains a separate way back
/// to the argument. An invalid neighbouring map must not hide either site.
#[test]
fn reverse_lookup_distinguishes_uses_in_the_same_subject() {
    let area = "# Premises\n\n\
        ## Lifetime `subject:backup-lifetime`\n\n### Duration\n\nOne week.\n\n\
        ## Restore `subject:restore-snapshot`\n\n### Recovery window\n\n\
        Compare `design@core-mock@backup-lifetime`.\n\n\
        - `relies-on` `design@core-mock@backup-lifetime`\n\
        \x20\x20We promise a month.\n\x20\x20A week falls short.\n\
        See `principle@restore-promptly`.\n\
        ### Restore promptly `principle:restore-promptly`\n\
        Start immediately.\n";
    let project = sandbox("reverse-lookup", area, &[]);
    let example = format!("{PREMISES}:{}", line_in(area, "Compare"));
    let claim = format!("{PREMISES}:{}", line_in(area, "relies-on"));
    let lookup = ["show", "design@core-mock@backup-lifetime"];
    let result = run(&project, &lookup, 0);
    let (uses, others) = result
        .split_once("Other references")
        .unwrap_or_else(|| panic!("{result}"));
    assert!(
        uses.contains("Restore `design@core-mock@restore-snapshot`"),
        "{result}"
    );
    assert!(
        uses.contains(&format!(
            "{claim}\n  We promise a month.\n  A week falls short."
        )),
        "{result}"
    );
    assert_eq!(others.trim(), example);
    assert!(!uses.contains(&example), "{result}");

    project.write(
        "part/docs/design/README.md",
        "# Part\n- `design-area@part@missing`\n",
    );
    project.stage();
    let result = run(&project, &lookup, 0);
    assert!(
        result.contains("Cannot distinguish declared applications"),
        "{result}"
    );
    assert!(
        result.contains(&claim) && result.contains(&example),
        "{result}"
    );

    // A broken collection still prevents reading a declaration by name.
    // Keep the failure explicit and the incoming sites available.
    let (_, error, code) = project.run(&["show", "principle@restore-promptly"]);
    assert_eq!(code, 2, "{error}");
    assert!(error.contains("Repair design under part"), "{error}");
    let citation = format!("{PREMISES}:{}", line_in(area, "See"));
    assert!(error.contains(&citation), "{error}");
}

/// The claim: a reliance names one permitted premise, once per passage, inside a passage that can
/// rely, and never itself. Each mistake is a finding at its bullet, and the same premise named by
/// the subject and by a declaration inside it is two claims rather than a repetition.
#[test]
fn a_reliance_keeps_every_requirement() {
    let area = "# Premises\n\n\
        - `relies-on` `principle@a-rule` \n\n\
        ## A topic `subject:a-topic`\n\n\
        - `relies-on` `goal@a-goal-here`\n\
        - `relies-on` `design@core-mock@a-topic`\n\
        - `relies-on` `design@core-mock@one-decision`\n\
        - `relies-on`  `design@core-mock@one-decision`\n\
        - relies-on `assumption@a-premise`\n\
        - `relies-on` `assumption@a-premise` with its reason\n\n\
        ### A rule `principle:a-rule`\n\n\
        - `relies-on` `principle@a-rule`\n\n\
        ### A premise `assumption:a-premise`\n\n\
        - `relies-on` `design@core-mock@one-decision`\n  It decides.\n\
        - `relies-on` `principle@a-rule`\n\
        - `relies-on` `principle@a-rule`\n";
    let project = sandbox("reliance-broken", area, &[]);
    let out = run(&project, &["check"], 1);
    let expected = [
        (3, "only inside a subject"),
        (7, "rely on a subject, a principle or an assumption"),
        (8, "reliance on itself"),
        (10, "one complete citation in backticks"),
        (11, "one complete citation in backticks"),
        (12, "one complete citation in backticks"),
        (16, "reliance on itself"),
        (23, "combine the reasons"),
    ];
    for (line, reason) in expected {
        let site = format!("{PREMISES}:{line}");
        assert!(invalid(&out, &site, reason), "{site} {reason}\n{out}");
    }
    assert!(
        out.contains(&format!("FAILED: {} findings above", expected.len())),
        "{out}"
    );

    let unknown = sandbox(
        "reliance-unknown",
        "# Premises\n\n## A topic `subject:a-topic`\n\n\
         - `relies-on` `assumption@no-such-premise`\n\n### Why\n\nIt.\n",
        &[],
    );
    let out = run(&unknown, &["check"], 1);
    assert!(
        reported(
            &out,
            &format!("{PREMISES}:5"),
            &["`assumption@no-such-premise`"]
        ),
        "{out}"
    );
}

/// The issue that takes over the assumption's citation of the rejected entry.
const CITING_ISSUE: &str = "---\nkind: observation\n---\n# An issue citing the lost design\n\n\
## Summary\n\nIt names `rejected@core-mock@other-way`.\n\n## Details\n\n### What\n\nIt.\n\n\
### Why it matters\n\nIt.\n\n### What would close it\n\nIt.\n";

/// The claim: a `rejected` entry that an embedded assumption alone cites is no orphan; once the
/// citation moves into an issue, it is.
#[test]
fn a_rejected_entry_an_assumption_alone_cites_is_no_orphan() {
    let choices = "# Choices\n\n## One decision `subject:one-decision`\n\n### Why\n\nIt.\n";
    let area = |body: &str| {
        format!(
            "# Premises\n\n## A topic `subject:a-topic`\n\n\
             ### A premise `assumption:a-premise`\n\n{body}\n"
        )
    };
    let project = sandbox(
        "rejected-cited-by-an-assumption",
        &area("It holds, so `rejected@core-mock@other-way` lost."),
        &[("docs/design/choices.md", choices)],
    );
    project.open_migration_window();
    project.write(
        "docs/rejected.md",
        "# Rejected designs\n\n### Deciding the other way `##other-way`\n\n`live`. It lost.\n",
    );
    project.stage();
    run(&project, &["generate"], 0);
    run(&project, &["check"], 0);

    project.write(PREMISES, &area("It holds."));
    project.write("docs/open-issues/an-issue-citing.md", CITING_ISSUE);
    run(&project, &["generate"], 0);
    project.stage();
    let out = run(&project, &["check"], 1);
    assert!(
        out.contains("the `rejected` entry `other-way` of `core-mock` is cited by no"),
        "{out}"
    );
}

/// The claim: `init` supplies current reading copies; a second `init` refuses at the existing
/// manifest and changes no byte; and prose already at a copy's path is kept, by the later
/// generation too. The reserved word is refused as a project name.
#[test]
fn init_supplies_the_reading_copies_and_keeps_what_exists() {
    let scratch = tempfile::TempDir::with_prefix("klarch-assumption-init-").expect("scratch");
    let dir = scratch.path().join("demo");
    let dir_arg = dir.to_string_lossy().into_owned();
    let (out, err, code) = run_in(scratch.path(), &["init", &dir_arg, "--name", "demo"]);
    assert_eq!(code, 0, "{out}{err}");
    assert!(!dir.join("docs/rejected.md").exists());
    assert!(!dir.join("docs/tripwires.md").exists());
    for kind in ["principles", "assumptions"] {
        let copy = std::fs::read_to_string(dir.join(format!("docs/{kind}.md"))).expect("the copy");
        assert!(copy.contains(&format!("No {kind} declared.")), "{copy}");
    }
    let (out, err, code) = run_in(&dir, &["check"]);
    assert_eq!(code, 0, "{out}{err}");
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
    let (out, err, code) = run_in(
        scratch.path(),
        &["init", &kept_arg, "--name", "kept", "--vcs", "none"],
    );
    assert_eq!(code, 2, "{out}{err}");
    assert!(!kept.join("knowledge-architect.toml").exists());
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
    assert!(!reserved.exists(), "{out}{err}");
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
    let file = core_with_a_part("grouped-goals", &[("docs/goals.md", goals)]);
    let directory = core_with_a_part(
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

/// A parent without the flag can still supply a design subject that lacks an internal
/// heading, which its own check would refuse. Each subsequent tree owns its own migration flag, including the parent of the closing commit.
#[test]
fn record_compatibility_belongs_to_the_selected_tree() {
    use support::fixtures::commit_all;
    let project = Sandbox::with_old_records("migration");
    let manifest = "knowledge-architect.toml";
    let choices = "docs/design/choices.md";
    let old = std::fs::read_to_string(project.path(manifest)).unwrap();
    let strict = old.replace("legacy-records = true\n", "");
    std::fs::remove_file(project.path("docs/open-issues/an-old-issue.md")).unwrap();
    let check = |args: &[&str], expected: i32| {
        let (out, err, code) = project.run(args);
        assert_eq!(code, expected, "{args:?}\n{out}{err}");
        out
    };
    project.write(manifest, &strict);
    project.write(
        choices,
        "# Choices\n\n## Old `subject:old-decision`\n\nOriginal.\n",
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
        choices,
        "# Choices\n\n## New `subject:new-decision`\n\nSee `rejected@core-mock@other-way`.\n",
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
    // The slug is a problem of the model, so the heading of the subject is not judged yet.
    assert!(!out.contains("internal heading"), "{out}");

    project.write(
        choices,
        "# Choices\n\n## New `subject:new-decision`\n\n### Why\n\nDecision.\n",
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
    let project = Sandbox::with_old_records("legacy-location");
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
    let project = Sandbox::with_old_records("migration-instructions");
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

/// An old listing holds a row per plan, and its ids are plain words. Neither the working tree
/// nor the staged one reads the listing in the migration window, so neither reports them.
#[test]
fn a_former_listing_with_rows_passes_in_both_trees_in_the_migration_window() {
    let project = Sandbox::new("former-listing-rows", "dirhome");
    project.open_migration_window();
    project.write(
        "docs/plans/index.md",
        "**Generated — do not edit.** `klarch index`\n\n1 entry\n\n\
         | Entry | Title |\n| --- | --- |\n| a-milestone | A milestone |\n",
    );
    project.stage();
    for args in [&["check"][..], &["check", "--staged"]] {
        let (out, err, code) = project.run(args);
        assert_eq!(code, 0, "{args:?}\n{out}{err}");
    }
}

/// A register that declares `sections` has each of them checked in every entry.
#[test]
fn an_entry_missing_a_section_its_register_declares_is_reported() {
    let project = Sandbox::new("missing-declared-section", "minimal");
    let entry = "notes/readings/one-concern/a-reading-the-mock-records.md";
    let text = std::fs::read_to_string(project.path(entry)).expect("the reading");
    assert!(text.contains("\n## Consequences\n"), "{text}");
    project.write(
        entry,
        &text.replace("\n## Consequences\n", "\n## Something else\n"),
    );
    project.stage();
    let (out, err, code) = project.run(&["check"]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(
        out.contains(entry) && out.contains("no level-two section `Consequences`"),
        "{out}"
    );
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
    let project = Sandbox::with_old_records("migration-staged");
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
    let project = Sandbox::with_old_records("migration-location");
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
    let project = Sandbox::with_old_records("migration-references");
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

/// The claim: a project still on the layout of version 0.12.0 finds the same work once it opens the
/// migration window, whether or not a definition is still installed. Mutation checked: the window's
/// policy in `Anchors::of` of `path@model@src/entity.rs` asked of `manifest.handbook()` too; caught.
#[test]
fn migration_lists_instruction_references_before_the_handbook_is_adopted() {
    let project = Sandbox::with_old_records("migration-before-adoption");
    to_the_old_layout(&project);
    project.write(
        ".claude/skills/knowledge-architect-plan/SKILL.md",
        "---\nname: knowledge-architect-plan\ndescription: Plan\n---\n\n# Plan\n",
    );
    project.write(
        "notes.md",
        "# Notes\n\n`skill@knowledge-architect-plan` and `skill@former-skill`.\n",
    );
    project.stage();
    let out = migration(&project, &[]);
    for target in ["skill@knowledge-architect-plan", "skill@former-skill"] {
        assert!(out.contains(target), "{target}\n{out}");
    }
}

/// The claim: a project that deletes the old CLAUDE.md before it adopts the handbook is told to
/// adopt, and never to write that file again. Mutation checked: `CLAUDE.md` added to
/// `COMPONENT_DOCUMENTS` of `path@model@src/manifest.rs`; caught.
#[test]
fn removing_claude_md_first_still_leads_to_the_handbook() {
    let project = Sandbox::new("claude-md-first", "core");
    to_the_old_layout(&project);
    let (out, err, code) = project.run(&["check"]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(out.contains("setup --handbook"), "{out}");
    assert!(!out.contains("CLAUDE.md  "), "{out}");
}

/// Take the handbook away from `project`, which then serves Claude as version 0.12.0 did.
fn to_the_old_layout(project: &Sandbox) {
    let manifest = std::fs::read_to_string(project.path("knowledge-architect.toml"))
        .expect("the manifest")
        .replace("handbook = \"v1\"\n", "")
        .replace("harness = []", "harness = [\"claude\"]");
    std::fs::remove_dir_all(project.path(".knowledge-architect")).expect("the handbook removed");
    std::fs::remove_file(project.path("AGENTS.md")).expect("the entry removed");
    project.write("knowledge-architect.toml", &manifest);
    project.write(
        ".gitignore",
        "/.knowledge-architect/worktrees/\nCLAUDE.local.md\n",
    );
    project.stage();
}

/// The claim: an issue in the legacy Summary and Details shape is reported, and an issue in the
/// current shape beside it is not.
#[test]
fn migration_reports_a_legacy_issue_and_not_a_new_one() {
    let project = Sandbox::with_old_records("migration-issues");
    project.write(
        "docs/open-issues/a-new-entry.md",
        "---\nkind: task\n---\n# A new entry\n\nIt is current.\n",
    );
    project.stage();
    let out = migration(&project, &[]);
    assert!(out.contains("an-old-issue"), "{out}");
    assert!(!out.contains("a-new-entry"), "{out}");
}

/// An unreadable source can hide references. Preserve the rest of the report.
#[test]
fn migration_reports_incomplete_scans() {
    let project = Sandbox::with_old_records("migration-gap");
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
    let project = Sandbox::with_old_records("migration-callers");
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
    let project = Sandbox::with_old_records("retire-listings");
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
    let project = Sandbox::with_old_records("register-status");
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
fn the_last_subject_can_take_the_location_itself_with_it() {
    let project = support::fixtures::game_sandbox("empty-location");
    std::fs::remove_dir_all(project.path("game-design")).unwrap();
    project.stage();
    for args in [
        &["check"][..],
        &["check", "--staged"],
        &["anchors"],
        &["show", "register@gdd@game-design"],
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

/// The claim: the maps set the reading order at every level, an intermediate area introduces its
/// children, and the principles are collected in that order rather than by name.
#[test]
fn nested_areas_are_read_in_the_order_of_their_maps() {
    let project = Sandbox::seeded(
        "nested-areas",
        "core",
        &[
            (
                "docs/design/README.md",
                "# Design\n\nStart with storage.\n\n\
                 - `design-area@core-mock@storage` — start here\n\
                 - `design-area@core-mock@choices`\n",
            ),
            (
                "docs/design/storage/README.md",
                "# Storage\n\nWhat must survive a crash.\n\n\
                 - `design-area@core-mock@storage/writes`\n\
                 - `design-area@core-mock@storage/reads`\n",
            ),
            (
                "docs/design/storage/reads.md",
                "# Reads\n\n## Stale reads `subject:stale-reads`\n\n\
                 ### Say how old `principle:say-how-old`\n\nIt.\n",
            ),
            (
                "docs/design/storage/writes.md",
                "# Writes\n\n## Torn writes `subject:torn-writes`\n\n\
                 ### Write twice `principle:write-twice`\n\nIt.\n\n\
                 ### Power loss `tag:warning`\n\nIt.\n",
            ),
        ],
    );
    run(&project, &["generate"], 0);
    run(&project, &["check"], 0);
    let in_order = |out: &str, expected: &[&str]| {
        let at: Vec<_> = expected
            .iter()
            .map(|e| out.find(e).unwrap_or_else(|| panic!("{e} missing\n{out}")))
            .collect();
        assert!(at.is_sorted(), "{expected:?} at {at:?}\n{out}");
    };
    in_order(
        &run(&project, &["show", "register@core-mock@design"], 0),
        &[
            "Start with storage.",
            "`design-area@core-mock@storage`",
            "`design-area@core-mock@storage/writes`",
            "`design@core-mock@torn-writes`",
            "Power loss `tag:warning`",
            "`design-area@core-mock@storage/reads`",
            "`design@core-mock@stale-reads`",
            "`design-area@core-mock@choices`",
        ],
    );
    in_order(
        &run(&project, &["show", "principles"], 0),
        &[
            "## `design-area@core-mock@storage/writes`",
            "`principle@write-twice`",
            "## `design-area@core-mock@storage/reads`",
            "`principle@say-how-old`",
        ],
    );
}

/// The claim: a map lists each immediate child once, in a bullet that starts with its reference.
/// A link or a mention in prose lists nothing, and a directory of areas owes a map of its own.
#[test]
fn a_design_map_lists_each_child_once() {
    let map = MAP.0;
    let row = "- `design-area@core-mock@choices`";
    for (text, site, reason) in [
        (
            "# Map\n\n- [Choices](choices.md)\n".to_string(),
            1,
            "starting with `design-area@core-mock@choices`",
        ),
        (
            format!("# Map\n\n- Read `design-area@core-mock@choices`.\n\n```\n{row}\n```\n"),
            1,
            "starting with `design-area@core-mock@choices`",
        ),
        (format!("# Map\n\n{row}\n{row}\n"), 4, "choices only once"),
        (
            format!("# Map\n\n{row}\n- `design-area@core-mock@elsewhere`\n"),
            4,
            "elsewhere is not an immediate child",
        ),
    ] {
        let project = Sandbox::seeded("design-map", "core", &[(map, &text)]);
        let out = run(&project, &["check"], 1);
        assert!(
            invalid(&out, &format!("{map}:{site}"), reason),
            "{text}\n{out}"
        );
        assert!(out.contains("FAILED: 1 finding above"), "{text}\n{out}");
    }
    let mention = format!("# Map\n\n{row} — see also `design-area@core-mock@choices`.\n");
    let project = Sandbox::seeded("design-mention", "core", &[(map, &mention)]);
    run(&project, &["check"], 0);

    project.write(
        map,
        &format!("{mention}- `design-area@core-mock@storage`\n"),
    );
    project.write(
        "docs/design/storage/writes.md",
        "# Writes\n\n## Torn writes `subject:torn-writes`\n\n### Why\n\nIt.\n",
    );
    let out = run(&project, &["check"], 1);
    assert!(
        invalid(
            &out,
            "docs/design/storage/README.md:1",
            "introduce this area"
        ),
        "{out}"
    );
}

/// The claim: one marked limitation inside a principle reaches a reader who selects by tag, opens
/// the principle, reads its generated copy, or opens or is assigned an argument relying on it. A
/// subject that only relies on it stays out of the inventory.
#[test]
fn an_implementation_gap_reaches_each_reader_of_its_principle() {
    let area = "# Premises\n\nShared premise.\n\n\
                ## Refuse bad input `subject:refuse-input`\n\n\
                ### Check first `principle:check-first`\n\nIt.\n\n\
                #### The old reader still accepts it `tag:implementation-gap`\n\nUse the new one.\n\n\
                ### Beside the rule `tag:implementation-gap`\n\nIt.\n\n\
                ## A new reader `subject:new-reader`\n\n### Why\n\nIt.\n\n\
                - `relies-on` `principle@check-first`\n";
    let project = sandbox("implementation-gap", area, &[]);
    run(&project, &["generate"], 0);
    run(&project, &["check"], 0);
    let inside = "The old reader still accepts it";
    let carried = format!("Implementation gap — {inside}");

    let every = ["show", "register@*@design", "--tag", "implementation-gap"];
    let outline = run(&project, &every, 0);
    for expected in [
        "`design@core-mock@refuse-input`",
        "Check first `principle:check-first`",
        inside,
        "Beside the rule",
        ": 2, in 1 of",
    ] {
        assert!(outline.contains(expected), "{expected}\n{outline}");
    }
    assert!(!outline.contains("new-reader") && !outline.contains("Use the new one."));

    let nested = "design-area@core-mock@premises";
    let bodies = run(
        &project,
        &["show", nested, "--tag", "implementation-gap", "--bodies"],
        0,
    );
    for once in ["Use the new one.", "Shared premise."] {
        assert_eq!(bodies.matches(once).count(), 1, "{once}\n{bodies}");
    }

    let alone = run(&project, &["show", "principle@check-first"], 0);
    let copy = std::fs::read_to_string(project.path("docs/principles.md")).unwrap();
    for reading in [&alone, &copy] {
        assert!(reading.contains(inside), "{reading}");
        assert!(!reading.contains("Beside the rule"), "{reading}");
    }

    for args in [
        &["show", "design@core-mock@new-reader"][..],
        &["show", nested],
        &["partition", "design", "--bodies"],
    ] {
        let reading = run(&project, args, 0);
        assert_eq!(reading.matches(&carried).count(), 1, "{args:?}\n{reading}");
        assert!(
            reading.contains("Used by `design@core-mock@new-reader`"),
            "{reading}"
        );
        assert!(
            !reading.contains("Implementation gap — Beside"),
            "{reading}"
        );
    }

    // An empty selection is a negative answer. An unsupported or unreadable one is refused.
    run(&project, &["show", nested, "--tag", "warning"], 1);
    for reference in [
        "register@core-mock@issue",
        "design@core-mock@new-reader",
        "principles",
    ] {
        run(&project, &["show", reference, "--tag", "warning"], 2);
    }
    project.write(
        PREMISES,
        &area.replace("gap`\n\nIt.", "gap` `tag:warning`\n\nIt."),
    );
    run(&project, &every, 2);
}

/// The claim: inside a design area each heading that reads as a declaration and is none is a
/// finding at its line. The markers of the earlier layout are among them, and a heading shown in a
/// fence is not.
#[test]
fn a_design_area_reports_each_unreadable_heading() {
    let cases = [
        ("## No marker", "end this heading with a subject identifier"),
        (
            "## A group `group:some-group`",
            "end this heading with a subject identifier",
        ),
        (
            "## One word `subject:word`",
            "end this heading with a subject identifier",
        ),
        (
            "### A short premise `assumption:word`",
            "invalid assumption identifier word",
        ),
        (
            "#### Too deep `principle:too-deep`",
            "misplaced marker principle:too-deep",
        ),
        ("### Odd `tag:unusual`", "unknown design tag unusual"),
        (
            "### Twice `tag:warning` `tag:warning`",
            "repeated marker tag:warning",
        ),
        (
            "### Both `principle:both-ways` `tag:implementation-gap`",
            "principle:both-ways and tag:implementation-gap on one heading",
        ),
    ];
    let mut area = "# Premises\n\n### Too early\n\n".to_string();
    for (index, (heading, _)) in cases.iter().enumerate() {
        area.push_str(&format!(
            "## Topic {index} `subject:topic-{index}`\n\n### Why\n\nIt.\n\n{heading}\n\nIt.\n\n"
        ));
    }
    area.push_str(
        "## Old layout `subject:old-layout`\n\n### An old entry `##old-entry`\n\nIt.\n\n\
         ```\n## Shown only\n```\n",
    );
    let project = sandbox("design-headings", &area, &[]);
    let out = run(&project, &["check"], 1);
    let at = |needle: &str| format!("{PREMISES}:{}", line_in(&area, needle));
    assert!(
        invalid(&out, &at("### Too early"), "inside a subject"),
        "{out}"
    );
    for (heading, reason) in cases {
        assert!(invalid(&out, &at(heading), reason), "{heading}\n{out}");
    }
    assert!(
        reported(
            &out,
            &at("### An old entry"),
            &["`##old-entry`", "defines nothing"]
        ),
        "{out}"
    );
    assert!(
        out.contains(&format!("FAILED: {} findings above", cases.len() + 2)),
        "{out}"
    );
}

/// A project works through a large record and some subjects have no internal heading yet. `check`
/// fails and says so, and everything else keeps working: a broken citation is found in the same
/// run, the subject opens, principles are listed and the generated files are written.
#[test]
fn a_subject_without_an_internal_heading_hides_nothing_else() {
    let project = Sandbox::new("bare-subject", "core");
    project.write(
        "docs/design/choices.md",
        "# Choices\n\n## One decision `subject:one-decision`\n\nThe whole reason.\n",
    );
    project.stage();
    run(&project, &["generate"], 0);
    project.stage();
    let bare = "docs/design/choices.md:3  this design subject has no internal heading";
    for args in [&["check"][..], &["check", "--staged"]] {
        let out = run(&project, args, 1);
        assert!(
            out.contains(bare) && out.contains("FAILED: 1 finding above"),
            "{out}"
        );
    }
    project.write("notes.md", "See `design@core-mock@no-such-decision`.\n");
    project.stage();
    let out = run(&project, &["check"], 1);
    assert!(out.contains(bare) && out.contains("notes.md:1"), "{out}");
    assert!(out.contains("FAILED: 2 findings above"), "{out}");
    let out = run(&project, &["show", "design@core-mock@one-decision"], 0);
    assert!(out.contains("The whole reason."), "{out}");
    run(&project, &["show", "principles"], 0);
    run(&project, &["generate"], 0);
}

/// `legacy-records` quiets the finding for design alone. Grounding and a custom register that chose
/// the subject shape owe their headings from the start.
#[test]
fn the_window_quiets_missing_headings_in_design_alone() {
    let project = Sandbox::new("bare-registers", "core");
    let manifest = "knowledge-architect.toml";
    let text = std::fs::read_to_string(project.path(manifest))
        .unwrap()
        .replace(
        "[walk]",
        "[registers.methods]\nscope = \"opt-in\"\nshape = \"subject\"\ndir = \"methods\"\ncomponents = [\"core-mock\"]\n\n[walk]",
    );
    project.write(
        "docs/design/choices.md",
        "# Choices\n\n## One decision `subject:one-decision`\n\nThe reason.\n",
    );
    for kind in ["grounding", "methods"] {
        let home = format!("docs/{kind}");
        let map = format!("# Map\n\n- `{kind}-area@core-mock@first`\n");
        project.write(&format!("{home}/README.md"), &map);
        let area = "# First\n\n## A subject `subject:a-subject`\n\nText.\n";
        project.write(&format!("{home}/first.md"), area);
    }
    let bare = |kind: &str| format!("this {kind} subject has no internal heading");
    for (open, design) in [(false, true), (true, false)] {
        let setting = if open {
            "[project]\nlegacy-records = true\n"
        } else {
            "[project]\n"
        };
        project.write(manifest, &text.replacen("[project]\n", setting, 1));
        project.stage();
        let out = run(&project, &["check"], 1);
        assert_eq!(out.contains(&bare("design")), design, "{out}");
        for kind in ["grounding", "methods"] {
            assert!(out.contains(&bare(kind)), "{out}");
        }
    }
}

/// The claim: `legacy-records` tolerates a subject with no internal heading and nothing else of
/// the design layout. The inventory lists that subject where the strict checker reports it, and
/// there is no converter to run.
#[test]
fn the_window_defers_only_the_internal_heading() {
    let project = Sandbox::with_old_records("design-window");
    let manifest = "knowledge-architect.toml";
    let choices = "docs/design/choices.md";
    let old = std::fs::read_to_string(project.path(manifest)).unwrap();
    let strict = old.replace("legacy-records = true\n", "");
    // The heading in the fence is an illustration and gives the reader no landmark.
    let bare = "# Choices\n\n## One decision `subject:one-decision`\n\nIt.\n\n\
                ```\n### Shown only\n```\n";
    project.write(choices, bare);
    for file in [
        "docs/tripwires.md",
        "docs/rejected.md",
        "docs/open-issues/an-old-issue.md",
    ] {
        std::fs::remove_file(project.path(file)).unwrap();
    }
    for file in ["docs/open-issues/index.md", "docs/plans/index.md"] {
        std::fs::remove_file(project.path(file)).unwrap();
    }
    project.stage();
    run(&project, &["check"], 0);
    for args in [&[][..], &["--staged"]] {
        let listed = migration(&project, args);
        assert!(
            listed.contains(&format!("  {choices}:3")) && listed.contains("internal heading"),
            "{listed}"
        );
    }
    run(&project, &["migration", "design"], 2);

    project.write(manifest, &strict);
    let out = run(&project, &["check"], 1);
    assert!(
        out.contains(&format!(
            "{choices}:3  this design subject has no internal heading"
        )),
        "{out}"
    );
    assert!(out.contains("FAILED: 1 finding above"), "{out}");
    project.write(choices, &bare.replace("It.\n\n", "### Why\n\nIt.\n\n"));
    run(&project, &["check"], 0);

    project.write(manifest, &old);
    project.write(choices, "# Choices\n\n### Old `##one-decision`\n\nIt.\n");
    let out = run(&project, &["check"], 1);
    assert!(reported(&out, &format!("{choices}:3"), &[]), "{out}");
    let out = run(&project, &["migration"], 1);
    assert!(
        out.contains("Scan incomplete") && out.contains(&format!("{choices}:3")),
        "{out}"
    );
    std::fs::remove_dir_all(project.path("docs/design")).unwrap();
    project.write(
        "docs/design.md",
        "# Design\n\n### Old `##one-decision`\n\nIt.\n",
    );
    project.stage();
    let out = run(&project, &["check"], 1);
    assert!(reported(&out, "docs/design.md", &["retired"]), "{out}");
}
