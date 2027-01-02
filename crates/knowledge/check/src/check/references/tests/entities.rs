use super::*;

#[test]
fn a_reference_resolves_against_the_anchor_and_register_it_names() {
    // The file that holds a definition decides who owns it. The two components can therefore use
    // the same id, and each can cite the other's.
    let (found, counts) = checked_docs(
        &manifest(),
        vec![
            (
                "docs/design/decisions.md",
                "# D\n\n## The decision `subject:a-decision`\n\nIt rests on `design@a-part@a-decision`.\n",
            ),
            (
                "parts/a-part/docs/design/decisions.md",
                "# D\n\n## The decision `subject:a-decision`\n\nIt rests on `design@a-project@a-decision`.\n",
            ),
        ],
        &[],
    );
    assert_eq!(found, Vec::<String>::new(), "{found:#?}");
    // The area of each file is an entity beside its subject.
    assert_eq!((counts.entities, counts.references), (4, 2));
}

#[test]
fn each_kind_resolves_in_its_own_register_and_not_in_another() {
    // An id is looked up only in the register that its citation names.
    let (found, _) = checked_declaring(
        vec![
            ("docs/goals.md", "### What it is for `##shared-word`\n"),
            ("docs/alarms.md", "## Guarding it `##shared-word`\n"),
            (
                "notes/a.md",
                "`goal@shared-word` and `alarm@a-project@shared-word` resolve;\n\
                     `design@a-project@shared-word` does not.\n",
            ),
        ],
        &[],
    );
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(
        found[0].starts_with("notes/a.md:2")
            && found[0].contains("`design@a-project@shared-word` names no entry"),
        "{found:#?}"
    );
}

#[test]
fn each_way_a_reference_resolves_to_nothing_is_reported_as_the_repair_it_needs() {
    let (found, _) = checked_docs(
        &manifest(),
        vec![
            ("docs/design/decisions.md", head()),
            (
                "docs/open-issues.md",
                "Naming an anchor nothing declares: `design@nowhere@a-decision`.\n\
                     Naming one that does not define it: `design@a-part@a-decision`.\n\
                     Two segments: `design@a-project`.\n\
                     Four segments: `design@a-project@a@decision`.\n",
            ),
        ],
        &[],
    );
    assert_eq!(found.len(), 4, "{found:#?}");
    let at = |line: u32, needle: &str| {
        let prefix = format!("docs/open-issues.md:{line}  ");
        assert!(
            found
                .iter()
                .any(|f| f.starts_with(&prefix) && f.contains(needle)),
            "expected {needle:?} at line {line}: {found:#?}"
        );
    };
    at(1, "names `nowhere`, which is no anchor of this project");
    at(
        2,
        "`design@a-part@a-decision` names no entry: `a-part` has no design with that identifier",
    );
    // Someone who renamed the entry on purpose reads this at each citation of the old name. Told
    // first to define the entry, they could bring the old name back. Words in place of a citation are
    // offered only for an entry that is gone. The whole text is compared, so that no edit drops one
    // of its actions unnoticed.
    at(
        2,
        "→ if the entry was renamed, moved or removed, this is a place to revisit: read whether the \
         passage still holds, then cite the entry by its new name or place. If it is gone, cite \
         what replaced it or say in words what still holds. `git log -S 'a-decision'` can find the \
         commit that renamed, moved or removed it. If the citation is mistyped, correct it. If the \
         entry is still to be written, ",
    );
    assert!(
        !found.iter().any(|f| f.contains("Ask the owner")),
        "{found:#?}"
    );
    at(3, "is malformed: two segments");
    at(4, "is malformed: four or more segments");
    // The repair lists the anchors to choose from.
    assert!(
        found.iter().any(|f| f.contains("a-project, a-part")),
        "{found:#?}"
    );
}

