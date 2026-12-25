//! Tests of the entries of a file register: metadata, title, introduction and sections.

use super::*;

/// The listing and the model of one issue instance holding one entry.
fn with_entry(body: &str) -> (Vec<String>, Model) {
    let mut present = all_of("");
    present.push("docs/open-issues/an-entry.md".to_string());
    let model = Model::from_documents(vec![(
        PathBuf::from("docs/open-issues/an-entry.md"),
        body.to_string(),
    )]);
    (present, model)
}

/// The findings of the issue instance holding one entry whose text is `body`.
fn entry_findings(body: &str) -> Vec<(String, RegistersFinding)> {
    let manifest = declaring("");
    let (present, model) = with_entry(body);
    kinds_over(&manifest, &present, model, &[])
}

/// Where the entry of [`with_entry`] is.
const AT: &str = "docs/open-issues/an-entry.md";

/// A well-formed issue, which the cases below break.
const ENTRY: &str = "---
kind: defect
---
# The title

What it is.

## Details

More of it.
";

/// `show --without-supplement` would cut a section after the supplement with it. A heading of level
/// one ends the supplement as one of level two does, and one of level three stays inside.
#[test]
fn an_issue_s_supplement_is_its_last_section() {
    let last = format!("{ENTRY}\n## Supplement\n\n### Runs\n\nThe runs.\n");
    assert!(
        entry_findings(&last).is_empty(),
        "{:#?}",
        entry_findings(&last)
    );
    for (after, next) in [("## Notes", "## Notes"), ("# Notes", "# Notes")] {
        let followed =
            format!("{ENTRY}\n## Supplement\n\n### Runs\n\nThe runs.\n\n{after}\n\nMore.\n");
        assert_eq!(
            entry_findings(&followed),
            vec![(
                AT.to_string(),
                RegistersFinding::SupplementNotLast {
                    register: "issue".to_string(),
                    next: next.to_string(),
                }
            )],
            "{after}"
        );
    }
}

#[test]
fn a_well_formed_entry_reports_nothing() {
    assert!(
        entry_findings(ENTRY).is_empty(),
        "{:#?}",
        entry_findings(ENTRY)
    );
}

#[test]
fn an_entry_owes_its_declared_metadata_with_a_declared_value() {
    let at = |kind: RegistersFinding| (AT.to_string(), kind);
    let issue = || "issue".to_string();
    let no_block = entry_findings(&ENTRY.replace("---\nkind: defect\n---\n", ""));
    assert_eq!(
        no_block,
        [at(RegistersFinding::NoFrontmatter {
            register: issue(),
            keys: vec!["kind".to_string()],
        })]
    );
    let wrong = entry_findings(&ENTRY.replace("kind: defect", "kind: nonesuch"));
    let unaccepted = RegistersFinding::UnacceptedValue {
        key: "kind".to_string(),
        value: "nonesuch".to_string(),
        register: issue(),
        accepted: ["defect", "observation", "question", "opportunity", "task"]
            .map(String::from)
            .to_vec(),
    };
    assert_eq!(wrong, [at(unaccepted.clone())]);
    let unknown = |key: &str| RegistersFinding::UnknownKey {
        key: key.to_string(),
        register: issue(),
        declared: vec!["kind".to_string()],
        built_in: true,
    };
    let extra = entry_findings(&ENTRY.replace("kind: defect", "kind: defect\ntheme: x"));
    assert_eq!(extra, [at(unknown("theme"))]);
    let other = entry_findings(&ENTRY.replace("kind: defect", "theme: x"));
    let undeclared = RegistersFinding::MissingKey {
        key: "kind".to_string(),
        register: issue(),
    };
    assert_eq!(other, [at(unknown("theme")), at(undeclared.clone())]);
    assert_eq!(texts(&undeclared).0, "this issue entry declares no `kind`");
    assert!(
        texts(&unaccepted)
            .0
            .starts_with("`kind: nonesuch` is no accepted value"),
        "{unaccepted:?}"
    );
}

#[test]
fn an_entry_owes_a_level_one_title() {
    let no_title = entry_findings(&ENTRY.replace("# The title", "## The title"));
    assert!(
        no_title.contains(&(
            AT.to_string(),
            RegistersFinding::NoTitle {
                register: "issue".to_string()
            }
        )),
        "{no_title:#?}"
    );
}

