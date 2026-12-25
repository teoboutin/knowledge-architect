use super::sections::{frontmatter_name, NameLine};
use super::*;
use crate::finding::RenderContext;
use std::path::PathBuf;

/// Every definition finding of the table is an entity finding.
fn entity(f: &ModelFinding) -> &EntityFinding {
    match f {
        ModelFinding::Entities(found) => &found.kind,
        other => panic!("not a finding of the entity table: {other:#?}"),
    }
}

/// Each definition finding with its location.
fn located(e: &Entities) -> Vec<(String, EntityFinding)> {
    e.definition_findings()
        .iter()
        .map(|f| (f.location(), entity(f).clone()))
        .collect()
}

/// The statement a finding renders, for a test of a piece of its wording.
fn what(k: &EntityFinding) -> String {
    k.texts(&RenderContext::default()).0
}

/// The repair a finding renders, for a test of a piece of its wording.
fn action(k: &EntityFinding) -> String {
    k.texts(&RenderContext::default()).1
}

// Citations stand in these fixtures as they are, since the checker reads no string literal of its
// own source, per `design@check@checker-source-literals-are-data`.

/// A project whose root component is `a-project` with one component under `parts/`.
fn anchors() -> Anchors {
    let text = "[project]\nchecker-version = \"fixture\"\nname = \"a-project\"\ncomponents = [\"parts/a-part\"]\n\n\
         [walk]\nskip-dirs = []\nskip-files = []\n\n\
         ";
    Anchors::declared(&Manifest::parse(Path::new("/nowhere"), text).expect("a declaration"))
}

/// The project of [`anchors`] with two heading registers of its own, `alarm` at level two and
/// `refusal` at level three, over a tree holding `paths`.
fn declaring_anchors(paths: &[&str]) -> Anchors {
    let text = "[project]\nchecker-version = \"fixture\"\nname = \"a-project\"\ncomponents = [\"parts/a-part\"]\n\n\
         [registers.alarm]\nscope = \"component\"\nshape = \"heading\"\ndir = \"alarms\"\nlevel = 2\n\n[registers.refusal]\nscope = \"component\"\nshape = \"heading\"\ndir = \"refusals\"\nlevel = 3\n\n\
         [walk]\nskip-dirs = []\nskip-files = []\n\n\
         ";
    let manifest = Manifest::parse(Path::new("/nowhere"), text).expect("a declaration");
    let paths: Vec<PathBuf> = paths.iter().map(PathBuf::from).collect();
    Anchors::of(&manifest, &paths)
}

fn table(docs: Vec<(&str, &str)>) -> Entities {
    table_under(docs, &anchors())
}

/// The table of `docs` under [`declaring_anchors`] read off the documents' own paths.
fn declaring_table(docs: Vec<(&str, &str)>) -> Entities {
    let paths: Vec<&str> = docs.iter().map(|(p, _)| *p).collect();
    let anchors = declaring_anchors(&paths);
    table_under(docs, &anchors)
}

fn declaring_findings(docs: Vec<(&str, &str)>) -> Vec<(String, EntityFinding)> {
    located(&declaring_table(docs))
}

fn table_under(docs: Vec<(&str, &str)>, anchors: &Anchors) -> Entities {
    let docs = docs
        .into_iter()
        .map(|(p, t)| (PathBuf::from(p), t.to_string()))
        .collect();
    Entities::build(&Model::from_documents(mapped(docs, anchors)), anchors)
}

/// `docs` with an empty design map for each component that has no design document. Every component
/// owes one, and most tests are about another register. A fixture that writes an area supplies its
/// own map, so a missing one still shows.
fn mapped(mut docs: Vec<(PathBuf, String)>, anchors: &Anchors) -> Vec<(PathBuf, String)> {
    for component in anchors.all().iter().filter(|a| a.is_component) {
        let home = component.home_base.join("design");
        let holds = |(p, _): &(PathBuf, String)| {
            p.starts_with(&home) && p.extension().is_some_and(|e| e == "md")
        };
        if !docs.iter().any(holds) {
            docs.push((home.join("README.md"), "# Design\n".to_string()));
        }
    }
    docs
}

/// The root's design map, listing the one area [`AREA_FILE`] holds.
const MAP: (&str, &str) = (
    "docs/design/README.md",
    "# Design\n\n- `design-area@a-project@general`\n",
);

/// The document of the area `general` at the root.
const AREA_FILE: &str = "docs/design/general.md";

/// Each problem of the design hierarchy among the findings, with its location.
fn structure(found: &[(String, EntityFinding)]) -> Vec<(&str, &str)> {
    found
        .iter()
        .filter_map(|(at, f)| match f {
            EntityFinding::SubjectStructure { reason } => Some((at.as_str(), reason.as_str())),
            _ => None,
        })
        .collect()
}

/// [`mapped`] hides this finding from the other tests.
#[test]
fn every_component_owes_a_design_map() {
    let a = anchors();
    let e = Entities::build(&Model::from_documents(Vec::new()), &a);
    let found = located(&e);
    let sites: Vec<&str> = structure(&found).iter().map(|(at, _)| *at).collect();
    assert_eq!(
        sites,
        [
            "docs/design/README.md:1",
            "parts/a-part/docs/design/README.md:1"
        ]
    );
    assert_eq!(found.len(), 2, "{found:#?}");
}

/// The table of a tree of working documents, whose anchors are read off the paths of the files.
fn work_table(docs: Vec<(&str, &str)>) -> (Entities, Vec<(String, EntityFinding)>) {
    let text =
        "[project]\nchecker-version = \"fixture\"\nname = \"a-project\"\ncomponents = []\n\n\
         [walk]\nskip-dirs = []\nskip-files = []\n\n";
    let manifest = Manifest::parse(Path::new("/nowhere"), text).expect("a declaration");
    let paths: Vec<PathBuf> = docs.iter().map(|(p, _)| PathBuf::from(p)).collect();
    let anchors = Anchors::of(&manifest, &paths);
    let e = table_under(docs, &anchors);
    let found = located(&e);
    (e, found)
}

#[test]
fn working_documents_own_named_headings_at_any_depth_across_files() {
    let (e, found) = work_table(vec![
        (
            "docs/work/worker-execution/README.md",
            "# Worker execution\n\n## Overview\n",
        ),
        (
            "docs/work/worker-execution/steps/README.md",
            "# Delivery `##delivery-order`\n\n#### Later `##next-steps`\n",
        ),
        (
            "docs/work/another-plan/README.md",
            "# Also delivery `##delivery-order`\n",
        ),
    ]);
    assert!(found.is_empty(), "{found:?}");
    for (kind, anchor, id) in [
        ("work", "a-project", "worker-execution"),
        (WORK_HEADING, "worker-execution", "delivery-order"),
        (WORK_HEADING, "worker-execution", "next-steps"),
        (WORK_HEADING, "another-plan", "delivery-order"),
    ] {
        assert!(
            e.defined
                .contains_key(&(Kind::new(kind), anchor.into(), id.into())),
            "{kind}@{anchor}@{id}"
        );
    }
}

#[test]
fn a_repeated_slug_collides_across_files_and_a_refused_document_defines_none() {
    let (_, found) = work_table(vec![
        (
            "docs/work/worker-execution/README.md",
            "# Worker execution\n\n## Overview `##delivery-order`\n",
        ),
        (
            "docs/work/worker-execution/steps.md",
            "#### Later `##delivery-order`\n",
        ),
        (
            "docs/work/invalid/README.md",
            "# Invalid `##invalid-name`\n",
        ),
    ]);
    assert_eq!(
        found
            .iter()
            .filter(|(_, f)| matches!(f, EntityFinding::Duplicate { .. }))
            .count(),
        2
    );
    assert!(found
        .iter()
        .any(|(_, f)| matches!(f, EntityFinding::UnanchoredDocumentSlug { .. })));
}

fn findings(docs: Vec<(&str, &str)>) -> Vec<(String, EntityFinding)> {
    located(&table(docs))
}

#[test]
fn a_slug_in_each_register_home_defines_an_entity_of_that_kind() {
    // One slug in four registers, to show that the register is part of an entity's identity. The
    // fifth entity is the design area.
    let docs = vec![
        MAP,
        (
            AREA_FILE,
            "# General\n\n## A decision `subject:same-slug`\n### Details\n",
        ),
        ("docs/goals.md", "### A goal `##same-slug`\n"),
        ("docs/alarms.md", "## Guarding it `##same-slug`\n"),
        ("docs/refusals.md", "### A design not kept `##same-slug`\n"),
    ];
    let a = declaring_anchors(&docs.iter().map(|(p, _)| *p).collect::<Vec<_>>());
    let e = table_under(docs, &a);
    assert_eq!(e.len(), 5);
    assert!(e.defines(&Kind::new("design-area"), "a-project", "general"));
    assert!(e.definition_findings().is_empty(), "{:#?}", e.findings);
    // The level is the register's own, so a level-three heading is an entry here.
    let unslugged = declaring_table(vec![("docs/refusals.md", "### A design not kept\n")]);
    assert_eq!(
        unslugged.definition_findings().len(),
        1,
        "{:#?}",
        unslugged.findings
    );
    for kind in ["design", "goal", "alarm", "refusal"] {
        assert_eq!(
            e.resolve(&a, &Kind::new(kind), "a-project", "same-slug"),
            Resolution::Resolved,
            "{kind}"
        );
    }
    assert_eq!(
        e.resolve(&a, &Kind::new("design"), "a-project", "other"),
        Resolution::Undefined
    );
}