/// A plan cites a stage of another one without knowing which file holds it, so a heading has to
/// resolve from every working document. The finding says whether the document or the heading is
/// missing.
#[test]
fn a_working_document_and_its_headings_resolve_from_every_one() {
    let m = manifest();
    let docs = vec![
        (
            "docs/work/worker-execution/README.md",
            "# Worker execution\n\n## Delivery `##delivery-order`\n",
        ),
        (
            "docs/work/worker-execution/steps/ordering.md",
            "# Ordering\n\n### Retries `##retry-ladder`\n\nAfter `work@worker-execution@delivery-order`.\n",
        ),
        (
            "docs/work/agent-operations/README.md",
            "# Agent operations\n\nIt follows `work@worker-execution`, \
                 `work@worker-execution@retry-ladder` and `work@worker-execution@none-such`.\n",
        ),
        (
            "notes/prose.md",
            "`work@worker-execution` resolves; `work@none-such` does not.\n",
        ),
    ];
    let present: Vec<PathBuf> = docs.iter().map(|(p, _)| PathBuf::from(p)).collect();
    let anchors = Anchors::of(&m, &present);
    let present: Vec<String> = docs.iter().map(|(p, _)| p.to_string()).collect();
    let (found, counts) = checked_under(docs, &present, &anchors);
    assert_eq!(counts.references, 6, "{found:#?}");
    assert_eq!(found.len(), 2, "{found:#?}");
    assert!(
        found.iter().any(|f| f.starts_with("notes/prose.md:1 ")
            && f.contains("`none-such`, which is no working document")
            && f.contains("→ if the document was renamed")),
        "{found:#?}"
    );
    assert!(
        found
            .iter()
            .any(|f| f.starts_with("docs/work/agent-operations/README.md:3 ")
                && f.contains("no heading of the working document `worker-execution`")
                && f.contains("→ if the heading was renamed")),
        "{found:#?}"
    );
}

/// An email address or a Git remote can start with the name of a working document, and must not
/// become a finding when somebody creates that document.
#[test]
fn a_working_document_s_name_in_the_kind_position_is_silent() {
    let m = manifest();
    let tree: Vec<PathBuf> = ["docs/work/a-host/README.md"]
        .iter()
        .map(PathBuf::from)
        .collect();
    let anchors = Anchors::of(&m, &tree);
    assert!(anchors.by_name("a-host").is_some());
    let text = "The remote is `a-host@example.test:org/repo.git`.\n";
    let (found, counts) = checked_under(vec![("notes/prose.md", text)], &[], &anchors);
    assert!(found.is_empty(), "{found:#?}");
    assert_eq!(counts.references, 0);
}

/// A working document is no component, so the generic anchor must not find its files. One whose
/// README.md the walk does not read defines nothing to cite.
#[test]
fn a_working_document_reached_through_the_generic_form_or_out_of_the_walk_resolves_nothing() {
    let m = manifest();
    let tree: Vec<PathBuf> = ["docs/work/a-plan/README.md", "docs/work/b-plan/README.md"]
        .iter()
        .map(PathBuf::from)
        .collect();
    let anchors = Anchors::of(&m, &tree);
    let present: Vec<String> = tree.iter().map(|p| p.display().to_string()).collect();
    // The second document's README is in the tree and not in the walk.
    let docs = vec![
        ("docs/work/a-plan/README.md", "# A plan\n"),
        (
            "notes/prose.md",
            "`path@*@a-plan/README.md` and `work@b-plan`.\n",
        ),
    ];
    let (found, _) = checked_under(docs, &present, &anchors);
    assert_eq!(found.len(), 2, "{found:#?}");
    assert!(
        found.iter().any(|f| f.contains("resolves in no component")),
        "{found:#?}"
    );
    assert!(
        found
            .iter()
            .any(|f| f.contains("`b-plan`, which is no working document")),
        "{found:#?}"
    );
}

/// A file of the working document is offered the relative link. In an ordinary document the link
/// would be refused too, per `design@check@relative-links-only-in-readmes-and-working-documents`.
#[test]
fn a_path_at_a_working_document_refused_in_its_readme_names_the_relative_link() {
    let m = manifest();
    let docs = vec![
        (
            "docs/work/a-plan/README.md",
            "# A plan\n\nSee `path@a-plan@notes.md`.\n",
        ),
        ("docs/work/a-plan/notes.md", "# Notes\n"),
        ("notes/prose.md", "See `path@a-plan@notes.md`.\n"),
    ];
    let tree: Vec<PathBuf> = docs.iter().map(|(p, _)| PathBuf::from(p)).collect();
    let anchors = Anchors::of(&m, &tree);
    let present: Vec<String> = docs.iter().map(|(p, _)| p.to_string()).collect();
    let (found, _) = checked_under(docs, &present, &anchors);
    let link = "relative link, `[notes.md](notes.md)`";
    let at = |file: &str| -> Vec<&String> {
        found
            .iter()
            .filter(|f| f.starts_with(file) && f.contains("by its path"))
            .collect()
    };
    let readme = at("docs/work/a-plan/README.md");
    assert_eq!(readme.len(), 1, "{found:#?}");
    assert!(readme[0].contains(link), "{found:#?}");
    let prose = at("notes/prose.md");
    assert_eq!(prose.len(), 1, "{found:#?}");
    assert!(!prose[0].contains("relative link"), "{found:#?}");
    assert!(prose[0].contains("`work@a-plan`"), "{found:#?}");
    assert_eq!(found.len(), 2, "{found:#?}");
}

