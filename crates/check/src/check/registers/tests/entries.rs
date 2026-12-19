//! The tests of a file register's entries: the frontmatter, the title, and the sections and
//! subsections each entry owes.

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
    let manifest = declaring_full("", "legacy-records = true\n", "[]", "[]", "[]", "[]");
    let (present, model) = with_entry(body);
    kinds_over(&manifest, &present, model, &[])
}

/// Where the entry of [`with_entry`] is.
const AT: &str = "docs/open-issues/an-entry.md";

/// The finding of the entry of [`with_entry`] missing the owed heading `name` of `level`.
fn issue_heading_missing(level: OwedLevel, name: &str) -> (String, RegistersFinding) {
    let (owed, under) = match level {
        OwedLevel::Section => (vec!["Summary".into(), "Details".into()], None),
        OwedLevel::Subsection => (
            ["What", "Why it matters", "What would close it"]
                .map(String::from)
                .to_vec(),
            Some("Details".to_string()),
        ),
    };
    (
        AT.to_string(),
        RegistersFinding::HeadingMissing {
            register: "issue".to_string(),
            level,
            name: name.to_string(),
            owed,
            under,
        },
    )
}

/// A well-formed issue entry, which every case below breaks in exactly one way.
const ENTRY: &str = "---\nkind: defect\n---\n# The title\n\n## Summary\n\nWhat it is.\n\n\
                         ## Details\n\n### What\n\nOne.\n\n### Why it matters\n\nTwo.\n\n\
                         ### What would close it\n\nThree.\n";

/// The claim: an issue entry's `## Supplement` is its last section, and a heading of level two or
/// one after it is a finding naming the first such heading; a level-three heading under it, or a
/// `## Supplement` alone at the end, is none. Mutations checked with `cargo x mutate`, each caught:
/// `l.line > at && *level <= 2` made `l.line > at && *level <= 3`, made `l.line > at && *level == 2`
/// and made `l.line >= at && *level <= 2`, and `register.name == ISSUE_REGISTER` made `!=`.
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
        accepted: [
            "defect",
            "observation",
            "question",
            "todo",
            "deferred",
            "design",
        ]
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
    // The texts the two variants render from their bricks, as a unit of the renderer.
    assert_eq!(texts(&undeclared).0, "this issue entry declares no `kind`");
    assert!(
        texts(&unaccepted)
            .0
            .starts_with("`kind: nonesuch` is no accepted value"),
        "{unaccepted:?}"
    );
}

/// The claim: an entry owes a level-one title, its sections in order and the subsections its
/// kind owes, each missing one a finding of its own. Mutation: `RegistersFinding::texts`'
/// `OwedLevel::Subsection => "level-three subsection",` given
/// `OwedLevel::Subsection => "level-two subsection",`, caught.
#[test]
fn an_entry_owes_a_level_one_title_its_sections_in_order_and_the_subsections_its_kind_owes() {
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
    let no_section = entry_findings(&ENTRY.replace("## Summary", "## Overview"));
    assert_eq!(
        no_section,
        [(AT.to_string(), RegistersFinding::MissingIntroduction)]
    );
    let no_sub = entry_findings(&ENTRY.replace("### Why it matters", "### Why"));
    let missing = issue_heading_missing(OwedLevel::Subsection, "Why it matters");
    assert!(no_sub.contains(&missing), "{no_sub:#?}");
    // The text the variant renders from its bricks, compared whole as a unit of the renderer.
    assert_eq!(
        texts(&missing.1).0,
        "this issue entry carries no level-three subsection `Why it matters` after the ones \
             before it"
    );
}

/// The claim: an issue's owed subsections are looked for under its last declared section
/// alone, and each one missing there is a finding naming that section. Mutation: `in_order`'s
/// `under: under.map(str::to_string),` given `under: None,`, caught.
#[test]
fn the_owed_subsections_are_asserted_under_the_last_declared_section_and_nowhere_else() {
    // All three present, all three under the summary, and the section that owes them
    // left empty. Read over the whole document the entry passes, which is the shape a
    // reader would call a defect.
    let misplaced = "---\nkind: defect\n---\n# The title\n\n## Summary\n\n\
                         ### What\n\nOne.\n\n### Why it matters\n\nTwo.\n\n\
                         ### What would close it\n\nThree.\n\n## Details\n\nNothing here.\n";
    let found = entry_findings(misplaced);
    let subsections = ["What", "Why it matters", "What would close it"]
        .map(|name| issue_heading_missing(OwedLevel::Subsection, name));
    assert_eq!(found, subsections);
    // And the section itself absent: the subsections are owed and none is found, beside
    // the finding naming the missing section.
    let no_section = "---\nkind: defect\n---\n# The title\n\n## Summary\n\nWhat it is.\n";
    let found = entry_findings(no_section);
    let mut owed = vec![issue_heading_missing(OwedLevel::Section, "Details")];
    owed.extend(subsections);
    assert_eq!(found, owed);
}