#[test]
fn a_file_register_defines_one_entity_per_entry_file_named_by_its_basename() {
    // The README and the index at the top are no entries. A file in a group is one.
    let e = table(vec![
        ("docs/open-issues/README.md", "# Open issues\n"),
        ("docs/open-issues/index.md", "# Index\n"),
        ("docs/open-issues/a-defect.md", "# A defect\n"),
        ("docs/open-issues/a-group/another-one.md", "# Another\n"),
    ]);
    assert_eq!(e.len(), 2, "{:#?}", e.defined);
    let a = anchors();
    for id in ["a-defect", "another-one"] {
        assert_eq!(
            e.resolve(&a, &Kind::new("issue"), "a-project", id),
            Resolution::Resolved,
            "{id}"
        );
    }
    assert!(e.definition_findings().is_empty(), "{:#?}", e.findings);
}

#[test]
fn an_entry_whose_basename_no_reference_can_spell_defines_nothing_and_is_reported() {
    // `index` passes a pattern of lower-case words, so only the rule of two segments refuses it.
    for at in [
        "docs/open-issues/a-group/README.md",
        "docs/open-issues/a-group/index.md",
        "docs/open-issues/Not_An_Id.md",
    ] {
        let found = findings(vec![(at, "# Not an entry name\n")]);
        assert_eq!(found.len(), 1, "{at}: {found:#?}");
        assert!(
            matches!(
                &found[0].1,
                EntityFinding::UnspellableEntryFile { register, .. } if register == "issue"
            ),
            "{at}: {found:#?}"
        );
        assert_eq!(
            table(vec![(at, "# Not an entry name\n")]).len(),
            0,
            "{at} must define nothing"
        );
    }
}

#[test]
fn a_directory_home_defines_in_its_subdocuments_and_not_in_its_readme() {
    // Goals, to show that the rule holds for other registers than design.
    let e = table(vec![
        ("docs/goals/one.md", "### A goal `##in-a-subdocument`\n"),
        ("docs/goals/README.md", "### A goal `##in-the-readme`\n"),
    ]);
    assert_eq!(e.len(), 1);
    let found = findings(vec![(
        "docs/goals/README.md",
        "### A goal `##in-the-readme`\n",
    )]);
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(
        matches!(
            &found[0].1,
            EntityFinding::MisplacedSlug { id, at: Misplacement::DirectoryReadme(dir), .. }
                if id == "in-the-readme" && dir == Path::new("docs/goals")
        ),
        "{found:#?}"
    );
}

#[test]
fn a_slug_outside_every_home_is_misplaced_and_defines_nothing() {
    let e = table(vec![("notes/a.md", "### A decision `##stray`\n")]);
    assert_eq!(e.len(), 0, "a misplaced slug defines nothing");
    let found = findings(vec![("notes/a.md", "### A decision `##stray`\n")]);
    assert_eq!(found.len(), 1, "{found:#?}");
    assert_eq!(found[0].0, "notes/a.md:1", "{found:#?}");
    assert!(
        matches!(
            &found[0].1,
            EntityFinding::MisplacedSlug { at: Misplacement::NoHome { file, owner }, .. }
                if file == Path::new("notes/a.md") && owner == "a-project"
        ),
        "{found:#?}"
    );
    // A file named like a home, in a directory that is no anchor's docs/.
    let found = findings(vec![("notes/docs/goals.md", "### A goal `##stray`\n")]);
    assert_eq!(found.len(), 1, "{found:#?}");
    // Version 0.12 kept designs, principles and assumptions in these files. An entry left behind
    // has to be reported, or its content is lost to every reader.
    for retired in ["design", "principles", "assumptions"] {
        let at = format!("parts/a-part/docs/{retired}.md");
        let docs = vec![(at.as_str(), "### An entry `##left-behind`\n")];
        let e = table(docs.clone());
        assert_eq!(e.len(), 0, "{at}");
        let found = located(&e);
        assert!(
            matches!(
                found.as_slice(),
                [(site, EntityFinding::MisplacedSlug { at: Misplacement::NoHome { .. } | Misplacement::FormerDeclaration(_), .. })]
                    if *site == format!("{at}:1")
            ),
            "{found:#?}"
        );
    }
    // The entries of a file register are files, so a slug inside one defines nothing.
    let found = findings(vec![(
        "docs/open-issues/an-entry.md",
        "### A decision `##stray`\n",
    )]);
    assert_eq!(found.len(), 1, "{found:#?}");
}

#[test]
fn a_slug_at_the_wrong_heading_level_or_at_a_line_head_is_misplaced_even_in_a_home() {
    for (line, why) in [
        ("# A title `##deep`\n", Misplacement::Level(1)),
        // One level off the goal register's level three, above and below.
        ("## A grouping `##deep`\n", Misplacement::Level(2)),
        ("#### A deep heading `##deep`\n", Misplacement::Level(4)),
        ("##### A deeper heading `##deep`\n", Misplacement::Level(5)),
        ("`##deep` — **The statement.**\n", Misplacement::LineHead),
        ("as `##deep` records\n", Misplacement::Inline),
        // A table cell defines nothing, in any column.
        ("| A decision in a row | `##deep` |\n", Misplacement::Cell),
        ("| `##deep` | A decision in a row |\n", Misplacement::Cell),
    ] {
        let e = table(vec![("docs/goals.md", line)]);
        assert_eq!(e.len(), 0, "{line:?} must define nothing");
        let found = findings(vec![("docs/goals.md", line)]);
        assert_eq!(found.len(), 1, "{line:?}: {found:#?}");
        assert!(
            matches!(
                &found[0].1,
                EntityFinding::MisplacedSlug { id, at, .. } if id == "deep" && *at == why
            ),
            "{line:?}: {found:#?}"
        );
        let w = what(&found[0].1);
        assert!(
            w.contains("`##deep` is written") && w.contains("and defines nothing"),
            "{line:?}: {found:#?}"
        );
    }
}

#[test]
fn a_slug_is_judged_against_the_level_of_the_register_whose_home_holds_it() {
    // Level three defines in the goals home and is misplaced in the alarms home, whose level is
    // two.
    let e = declaring_table(vec![
        ("docs/goals.md", "### A goal `##at-three`\n"),
        ("docs/alarms.md", "## Guarding it `##at-two`\n"),
    ]);
    assert_eq!(e.len(), 2);
    assert!(e.definition_findings().is_empty(), "{:#?}", e.findings);
    let e = declaring_table(vec![("docs/alarms.md", "### Guarding it `##at-three`\n")]);
    assert_eq!(e.len(), 0);
    let found = whats(&e);
    assert_eq!(found.len(), 1, "{found:#?}");
    let EntityFinding::MisplacedSlug { at, homes, .. } = &found[0] else {
        panic!("not a misplaced slug: {found:#?}");
    };
    assert_eq!(*at, Misplacement::Level(3), "{found:#?}");
    // The repair names the level to move the slug to.
    assert!(
        homes
            .iter()
            .any(|h| h.register == "alarm" && h.level == Some(2)),
        "{found:#?}"
    );
    // In the goals home, a level-two heading is the title of a group.
    let e = table(vec![("docs/goals.md", "## A goal `##at-two`\n")]);
    assert_eq!(e.len(), 0);
    let found = whats(&e);
    assert_eq!(found.len(), 1, "{found:#?}");
    let EntityFinding::MisplacedSlug { at, homes, .. } = &found[0] else {
        panic!("not a misplaced slug: {found:#?}");
    };
    assert_eq!(*at, Misplacement::Level(2), "{found:#?}");
    assert!(
        homes
            .iter()
            .any(|h| h.register == "goal" && h.level == Some(3)),
        "{found:#?}"
    );
}

#[test]
fn a_heading_at_the_register_level_with_no_slug_is_a_finding_and_no_other_is() {
    let goals = findings(vec![(
        "docs/goals.md",
        "## Group\n### Missing slug\n#### Detail\n",
    )]);
    assert!(
        matches!(goals.as_slice(), [(site, EntityFinding::UnsluggedEntry { level: 3, register, .. })]
        if site == "docs/goals.md:2" && register == "goal"),
        "{goals:#?}"
    );
    let found = declaring_findings(vec![("docs/alarms.md", "## Guarding it\n")]);
    assert_eq!(found.len(), 1, "{found:#?}");
    assert_eq!(
        found[0],
        (
            "docs/alarms.md:1".to_string(),
            EntityFinding::UnsluggedEntry {
                level: 2,
                text: "Guarding it".to_string(),
                register: "alarm".to_string(),
            }
        )
    );
    let w = what(&found[0].1);
    assert!(
        w.contains("heading \"Guarding it\"")
            && w.contains("in a home of the alarm register carries no slug"),
        "{found:#?}"
    );
    assert_eq!(
        declaring_table(vec![("docs/alarms.md", "## Guarding it\n")]).len(),
        0
    );
    // In a design area, level two owes an identifier. The title and the headings inside a subject
    // owe none.
    let found = findings(vec![
        MAP,
        (
            AREA_FILE,
            "# General\n\n## Lost its identifier\n\n### Detail\n\n## Kept `subject:kept-one`\n\n\
             ### Detail\n\n#### Finer detail\n",
        ),
    ]);
    assert_eq!(found.len(), 1, "{found:#?}");
    let [(site, reason)] = structure(&found)[..] else {
        panic!("{found:#?}");
    };
    assert_eq!(site, "docs/design/general.md:3");
    assert!(reason.contains("subject identifier"), "{reason}");
}

