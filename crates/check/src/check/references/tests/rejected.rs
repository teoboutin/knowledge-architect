use super::*;

// --- rejected entries -------------------------------------------------------------

/// A rejected home defining `not-kept`, the entry the tests below cite or leave uncited.
fn not_kept() -> (&'static str, &'static str) {
    (
        "docs/rejected.md",
        "# Rejected\n\n### A design not kept `##not-kept`\n\n`live`. The reason.\n",
    )
}

/// The claim, per `design@check@rejected-register`: a `rejected` reference resolves to an
/// entry of the `rejected` home, a dangling one is reported like any table reference, and an
/// entry a design entry cites is no orphan. Mutation checked: `REJECTED_REGISTER` left out of
/// `Registers::built_in`, which leaves the kind unknown and the span silent, so the dangling
/// citation is not reported.
#[test]
fn a_rejected_reference_resolves_and_a_cited_entry_is_no_orphan() {
    let (found, counts) = checked_docs(
        &manifest(),
        vec![
            not_kept(),
            (
                "docs/design.md",
                "### The decision `##a-decision`\n\nIt did not keep `rejected@a-project@not-kept`, \
                     nor `rejected@a-project@nowhere`.\n",
            ),
        ],
        &[],
    );
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(
        found[0].contains("`rejected@a-project@nowhere` is referenced"),
        "{found:#?}"
    );
    assert_eq!(counts.entities, 2);
}

/// The claim: the plain-word finding's repair for a word meant as an ordinary term asks the
/// entry to be renamed so that its slug is not an ordinary word, whatever its kind, a design
/// head included, per `design@check@plain-word-lint`; a goal's renaming is the owner's,
/// through goal-setting, per `goal@the-owner-decides`. Mutations: the repair text replaced by
/// the one that asked a design head's slug to state its decision fails the design case, the
/// first the test reaches; the goal clause's test `forms.iter().any(|f| f.starts_with("goal@"))`
/// replaced by `false` fails the goal's case, and by `true` the design entry's; and the bare
/// form given the goal clause, `IdForm::Bare => String::new(),` replaced by
/// `IdForm::Bare => goal.to_string(),`, fails the bare goal's case, since the clause answers a
/// plain word alone.
#[test]
fn the_plain_word_repair_is_one_rename_whatever_the_kind_of_the_entry() {
    let (found, _) = checked_docs(
        &manifest(),
        vec![
            (
                "docs/design.md",
                "# Design\n\n### The decision `##a-decision`\n\nIt holds.\n\n\
                     ### Another decision `##a-mixed-slug`\n\nIt holds.\n",
            ),
            ("docs/open-issues/an-issue.md", "# An issue\n\nIt holds.\n"),
            ("docs/open-issues/a-mixed-slug.md", "# Mixed\n\nIt holds.\n"),
            ("docs/goals.md", "# Goals\n\n## A goal `##a-plain-goal`\n\nIt holds.\n"),
            (
                "docs/notes.md",
                "# Notes\n\nThe a-decision word.\n\nThe an-issue word.\n\nThe a-mixed-slug word.\n\n\
                     The a-plain-goal word.\n\nThe bare `a-plain-goal`.\n",
            ),
        ],
        &[],
    );
    let plain = |id: &str| {
        found
            .iter()
            .find(|f| f.contains(&format!("`{id}` is written as a plain word")))
            .unwrap_or_else(|| panic!("{found:#?}"))
            .clone()
    };
    let rename = "rename what it names so that its slug is not an ordinary word";
    let design = plain("a-decision");
    assert!(design.contains(rename), "{design}");
    assert!(!design.contains("its decision"), "{design}");
    assert!(!design.contains("goal-setting"), "{design}");
    let issue = plain("an-issue");
    assert!(issue.contains(rename), "{issue}");
    assert!(!issue.contains("its decision"), "{issue}");
    assert!(!issue.contains("goal-setting"), "{issue}");
    // A bare id's repair is its reference form alone: the renaming, and a goal's clause with
    // it, answer a word meant as an ordinary term, which a span in backticks is not.
    let bare = found
        .iter()
        .find(|f| f.contains("`a-plain-goal` is written in backticks without its kind"))
        .unwrap_or_else(|| panic!("{found:#?}"));
    assert!(bare.ends_with("→ write `goal@a-plain-goal`"), "{bare}");
    let goal = plain("a-plain-goal");
    assert!(
        goal.contains(
            "so that its slug is not an ordinary word; a goal is renamed by the \
                 owner, through its project's goal-setting"
        ),
        "{goal}"
    );
    let mixed = plain("a-mixed-slug");
    assert!(
        mixed.contains(rename),
        "one repair where the forms mix kinds: {mixed}"
    );
    assert!(!mixed.contains("its decision"), "{mixed}");
}