#[test]
fn a_deferred_entry_owes_a_trigger_where_the_others_owe_a_closure() {
    // The kind decides the last owed subsection, which is what makes the kind list worth
    // being closed: an unknown kind would silently owe the wrong three.
    let deferred = ENTRY
        .replace("kind: defect", "kind: deferred")
        .replace("### What would close it", "### Trigger");
    assert!(
        entry_findings(&deferred).is_empty(),
        "{:#?}",
        entry_findings(&deferred)
    );
    let wrong = ENTRY.replace("kind: defect", "kind: deferred");
    let found = entry_findings(&wrong);
    assert_eq!(
        found,
        [(
            AT.to_string(),
            RegistersFinding::HeadingMissing {
                register: "issue".to_string(),
                level: OwedLevel::Subsection,
                name: "Trigger".to_string(),
                owed: ["What", "Why it matters", "Trigger"]
                    .map(String::from)
                    .to_vec(),
                under: Some("Details".to_string()),
            }
        )]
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
    // A register with no declared metadata refuses a block: the keys would be unchecked.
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
    present.push("notes/readings/index.md".to_string());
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
        "notes/readings/index.md",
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

/// The one finding of `found`, a block that does not parse in an entry of `register`, with
/// the bricks `keys_declared` and `built_in`; its statement names the parse's cause.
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

/// The claims: a block that does not parse, in a register declaring no key, names the
/// deletion that the finding on a parsed block would name next; an undeclared key names its
/// rename, its deletion, and its declaration where the register is declared, and no
/// declaration in a built-in register, whose metadata a declaration cannot change. Mutations:
/// the first arm's old rule text, and the declaration offered whatever the register, each
/// fail a case; and `entry`'s `keys_declared: !declared.is_empty(),` given
/// `keys_declared: declared.is_empty(),`, caught.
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

/// The claim: a block that does not parse, in a built-in register that declares no key, names
/// the deletion alone: a built-in register's metadata is compiled in, so no declaration is
/// offered, and the deletion is what the finding on a parsed block would name next. No built-in
/// register whose entries this check reads declares no key, so the kind is built directly.
#[test]
fn a_frontmatter_that_does_not_parse_in_a_built_in_register_names_its_deletion() {
    let kind = RegistersFinding::FrontmatterUnparsed {
        register: "plan".to_string(),
        why: "a nested value".to_string(),
        keys_declared: false,
        built_in: true,
    };
    assert_eq!(texts(&kind).1, "delete the block");
}

/// The claims: an entry whose block holds a blank line is read as carrying none, and the
/// repair names the shape that is read; owed subsections found under another section name
/// the section they go under. Mutations: the old action of each fails its case.
#[test]
fn a_misshapen_block_and_misplaced_subsections_name_where_the_shape_fails() {
    // The block's closing `---` then reads as a heading's underline, which phase 2 reports
    // beside this family's finding.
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
    let misplaced = "---\nkind: defect\n---\n# The title\n\n## Summary\n\n\
                         ### What\n\nOne.\n\n### Why it matters\n\nTwo.\n\n\
                         ### What would close it\n\nThree.\n\n## Details\n\nNothing here.\n";
    let found = entry_findings(misplaced);
    assert_eq!(found.len(), 3, "{found:#?}");
    assert!(
        found.iter().all(|(_, kind)| texts(kind).1
            == "the owed level-three subsections, in this order, under `## Details`: What, \
                    Why it matters, What would close it"),
        "{found:#?}"
    );
}

#[test]
fn an_issue_introduces_itself_before_any_sections_in_both_modes() {
    let findings = |extra: &str, body: &str| {
        let manifest = declaring_full("", extra, "[]", "[]", "[]", "[]");
        let (present, model) = with_entry(body);
        kinds_over(&manifest, &present, model, &[])
    };
    let issue = |text: &str| format!("---\nkind: opportunity\n---\n# Faster lookup\n\n{text}\n");
    let missing = vec![(AT.to_string(), RegistersFinding::MissingIntroduction)];
    for mode in ["", "legacy-records = true\n"] {
        for intro in [
            "",
            "   ",
            "## Details\nSomething.",
            "### Idea\nTry it.",
            "~~~\n## Example\n~~~",
            "<!-- pending -->",
        ] {
            assert_eq!(findings(mode, &issue(intro)), missing, "{intro}");
        }
        for text in [
            "Use an index.",
            "Use an index.\n\n## Alternatives\nCache it.",
            "```md\n## Example\n```\nUse an index.\n\n## Supplement\nStats.",
        ] {
            let body = issue(text);
            assert_eq!(findings(mode, &body), vec![]);
            assert_eq!(findings(mode, &body.replace("opportunity", "task")), vec![]);
        }
        assert!(matches!(
            findings(mode, &issue("Index.\n## Supplement\nStats.\n## Costs")).as_slice(),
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
    assert!(matches!(
        entry_findings(&ENTRY.replace("defect", "task")).as_slice(),
        [(_, RegistersFinding::UnacceptedValue { .. })]
    ));
    let custom = "legacy-records = true\n[registers.issue]\nkinds = [\"survey\"]";
    assert!(findings(custom, &ENTRY.replace("defect", "survey")).is_empty());
    assert!(findings(custom, &issue("Read it.").replace("opportunity", "survey")).is_empty());
    assert!(matches!(
        findings(custom, &ENTRY.replace("defect", "todo")).as_slice(),
        [(_, RegistersFinding::UnacceptedValue { .. })]
    ));
    assert_eq!(
        entry_findings(&ENTRY.replace("## Summary", "## Details\n## Summary")),
        missing
    );
    assert_eq!(findings("", ENTRY), missing);
    assert_eq!(entry_findings(ENTRY), vec![]);
    assert_eq!(
        findings(
            "[registers.issue]\nkinds = [\"survey\"]",
            &issue("Read it.").replace("opportunity", "survey")
        ),
        vec![]
    );
}