#[test]
fn an_indented_heading_is_judged_like_any_other() {
    // Markdown takes up to three spaces before a heading. Reading only unindented ones would let
    // this entry vanish without a finding.
    let found = findings(vec![("docs/goals.md", "   ### Indented and unslugged\n")]);
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(
        matches!(
            &found[0].1,
            EntityFinding::UnsluggedEntry { level: 3, register, .. } if register == "goal"
        ),
        "{found:#?}"
    );
    // The same for a subject, which defines when it is indented and still owes its identifier.
    let docs = vec![
        MAP,
        (
            AREA_FILE,
            "# General\n\n   ## Indented `subject:indented-one`\n### Details\n\n   ## Unmarked\n",
        ),
    ];
    let e = table(docs);
    assert!(e.defines(&Kind::new("design"), "a-project", "indented-one"));
    let found = located(&e);
    assert_eq!(found.len(), 1, "{found:#?}");
    assert_eq!(structure(&found)[0].0, "docs/design/general.md:6");
}

#[test]
fn a_reference_on_an_unslugged_heading_is_not_its_slug() {
    // A heading that cites what it guards could be taken for one that has its slug.
    let found = declaring_findings(vec![(
        "docs/alarms.md",
        "## Guarding `design@a-project@a-decision`\n",
    )]);
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(
        matches!(
            &found[0].1,
            EntityFinding::UnsluggedEntry { level: 2, register, .. } if register == "alarm"
        ),
        "{found:#?}"
    );
}

#[test]
fn a_rust_file_under_a_directory_home_is_no_register_document() {
    // A heading in a doc comment is no entry, whatever directory the file is in. Without this, an
    // example beside the documents would owe slugs.
    for at in ["docs/goals/example.rs", "docs/design/example.rs"] {
        let e = table(vec![(
            at,
            "//! ### A heading in a doc comment\n//! ### Another `##from-rust`\nfn f() {}\n",
        )]);
        assert_eq!(e.len(), 0, "{at}: {:#?}", e.defined);
        let found = whats(&e);
        assert_eq!(found.len(), 1, "{at}: {found:#?}");
        assert!(
            matches!(
                &found[0],
                EntityFinding::MisplacedSlug {
                    at: Misplacement::NoHome { .. },
                    ..
                }
            ),
            "{at}: {found:#?}"
        );
    }
}

#[test]
fn the_findings_of_one_document_come_in_line_order() {
    // Two passes produce these findings, and a reader goes through the file from top to bottom.
    let found = findings(vec![(
        "docs/goals.md",
        "#### Deep `##a-deep-one`\n\n### No slug\n\n#### Deep `##another`\n",
    )]);
    let lines: Vec<&str> = found.iter().map(|(at, _)| at.as_str()).collect();
    assert_eq!(
        lines,
        vec!["docs/goals.md:1", "docs/goals.md:3", "docs/goals.md:5"],
        "{found:#?}"
    );
}

#[test]
fn the_readme_of_a_directory_home_owes_no_slug() {
    // The README introduces the entries and is none itself.
    let found = findings(vec![
        ("docs/goals/README.md", "# Goals\n\n### How to read them\n"),
        ("docs/design/README.md", "# Design\n\n### How to read it\n"),
        ("docs/alarms/README.md", "# Alarms\n\n## How to read them\n"),
    ]);
    assert!(found.is_empty(), "{found:#?}");
    // A file that is no home owes nothing either.
    assert!(findings(vec![("notes/a.md", "### A heading\n")]).is_empty());
}

#[test]
fn a_declared_register_is_judged_at_the_level_it_declares() {
    // No built-in register uses level five, so this fails if the levels are compiled in or deep
    // headings are not read.
    let text =
        "[project]\nhandbook = 'v1'\nchecker-version = \"fixture\"\nname = \"a-project\"\ncomponents = []\n\n\
         [registers.note]\nscope = \"component\"\nshape = \"heading\"\ndir = \"notes\"\n\
         level = 5\n\n\
         [walk]\nskip-dirs = []\nskip-files = []\n\n\
         ";
    let m = Manifest::parse(Path::new("/nowhere"), text).expect("a declaration");
    assert!(m.complaints().is_empty(), "{:#?}", m.complaints());
    let a = Anchors::declared(&m);
    let e = table_under(
        vec![(
            "docs/notes.md",
            "# Notes\n\n##### A note `##a-note`\n\n### Too shallow `##shallow`\n\n\
             ##### No slug\n",
        )],
        &a,
    );
    assert_eq!(
        e.resolve(&a, &Kind::new("note"), "a-project", "a-note"),
        Resolution::Resolved
    );
    let found = located(&e);
    assert_eq!(found.len(), 2, "{found:#?}");
    assert!(
        found.iter().any(|(at, k)| at == "docs/notes.md:5"
            && matches!(
                k,
                EntityFinding::MisplacedSlug {
                    at: Misplacement::Level(3),
                    ..
                }
            )),
        "{found:#?}"
    );
    assert!(
        found.iter().any(|(at, k)| at == "docs/notes.md:7"
            && matches!(k, EntityFinding::UnsluggedEntry { level: 5, .. })),
        "{found:#?}"
    );
}

#[test]
fn a_register_declared_at_level_six_sees_its_headings() {
    // The deepest level Markdown has.
    let text =
        "[project]\nhandbook = 'v1'\nchecker-version = \"fixture\"\nname = \"a-project\"\ncomponents = []\n\n\
         [registers.note]\nscope = \"component\"\nshape = \"heading\"\ndir = \"notes\"\n\
         level = 6\n\n\
         [walk]\nskip-dirs = []\nskip-files = []\n\n\
         ";
    let m = Manifest::parse(Path::new("/nowhere"), text).expect("a declaration");
    let a = Anchors::declared(&m);
    let e = table_under(
        vec![(
            "docs/notes.md",
            "###### A note `##a-note`\n\n###### No slug\n",
        )],
        &a,
    );
    assert_eq!(e.len(), 1);
    assert_eq!(e.definition_findings().len(), 1, "{:#?}", e.findings);
    assert!(
        matches!(
            entity(&e.definition_findings()[0]),
            EntityFinding::UnsluggedEntry { level: 6, .. }
        ),
        "{:#?}",
        e.findings
    );
}

#[test]
fn a_definition_belongs_to_the_deepest_anchor_holding_its_document() {
    let area = "# General\n\n## A decision `subject:a-word`\n### Details\n";
    let e = table(vec![
        MAP,
        (AREA_FILE, area),
        (
            "parts/a-part/docs/design/README.md",
            "# Design\n\n- `design-area@a-part@general`\n",
        ),
        ("parts/a-part/docs/design/general.md", area),
    ]);
    assert_eq!(e.of_kind(&Kind::new("design")).len(), 2);
    assert_eq!(
        e.len(),
        4,
        "two anchors, each with its subject and its area"
    );
    assert!(e.definition_findings().is_empty());
    let a = anchors();
    assert_eq!(
        e.resolve(&a, &Kind::new("design"), "a-part", "a-word"),
        Resolution::Resolved
    );
    assert_eq!(
        e.resolve(&a, &Kind::new("design"), "a-project", "a-word"),
        Resolution::Resolved
    );
}

#[test]
fn two_definitions_in_one_instance_are_a_finding_at_each_site() {
    let twice = |named: &str, file: &str, line: u32, other: u32| {
        (
            format!("{file}:{line}"),
            EntityFinding::Duplicate {
                named: named.to_string(),
                others: vec![Site {
                    file: PathBuf::from(file),
                    line: other,
                }],
            },
        )
    };
    let subject = "# General\n\n## One `subject:twice-defined`\n### Details\n";
    let e = table(vec![
        (
            "docs/goals.md",
            "### One `##twice-defined`\n\n### Two `##twice-defined`\n",
        ),
        MAP,
        (AREA_FILE, subject),
    ]);
    // Each names the entity as a citation spells it, and the other site.
    let goal = |line, other| twice("goal@twice-defined", "docs/goals.md", line, other);
    assert_eq!(located(&e), vec![goal(1, 3), goal(3, 1)]);
    // Two copies of one entry and two entries that share an id need different repairs, so the text
    // has to give both.
    assert!(
        whats(&e).iter().all(|k| {
            matches!(k, EntityFinding::Duplicate { .. })
            && action(k).contains(
                "where they are two entries, give one a new id, and the references meant for it"
            )
        }),
        "{:#?}",
        e.definition_findings()
    );
    // Two subjects of one register are told in the same way, beside the hierarchy's own problem at
    // the second.
    let found = findings(vec![
        MAP,
        (
            AREA_FILE,
            &format!("{subject}## Two `subject:twice-defined`\n### Details\n"),
        ),
    ]);
    let duplicates: Vec<_> = found
        .iter()
        .filter(|(_, f)| matches!(f, EntityFinding::Duplicate { .. }))
        .cloned()
        .collect();
    let design = |line, other| twice("design@a-project@twice-defined", AREA_FILE, line, other);
    assert_eq!(duplicates, vec![design(3, 5), design(5, 3)]);
    assert!(
        structure(&found)
            .iter()
            .all(|(at, _)| *at == "docs/design/general.md:5"),
        "{found:#?}"
    );
}