/// Outside a working document the repair is to cite the whole document, even if the heading does not
/// exist. Correcting the slug first would only lead to the next refusal. A working document takes
/// no `path` citation either.
#[test]
fn a_heading_resolves_from_a_working_document_and_is_refused_elsewhere() {
    let m = manifest();
    let docs = vec![
        (
            "docs/work/a-plan/README.md",
            "# A plan\n\n### A step `##step-one`\n\nIt cites `work@a-plan@step-one` and \
                 `work@a-plan@no-such`.\n",
        ),
        (
            "notes/prose.md",
            "`work@a-plan@step-one`, `work@a-plan@none-such`, `work@a-plan` and `path@a-plan@x.md`.\n",
        ),
        // It lies in docs/work/ and belongs to no working document.
        ("docs/work/README.md", "First `work@a-plan@step-one`.\n"),
    ];
    let tree: Vec<PathBuf> = docs.iter().map(|(p, _)| PathBuf::from(p)).collect();
    let anchors = Anchors::of(&m, &tree);
    let present: Vec<String> = docs.iter().map(|(p, _)| p.to_string()).collect();
    let (found, _) = checked_under(docs, &present, &anchors);
    let outside: Vec<&String> = found
        .iter()
        .filter(|f| {
            f.contains(
                "cites a heading of the working document `a-plan`, which only a working document \
                 may cite",
            )
        })
        .collect();
    assert_eq!(outside.len(), 3, "{found:#?}");
    assert!(
        outside[0].contains("cite the document whole as `work@a-plan`")
            && outside[0].contains("Describe the significance of #step-one"),
        "{found:#?}"
    );
    assert!(found
        .iter()
        .any(|f| f.contains("`path@a-plan@x.md`") && f.contains("by its path")));
    // In a working document, a heading that does not exist is an ordinary dangling citation.
    assert!(found
        .iter()
        .any(|f| f.contains("no heading of the working document `a-plan` has the slug `no-such`")));
    assert_eq!(found.len(), 5, "{found:#?}");
}

/// Nothing but a working document may cite the heading, per `design@model@work-headings-are-cited-only-by-working-documents`. A finding
/// on the plain word there would suggest a form that is refused.
#[test]
fn a_heading_s_slug_written_plain_is_reported_inside_docs_work_alone() {
    let m = manifest();
    let docs = vec![
        (
            "docs/work/a-plan/README.md",
            "# A plan\n\n### A step `##step-one`\n\nThe step-one rule, and `step-one`.\n",
        ),
        ("notes/prose.md", "The step-one rule, and `step-one`.\n"),
    ];
    let tree: Vec<PathBuf> = docs.iter().map(|(p, _)| PathBuf::from(p)).collect();
    let anchors = Anchors::of(&m, &tree);
    let present: Vec<String> = docs.iter().map(|(p, _)| p.to_string()).collect();
    let (found, _) = checked_under(docs, &present, &anchors);
    assert_eq!(found.len(), 2, "{found:#?}");
    assert!(found
        .iter()
        .all(|f| f.starts_with("docs/work/a-plan/README.md:5")
            && f.contains("names `work@a-plan@step-one`")));
}