#[test]
fn frontmatter_outside_the_subset_is_reported_and_a_register_declaring_none_refuses_a_block() {
    let bad = entry_findings(&ENTRY.replace("kind: defect", "kind:\n  nested: 1"));
    assert!(
        bad.iter().any(|(at, kind)| at == AT
            && matches!(
                kind,
                RegistersFinding::FrontmatterUnparsed {
                    register,
                    keys_declared: true,
                    built_in: true,
                    ..
                } if register == "issue"
            )),
        "{bad:#?}"
    );
    // A register without declared metadata refuses a block, since nothing would check its keys.
    let manifest = declaring_full(
        "",
        "[locations.notes]\npath = \"notes\"\nregisters = [\"reading\"]\n\n\
             [registers.reading]\nscope = \"opt-in\"\nshape = \"file\"\ndir = \"readings\"\n\n",
        "[]",
        "[]",
        "[]",
        "[]",
    );
    let mut present = all_of("");
    present.push("notes".to_string());
    present.push("notes/readings".to_string());
    present.push("notes/readings/README.md".to_string());
    present.push("notes/readings/a-reading.md".to_string());
    let model = Model::from_documents(vec![(
        PathBuf::from("notes/readings/a-reading.md"),
        "---\nstatus: settled\n---\n# A reading\n".to_string(),
    )]);
    let found = kinds_over(&manifest, &present, model, &[]);
    assert_eq!(
        found,
        [(
            "notes/readings/a-reading.md".to_string(),
            RegistersFinding::FrontmatterNotDeclared {
                register: "reading".to_string(),
                built_in: false,
            }
        )]
    );
}

/// A manifest declaring the location `notes` with the register `reading`, declaring the
/// metadata `extra`, and the listing of its one entry.
fn a_reading(extra: &str) -> (Manifest, Vec<String>) {
    let manifest = declaring_full(
        "",
        &format!(
            "[locations.notes]\npath = \"notes\"\nregisters = [\"reading\"]\n\n\
                 [registers.reading]\nscope = \"opt-in\"\nshape = \"file\"\ndir = \"readings\"\n\
                 {extra}\n"
        ),
        "[]",
        "[]",
        "[]",
        "[]",
    );
    let mut present = all_of("");
    for p in [
        "notes",
        "notes/readings",
        "notes/readings/README.md",
        "notes/readings/a-reading.md",
    ] {
        present.push(p.to_string());
    }
    (manifest, present)
}

/// The findings of the location `notes` of [`a_reading`], its entry's text `body`.
fn reading_findings(extra: &str, body: &str) -> Vec<(String, RegistersFinding)> {
    let (manifest, present) = a_reading(extra);
    let model = Model::from_documents(vec![(
        PathBuf::from("notes/readings/a-reading.md"),
        body.to_string(),
    )]);
    kinds_over(&manifest, &present, model, &[])
}

/// The one block among `found` that does not parse. It has to be of `register`, carry the two flags
/// and print the parser's cause.
fn unparsed_block(
    found: &[(String, RegistersFinding)],
    register: &str,
    keys_declared: bool,
    built_in: bool,
) -> RegistersFinding {
    let blocks: Vec<&RegistersFinding> = found
        .iter()
        .map(|(_, kind)| kind)
        .filter(|kind| matches!(kind, RegistersFinding::FrontmatterUnparsed { .. }))
        .collect();
    assert_eq!(blocks.len(), 1, "{found:#?}");
    let RegistersFinding::FrontmatterUnparsed { why, .. } = blocks[0] else {
        unreachable!("filtered above")
    };
    let expected = RegistersFinding::FrontmatterUnparsed {
        register: register.to_string(),
        why: why.clone(),
        keys_declared,
        built_in,
    };
    assert_eq!(*blocks[0], expected);
    assert!(texts(&expected)
        .0
        .ends_with(&format!("does not parse: {why}")));
    expected
}

