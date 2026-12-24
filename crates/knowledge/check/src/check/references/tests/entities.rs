use super::*;

// --- table kinds -----------------------------------------------------------------

#[test]
fn a_reference_resolves_against_the_anchor_and_register_it_names() {
    // Both directions across the boundary, and a definition is owned by where its
    // document sits rather than by anything the line says.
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
    // Each area is an entity beside its subject.
    assert_eq!((counts.entities, counts.references), (4, 2));
}

#[test]
fn each_kind_resolves_in_its_own_register_and_not_in_another() {
    // The same word in the goals and alarms homes, and a reference of each kind. A
    // design reference to the word is dangling: the register is part of the key.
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
            && found[0].contains("defines no design `shared-word`"),
        "{found:#?}"
    );
}

#[test]
fn each_way_a_reference_resolves_to_nothing_is_reported_as_the_repair_it_needs() {
    // Unknown anchor, undefined id, and the two malformed counts; the anchor-lacks-
    // register arm is constructed in `entity`, no component lacking one.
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
    // Each line's finding is told by a fragment of the text its variant renders from its
    // bricks, with the anchor or the entry it names: that text is internal, and is tested here
    // as a unit of the renderer.
    at(1, "names `nowhere`, which is no anchor of this project");
    at(
        2,
        "is referenced and `a-part` defines no design `a-decision`",
    );
    at(3, "is malformed: two segments");
    at(4, "is malformed: four or more segments");
    // The unknown-anchor repair lists the anchors, which is what makes it a repair.
    assert!(
        found.iter().any(|f| f.contains("a-project, a-part")),
        "{found:#?}"
    );
}

/// The claim: a working document resolves as `work@<id>` from anywhere, and a heading in it as
/// `work@<id>@<slug>` from any authored file of a working document, its own nested ones and another
/// document's alike, whichever of its files holds the heading. An absent document or slug is a
/// finding that says which of the two is missing.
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
            && f.contains("`none-such`, which is no working document")),
        "{found:#?}"
    );
    assert!(
        found
            .iter()
            .any(|f| f.starts_with("docs/work/agent-operations/README.md:3 ")
                && f.contains("no heading of the working document `worker-execution`")),
        "{found:#?}"
    );
}

/// The claim: a working document's name in the kind position is no retired form, so an email address or a
/// git remote stays silent when a document of that name exists.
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

/// The claims of the reference arms that reach a working document another way: the generic form
/// names no copy one holds, so its files are no copy of any component; and a document
/// whose README the walk does not read defines nothing, so a reference to it dangles.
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

/// The claim: a `path` reference at a working document, refused in its own `README.md`, is reported
/// with the repair as it reads at that file, which names the relative link to the file beside
/// it, and refused elsewhere with no such clause, since
/// `design@check@links-are-navigation-rows` admits no link there.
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

/// The claim: a heading of a working document resolves from inside docs/work/ and is refused from
/// outside, where the repair cites the document whole, and the scope is judged before the slug, so
/// an undefined one cited from outside gets the same repair; and a working document carries no
/// `path` kind.
#[test]
fn a_heading_resolves_from_inside_docs_work_and_is_refused_from_outside() {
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
    ];
    let tree: Vec<PathBuf> = docs.iter().map(|(p, _)| PathBuf::from(p)).collect();
    let anchors = Anchors::of(&m, &tree);
    let present: Vec<String> = docs.iter().map(|(p, _)| p.to_string()).collect();
    let (found, _) = checked_under(docs, &present, &anchors);
    let outside: Vec<&String> = found
        .iter()
        .filter(|f| f.contains("cites a heading of the working document `a-plan` from outside"))
        .collect();
    assert_eq!(outside.len(), 2, "{found:#?}");
    assert!(
        outside[0].contains("cite the document whole as `work@a-plan`")
            && outside[0].contains("Describe the significance of #step-one"),
        "{found:#?}"
    );
    assert!(found
        .iter()
        .any(|f| f.contains("`path@a-plan@x.md`") && f.contains("by its path")));
    // An undefined slug cited from inside docs/work/ is the ordinary dangling finding, told by
    // the text its variant renders from its bricks, the document and the slug it names.
    assert!(found
        .iter()
        .any(|f| f.contains("no heading of the working document `a-plan` has the slug `no-such`")));
    assert_eq!(found.len(), 4, "{found:#?}");
}

/// The claim: a heading's slug written outside its reference form is reported inside its own
/// document, with its reference, and is silent outside docs/work/, where nothing may cite the
/// heading, per `design@model@plan-item-scope`. Mutation checked: dropping the resolution test of
/// `defined_pairs` reports the plain word in notes/prose.md.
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