/// The second paragraph is allowed by `design@methodology@plain-text-exceptions`, since it cites an
/// issue as well. The tokens in the last paragraph look like citations and are none. They have too
/// few segments, an id that is none, as in an address or a version, an id of one word, or a
/// placeholder.
#[test]
fn a_reference_written_without_backticks_is_reported_except_beside_an_issue() {
    let m = manifest();
    let docs = vec![
        (
            "parts/a-part/docs/design/decisions.md",
            "# Design\n\n## A decision `subject:a-decision`\n",
        ),
        ("parts/a-part/docs/open-issues/a-gap.md", "# A gap\n"),
        (
            "notes/prose.md",
            "See design@a-part@a-decision here.\n\nSee design@a-part@a-decision, beside \
                 `issue@a-part@a-gap`.\n\nNot design@a-part, skill@example.test, design@a-part@Not.an-id, \
                 design@a-part@one, skill@v2, nor design@<anchor>@<id>.\n",
        ),
    ];
    let present: Vec<String> = docs.iter().map(|(p, _)| p.to_string()).collect();
    let (found, _) = checked_docs(&m, docs, &present);
    let tokens: Vec<&String> = found
        .iter()
        .filter(|f| f.contains("written without backticks"))
        .collect();
    assert_eq!(tokens.len(), 1, "{found:#?}");
    assert!(tokens[0].starts_with("notes/prose.md:1"), "{found:#?}");
    assert!(
        tokens[0].contains("write it in backticks, as `design@a-part@a-decision`"),
        "{found:#?}"
    );
}

/// Material is outside the walk and still in the listing, so a link into it resolves or dangles
/// like any other. That holds from docs/work/README.md too.
#[test]
fn a_link_into_a_working_document_s_material_resolves_or_dangles_as_any_link() {
    let m = manifest();
    let tree: Vec<PathBuf> = [
        "docs/work/README.md",
        "docs/work/a-plan/README.md",
        "docs/work/a-plan/material/survey.md",
        "docs/work/a-plan/material/previous/README.md",
        "docs/work/a-plan/material/run.log",
    ]
    .iter()
    .map(PathBuf::from)
    .collect();
    let anchors = Anchors::of(&m, &tree);
    let present: Vec<String> = tree
        .iter()
        .map(|p| p.display().to_string())
        .chain(
            [
                "docs/work",
                "docs/work/a-plan",
                "docs/work/a-plan/material",
                "docs/work/a-plan/material/previous",
            ]
            .map(String::from),
        )
        .collect();
    let docs = vec![
        (
            "docs/work/README.md",
            "# Plans\n\n[A survey](a-plan/material/survey.md).\n",
        ),
        (
            "docs/work/a-plan/README.md",
            "# A plan\n\n[The survey](material/survey.md).\n\n[Earlier](material/previous/).\n\n\
                 [The log](material/run.log).\n\n[Gone](material/gone.md).\n",
        ),
    ];
    let (found, counts) = checked_under(docs, &present, &anchors);
    assert_eq!(counts.links, 5, "{found:#?}");
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(
        found[0].starts_with("docs/work/a-plan/README.md:9 ")
            && found[0].contains("material/gone.md"),
        "{found:#?}"
    );
}

/// A report kept as material may quote citations that no longer resolve, and the prose of its
/// document may not. This asserts the rule that leaves material out. That the walk applies it is
/// tested in `model`.
#[test]
fn a_broken_citation_in_a_working_document_s_prose_is_reported_and_its_material_is_not_read() {
    let m = manifest();
    let quoted = "It cites `design@a-project@gone-decision`.\n";
    let tree: Vec<PathBuf> = [
        "docs/work/a-plan/README.md",
        "docs/work/a-plan/material/survey.md",
    ]
    .iter()
    .map(PathBuf::from)
    .collect();
    assert!(crate::model::listing::work_material(Path::new(
        "docs/work/a-plan/material/survey.md"
    )));
    assert!(!crate::model::listing::work_material(Path::new(
        "docs/work/a-plan/README.md"
    )));
    let anchors = Anchors::of(&m, &tree);
    let present: Vec<String> = tree.iter().map(|p| p.display().to_string()).collect();
    // What the walk would give: every file but the material.
    let docs: Vec<(&str, &str)> = vec![
        ("docs/work/a-plan/README.md", quoted),
        ("docs/work/a-plan/material/survey.md", quoted),
    ]
    .into_iter()
    .filter(|(p, _)| !crate::model::listing::work_material(Path::new(p)))
    .collect();
    assert_eq!(docs.len(), 1);
    let (found, _) = checked_under(docs, &present, &anchors);
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(
        found[0].starts_with("docs/work/a-plan/README.md:1 ")
            && found[0].contains("@gone-decision` names no entry"),
        "{found:#?}"
    );
}