/// Each hierarchy is sound by itself, so only the project-wide identity shows that a citation would
/// have two targets.
#[test]
fn a_declaration_embedded_in_two_components_is_a_duplicate() {
    let area = "# General\n\n## A decision `subject:a-word`\n\
                ### Reuse the reader `principle:shared-rule`\n";
    let docs = vec![
        MAP,
        (AREA_FILE, area),
        (
            "parts/a-part/docs/design/README.md",
            "# Design\n\n- `design-area@a-part@general`\n",
        ),
        ("parts/a-part/docs/design/general.md", area),
    ];
    let e = table(docs);
    let found = located(&e);
    let sites: Vec<&str> = found
        .iter()
        .map(|(at, f)| {
            assert!(
                matches!(f, EntityFinding::Duplicate { named, others }
                    if named == "principle@shared-rule" && others.len() == 1),
                "{f:#?}"
            );
            at.as_str()
        })
        .collect();
    assert_eq!(
        sites,
        [
            "docs/design/general.md:4",
            "parts/a-part/docs/design/general.md:4"
        ]
    );
}

#[test]
fn a_misplaced_definition_does_not_count_toward_a_duplicate() {
    // It defines nothing, so it cannot collide with the one that does.
    let found = findings(vec![
        MAP,
        (
            AREA_FILE,
            "# General\n\n## One `subject:just-once`\n### Details\n",
        ),
        ("notes/a.md", "### One `##just-once`\n"),
    ]);
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(
        matches!(
            &found[0],
            (place, EntityFinding::MisplacedSlug { id, at: Misplacement::NoHome { .. }, .. })
                if place == "notes/a.md:1" && id == "just-once"
        ),
        "{found:#?}"
    );
}

/// Each anchored spelling has to be refused with a repair. Read as ordinary text, it would be a
/// dangling citation that nobody reports.
#[test]
fn a_root_register_is_read_with_no_anchor_and_its_anchored_forms_are_malformed() {
    let a = anchors();
    assert_eq!(
        candidate("goal@be-fast", &a),
        Candidate::Reference {
            kind: Kind::new("goal"),
            anchor: "a-project",
            id: "be-fast"
        }
    );
    assert_eq!(
        candidate("register@goal", &a),
        Candidate::Reference {
            kind: Kind::register(),
            anchor: "a-project",
            id: "goal"
        }
    );
    for span in [
        "goal@a-project@be-fast",
        "goal@a-part@be-fast",
        "goal@*@be-fast",
        "register@a-project@goal",
        "register@*@goal",
    ] {
        let Candidate::Malformed { repair, .. } = candidate(span, &a) else {
            panic!("{span} is not malformed: {:?}", candidate(span, &a));
        };
        assert!(repair.contains("with no anchor"), "{span}: {repair}");
    }
    let Candidate::Malformed { why, .. } = candidate("goal@", &a) else {
        panic!("an empty id is not malformed");
    };
    assert_eq!(why, "the id segment is empty");
    // Every other register keeps its anchor.
    assert!(matches!(
        candidate("design@a-project", &a),
        Candidate::Malformed { .. }
    ));
    assert!(matches!(
        candidate("register@design", &a),
        Candidate::Malformed { .. }
    ));
}

/// A citation of the register home they once had is told where they are read today.
#[test]
fn embedded_declarations_are_cited_with_no_anchor_and_have_no_register_home() {
    let a = anchors();
    for kind in ["principle", "assumption"] {
        assert_eq!(
            candidate(&format!("{kind}@be-fast"), &a),
            Candidate::Reference {
                kind: Kind::new(kind),
                anchor: "a-project",
                id: "be-fast"
            }
        );
        assert_eq!(
            spelled(kind, "a-project", "be-fast"),
            format!("{kind}@be-fast")
        );
        for span in [
            format!("{kind}@a-project@be-fast"),
            format!("{kind}@a-part@be-fast"),
            format!("{kind}@*@be-fast"),
        ] {
            let Candidate::Malformed { repair, .. } = candidate(&span, &a) else {
                panic!("{span} is not malformed: {:?}", candidate(&span, &a));
            };
            assert!(repair.contains("with no anchor"), "{span}: {repair}");
        }
        for span in [format!("register@{kind}"), format!("register@{kind}#top")] {
            let Candidate::Malformed { repair, .. } = candidate(&span, &a) else {
                panic!("{span} is not malformed: {:?}", candidate(&span, &a));
            };
            assert!(repair.contains(&format!("{kind}@<id>")), "{span}: {repair}");
        }
    }
}

/// Messages print these, so a wrong form would send the reader to a citation the checker refuses.
#[test]
fn spelled_writes_the_root_s_register_with_no_anchor() {
    assert_eq!(spelled("goal", "a-project", "be-fast"), "goal@be-fast");
    assert_eq!(spelled("register", "a-project", "goal"), "register@goal");
    assert_eq!(spelled("register", "*", "goal"), "register@goal");
    assert_eq!(
        spelled("register", "a-project", "design"),
        "register@a-project@design"
    );
    assert_eq!(spelled("design", "a-part", "x-y"), "design@a-part@x-y");
    assert_eq!(spelled("skill", "", "a-skill"), "skill@a-skill");
    assert_eq!(
        spelled("skill", "a-skill", "a-slug"),
        "skill@a-skill@a-slug"
    );
}

#[test]
fn the_candidate_rule_admits_a_kind_or_an_anchor_at_the_head_and_nothing_else() {
    let a = anchors();
    assert_eq!(
        candidate("design@a-project@x-y", &a),
        Candidate::Reference {
            kind: Kind::new("design"),
            anchor: "a-project",
            id: "x-y"
        }
    );
    // Forms that older records used.
    for span in ["a-project@docs/x.md", "*@docs/x.md", "elsewhere@x"] {
        assert!(
            matches!(candidate(span, &a), Candidate::AnchorInKindPosition { .. }),
            "{span}"
        );
    }
    // An address, a remote, a misspelt kind before no anchor or before no id, an annotation, a scoped package and the import line of
    // an instruction file are ordinary text.
    for span in [
        "user@example.test",
        "git@host:x/y.git",
        "desing@elsewhere-else@x-y",
        "desing@a-project@1.0",
        "@Test",
        "@types/node",
        "@types/node@22.1.0",
        "@docs/x.md",
    ] {
        assert_eq!(candidate(span, &a), Candidate::NotOne, "{span}");
    }
    // Before an anchor and an id or an area's path, the word was meant as a kind.
    for span in [
        "desing@a-project@x-y",
        "arg@a-part@x-y",
        "desing-area@a-project@one/two",
    ] {
        let head = span.split('@').next().unwrap();
        assert_eq!(
            candidate(span, &a),
            Candidate::UnknownKind { head },
            "{span}"
        );
    }
    // An empty head before an anchor is a pointer whose kind is missing. Left alone, no check would
    // read it.
    for span in ["@a-project@docs/x.md", "@*@docs/x.md", "@a-part@x-y"] {
        assert!(
            matches!(candidate(span, &a), Candidate::Malformed { .. }),
            "{span}"
        );
    }
}

#[test]
fn a_declared_register_becomes_a_kind_the_candidate_rule_admits() {
    // A project's own register is a kind like the built-in ones, so nothing here may depend on a
    // fixed list.
    let text =
        "[project]\nhandbook = 'v1'\nchecker-version = \"fixture\"\nname = \"a-project\"\ncomponents = []\n\n\
         [locations.notes]\npath = \"notes\"\nregisters = [\"reading\", \"alarm\"]\n\n\
         [registers.reading]\nscope = \"opt-in\"\nshape = \"file\"\ndir = \"readings\"\n\n\
         [walk]\nskip-dirs = []\nskip-files = []\n\n\
         ";
    let m = Manifest::parse(Path::new("/nowhere"), text).expect("a declaration");
    let a = Anchors::declared(&m);
    assert!(a.kinds_listed().contains("reading"));
    assert_eq!(
        candidate("reading@notes@a-reading", &a),
        Candidate::Reference {
            kind: Kind::new("reading"),
            anchor: "notes",
            id: "a-reading"
        }
    );
    // A location keeps its homes under its own path, with no docs/ between.
    let e = table_under(vec![("notes/readings/a-reading.md", "# A reading\n")], &a);
    assert_eq!(
        e.resolve(&a, &Kind::new("reading"), "notes", "a-reading"),
        Resolution::Resolved
    );
    // It carries only the registers it names, and the answer says who carries the other.
    assert_eq!(
        e.resolve(&a, &Kind::new("design"), "notes", "anything"),
        Resolution::AnchorLacksRegister {
            carriers: vec!["a-project".to_string()]
        }
    );
}

#[test]
fn a_location_inside_a_component_owns_the_documents_under_it() {
    // If the root owned this file, every entry in the location would be reported as misplaced.
    let text =
        "[project]\nhandbook = 'v1'\nchecker-version = \"fixture\"\nname = \"a-project\"\ncomponents = []\n\n\
         [locations.notes]\npath = \"notes\"\nregisters = [\"alarm\"]\n\n\
         [registers.alarm]\nscope = \"component\"\nshape = \"heading\"\ndir = \"alarms\"\nlevel = 2\n\n\
         [walk]\nskip-dirs = []\nskip-files = []\n\n\
         ";
    let m = Manifest::parse(Path::new("/nowhere"), text).expect("a declaration");
    let a = Anchors::of(
        &m,
        &[
            PathBuf::from("notes/alarms.md"),
            PathBuf::from("docs/alarms.md"),
        ],
    );
    let e = table_under(
        vec![
            ("notes/alarms.md", "## Guarding it `##an-alarm`\n"),
            ("docs/alarms.md", "# Alarms\n"),
        ],
        &a,
    );
    assert!(
        e.definition_findings().is_empty(),
        "{:#?}",
        e.definition_findings()
    );
    assert_eq!(
        e.resolve(&a, &Kind::new("alarm"), "notes", "an-alarm"),
        Resolution::Resolved
    );
    // The two anchors hold separate instances of one register.
    assert_eq!(
        e.resolve(&a, &Kind::new("alarm"), "a-project", "an-alarm"),
        Resolution::Undefined
    );
}