/// The claim: a reference-shaped token outside backticks is reported where its kind and its
/// segments make a reference, and is silent beside a backticked reference to an issue entry
/// in its paragraph, per `design@methodology@plain-text-exceptions`; a token of the wrong
/// arity, one whose id is no id, as an address is not, one whose id has one segment, and a
/// placeholder are silent.
/// Mutations checked: ignoring `beside_issue` reports line 3; dropping the id grammar from
/// `written_reference` reports an address, under a harness kind and under a register kind.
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

/// The claim: a relative link into a working document's `material/` resolves like any other link, from the
/// document's README and from a nested file's directory alike, and one to a file the material
/// does not hold dangles: material leaves the walk and stays in the listing. A link from outside
/// the document is judged by the same rule, so docs/work/README.md reaches it too.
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

/// The claim: a broken citation in a working document's own prose is a finding, where a file of its
/// `material/` that quotes it is read by no check: the walk leaves out what
/// `listing::work_material` names, as `Model::build` does, so material never reaches this check
/// as a document. The walk itself is asserted in `model`; this asserts the rule it applies and
/// that what reaches the check from the document is judged.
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
    // The documents a walk gives: every file of the tree but the material.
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
            && found[0].contains("defines no design `gone-decision`"),
        "{found:#?}"
    );
}

/// The claim: a working document is judged by where it sits, not by whether it exists, so a path
/// citation of a deleted one, of a file under it or of its material gets the document's form too.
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
    // Resolved by rustdoc against the crate namespace; reading it as an index row would
    // report every intra-doc link. Mutation checked: with the `is_markdown` guard made
    // always true, the dangling target below is reported.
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
    // `*` and `elsewhere` are anchors for a path. Under a table kind they name nothing,
    // and the finding says which anchors do.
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
    // The migration's commonest leftover: `<anchor>@<path>`. Mutation checked: with the
    // `AnchorInKindPosition` arm pushing nothing, all three are silent.
    let (found, _) = checked(
        &manifest(),
        "`a-project@docs/design.md`, `*@docs/design.md` and `elsewhere@foreign/x`\n",
        &[],
    );
    assert_eq!(found.len(), 3, "{found:#?}");
    for f in &found {
        // The anchor-in-kind-position variant, told by the text it renders from its bricks.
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
    // An email, a remote, a typo in the kind: not candidates. The typo is the accepted
    // gap, guarded by a tripwire.
    let (found, counts) = checked(
        &manifest(),
        "`user@example.test`, `git@host:x/y.git`, `desing@a-project@x`, `@Test`\n",
        &[],
    );
    assert_eq!(found, Vec::<String>::new(), "{found:#?}");
    assert_eq!(counts.references, 0);
    // An empty head in front of a path shape is not silent: it had a check before the
    // grammar and keeps one.
    let (found, _) = checked(&manifest(), "the retired escape `@docs/a.md`\n", &[]);
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(
        found[0].contains("is malformed: the kind segment is empty"),
        "{found:#?}"
    );
}

/// The claim: a backticked `#<id>` or `<word>#<id>` is read by no lint and is no reference,
/// whatever it names: an entry of this project, under an anchor, a kind, an anchor's former
/// name or no word, and another tool's notation alike, per
/// `design@check@hash-slug-span-read-by-no-lint`. Observed failing before the lint was
/// removed: the four spans naming `a-decision` were each reported as the retired form.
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
    // One stance for every kind: the sketch names what it names, and the illustration
    // writes angle brackets.
    let text = "```\n`design@a-project@nothing` and `design@<component>@<slug>`\n```\n";
    let (found, counts) = checked(&manifest(), text, &[]);
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(
        found[0].contains("defines no design `nothing`"),
        "{found:#?}"
    );
    assert_eq!(counts.references, 1);
}

#[test]
fn the_definition_findings_belong_to_the_entity_table_and_not_to_this_check() {
    // Where a definition may sit is the entity table's finding, phase 3, which stops the
    // run before this check runs. This check still resolves against the table the
    // same build produced, so the entity count is unaffected by the move.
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
    // Occurrences for references, because every one is judged; distinct entities for
    // the table, because that is what it holds.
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

/// The claim: the plain-word finding's repair for a word meant as an ordinary term asks the
/// entry to be renamed so that its slug is not an ordinary word, whatever its kind, a design
/// head included, per `design@check@plain-word-lint`; a goal's renaming is the owner's,
/// through goal-setting, per `goal@owner-direction-and-authority`. Mutations: the repair text replaced by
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