/// A repair has to lead to a state that the next run accepts. Where the register declares no key,
/// correcting the block would not, since a block that parses is refused as well. For a built-in
/// register the repair must not offer a declaration, which the manifest would refuse.
#[test]
fn a_frontmatter_finding_names_the_repairs_its_register_admits() {
    let found = reading_findings("", "---\nstatus:\n  nested: 1\n---\n# A reading\n");
    assert_eq!(found.len(), 1, "{found:#?}");
    let kind = unparsed_block(&found, "reading", false, false);
    let repair = texts(&kind).1;
    assert!(
        repair.starts_with("delete the block, or declare its keys in")
            && repair.contains("[registers.reading.metadata]"),
        "{repair}"
    );
    let found = reading_findings(
        "metadata.status.values = [\"open\"]\n",
        "---\nstatus: open\ntheme: x\n---\n# A reading\n",
    );
    let kind = RegistersFinding::UnknownKey {
        key: "theme".to_string(),
        register: "reading".to_string(),
        declared: vec!["status".to_string()],
        built_in: false,
    };
    assert_eq!(
        found,
        [("notes/readings/a-reading.md".to_string(), kind.clone())]
    );
    assert_eq!(
        texts(&kind).1,
        "rename it to a declared key (status), delete it, or declare it in \
             knowledge-architect.toml under [registers.reading.metadata]"
    );
    let found = entry_findings(&ENTRY.replace("kind: defect", "kind: defect\ntheme: x"));
    let kind = RegistersFinding::UnknownKey {
        key: "theme".to_string(),
        register: "issue".to_string(),
        declared: vec!["kind".to_string()],
        built_in: true,
    };
    assert_eq!(found, [(AT.to_string(), kind.clone())]);
    assert_eq!(
        texts(&kind).1,
        "rename it to a declared key (kind), or delete it"
    );
    let found = entry_findings(&ENTRY.replace("kind: defect", "kind:\n  nested: 1"));
    let kind = unparsed_block(&found, "issue", true, true);
    assert!(texts(&kind).1.starts_with("rewrite it as "), "{kind:?}");
}

/// No built-in register whose entries this check reads is without a key, so no document raises this
/// finding and we build it by hand. Deleting the block is the only repair.
#[test]
fn a_frontmatter_that_does_not_parse_in_a_built_in_register_names_its_deletion() {
    let kind = RegistersFinding::FrontmatterUnparsed {
        register: "work".to_string(),
        why: "a nested value".to_string(),
        keys_declared: false,
        built_in: true,
    };
    assert_eq!(texts(&kind).1, "delete the block");
}

/// A blank line makes the block read as absent. The author sees a block, so the repair has to say
/// which shape is read.
#[test]
fn a_misshapen_block_names_the_shape_that_is_read() {
    // The closing `---` then reads as the underline of a heading, which phase 2 reports beside this
    // finding.
    let (present, model) = with_entry(&ENTRY.replace("kind: defect", "\nkind: defect"));
    let found = registers_of(&found_over(&declaring(""), &present, model, &[]));
    let kind = RegistersFinding::NoFrontmatter {
        register: "issue".to_string(),
        keys: vec!["kind".to_string()],
    };
    assert!(
        found.contains(&(AT.to_string(), kind.clone())),
        "{found:#?}"
    );
    assert!(texts(&kind).1.contains("no blank line"), "{kind:?}");
}

#[test]
fn an_issue_introduces_itself_before_any_sections() {
    let findings = |extra: &str, body: &str| {
        let manifest = declaring_full("", extra, "[]", "[]", "[]", "[]");
        let (present, model) = with_entry(body);
        kinds_over(&manifest, &present, model, &[])
    };
    let issue = |text: &str| format!("---\nkind: opportunity\n---\n# Faster lookup\n\n{text}\n");
    let missing = vec![(AT.to_string(), RegistersFinding::MissingIntroduction)];
    {
        for intro in [
            "",
            "   ",
            "## Details\nSomething.",
            "### Idea\nTry it.",
            "~~~\n## Example\n~~~",
            "<!-- pending -->",
        ] {
            assert_eq!(findings("", &issue(intro)), missing, "{intro}");
        }
        for text in [
            "Use an index.",
            "Use an index.\n\n## Alternatives\nCache it.",
            "```md\n## Example\n```\nUse an index.\n\n## Supplement\nStats.",
        ] {
            let body = issue(text);
            assert_eq!(findings("", &body), vec![]);
            assert_eq!(findings("", &body.replace("opportunity", "task")), vec![]);
        }
        assert!(matches!(
            findings("", &issue("Index.\n## Supplement\nStats.\n## Costs")).as_slice(),
            [(_, RegistersFinding::SupplementNotLast { .. })]
        ));
    }
    for old in ["todo", "deferred", "design"] {
        let body = issue("Read it.").replace("opportunity", old);
        assert!(matches!(
            entry_findings(&body).as_slice(),
            [(_, RegistersFinding::UnacceptedValue { .. })]
        ));
    }
    let old = "---
kind: defect
---
# Old

## Summary

It fails.

## Details

More.
";
    assert_eq!(findings("", old), missing);
    assert_eq!(
        findings(
            "[registers.issue]\nkinds = [\"survey\"]",
            &issue("Read it.").replace("opportunity", "survey")
        ),
        vec![]
    );
}