/// The location decides, so a path to a document that has been deleted still gets the `work` form.
#[test]
fn a_deleted_plan_cited_by_its_path_gets_the_kind_form() {
    let m = manifest();
    let present: Vec<PathBuf> = ["docs/work", "docs/work/README.md"]
        .iter()
        .map(PathBuf::from)
        .collect();
    let anchors = Anchors::of(&m, &present);
    let text = "`path@a-project@docs/work/gone-one/` and `path@a-project@docs/work/gone-one/steps.md` and \
                    `path@a-project@docs/work/gone-one/material/run.log` are gone.\n";
    let present: Vec<String> = present.iter().map(|p| p.display().to_string()).collect();
    let (found, _) = checked_under(vec![("notes/prose.md", text)], &present, &anchors);
    assert_eq!(found.len(), 3, "{found:#?}");
    assert!(
        found
            .iter()
            .all(|f| f.contains("cites a working document by its path")
                && f.contains("`work@gone-one`")),
        "{found:#?}"
    );
}

#[test]
fn a_markdown_link_in_a_rust_doc_comment_is_rustdocs_and_not_a_navigation_row() {
    // Rustdoc resolves these against the crate's items. Judged here, every link between items would
    // be reported.
    let (found, counts) = checked_in(
        &manifest(),
        "src/lib.rs",
        "/// see [the type](notes/gone.md)\nfn f() {}\n",
        &[],
    );
    assert_eq!(found, Vec::<String>::new(), "{found:#?}");
    assert_eq!(counts.links, 0);
}

#[test]
fn a_reserved_anchor_serves_the_path_kind_alone() {
    // With any kind but a path, these two anchors name nothing.
    let (found, _) = checked_docs(
        &manifest(),
        vec![
            ("docs/design/decisions.md", head()),
            (
                "notes/a.md",
                "`design@*@a-decision` and `design@elsewhere@a-decision`\n",
            ),
        ],
        &[],
    );
    assert_eq!(found.len(), 2, "{found:#?}");
    assert!(
        found
            .iter()
            .all(|f| f.contains("no anchor of this project") && f.contains("path kind alone")),
        "{found:#?}"
    );
}

#[test]
fn the_old_forms_are_reported_as_an_anchor_in_kind_position_naming_the_kinds() {
    // Paths were once cited without a kind, and a writer may still forget it.
    let (found, _) = checked(
        &manifest(),
        "`a-project@docs/design.md`, `*@docs/design.md` and `elsewhere@foreign/x`\n",
        &[],
    );
    assert_eq!(found.len(), 3, "{found:#?}");
    for f in &found {
        assert!(
            f.contains("opens with `") && f.contains("`, an anchor, where the kind goes"),
            "{f}"
        );
        assert!(
            f.contains(&Anchors::of(&manifest(), &[] as &[std::path::PathBuf]).kinds_listed()),
            "the repair names the kinds: {f}"
        );
    }
}

#[test]
fn a_span_whose_head_is_neither_kind_nor_anchor_is_silent() {
    // None of these cites this project.
    let (found, counts) = checked(
        &manifest(),
        "`user@example.test`, `git@host:x/y.git`, `desing@another@x-y`, `@Test`, `@types/node`\n",
        &[],
    );
    assert_eq!(found, Vec::<String>::new(), "{found:#?}");
    assert_eq!(counts.references, 0);
    let (found, _) = checked(
        &manifest(),
        "a kind forgotten `@a-project@docs/a.md`\n",
        &[],
    );
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(
        found[0].contains("is malformed: the kind segment is empty"),
        "{found:#?}"
    );
}

/// The citation resolves to nothing and no list of uses holds it, so the check has to say it.
#[test]
fn a_misspelt_kind_before_an_anchor_and_an_id_is_reported_with_the_kinds() {
    let (found, counts) = checked(&manifest(), "`desing@a-project@a-decision`\n", &[]);
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(
        found[0].contains("opens with `desing`, which is no kind")
            && found[0].contains("one of goal, design, "),
        "{found:#?}"
    );
    assert_eq!(counts.references, 0);
}

