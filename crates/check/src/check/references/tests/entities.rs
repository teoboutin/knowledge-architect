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
                "docs/design.md",
                "### The decision `##a-decision`\n\nIt rests on `design@a-part@a-decision`.\n",
            ),
            (
                "parts/a-part/docs/design.md",
                "### The decision `##a-decision`\n\nIt rests on `design@a-project@a-decision`.\n",
            ),
        ],
        &[],
    );
    assert_eq!(found, Vec::<String>::new(), "{found:#?}");
    assert_eq!((counts.entities, counts.references), (2, 2));
}

#[test]
fn each_kind_resolves_in_its_own_register_and_not_in_another() {
    // The same word in the goals and tripwires homes, and a reference of each kind. A
    // design reference to the word is dangling: the register is part of the key.
    let (found, _) = checked_docs(
        &manifest(),
        vec![
            ("docs/goals.md", "## What it is for `##shared-word`\n"),
            ("docs/tripwires.md", "## Guarding it `##shared-word`\n"),
            (
                "notes/a.md",
                "`goal@shared-word` and `tripwire@a-project@shared-word` resolve;\n\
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
            ("docs/design.md", head()),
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

/// The claim: a spec of `specs/`, a milestone and a slice spec each resolve by their kind,
/// each in its own anchor, and an absent id in each is the ordinary dangling finding.
/// Mutation checked: `file_definitions` filing a milestone's slice specs under `plans`.
#[test]
fn the_plan_kinds_resolve_each_in_its_own_anchor() {
    let m = manifest();
    let docs = vec![
        ("docs/plans/specs/a-spec/README.md", "# A spec\n"),
        ("docs/plans/milestones/m-one/README.md", "# A milestone\n"),
        ("docs/plans/milestones/m-one/a-slice/README.md", "# A slice\n"),
        (
            "notes/prose.md",
            "`spec@plans@a-spec`, `milestone@plans@m-one` and `spec@m-one@a-slice` resolve;\n\
                 `spec@plans@none-such`, `milestone@plans@none-such` and `spec@m-one@none-such` do not.\n",
        ),
    ];
    let present: Vec<PathBuf> = docs.iter().map(|(p, _)| PathBuf::from(p)).collect();
    let anchors = Anchors::of(&m, &present);
    let present: Vec<String> = docs.iter().map(|(p, _)| p.to_string()).collect();
    let (found, counts) = checked_under(docs, &present, &anchors);
    assert_eq!(counts.references, 6, "{found:#?}");
    assert_eq!(found.len(), 3, "{found:#?}");
    assert!(found
        .iter()
        .any(|f| f.contains("`plans` defines no spec `none-such`")));
    assert!(found
        .iter()
        .any(|f| f.contains("`plans` defines no milestone `none-such`")));
    assert!(found
        .iter()
        .any(|f| f.contains("`m-one` defines no spec `none-such`")));
}

/// The claim: a milestone's name in the kind position is no retired form, so an email
/// address or a git remote stays silent when a milestone of that name exists. Mutation
/// checked: `Anchors::is_anchor_word` counting milestone anchors.
#[test]
fn a_milestone_name_in_the_kind_position_is_silent() {
    let m = manifest();
    let tree: Vec<PathBuf> = ["docs/plans/milestones/a-host/README.md"]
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

/// The claims of the reference arms that reach a plan document another way: the generic
/// form names no copy the plans anchors hold, so a spec is no copy of any component; and a
/// milestone whose README the walk does not read defines nothing, so a reference to it
/// dangles. Mutations checked: the filter on the tool's anchors removed from the `*` arm of
/// `path`; the walked-README test removed from `Entities::directory_definitions`.
#[test]
fn a_plan_document_reached_through_the_generic_form_or_out_of_the_walk_resolves_nothing() {
    let m = manifest();
    let tree: Vec<PathBuf> = [
        "docs/plans/specs/a-spec/README.md",
        "docs/plans/milestones/m-one/README.md",
        "docs/plans/milestones/m-one/a-slice/README.md",
    ]
    .iter()
    .map(PathBuf::from)
    .collect();
    let anchors = Anchors::of(&m, &tree);
    let present: Vec<String> = tree.iter().map(|p| p.display().to_string()).collect();
    // The milestone's README is in the tree and not in the walk.
    let docs = vec![
        ("docs/plans/specs/a-spec/README.md", "# A spec\n"),
        (
            "docs/plans/milestones/m-one/a-slice/README.md",
            "# A slice\n",
        ),
        (
            "notes/prose.md",
            "`path@*@specs/a-spec.md`, `path@*@a-slice.md` and `milestone@plans@m-one`.\n",
        ),
    ];
    let (found, _) = checked_under(docs, &present, &anchors);
    assert_eq!(found.len(), 3, "{found:#?}");
    assert_eq!(
        found
            .iter()
            .filter(|f| f.contains("resolves in no component"))
            .count(),
        2,
        "{found:#?}"
    );
    assert!(found
        .iter()
        .any(|f| f.contains("`plans` defines no milestone `m-one`")));
}

/// The claim: a `path` reference at a spec, refused in the spec's own `README.md`, is reported
/// with the repair as it reads at that file, which names the relative link to the file beside
/// it, and refused elsewhere with no such clause, its repair compared whole there, per
/// `design@knowledge-architect@cause-text-by-fragment-unless-absence`, since the claim is that
/// it offers no link where `design@check@links-are-navigation-rows` admits none. Mutation
/// checked, each caught: in `reported`, `Some(rel)` made `None`; and in `link_clause` of
/// `model`, the `None` arm made to add a clause.
#[test]
fn a_path_at_a_plan_refused_in_its_readme_names_the_relative_link() {
    let m = manifest();
    let docs = vec![
        (
            "docs/plans/specs/a-spec/README.md",
            "# A spec\n\nSee `path@a-spec@deliberation.md`.\n",
        ),
        ("notes/prose.md", "See `path@a-spec@deliberation.md`.\n"),
    ];
    let tree: Vec<PathBuf> = docs.iter().map(|(p, _)| PathBuf::from(p)).collect();
    let anchors = Anchors::of(&m, &tree);
    let present: Vec<String> = docs.iter().map(|(p, _)| p.to_string()).collect();
    let (found, _) = checked_under(docs, &present, &anchors);
    let link = "relative navigation link, `[deliberation.md](deliberation.md)`";
    let at = |file: &str| -> Vec<&String> {
        found
            .iter()
            .filter(|f| f.contains(file) && f.contains("carries no path kind"))
            .collect()
    };
    let readme = at("docs/plans/specs/a-spec/README.md");
    assert_eq!(readme.len(), 1, "{found:#?}");
    assert!(readme[0].contains(link), "{found:#?}");
    let prose = at("notes/prose.md");
    assert_eq!(prose.len(), 1, "{found:#?}");
    let whole = format!(
        "cite the spec as `spec@{}@a-spec`, and from inside it its items as \
             `<kind>@a-spec@<id>`; a plan document has one name, so `show` finds every citation \
             of it",
        "plans"
    );
    assert!(prose[0].ends_with(&whole), "{found:#?}");
}

/// The claim: an item of a plan resolves from inside its plan and is refused from outside
/// it, with the whole-document repair, and the scope is judged before the id, so an
/// undefined item cited from outside gets the same repair; and a spec anchor carries no
/// `path` kind. Mutations checked: the scope judged after the id lookup; a spec anchor
/// carrying `path`.
#[test]
fn an_item_resolves_from_inside_its_plan_and_is_refused_from_outside() {
    let m = manifest();
    let docs = vec![
        (
            "docs/plans/specs/a-spec/README.md",
            "# A spec\n\n## Threads\n\n### A thread `##thread-one`\n\nIt cites `thread@a-spec@thread-one` and \
                 `thread@a-spec@no-such`.\n",
        ),
        (
            "notes/prose.md",
            "`thread@a-spec@thread-one`, `thread@a-spec@none-such`, `spec@plans@a-spec` and `path@a-spec@x.md`.\n",
        ),
    ];
    let tree: Vec<PathBuf> = docs.iter().map(|(p, _)| PathBuf::from(p)).collect();
    let anchors = Anchors::of(&m, &tree);
    let present: Vec<String> = docs.iter().map(|(p, _)| p.to_string()).collect();
    let (found, _) = checked_under(docs, &present, &anchors);
    let outside: Vec<&String> = found
        .iter()
        .filter(|f| f.contains("cites an item of the plan `a-spec` from outside it"))
        .collect();
    assert_eq!(outside.len(), 2, "{found:#?}");
    assert!(
        outside[0].contains("name the item beside it in plain text as #thread-one"),
        "the name the planning skill gives an item outside its plan: {found:#?}"
    );
    assert!(found
        .iter()
        .any(|f| f
            .contains("`path@a-spec@x.md` names the spec `a-spec`, which carries no path kind")));
    // An undefined item cited from inside its plan is the ordinary dangling finding, told by
    // the text its variant renders from its bricks, the plan and the item it names.
    assert!(found
        .iter()
        .any(|f| f.contains("is referenced and `a-spec` defines no thread `no-such`")));
    assert_eq!(found.len(), 4, "{found:#?}");
}

/// The claim: an item's id written outside its reference form is reported inside its own
/// plan, with the item's reference, and is silent outside it, where no document may cite the
/// item, per `design@model@plan-item-scope`. Mutation checked: dropping the resolution test of
/// `defined_pairs` reports the plain word in notes/prose.md.
#[test]
fn an_item_id_written_plain_is_reported_inside_its_plan_alone() {
    let m = manifest();
    let docs = vec![
        (
            "docs/plans/specs/a-spec/README.md",
            "# A spec\n\n## Threads\n\n### A thread `##thread-one`\n\nThe thread-one rule, \
                 and `thread-one`.\n",
        ),
        ("notes/prose.md", "The thread-one rule, and `thread-one`.\n"),
    ];
    let tree: Vec<PathBuf> = docs.iter().map(|(p, _)| PathBuf::from(p)).collect();
    let anchors = Anchors::of(&m, &tree);
    let present: Vec<String> = docs.iter().map(|(p, _)| p.to_string()).collect();
    let (found, _) = checked_under(docs, &present, &anchors);
    assert_eq!(found.len(), 2, "{found:#?}");
    assert!(found
        .iter()
        .all(|f| f.starts_with("docs/plans/specs/a-spec/README.md:7")
            && f.contains("names `thread@a-spec@thread-one`")));
}

/// The claim: a reference-shaped token outside backticks is reported where its kind and its
/// segments make a reference, and is silent beside a backticked reference to an issue entry
/// in its paragraph, per `design@agent-skills@plain-text-exceptions`; a token of the wrong
/// arity, one whose id is no id, as an address is not, one whose id has one segment, and a
/// placeholder are silent.
/// Mutations checked: ignoring `beside_issue` reports line 3; dropping the id grammar from
/// `written_reference` reports an address, under a harness kind and under a register kind.
#[test]
fn a_reference_written_without_backticks_is_reported_except_beside_an_issue() {
    let m = manifest();
    let docs = vec![
        (
            "parts/a-part/docs/design.md",
            "# Design\n\n### A decision `##a-decision`\n",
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

/// The claim: a relative link into a milestone's `harvested/`, from a README.md outside the
/// milestone's directory, is refused as a reference to it is, its repair naming the
/// milestone: a link to a file of a harvested slice, to the slice's directory with or without
/// its trailing slash, and to `harvested/` itself; the same link from the milestone's own
/// README.md resolves. Mutations checked: `&& !doc.rel.starts_with(&f.milestone_dir)` dropped
/// from `link`, which refuses the milestone's own link; the `harvested` filter made `None`,
/// which accepts the outside links; `as_directory` made `file_part.ends_with('/')` alone,
/// which names no slice for the directory written without its slash; and `placed` made
/// `resolved.clone()`, which names no slice for the slice's directory and accepts
/// `harvested/`; each caught.
#[test]
fn a_link_into_a_harvested_slice_from_outside_its_milestone_is_refused() {
    let m = manifest();
    let tree: Vec<PathBuf> = [
        "docs/plans/README.md",
        "docs/plans/milestones/README.md",
        "docs/plans/milestones/m-one/README.md",
        "docs/plans/milestones/m-one/harvested/a-slice/README.md",
    ]
    .iter()
    .map(PathBuf::from)
    .collect();
    let anchors = Anchors::of(&m, &tree);
    // A checkout lists its directories beside its files, and the links name three of them.
    let present: Vec<String> = tree
        .iter()
        .map(|p| p.display().to_string())
        .chain(
            [
                "docs/plans/milestones/m-one",
                "docs/plans/milestones/m-one/harvested",
                "docs/plans/milestones/m-one/harvested/a-slice",
            ]
            .map(String::from),
        )
        .collect();
    let docs = vec![
        (
            "docs/plans/milestones/README.md",
            "# Milestones\n\n[A landed slice](m-one/harvested/a-slice/README.md).\n\n\
                 [Its directory](m-one/harvested/a-slice/).\n\n\
                 [Without its slash](m-one/harvested/a-slice).\n\n\
                 [The landed slices](m-one/harvested/).\n",
        ),
        (
            "docs/plans/milestones/m-one/README.md",
            "# A milestone\n\n[Its landed slice](harvested/a-slice/README.md).\n\n\
                 [Its directory](harvested/a-slice/).\n\n[Its landed slices](harvested/).\n",
        ),
    ];
    let (found, _) = checked_under(docs, &present, &anchors);
    assert_eq!(found.len(), 4, "{found:#?}");
    for (at, line) in [3, 5, 7].into_iter().enumerate() {
        assert!(
            found[at].starts_with(&format!("docs/plans/milestones/README.md:{line} "))
                && found[at].contains(
                    "cites the harvested slice `a-slice` of the milestone `m-one` from \
                         outside the milestone"
                )
                && found[at].contains("cite the milestone whole, as `milestone@plans@m-one`"),
            "{found:#?}"
        );
    }
    assert!(
        found[3].starts_with("docs/plans/milestones/README.md:9 ")
            && found[3].contains(
                "cites the harvested/ of the milestone `m-one` from outside the milestone"
            )
            && found[3].contains("cite the milestone whole, as `milestone@plans@m-one`"),
        "{found:#?}"
    );
}

/// The claim: an item a slice spec defines, cited from outside its milestone, gets the slice
/// spec as the whole-document form; one the README defines gets the milestone. Mutation
/// checked: the milestone form for every item of a milestone.
#[test]
fn an_item_cited_from_outside_names_the_document_that_defines_it() {
    let m = manifest();
    let docs = [
        (
            "docs/plans/milestones/m-one/README.md",
            "# A milestone\n\n## Threads\n\n### In the README `##in-readme`\n",
        ),
        (
            "docs/plans/milestones/m-one/a-slice/README.md",
            "# A slice\n\n## Threads\n\n### In the slice `##in-slice`\n",
        ),
        (
            "notes/prose.md",
            "`thread@m-one@in-readme` and `thread@m-one@in-slice`.\n",
        ),
    ];
    let tree: Vec<PathBuf> = docs.iter().map(|(p, _)| PathBuf::from(p)).collect();
    let anchors = Anchors::of(&m, &tree);
    let model = Model::from_documents(
        docs.iter()
            .map(|(p, t)| (PathBuf::from(p), t.to_string()))
            .collect(),
    );
    let entities = Entities::build(&model, &anchors);
    let notes = Path::new("notes/prose.md");
    let form = |id: &str| match entities.resolve_from(
        &anchors,
        &Kind::new("thread"),
        "m-one",
        id,
        Some(notes),
    ) {
        table::Resolution::OutsidePlan { form } => form,
        other => panic!("{other:?}"),
    };
    assert_eq!(form("in-readme"), "milestone@plans@m-one");
    assert_eq!(form("in-slice"), "spec@m-one@a-slice");
    // And the Undefined repair of an item names its section, not a home.
    let (found, _) = checked_under(
        vec![(
            "docs/plans/milestones/m-one/README.md",
            "# A milestone\n\nIt cites `thread@m-one@no-such`.\n",
        )],
        &[],
        &anchors,
    );
    assert!(
        found
            .iter()
            .any(|f| f.contains("defines no thread `no-such`")),
        "{found:#?}"
    );
}

/// The claim: a plan document is judged by where it sits, not by whether it exists, so a
/// citation of a deleted milestone or of a deleted slice gets the kind form too. Mutation
/// checked: `plan_document` asking the owning anchor, which a deleted milestone no longer is.
#[test]
fn a_deleted_plan_document_cited_by_its_path_gets_the_kind_form() {
    let m = manifest();
    let present: Vec<PathBuf> = ["docs/plans", "docs/plans/milestones"]
        .iter()
        .map(PathBuf::from)
        .collect();
    let anchors = Anchors::of(&m, &present);
    let text =
        "`path@plans@milestones/gone-one/` and `path@plans@milestones/gone-one/a-slice.md` and \
                    `path@plans@specs/gone-one.md` are gone.\n";
    let present: Vec<String> = present.iter().map(|p| p.display().to_string()).collect();
    let (found, _) = checked_under(vec![("notes/prose.md", text)], &present, &anchors);
    assert_eq!(found.len(), 3, "{found:#?}");
    assert!(found
        .iter()
        .all(|f| f.contains("cites a plan document by its path")));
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
            ("docs/design.md", head()),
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
            ("docs/design.md", head()),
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
                "docs/design.md",
                "### One `##defined-twice`\n\n### Two `##defined-twice`\n\n#### Deep `##deep`\n",
            ),
            ("notes/a.md", "### Stray `##stray`\n"),
        ],
        &[],
    );
    assert_eq!(found, Vec::<String>::new(), "{found:#?}");
    assert_eq!(counts.entities, 1, "one entity, defined twice");
}

#[test]
fn the_counts_are_entities_reference_occurrences_and_links() {
    // Occurrences for references, because every one is judged; distinct entities for
    // the table, because that is what it holds.
    let (found, counts) = checked_docs(
        &manifest(),
        vec![
            ("docs/design.md", head()),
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
        (1, 3, 1)
    );
}