/// The claim, per `design@check@orphan-rejected-entry`:
/// an entry no design entry cites is reported at its definition site, whatever else cites
/// it: a goal, an issue, another `rejected` entry, or the design home's own introduction,
/// which is no entry. Mutation checked: `cited_within` reading every span of the design
/// home's document rather than the entry's section, which lets the introduction's citation
/// pass the entry.
#[test]
fn an_entry_no_design_entry_cites_is_reported_whatever_else_cites_it() {
    let (found, _) = found_docs(
        &manifest(),
        vec![
            (
                "docs/rejected.md",
                "# Rejected\n\n### Not kept `##not-kept`\n\n`live`. It cites `rejected@a-project@other-kept`.\n\n\
                     ### Other `##other-kept`\n\n`live`. The reason.\n",
            ),
            (
                "docs/design.md",
                "# Design\n\nThis home did not keep `rejected@a-project@not-kept`.\n\n\
                     ### The decision `##a-decision`\n\nIt cites nothing rejected.\n",
            ),
            (
                "docs/goals.md",
                "## A goal `##a-goal`\n\nIt cites `rejected@a-project@not-kept`.\n",
            ),
            (
                "docs/open-issues/an-issue.md",
                "# An issue\n\nIt cites `rejected@a-project@other-kept`.\n",
            ),
        ],
        &[],
    );
    let orphan = |id: &str, line| {
        found_at(
            ReferencesFinding::OrphanRejected {
                id: id.to_string(),
                anchor: "a-project".to_string(),
            },
            "docs/rejected.md",
            line,
        )
    };
    assert_eq!(
        orphans(&found),
        [orphan("not-kept", 3), orphan("other-kept", 7)],
        "{found:#?}"
    );
    let (what, action) = orphans(&found)[0].texts(&crate::model::RenderContext::default());
    assert_eq!(
        what,
        "the `rejected` entry `not-kept` of `a-project` is cited by no design entry, no \
             principle and no assumption"
    );
    assert_eq!(
        action,
        "cite it from the design head, the principle or the assumption whose argument covers \
             it, or from a head of absence that records the decision not to build it; where no head's argument \
             covers it any longer, delete it",
        "the three routes of the repair, the third moving no reason anywhere"
    );
}

/// The claim, per `design@check@orphan-rejected-entry`: a citation counts only inside the design
/// entry's own section, its heading line included, and only of the `rejected` kind. Mutations
/// checked: the section's upper bound dropped, which counts the text under a later level-two
/// heading; the kind test dropped, which counts a goal reference sharing the id; the heading
/// line excluded from the range.
#[test]
fn a_citation_counts_inside_its_entry_s_section_and_of_its_own_kind_only() {
    let orphans = |design: &str| {
        let (found, _) = found_docs(
            &manifest(),
            vec![
                not_kept(),
                ("docs/goals.md", "## A goal `##not-kept`\n"),
                ("docs/design.md", design),
            ],
            &[],
        );
        orphans(&found).len()
    };
    // A citation in a design home's text after the entry's section: no citation.
    assert_eq!(
        orphans(
            "### D `##a-design`\n\nBody.\n\n## Next subject\n\nCites `rejected@a-project@not-kept`.\n"
        ),
        1
    );
    // A reference of another kind with the same id: no citation.
    assert_eq!(
        orphans("### D `##a-design`\n\nServes `goal@not-kept`.\n"),
        1
    );
    // A citation in the entry's own heading line: a citation.
    assert_eq!(
        orphans("### Not `rejected@a-project@not-kept` `##a-design`\n\nBody.\n"),
        0
    );
}

/// The claim, per `design@check@orphan-rejected-entry`: a citation from a design entry of a
/// directory-shaped design home, in a subdocument and in another anchor, counts. Mutation
/// checked: `cited_within` keeping only citations whose anchor is the citing entry's own,
/// which reports the entry the other anchor's head cites.
#[test]
fn a_citation_from_a_subdocument_or_another_anchor_counts() {
    let (found, _) = found_docs(
        &manifest(),
        vec![
            not_kept(),
            ("docs/design/README.md", "# Design\n\n- [One](one.md)\n"),
            (
                "docs/design/one.md",
                "### The decision `##a-decision`\n\nIt did not keep `rejected@a-project@not-kept`.\n",
            ),
            (
                "parts/a-part/docs/rejected.md",
                "### Elsewhere `##kept-elsewhere`\n\n`live`. The reason.\n",
            ),
        ],
        &[],
    );
    assert!(
        found.iter().all(|f| !f.to_string().contains("not-kept")),
        "{found:#?}"
    );
    assert_eq!(
        orphans(&found),
        [found_at(
            ReferencesFinding::OrphanRejected {
                id: "kept-elsewhere".to_string(),
                anchor: "a-part".to_string(),
            },
            "parts/a-part/docs/rejected.md",
            1
        )],
        "{found:#?}"
    );
    let (found, _) = checked_docs(
        &manifest(),
        vec![
            (
                "parts/a-part/docs/rejected.md",
                "### Elsewhere `##kept-elsewhere`\n\n`live`. The reason.\n",
            ),
            (
                "docs/design.md",
                "### The decision `##a-decision`\n\nThe part did not keep `rejected@a-part@kept-elsewhere`.\n",
            ),
        ],
        &[],
    );
    assert_eq!(found, Vec::<String>::new(), "{found:#?}");
}

/// The claim: a `rejected` entry cited solely by an assumption is no orphan, and the same citation
/// moved into an issue leaves it one, so the assumption's section is what counts. Mutation
/// checked: in `orphans`, `[PRINCIPLE_REGISTER, ASSUMPTION_REGISTER]` made `[PRINCIPLE_REGISTER]`,
/// which reports the entry the assumption cites.
#[test]
fn a_rejected_entry_an_assumption_cites_is_no_orphan() {
    let citing = |path: &'static str, text: &'static str| {
        let (found, _) = found_docs(&manifest(), vec![not_kept(), (path, text)], &[]);
        orphans(&found)
    };
    let supported = citing(
        "docs/assumptions.md",
        "# Assumptions\n\n### A premise `##a-premise`\n\nIt did not keep \
         `rejected@a-project@not-kept`.\n\n**Applies to:**\n\n- `*`\n",
    );
    assert_eq!(supported, [], "{supported:#?}");
    let moved = citing(
        "docs/open-issues/an-issue.md",
        "# An issue\n\nIt did not keep `rejected@a-project@not-kept`.\n",
    );
    assert_eq!(
        moved,
        [found_at(
            ReferencesFinding::OrphanRejected {
                id: "not-kept".to_string(),
                anchor: "a-project".to_string(),
            },
            "docs/rejected.md",
            3,
        )],
        "{moved:#?}"
    );
}