#[test]
fn segmentation_takes_three_segments_except_that_a_path_may_hold_an_at_sign() {
    // A path may hold `@`, so its id is not split.
    let a = anchors();
    assert_eq!(
        candidate("path@a-project@notes/a@b.md", &a),
        Candidate::Reference {
            kind: Kind::path(),
            anchor: "a-project",
            id: "notes/a@b.md"
        }
    );
    for span in [
        "design@a-project",
        "design@a-project@x@y",
        "design@@x",
        "design@a-project@",
        "path@a-project",
        "path@@x",
        "path@a-project@",
    ] {
        assert!(
            matches!(candidate(span, &a), Candidate::Malformed { .. }),
            "{span}"
        );
    }
}

#[test]
fn each_way_a_reference_resolves_to_nothing_is_told_apart() {
    // Every component carries `design`, so the anchor that lacks it has to be built by hand.
    let base = anchors();
    let root = base.by_name("a-project").expect("the root").clone();
    let bare = Anchor::location("bare", Path::new("bare"), vec!["alarm".to_string()]);
    let a = Anchors::from_list(vec![root, bare], base.registers().clone());
    let e = table_under(
        vec![
            MAP,
            (
                AREA_FILE,
                "# General\n\n## A decision `subject:a-word`\n### Details\n",
            ),
        ],
        &a,
    );
    assert_eq!(
        e.resolve(&a, &Kind::new("design"), "nowhere", "a-word"),
        Resolution::UnknownAnchor
    );
    assert_eq!(
        e.resolve(&a, &Kind::new("design"), "bare", "a-word"),
        Resolution::AnchorLacksRegister {
            carriers: vec!["a-project".to_string()]
        }
    );
    assert_eq!(
        e.resolve(&a, &Kind::new("design"), "a-project", "other"),
        Resolution::Undefined
    );
    assert_eq!(
        e.resolve(&a, &Kind::new("design"), "a-project", "a-word"),
        Resolution::Resolved
    );
    // Every anchor but a working document carries `path`, whatever its registers.
    assert!(a.by_name("bare").unwrap().carries(&Kind::path()));
}

#[test]
fn the_required_document_set_carries_each_shape_with_its_kind() {
    // Introductions and retired listings are optional, so a path to one is checked like any other.
    let a = declaring_anchors(&[]);
    assert_eq!(a.required_kind("README.md"), Some(false));
    assert_eq!(a.required_kind("docs/refusals-elsewhere.md"), None);
    assert_eq!(a.required_kind("docs/open-issues/README.md"), None);
    assert_eq!(a.required_kind("docs/open-issues/index.md"), None);
    for home in [
        "docs/refusals.md",
        "docs/refusals",
        "docs/alarms.md",
        "docs/design",
        "docs/open-issues",
        "docs/alarms/README.md",
    ] {
        assert_eq!(a.required_kind(home), None, "{home}");
        assert!(a.generic_home_target(home).is_some(), "{home}");
    }
    // The root alone carries goals. A path to their home under `*` is still a home, and is told to
    // use the `register` form.
    for home in ["docs/goals.md", "docs/goals", "docs/goals/README.md"] {
        assert_eq!(a.required_kind(home), None, "{home}");
        assert!(a.generic_home_target(home).is_some(), "{home}");
    }
    // A file register has no single-file shape, and a subdocument is no home.
    assert_eq!(a.required_kind("docs/open-issues.md"), None);
    assert!(a.generic_home_target("docs/open-issues.md").is_none());
    assert!(a
        .generic_home_target("docs/open-issues/README.md")
        .is_none());
    assert_eq!(a.required_kind("docs/design/one.md"), None);
    assert!(a.generic_home_target("docs/design/one.md").is_none());
    assert_eq!(a.required_kind("src/lib.rs"), None);
}

#[test]
fn the_deepest_anchor_wins_and_a_component_wins_a_tie() {
    // The manifest refuses two anchors at one path. Until that is repaired the component keeps its
    // documents, or every slug in them would be reported as misplaced.
    let a = anchors();
    assert_eq!(
        a.owning(Path::new("parts/a-part/docs/design.md")).name,
        "a-part"
    );
    assert_eq!(a.owning(Path::new("docs/design.md")).name, "a-project");
    let base = anchors();
    let root = base.by_name("a-project").expect("the root").clone();
    let shadow = Anchor::location("shadow", Path::new(""), vec!["issue".to_string()]);
    let tied = Anchors::from_list(vec![root, shadow], base.registers().clone());
    assert_eq!(tied.owning(Path::new("docs/design.md")).name, "a-project");
}

#[test]
fn a_register_whose_name_merely_ends_in_the_path_word_is_not_the_path_kind() {
    let text =
        "[project]\nhandbook = 'v1'\nchecker-version = \"fixture\"\nname = \"a-project\"\ncomponents = []\n\n\
         [registers.subpath]\nscope = \"opt-in\"\nshape = \"file\"\ndir = \"subpaths\"\n\n\
         [walk]\nskip-dirs = []\nskip-files = []\n\n\
         ";
    let m = Manifest::parse(Path::new("/nowhere"), text).expect("a declaration");
    let a = Anchors::declared(&m);
    assert_eq!(a.kind("subpath"), Some(Kind::new("subpath")));
    assert!(!a.kind("subpath").expect("the kind").is_path());
    assert!(a.kind("path").expect("the path kind").is_path());
}

#[test]
fn an_anchor_name_is_spellable_exactly_when_the_pattern_accepts_it() {
    for (name, ok) in [
        ("a-tool", true),
        ("an.engine", true),
        (".claude", true),
        ("an_engine", true),
        ("9lives", true),
        ("-leading-dash", false),
        ("has/slash", false),
        ("has space", false),
        ("", false),
    ] {
        assert_eq!(is_anchor_name(name), ok, "{name:?}");
    }
}

// The kinds of the layout of version 0.12, per `design@model@harness-kinds`.

/// The table of walked documents and installed copies. The fixture serves Claude, since it has no
/// `[agents]` table, and has no handbook.
fn harness_table(walked: Vec<(&str, &str)>, installed: Vec<(&str, &str)>) -> Entities {
    let anchors = anchors();
    let walked = walked
        .into_iter()
        .map(|(p, t)| (PathBuf::from(p), t.to_string()))
        .collect();
    let mut model = Model::from_documents(mapped(walked, &anchors));
    model.set_installed(
        installed
            .into_iter()
            .map(|(p, t)| (PathBuf::from(p), t.to_string()))
            .collect(),
    );
    Entities::build(&model, &anchors)
}

fn whats(e: &Entities) -> Vec<EntityFinding> {
    e.definition_findings()
        .iter()
        .map(|f| entity(f).clone())
        .collect()
}

/// Without the installed copies, a citation of an installed skill would dangle in every project
/// that has them.
#[test]
fn a_skill_is_defined_from_the_walk_and_from_an_installed_copy() {
    let own = "---\nname: my-skill\n---\n# Mine\n\n## Its part `##its-part`\n";
    let installed = "---\nname: knowledge-architect-review\n---\n# Review\n\n\
                     ## The axes `##review-axes`\n";
    let e = harness_table(
        vec![(".claude/skills/my-skill/SKILL.md", own)],
        vec![(
            ".claude/skills/knowledge-architect-review/SKILL.md",
            installed,
        )],
    );
    assert!(e.definition_findings().is_empty(), "{:#?}", whats(&e));
    let skill = Kind::new(SKILL_KIND);
    assert!(e.defines(&skill, "", "my-skill"));
    assert!(e.defines(&skill, "my-skill", "its-part"));
    assert!(e.defines(&skill, "", "knowledge-architect-review"));
    assert!(e.defines(&skill, "knowledge-architect-review", "review-axes"));
    assert!(!e.defines(&skill, "my-skill", "review-axes"));
}

/// Claude scanned the directory recursively, and took a file with no `name` for documentation.
#[test]
fn an_agent_is_a_named_file_at_any_depth_and_a_file_with_no_name_is_none() {
    let agent = "---\nname: a-reviewer\ndescription: d\n---\n# A\n\n## Its steps `##its-steps`\n";
    let nested = "---\nname: deep-one\n---\n# D\n";
    let readme = "# Agents\n\nWhat sits here.\n";
    let e = harness_table(
        vec![
            (".claude/agents/a-reviewer.md", agent),
            (".claude/agents/review/deep-one.md", nested),
            (".claude/agents/README.md", readme),
        ],
        vec![],
    );
    assert!(e.definition_findings().is_empty(), "{:#?}", whats(&e));
    let kind = Kind::new(AGENT_KIND);
    assert!(e.defines(&kind, "", "a-reviewer"));
    assert!(e.defines(&kind, "a-reviewer", "its-steps"));
    assert!(e.defines(&kind, "", "deep-one"));
    assert!(!e.defines(&kind, "", "README"));
}

/// They belong to no skill or agent, so their sections have an empty owner.
#[test]
fn the_primer_and_the_root_instructions_define_their_sections() {
    let e = harness_table(
        vec![("CLAUDE.md", "# P\n\n## Git `##git-workflow`\n")],
        vec![(
            PRIMER_PATH,
            "# Primer\n\n## Room to judge `##room-to-judge`\n",
        )],
    );
    assert!(e.definition_findings().is_empty(), "{:#?}", whats(&e));
    assert!(e.defines(&Kind::new(INSTRUCTIONS_KIND), "", "git-workflow"));
    assert!(e.defines(&Kind::new(PRIMER_KIND), "", "room-to-judge"));
}