/// Other tools give a word after a hash sign their own meaning, so none of these is read, even
/// where it names an entry here. See `design@check@hash-slug-span-read-by-no-lint`.
#[test]
fn a_hash_slug_span_is_read_by_no_lint_whatever_it_names() {
    let (found, counts) = checked_docs(
        &manifest(),
        vec![
            ("docs/design/decisions.md", head()),
            (
                "notes/prose.md",
                "`a-project#a-decision`, `design#a-decision`, `knowledge#a-decision`, \
                     `#a-decision`, `serde#derive`, `#include`, `#123` and R15\n",
            ),
        ],
        &[],
    );
    assert_eq!(found, Vec::<String>::new(), "{found:#?}");
    assert_eq!(
        counts.references, 0,
        "a span with a hash sign is no reference"
    );
}

#[test]
fn a_fenced_reference_is_live_and_a_placeholder_is_silent() {
    // A citation in a code block still has to resolve. An example puts its placeholders in angle
    // brackets.
    let text = "```\n`design@a-project@nothing` and `design@<component>@<slug>`\n```\n";
    let (found, counts) = checked(&manifest(), text, &[]);
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(
        found[0].contains("`design@a-project@nothing` names no entry"),
        "{found:#?}"
    );
    assert_eq!(counts.references, 1);
}

#[test]
fn the_definition_findings_belong_to_the_entity_table_and_not_to_this_check() {
    // The entity table reports misplaced and repeated definitions in phase 3, so this check must
    // not report them again.
    let (found, counts) = checked_docs(
        &manifest(),
        vec![
            (
                "docs/design/decisions.md",
                "# D\n\n## One `subject:defined-twice`\n\n## Two `subject:defined-twice`\n\n### Deep `##deep`\n",
            ),
            ("notes/a.md", "### Stray `##stray`\n"),
        ],
        &[],
    );
    assert_eq!(found, Vec::<String>::new(), "{found:#?}");
    assert_eq!(
        counts.entities, 2,
        "the area and one subject, defined twice"
    );
}

#[test]
fn the_counts_are_entities_reference_occurrences_and_links() {
    // Every occurrence of a reference is judged and counted. An entity is counted once.
    let (found, counts) = checked_docs(
        &manifest(),
        vec![
            ("docs/design/decisions.md", head()),
            (
                "docs/open-issues.md",
                "`design@a-project@a-decision` and again `design@a-project@a-decision`.\n",
            ),
            (
                "README.md",
                "`design@a-project@a-decision` a third time, and [a row](CLAUDE.md).\n",
            ),
        ],
        &["CLAUDE.md".to_string()],
    );
    assert!(found.is_empty(), "{found:#?}");
    assert_eq!(
        (counts.entities, counts.references, counts.links),
        (2, 3, 1),
        "the area and its subject are entities"
    );
}

/// A goal belongs to the owner, so its repair must not invite anybody to rename it without them.
/// The repairs for other entries must not send anybody to the owner. See
/// `design@check@an-id-used-as-a-plain-word-is-reported`.
#[test]
fn the_plain_word_repair_is_one_rename_whatever_the_kind_of_the_entry() {
    let (found, _) = checked_docs(
        &manifest(),
        vec![
            (
                "docs/design/decisions.md",
                "# Design\n\n## The decision `subject:a-decision`\n\nIt holds.\n\n\
                     ## Another decision `subject:a-mixed-slug`\n\nIt holds.\n",
            ),
            ("docs/open-issues/an-issue.md", "# An issue\n\nIt holds.\n"),
            ("docs/open-issues/a-mixed-slug.md", "# Mixed\n\nIt holds.\n"),
            ("docs/goals.md", "# Goals\n\n### A goal `##a-plain-goal`\n\nIt holds.\n"),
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
    assert!(!design.contains("ask the owner"), "{design}");
    let issue = plain("an-issue");
    assert!(issue.contains(rename), "{issue}");
    assert!(!issue.contains("its decision"), "{issue}");
    assert!(!issue.contains("ask the owner"), "{issue}");
    // A word in backticks is meant as a pointer, so the repair offers its citation and no renaming.
    // The sentence may still be about another entry that had the same id and was removed.
    let bare = found
        .iter()
        .find(|f| f.contains("`a-plain-goal` is written in backticks without its kind"))
        .unwrap_or_else(|| panic!("{found:#?}"));
    assert!(
        bare.ends_with(
            "→ write `goal@a-plain-goal`; if the sentence is about another entry that had \
             this id and was removed, say so in words and cite what replaced it, if anything did"
        ),
        "{bare}"
    );
    let goal = plain("a-plain-goal");
    assert!(
        goal.contains(
            "so that its slug is not an ordinary word; ask the owner before you \
                 rename a goal"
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