/// A fenced heading owes nothing, since it is an example.
#[test]
fn a_section_home_owes_a_slug_on_every_level_two_heading() {
    let skill = "# S\n\n## Bare\n\n### Deep `##too-deep`\n\n```\n## Fenced\n```\n";
    let e = harness_table(vec![(".claude/skills/a-skill/SKILL.md", skill)], vec![]);
    let found = whats(&e);
    assert_eq!(found.len(), 2, "{found:#?}");
    assert_eq!(
        found[0],
        EntityFinding::UnsluggedSection {
            text: "Bare".to_string(),
            file: SectionFile::Skill,
        }
    );
    assert!(
        action(&found[0]).contains("end it with its slug"),
        "{}",
        action(&found[0])
    );
    assert!(
        matches!(
            &found[1],
            EntityFinding::MisplacedSection { id, file: SectionFile::Skill, .. }
                if id == "too-deep"
        ),
        "{found:#?}"
    );
    assert!(what(&found[0]).contains("heading \"Bare\""), "{found:#?}");
    assert!(
        what(&found[1]).contains("`##too-deep` is written")
            && what(&found[1]).contains("and defines nothing"),
        "{found:#?}"
    );
    assert!(!e.defines(&Kind::new(SKILL_KIND), "a-skill", "too-deep"));
}

/// A citation uses the name of the directory or the file. If the frontmatter gives another, its
/// reader could ask Claude for a name it does not know. A skill needs no `name`.
#[test]
fn a_name_its_frontmatter_contradicts_is_a_finding() {
    let e = harness_table(
        vec![
            (
                ".claude/skills/a-skill/SKILL.md",
                "---\nname: other-one\n---\n# S\n",
            ),
            (
                ".claude/agents/an-agent.md",
                "---\nname: b-agent\n---\n# A\n",
            ),
            (
                ".claude/agents/t-agent.md",
                "---\nname: t-agent\nname: t-agent\n---\n# T\n",
            ),
            (
                ".claude/skills/plain-skill/SKILL.md",
                "---\ndescription: d\n---\n# P\n",
            ),
        ],
        vec![],
    );
    let found = whats(&e);
    assert_eq!(found.len(), 3, "{found:#?}");
    for expected in [
        EntityFinding::NameMismatch {
            kind: HarnessKind::Skill,
            set: "other-one".to_string(),
            name: "a-skill".to_string(),
        },
        EntityFinding::NameMismatch {
            kind: HarnessKind::Agent,
            set: "b-agent".to_string(),
            name: "an-agent".to_string(),
        },
        EntityFinding::NameSetTwice {
            kind: HarnessKind::Agent,
            name: "t-agent".to_string(),
        },
    ] {
        assert!(found.contains(&expected), "{expected:?}: {found:#?}");
    }
    assert!(e.defines(&Kind::new(SKILL_KIND), "", "plain-skill"));
}

/// No citation can spell such a name, so the file defines nothing.
#[test]
fn a_name_outside_the_id_grammar_is_a_finding() {
    let e = harness_table(vec![(".claude/skills/My_Skill/SKILL.md", "# S\n")], vec![]);
    assert_eq!(
        whats(&e),
        vec![EntityFinding::UnspellableHarnessName {
            kind: HarnessKind::Skill,
            name: "My_Skill".to_string(),
        }]
    );
    assert!(!e.defines(&Kind::new(SKILL_KIND), "", "My_Skill"));
}

/// The checker's own frontmatter reader refuses the list and the folded text here. The name has to
/// be found all the same.
#[test]
fn the_name_line_is_read_alone() {
    let yaml = "---\nname: \"a-skill\"\ntools: [Read, Grep]\ndescription: >\n  folded\n---\n";
    assert_eq!(frontmatter_name(yaml), NameLine::One("a-skill".to_string()));
    assert_eq!(frontmatter_name("# no block\n"), NameLine::Absent);
    assert_eq!(frontmatter_name("---\nname: x\n"), NameLine::Absent);
    assert_eq!(
        frontmatter_name("---\nname: x\nname: y\n---\n"),
        NameLine::Twice
    );
    // A YAML comment ends an unquoted value, and a quoted value ends at its closing quote.
    assert_eq!(
        frontmatter_name("---\nname: deploy  # the command\n---\n"),
        NameLine::One("deploy".to_string())
    );
    assert_eq!(
        frontmatter_name("---\nname: \"my-skill\"   # it\n---\n"),
        NameLine::One("my-skill".to_string())
    );
    // A blank line is part of the block, an indented `name:` belongs to a nested mapping, and an
    // empty value is no name.
    assert_eq!(
        frontmatter_name("---\ndescription: d\n\nname: x\n---\n"),
        NameLine::One("x".to_string())
    );
    assert_eq!(
        frontmatter_name("---\nmetadata:\n  name: x\n---\n"),
        NameLine::Absent
    );
    assert_eq!(frontmatter_name("---\nname:\n---\n"), NameLine::Absent);
}

/// A span with another number of segments is told the right forms. In a project that serves no
/// harness, the four words are ordinary text.
#[test]
fn a_harness_kind_takes_its_arities_and_no_other() {
    let a = anchors();
    let harness = |span: &'static str| match candidate(span, &a) {
        Candidate::Harness { kind, owner, id } => Some((kind.name().to_string(), owner, id)),
        _ => None,
    };
    assert_eq!(harness("skill@x"), Some(("skill".into(), "", "x")));
    assert_eq!(harness("skill@x@part"), Some(("skill".into(), "x", "part")));
    assert_eq!(harness("agent@y"), Some(("agent".into(), "", "y")));
    assert_eq!(harness("agent@y@part"), Some(("agent".into(), "y", "part")));
    assert_eq!(harness("primer@part"), Some(("primer".into(), "", "part")));
    assert_eq!(
        harness("instructions@part"),
        Some(("instructions".into(), "", "part"))
    );
    for span in [
        "skill@x@part@more",
        "agent@y@a@b",
        "primer@x@part",
        "instructions@x@part",
        "skill@",
        "skill@x@",
        "primer@",
    ] {
        assert!(
            matches!(candidate(span, &a), Candidate::Malformed { .. }),
            "{span}"
        );
    }
    let none =
        "[project]\nchecker-version = \"fixture\"\nname = \"a-project\"\ncomponents = []\n\n\
                [walk]\nskip-dirs = []\nskip-files = []\n\n[agents]\nharness = []\n";
    let quiet =
        Anchors::declared(&Manifest::parse(Path::new("/nowhere"), none).expect("a declaration"));
    for span in [
        "skill@x",
        "agent@y@part",
        "primer@part",
        "instructions@part",
    ] {
        assert_eq!(candidate(span, &quiet), Candidate::NotOne, "{span}");
    }
}

/// The heading's kind has no spelling of its own, so `spelled` has to write the same first word for
/// both.
#[test]
fn a_working_document_and_its_headings_share_one_kind_word() {
    let a = anchors();
    for (span, name) in [
        ("work@a-plan", "work"),
        ("work@a-plan@a-step", WORK_HEADING),
    ] {
        let Candidate::Reference { kind, anchor, id } = candidate(span, &a) else {
            panic!("{span} is no reference");
        };
        assert_eq!(kind.name(), name);
        assert_eq!(spelled(kind.name(), anchor, id), span);
    }
    for span in ["work@", "work@@x", "work@a-plan@", "work@a@b@c"] {
        let Candidate::Malformed { repair, .. } = candidate(span, &a) else {
            panic!("{span} is not malformed");
        };
        assert_eq!(repair, WORK_REPAIR, "{span}");
    }
    assert_eq!(
        candidate("work heading@a-plan@a-step", &a),
        Candidate::NotOne
    );
    // A misspelt kind is reported here too, once the document exists.
    assert_eq!(
        candidate(
            "wrok@a-plan@a-step",
            &declaring_anchors(&["docs/work/a-plan/README.md"])
        ),
        Candidate::UnknownKind { head: "wrok" }
    );
}

/// The project cannot repair a copy of our text, so a finding there would ask for the impossible.
#[test]
fn an_installed_copy_defines_and_reports_nothing() {
    let e = harness_table(
        vec![],
        vec![(
            ".claude/skills/knowledge-architect-old/SKILL.md",
            "---\nname: other\n---\n# Old\n\n## Unslugged\n\n## Slugged `##slugged-part`\n",
        )],
    );
    assert!(e.definition_findings().is_empty(), "{:#?}", whats(&e));
    assert!(e.defines(
        &Kind::new(SKILL_KIND),
        "knowledge-architect-old",
        "slugged-part"
    ));
}

/// `report_duplicates` runs over the whole table and leaves out the installed copies by itself. A
/// walked file that collides with a copy is still told.
#[test]
fn a_slug_an_installed_copy_defines_twice_reports_nothing() {
    let twice = "---\nname: knowledge-architect-old\n---\n# Old\n\n\
                 ## One `##twice-over`\n\n## Two `##twice-over`\n";
    let path = ".claude/skills/knowledge-architect-old/SKILL.md";
    let e = harness_table(vec![], vec![(path, twice)]);
    assert!(e.definition_findings().is_empty(), "{:#?}", whats(&e));
}

/// The blank line matters. The checker's own frontmatter reader refuses the block, so the line that
/// looks like a heading reaches the table as one.
#[test]
fn a_frontmatter_line_is_no_section_heading() {
    let agent = "---\nname: my-agent\n\n## The tools it may use\ntools: Read\n---\n# A\n";
    let e = harness_table(vec![(".claude/agents/my-agent.md", agent)], vec![]);
    assert!(e.definition_findings().is_empty(), "{:#?}", whats(&e));
    assert!(e.defines(&Kind::new(AGENT_KIND), "", "my-agent"));
}

/// The agent is `dup.md`, which no citation can spell. Stripping every `.md` would define `dup` for
/// a file with another name.
#[test]
fn an_agent_s_id_strips_one_suffix() {
    let e = harness_table(
        vec![(".claude/agents/dup.md.md", "---\nname: dup\n---\n# D\n")],
        vec![],
    );
    let found = whats(&e);
    assert!(
        found.contains(&EntityFinding::UnspellableHarnessName {
            kind: HarnessKind::Agent,
            name: "dup.md".to_string(),
        }),
        "{found:#?}"
    );
    assert!(!e.defines(&Kind::new(AGENT_KIND), "", "dup"));
}

/// Such a slug is misplaced, per `design@model@harness-kinds`, and must not pass unread. The kinds
/// offered in a repair leave out the four words too.
#[test]
fn under_no_harness_a_section_home_is_an_ordinary_document() {
    let none =
        "[project]\nchecker-version = \"fixture\"\nname = \"a-project\"\ncomponents = []\n\n\
                [walk]\nskip-dirs = []\nskip-files = []\n\n[agents]\nharness = []\n";
    let quiet =
        Anchors::declared(&Manifest::parse(Path::new("/nowhere"), none).expect("a declaration"));
    let e = table_under(
        vec![
            ("CLAUDE.md", "# P\n\n## Git `##git-workflow`\n"),
            (".claude/skills/s/SKILL.md", "# S\n\n## Part `##part`\n"),
        ],
        &quiet,
    );
    assert_eq!(e.definition_findings().len(), 2, "{:#?}", whats(&e));
    assert!(!quiet.kinds_listed().contains(SKILL_KIND));
    assert!(anchors()
        .kinds_listed()
        .ends_with("skill, agent, primer, instructions"));
}

/// A CLAUDE.md of a component and a file deeper in a skill are ordinary documents.
#[test]
fn only_the_root_claude_md_and_a_direct_skill_are_section_homes() {
    assert_eq!(
        SectionHome::of(Path::new("CLAUDE.md"), ""),
        Some(SectionHome::Instructions)
    );
    assert_eq!(SectionHome::of(Path::new("crates/x/CLAUDE.md"), ""), None);
    assert_eq!(
        SectionHome::of(Path::new(".claude/skills/a/SKILL.md"), ""),
        Some(SectionHome::Skill("a".to_string()))
    );
    assert_eq!(
        SectionHome::of(Path::new(".claude/skills/a/b/SKILL.md"), ""),
        None
    );
    assert_eq!(
        SectionHome::of(Path::new(".claude/skills/a/other.md"), ""),
        None
    );
}

/// They have two files and one name, so a citation would have two targets.
#[test]
fn two_agents_of_one_name_are_a_duplicate() {
    let e = harness_table(
        vec![
            (
                ".claude/agents/a/twin-agent.md",
                "---\nname: twin-agent\n---\n# T\n",
            ),
            (
                ".claude/agents/b/twin-agent.md",
                "---\nname: twin-agent\n---\n# T\n",
            ),
        ],
        vec![],
    );
    let found = whats(&e);
    assert_eq!(found.len(), 2, "{found:#?}");
    assert!(
        found.iter().all(|k| matches!(
            k,
            EntityFinding::Duplicate { named, others } if named == "agent@twin-agent" && others.len() == 1
        )),
        "{found:#?}"
    );
}

/// A reader knows this file as the root CLAUDE.md, and not as a section home.
#[test]
fn an_unslugged_heading_names_its_file() {
    let e = harness_table(vec![("CLAUDE.md", "# P\n\n## Bare\n")], vec![]);
    let found = whats(&e);
    assert_eq!(
        found,
        vec![EntityFinding::UnsluggedSection {
            text: "Bare".to_string(),
            file: SectionFile::Instructions,
        }]
    );
    assert!(what(&found[0]).contains("heading \"Bare\""), "{found:#?}");
}

/// Claude Code's documentation said that it loads neither, per
/// `design@model@installed-entities-from-the-tree`. The id grammar refuses `synced`, and only the
/// prefix needs a rule. `synced-notes` shows that the rule takes no more than that.
#[test]
fn a_skill_name_the_harness_reserves_is_a_finding() {
    let e = harness_table(
        vec![
            (".claude/skills/synced/SKILL.md", "# S\n"),
            (".claude/skills/anthropic-skills-x/SKILL.md", "# A\n"),
            (".claude/skills/synced-notes/SKILL.md", "# N\n"),
        ],
        vec![],
    );
    let found = whats(&e);
    assert_eq!(found.len(), 2, "{found:#?}");
    assert!(
        found.contains(&EntityFinding::UnspellableHarnessName {
            kind: HarnessKind::Skill,
            name: "synced".to_string(),
        }),
        "{found:#?}"
    );
    assert!(
        found.contains(&EntityFinding::ReservedSkillName {
            name: "anthropic-skills-x".to_string(),
        }),
        "{found:#?}"
    );
}

/// The definition findings of a project that serves Claude, so that the root CLAUDE.md is a section
/// home. The table needs the documents alone, and no file system.
fn misplaced(docs: Vec<(&str, &str)>) -> Vec<ModelFinding> {
    let (e, _) = work_table(docs);
    e.definition_findings().to_vec()
}

/// The id and the reference forms of a misplaced slug. A new kind that offers forms has to be added
/// here, as in `EntityFinding::forms_mut`.
fn slug_and_forms(k: &EntityFinding) -> Option<(&str, &[String])> {
    match k {
        EntityFinding::MisplacedSlug { id, forms, .. }
        | EntityFinding::MisplacedWorkHeading { id, forms, .. }
        | EntityFinding::MisplacedSection { id, forms, .. } => Some((id, forms)),
        _ => None,
    }
}

/// The one finding of the misplaced slug `id`.
fn one_finding(found: &[ModelFinding], id: &str) -> ModelFinding {
    let hits: Vec<&ModelFinding> = found
        .iter()
        .filter(|f| slug_and_forms(entity(f)).is_some_and(|(i, _)| i == id))
        .collect();
    assert_eq!(hits.len(), 1, "expected exactly one {id:?} in {found:#?}");
    hits[0].clone()
}

/// The reference forms a misplaced slug's finding offers.
fn forms(f: &ModelFinding) -> Vec<String> {
    slug_and_forms(entity(f))
        .map(|(_, forms)| forms.to_vec())
        .unwrap_or_else(|| panic!("not a misplaced slug: {f:#?}"))
}

/// The writer meant a pointer, so moving the slug would be the wrong repair. See
/// `design@check@finding-names-the-repair`.
#[test]
fn a_slug_in_a_working_document_naming_a_section_of_the_root_instructions_names_its_reference() {
    let found = misplaced(vec![
        (
            "CLAUDE.md",
            "# The project\n\n## Git `##git-workflow`\n\nAll work happens on a branch.\n",
        ),
        (
            "docs/work/a-spec/README.md",
            "# A spec\n\nThe branch follows `##git-workflow` of the root CLAUDE.md.\n",
        ),
    ]);
    let f = one_finding(&found, "git-workflow");
    assert_eq!(
        f.path().expect("a path"),
        Path::new("docs/work/a-spec/README.md")
    );
    assert!(
        matches!(
            entity(&f),
            EntityFinding::MisplacedWorkHeading { at: SlugSite::Inline, document, .. } if document == "a-spec"
        ),
        "{f:#?}"
    );
    assert_eq!(forms(&f), vec!["instructions@git-workflow"], "{f:#?}");
}

/// The findings are sorted by line after they are found, and the forms are filled in by index. An
/// index that did not follow would leave this finding without its form.
#[test]
fn a_heading_cited_in_its_definition_form_names_its_reference() {
    let spec = "# A spec\n\n## Arguments\n\n### The argument `##the-argument`\n\nBody.\n\n\
                ## Threads\n\n### A thread `##a-thread`\n\nIt rests on `##the-argument`.\n\n\
                ### A thread with no slug\n";
    let found = misplaced(vec![("docs/work/a-spec/README.md", spec)]);
    assert_eq!(found.len(), 1);
    let f = one_finding(&found, "the-argument");
    let k = entity(&f);
    assert!(
        matches!(
            k,
            EntityFinding::MisplacedWorkHeading { at: SlugSite::Inline, document, .. } if document == "a-spec"
        ),
        "{f:#?}"
    );
    assert_eq!(
        what(k),
        "`##the-argument` is written in the middle of a line of the working document `a-spec` and \
         defines nothing"
    );
    assert_eq!(forms(&f), vec!["work@a-spec@the-argument"], "{f:#?}");
}

#[test]
fn a_heading_can_be_named_from_a_sibling_document() {
    let found = misplaced(vec![
        (
            "docs/work/a-spec/README.md",
            "# A spec\n\n## Arguments\n\n### The argument `##the-argument`\n",
        ),
        (
            "docs/work/another-spec/README.md",
            "# Another spec\n\nIt reads `##the-argument` and `##names-nothing`.\n",
        ),
    ]);
    for slug in ["the-argument", "names-nothing"] {
        let f = one_finding(&found, slug);
        assert_eq!(
            f.path().expect("a path"),
            Path::new("docs/work/another-spec/README.md")
        );
        if slug == "the-argument" {
            assert_eq!(forms(&f), ["work@a-spec@the-argument"]);
        } else {
            assert!(forms(&f).is_empty(), "{f:#?}");
        }
    }
}

/// Every form is offered, since only the writer knows which entity was meant. The slug in CLAUDE.md
/// takes another path through the code than the one in the design area.
#[test]
fn a_slug_naming_several_entities_names_each_form() {
    let found = misplaced(vec![
        (
            "CLAUDE.md",
            "# The project\n\n## Git `##git-workflow`\n\nAs `##git-workflow` says.\n",
        ),
        MAP,
        (
            AREA_FILE,
            "# General\n\n## A decision `subject:one-subject`\n### Details\n\n\
             See `##one-subject` below.\n",
        ),
        (
            "docs/open-issues/one-subject.md",
            "---\nkind: defect\n---\n# The subject\n",
        ),
    ]);
    let f = one_finding(&found, "one-subject");
    assert_eq!(
        forms(&f),
        vec![
            "design@a-project@one-subject",
            "issue@a-project@one-subject"
        ],
        "{f:#?}"
    );
    let f = one_finding(&found, "git-workflow");
    assert!(
        matches!(
            entity(&f),
            EntityFinding::MisplacedSection {
                file: SectionFile::Instructions,
                ..
            }
        ),
        "{f:#?}"
    );
    assert_eq!(forms(&f), vec!["instructions@git-workflow"], "{f:#?}");
}

/// The subject has the same name as the cited skill, and the repair must not offer it. The harness
/// list makes no difference, since the handbook retires these kinds.
#[test]
fn retired_citations() {
    for agents in [
        "",
        "[]",
        r#"["claude"]"#,
        r#"["codex"]"#,
        r#"["claude","codex"]"#,
    ] {
        let mut text=String::from("[project]\nhandbook = \"v1\"\nchecker-version = \"fixture\"\nname = \"example\"\ncomponents = []\n[walk]\nskip-dirs = []\nskip-files = []\n");
        if !agents.is_empty() {
            text.push_str(&format!("[agents]\nharness = {agents}\n"));
        }
        let m = Manifest::parse(Path::new("/nowhere"), &text).unwrap();
        assert!(m.complaints().is_empty());
        assert!(!m.owned(Path::new(PRIMER_PATH)));
        let a = Anchors::declared(&m);
        let e = table_under(
            vec![
                (
                    "docs/design/README.md",
                    "# Design\n\n- `design-area@example@general`\n",
                ),
                (
                    AREA_FILE,
                    "# General\n\n## Kept `subject:same-name`\n### Details\n",
                ),
                (".claude/skills/same-name/SKILL.md", "# Project skill\n"),
            ],
            &a,
        );
        assert_eq!(e.len(), 2, "the subject and its area");
        assert_eq!(
            e.resolve(&a, &Kind::new("design"), "example", "same-name"),
            Resolution::Resolved
        );
        for span in [
            "skill@same-name",
            "agent@same-name",
            "skill@other@same-name",
            "primer@same-name",
            "instructions@same-name",
        ] {
            let Candidate::Malformed { repair, .. } = candidate(span, &a) else {
                panic!("{agents} allowed {span}")
            };
            assert!(repair.contains("by its path") && !repair.contains("same-name"));
        }
    }
}

#[test]
fn old_plan_kinds_cannot_leave_live_pointers_unchecked() {
    let a = anchors();
    for span in [
        "spec@plans@worker-execution",
        "milestone@plans@worker-execution",
        "thread@worker-execution@delivery-order",
        "criterion@worker-execution@delivery-order",
        "register@plans@spec",
        "path@plans@README.md",
        "path@plans@specs/worker-execution/README.md",
    ] {
        let Candidate::Malformed { repair, .. } = candidate(span, &a) else {
            panic!("{span} is left as it is");
        };
        assert!(repair.contains("`work@<id>`"), "{span}: {repair}");
    }
    assert!(matches!(
        candidate("argument@example.org", &a),
        Candidate::NotOne
    ));
}

#[test]
fn design_area_names_are_local_and_subjects_have_their_own_namespace() {
    let a = anchors();
    let e = table(vec![
        (
            "docs/design/README.md",
            "# Design\n\n- `design-area@a-project@one`\n",
        ),
        (
            "docs/design/one/README.md",
            "# One\n\n- `design-area@a-project@one/two`\n",
        ),
        (
            "docs/design/one/two.md",
            "# Two\n\n## Subject `subject:nested-subject`\n### Details\n",
        ),
        (
            "parts/a-part/docs/design/README.md",
            "# Design\n\n- `design-area@a-part@small-area`\n",
        ),
        (
            "parts/a-part/docs/design/small-area.md",
            "# Small\n\n## Subject `subject:small-area`\n### Details\n",
        ),
    ]);
    assert!(located(&e).is_empty(), "{:#?}", located(&e));
    for (form, expected) in [
        ("design-area@a-project@one", Resolution::Resolved),
        ("design-area@a-project@one/two", Resolution::Resolved),
        // The path names an area, so its last segment alone does not.
        ("design-area@a-project@two", Resolution::Undefined),
        ("design@a-project@nested-subject", Resolution::Resolved),
        ("design-area@a-part@small-area", Resolution::Resolved),
        ("design@a-part@small-area", Resolution::Resolved),
        ("design-area@a-project@small-area", Resolution::Undefined),
        ("design@a-project@small-area", Resolution::Undefined),
    ] {
        let Candidate::Reference { kind, anchor, id } = candidate(form, &a) else {
            panic!("{form}")
        };
        assert_eq!(e.resolve(&a, &kind, anchor, id), expected, "{form}");
    }
    // A citation of the retired `design-group` is told what to use instead.
    let Candidate::Malformed { repair, .. } = candidate("design-group@a-project@small-area", &a)
    else {
        panic!("a group citation still reads as a reference");
    };
    assert!(repair.contains("design-area@<anchor>@<path>"), "{repair}");
}

#[test]
fn design_problems_are_visible_together_even_when_two_layouts_claim_an_area() {
    let e = table(vec![
        (
            "docs/design/README.md",
            "# Map\n\n- `design-area@a-project@a`\n- `design-area@a-project@b`\n",
        ),
        (
            "docs/design/a.md",
            "# A\n## Subject `subject:some-name`\n### Risk `tag:other` `tag:warning` `tag:warning`",
        ),
        ("docs/design/b.md", "# B"),
        ("docs/design/b/README.md", "# B again"),
        ("docs/design/wrong_name.md", "# Another"),
        ("docs/design/bad_dir/c.md", "# C"),
    ]);
    let found = located(&e);
    let problems = structure(&found);
    for (site, reason) in [
        ("docs/design/a.md:3", "unknown design tag other"),
        ("docs/design/a.md:3", "repeated marker tag:warning"),
        ("docs/design/b.md:1", "design-area b already defined"),
        ("docs/design/wrong_name.md:1", "lowercase area name"),
        ("docs/design/bad_dir/c.md:1", "invalid area name bad_dir"),
    ] {
        assert!(
            problems
                .iter()
                .any(|(at, why)| *at == site && why.contains(reason)),
            "{site} {reason}: {found:#?}"
        );
    }
    assert_eq!(problems.len(), 6, "{found:#?}");
    // A reader who opens either layout learns of the other.
    let duplicates: Vec<&str> = found
        .iter()
        .filter(|(_, f)| {
            matches!(f, EntityFinding::Duplicate { named, .. }
                if named == "design-area@a-project@b")
        })
        .map(|(at, _)| at.as_str())
        .collect();
    assert_eq!(
        duplicates,
        ["docs/design/b/README.md:1", "docs/design/b.md:1"]
    );
    assert_eq!(found.len(), 8, "{found:#?}");
}

#[test]
fn design_markers_must_attach_to_the_heading_they_classify() {
    let e = table(vec![
        (
            "docs/design/README.md",
            "# Map\n## Navigation `group:bad`\n- `design-area@a-project@a`",
        ),
        (
            "docs/design/a.md",
            "# A
### Outside `tag:warning`
## Subject `tag:warning` `subject:some-name`
### A `tag:warning` inside a title
### `tag:warning` Prefix
### Valid `tag:implementation-gap`
#### Wrong level `principle:some-rule`
### Retired `group:example`
Prose about `tag:warning`.
```
### `tag:warning` example
```
### Rule `principle:kept-rule`",
        ),
    ]);
    let found = located(&e);
    let mut sites: Vec<&str> = structure(&found).iter().map(|(at, _)| *at).collect();
    sites.sort_unstable();
    assert_eq!(
        sites,
        [
            "docs/design/README.md:2",
            "docs/design/a.md:2",
            "docs/design/a.md:3",
            "docs/design/a.md:4",
            "docs/design/a.md:5",
            "docs/design/a.md:7",
            "docs/design/a.md:8",
        ],
        "{found:#?}"
    );
    assert_eq!(found.len(), sites.len(), "{found:#?}");
    // Such a marker defines nothing, and does not hide a later one.
    let principle = Kind::new("principle");
    assert!(!e.defines(&principle, "a-project", "some-rule"));
    assert!(e.defines(&principle, "a-project", "kept-rule"));
}

#[test]
fn an_old_design_heading_points_to_the_subject_form() {
    let found = findings(vec![
        MAP,
        (AREA_FILE, "# Choices\n### Old heading `##first-choice`\n"),
    ]);
    assert!(found.iter().any(|(_, problem)| matches!(
        problem,
        EntityFinding::MisplacedSlug {
            at: Misplacement::Design,
            ..
        }
    )));
}
