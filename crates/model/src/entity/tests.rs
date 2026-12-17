use super::sections::{frontmatter_name, NameLine};
use super::*;
use crate::finding::RenderContext;
use std::path::PathBuf;

/// The entity finding a definition finding holds: every finding of the table is one.
fn entity(f: &ModelFinding) -> &EntityFinding {
    match f {
        ModelFinding::Entities(found) => &found.kind,
        other => panic!("not a finding of the entity table: {other:#?}"),
    }
}

/// Each definition finding of the table, with its location.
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

// Every fixture is inline: the checker reads no string literal of its own source, per
// `design@check@checker-source-literals-are-data`.

/// A project whose root component is `a-project` with one component under `parts/`.
fn anchors() -> Anchors {
    let text = "[project]\nchecker-version = \"fixture\"\nname = \"a-project\"\ncomponents = [\"parts/a-part\"]\n\n\
         [walk]\nskip-dirs = []\nskip-files = []\n\n\
         ";
    Anchors::declared(&Manifest::parse_legacy(Path::new("/nowhere"), text).expect("a declaration"))
}

fn table(docs: Vec<(&str, &str)>) -> Entities {
    table_under(docs, &anchors())
}

fn table_under(docs: Vec<(&str, &str)>, anchors: &Anchors) -> Entities {
    let model = Model::from_documents(
        docs.into_iter()
            .map(|(p, t)| (PathBuf::from(p), t.to_string()))
            .collect(),
    );
    Entities::build(&model, anchors)
}

/// The table of a tree of plan documents, its anchors read off the documents' own paths, as
/// every caller reads the plan anchors off its tree.
fn plan_table(docs: Vec<(&str, &str)>) -> (Entities, Vec<(String, EntityFinding)>) {
    let text =
        "[project]\nchecker-version = \"fixture\"\nname = \"a-project\"\ncomponents = []\n\n\
         [walk]\nskip-dirs = []\nskip-files = []\n\n";
    let manifest = Manifest::parse_legacy(Path::new("/nowhere"), text).expect("a declaration");
    let paths: Vec<PathBuf> = docs.iter().map(|(p, _)| PathBuf::from(p)).collect();
    let anchors = Anchors::of(&manifest, &paths);
    let e = table_under(docs, &anchors);
    let found = located(&e);
    (e, found)
}

/// The claim: an item is defined by the level-two section in force above it, in the plan
/// anchor that owns the document, and a milestone's README and its slice specs share one
/// namespace. Mutation checked: the kind read from the first level-two section of the
/// document rather than the one in force.
#[test]
fn an_item_is_defined_by_the_section_in_force_in_its_plan() {
    let spec = "# A spec\n\n## Threads\n\n### A thread `##thread-one`\n\n\
                ## Arguments\n\n### An argument `##arg-1`\n";
    let readme = "# A milestone\n\n## Criteria\n\n### A criterion `##a-crit`\n";
    let step = "# A slice\n\n## Acceptance criteria\n\n### It holds `##it-holds`\n";
    let (e, found) = plan_table(vec![
        ("docs/plans/specs/a-spec/README.md", spec),
        ("docs/plans/milestones/m-one/README.md", readme),
        ("docs/plans/milestones/m-one/a-slice/README.md", step),
    ]);
    assert!(found.is_empty(), "{found:#?}");
    let a = |kind: &str, anchor: &str, id: &str| {
        e.defined
            .contains_key(&(Kind::new(kind), anchor.to_string(), id.to_string()))
    };
    assert!(a("thread", "a-spec", "thread-one"));
    assert!(a("argument", "a-spec", "arg-1"));
    assert!(!a("thread", "a-spec", "arg-1"));
    assert!(a("criterion", "m-one", "a-crit"));
    assert!(a("acceptance", "m-one", "it-holds"));
    // The spec's directory is still an entry of the `spec` register of `plans`.
    assert!(a("spec", "plans", "a-spec"));
}

/// The claims at the edges of an item section: a level-one heading closes it, a heading
/// deeper than three owes nothing there, and a source file inside a plan is not read for
/// items. Mutations checked: the section closed by a level-two heading alone; every level
/// from three down owing a slug; every document of a plan read for items.
#[test]
fn an_item_section_ends_at_a_shallower_heading_and_owes_level_three_alone() {
    let spec =
        "# A spec\n\n## Threads\n\n### A thread `##thread-one`\n\n#### A detail, no slug\n\n\
                # Appendix\n\n### After the appendix `##a-stray`\n";
    let (e, found) = plan_table(vec![
        ("docs/plans/specs/a-spec/README.md", spec),
        ("docs/plans/milestones/m-one/README.md", "# A milestone\n"),
        (
            "docs/plans/milestones/m-one/tool.rs",
            "//! ## Threads\n//!\n//! ### A comment heading `##in-source`\n",
        ),
    ]);
    assert!(e.defined.contains_key(&(
        Kind::new("thread"),
        "a-spec".to_string(),
        "thread-one".to_string()
    )));
    assert!(!e.defined.contains_key(&(
        Kind::new("thread"),
        "a-spec".to_string(),
        "a-stray".to_string()
    )));
    assert!(!e.defined.contains_key(&(
        Kind::new("thread"),
        "m-one".to_string(),
        "in-source".to_string()
    )));
    assert!(
        found.iter().any(|(_, k)| matches!(
            k,
            EntityFinding::MisplacedItem { id, at: SlugSite::Heading(3), .. } if id == "a-stray"
        )),
        "{found:#?}"
    );
    assert!(
        !found.iter().any(|(_, k)| matches!(
            k,
            EntityFinding::UnsluggedItem { text, .. }
                | EntityFinding::UnsluggedEntry { text, .. }
                | EntityFinding::UnsluggedSection { text, .. }
                if text.contains("A detail")
        )),
        "{found:#?}"
    );
}

/// The claims found at the review: a README.md that is a directory heads no spec, so a
/// listing of files and directories gives the anchors a listing of files gives; the slugs of
/// a plan that is no anchor name that cause; and a slug at another level inside an item
/// section is reported for its level. Mutations checked: the `not_files` retain dropped from
/// `plan::headed`; the cause-naming branch dropped; the level branch dropped.
#[test]
fn a_spec_anchor_is_a_directory_and_an_unanchored_plan_says_so() {
    let files: Vec<PathBuf> = [
        "docs/plans/specs/x/README.md/z.md",
        "docs/plans/specs/y/x/README.md",
    ]
    .iter()
    .map(PathBuf::from)
    .collect();
    let mut with_dirs = files.clone();
    for d in [
        "docs/plans/specs/x",
        "docs/plans/specs/x/README.md",
        "docs/plans/specs/y",
        "docs/plans/specs/y/x",
    ] {
        with_dirs.push(PathBuf::from(d));
    }
    let spec_dirs = crate::plan::spec_dirs;
    assert_eq!(spec_dirs(&files), spec_dirs(&with_dirs));
    assert_eq!(
        spec_dirs(&with_dirs).get("x"),
        Some(&PathBuf::from("docs/plans/specs/y/x"))
    );
    let (_, found) = plan_table(vec![
        (
            "docs/plans/specs/Bad_Name/deliberation.md",
            "# A spec\n\n## Threads\n\n### A thread `##thread-one`\n",
        ),
        ("docs/plans/specs/Bad_Name/README.md", "# A spec\n"),
        (
            "docs/plans/specs/a-spec/deliberation.md",
            "# A spec\n\n## Threads\n\n#### Too deep `##too-deep`\n",
        ),
        ("docs/plans/specs/a-spec/README.md", "# A spec\n"),
    ]);
    assert!(
        found.iter().any(|(_, k)| matches!(
            k,
            EntityFinding::UnanchoredPlanSlug { id, .. } if id == "thread-one"
        )),
        "{found:#?}"
    );
    assert!(
        found.iter().any(|(_, k)| matches!(
            k,
            EntityFinding::MisplacedItemLevel { id, level: 4, section, .. }
                if id == "too-deep" && section == "Threads"
        )),
        "{found:#?}"
    );
    // The text each variant renders from its bricks names its slug and that it defines nothing.
    for slug in ["`##thread-one`", "`##too-deep`"] {
        assert!(
            found.iter().any(|(_, k)| {
                let w = what(k);
                w.contains(slug) && w.contains("and defines nothing")
            }),
            "{slug}: {found:#?}"
        );
    }
}

/// The claim: a plan's directory whose name is no id is one finding at its README.md, its
/// repair one sentence with no run of spaces in it. Mutation checked: the `\` that continues
/// the repair's literal in the arm `UnspellablePlanDir` of `EntityFinding::texts` removed,
/// which keeps the next line's indent in the text; caught.
#[test]
fn a_plan_directory_named_no_id_is_told_to_rename_it_in_one_sentence() {
    let text =
        "[project]\nchecker-version = \"fixture\"\nname = \"a-project\"\ncomponents = []\n\n\
         [walk]\nskip-dirs = []\nskip-files = []\n\n";
    let manifest = Manifest::parse(Path::new("/nowhere"), text).expect("a declaration");
    let docs = vec![("docs/plans/specs/Bad_Name/README.md", "# A spec\n")];
    let paths: Vec<PathBuf> = docs.iter().map(|(p, _)| PathBuf::from(p)).collect();
    let e = table_under(docs, &Anchors::of(&manifest, &paths));
    let found: Vec<EntityFinding> = whats(&e)
        .into_iter()
        .filter(
            |k| matches!(k, EntityFinding::UnspellablePlanDir { name, .. } if name == "Bad_Name"),
        )
        .collect();
    assert_eq!(found.len(), 1, "{:#?}", e.definition_findings());
    assert_eq!(
        found[0],
        EntityFinding::UnspellablePlanDir {
            name: "Bad_Name".to_string(),
            register: SPEC_REGISTER.to_string(),
        }
    );
    assert_eq!(
        action(&found[0]),
        "name the directory in two or more lower-case words joined by hyphens; an id no \
         reference can spell is a plan document nothing points at"
    );
}

/// The claims on which specs are anchors: a spec named like a milestone leaves the
/// name to the milestone, and one named like a component is no anchor; a plan's name is no
/// anchor word. Mutations checked: each name test dropped from `Anchors::of`; plan names
/// counted as anchor words.
#[test]
fn a_spec_anchor_takes_no_name_another_anchor_holds() {
    let text = "[project]\nchecker-version = \"fixture\"\nname = \"a-project\"\ncomponents = [\"parts/a-widget\"]\n\n\
         [walk]\nskip-dirs = []\nskip-files = []\n\n";
    let manifest = Manifest::parse(Path::new("/nowhere"), text).expect("a declaration");
    let tree: Vec<PathBuf> = [
        "docs/plans/specs/m-one/README.md",
        "docs/plans/specs/a-widget/README.md",
        "docs/plans/specs/a-spec/README.md",
        "docs/plans/milestones/m-one/README.md",
    ]
    .iter()
    .map(PathBuf::from)
    .collect();
    let a = Anchors::of(&manifest, &tree);
    assert!(a.by_name("m-one").is_some_and(|m| m.is_milestone()));
    assert_eq!(a.all().iter().filter(|x| x.name == "m-one").count(), 1);
    assert!(a.by_name("a-widget").is_some_and(|w| w.is_component));
    assert_eq!(a.all().iter().filter(|x| x.name == "a-widget").count(), 1);
    assert!(a.by_name("a-spec").is_some_and(|s| s.is_plan()));
    assert!(!a.is_anchor_word("a-spec"));
    assert!(!a.is_anchor_word("m-one"));
}

/// The claim: only the four item sections owe a slug, and a slug anywhere else in a plan
/// document defines nothing and is reported with a reason naming those sections. Mutations
/// checked: a slug required at every level-three heading of a plan document; the generic
/// misplaced reason for a slug of a plan document.
#[test]
fn a_plan_document_owes_slugs_in_its_item_sections_alone() {
    let spec = "# A spec\n\n## Decided design\n\n### A subsection, no slug\n\n\
                ### A subsection with one `##a-stray`\n\n\
                ## Threads\n\n### A thread with none\n";
    let (_, found) = plan_table(vec![("docs/plans/specs/a-spec/README.md", spec)]);
    assert_eq!(found.len(), 2, "{found:#?}");
    assert!(
        found.iter().any(|(_, k)| matches!(
            k,
            EntityFinding::MisplacedItem { id, at: SlugSite::Heading(3), .. } if id == "a-stray"
        )),
        "{found:#?}"
    );
    assert!(
        found.iter().any(|(_, k)| matches!(
            k,
            EntityFinding::UnsluggedItem { text, section, .. }
                if text == "A thread with none" && section == "Threads"
        )),
        "{found:#?}"
    );
}

fn findings(docs: Vec<(&str, &str)>) -> Vec<(String, EntityFinding)> {
    located(&table(docs))
}

#[test]
fn a_slug_in_each_register_home_defines_an_entity_of_that_kind() {
    // The four heading registers, file shape, each defining the same word: four
    // entities, because the register is part of the key.
    let e = table(vec![
        ("docs/design.md", "### A decision `##same-slug`\n"),
        ("docs/goals.md", "## A goal `##same-slug`\n"),
        ("docs/tripwires.md", "## Guarding it `##same-slug`\n"),
        ("docs/rejected.md", "### A design not kept `##same-slug`\n"),
    ]);
    assert_eq!(e.len(), 4);
    assert!(e.definition_findings().is_empty(), "{:#?}", e.findings);
    // A level-three heading of the rejected home is an entry, so one with no slug is
    // reported, per `design@check@rejected-register`.
    let unslugged = table(vec![("docs/rejected.md", "### A design not kept\n")]);
    assert_eq!(
        unslugged.definition_findings().len(),
        1,
        "{:#?}",
        unslugged.findings
    );
    let a = anchors();
    for kind in ["design", "goal", "tripwire", "rejected"] {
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
    // The two navigation files at the top level are not entries; a file in a group is.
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
    // Both navigation names inside a group, and a stem outside the id grammar. `index`
    // passes that grammar, so it is the one the pattern alone would let through.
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
    // Both shapes, for a register other than design, so the two-shape rule is shown to
    // generalise. The README is the head and defines nothing.
    let e = table(vec![
        ("docs/goals/one.md", "## A goal `##in-a-subdocument`\n"),
        ("docs/goals/README.md", "## A goal `##in-the-readme`\n"),
    ]);
    assert_eq!(e.len(), 1);
    let found = findings(vec![(
        "docs/goals/README.md",
        "## A goal `##in-the-readme`\n",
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
    // Mutation checked: with the `None` arm pushing no finding, the count is zero.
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
    // A file merely NAMED like a home, in a directory that is no anchor's docs/.
    let found = findings(vec![("notes/docs/design.md", "### A decision `##stray`\n")]);
    assert_eq!(found.len(), 1, "{found:#?}");
    // A slug inside a FILE register's instance is misplaced too: its entries are files.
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
        // One level off the design register's level three, above and below.
        ("## A grouping `##deep`\n", Misplacement::Level(2)),
        ("#### A deep heading `##deep`\n", Misplacement::Level(4)),
        ("##### A deeper heading `##deep`\n", Misplacement::Level(5)),
        ("`##deep` — **The statement.**\n", Misplacement::LineHead),
        ("as `##deep` records\n", Misplacement::Inline),
        // A table cell defines nothing, in any column.
        ("| A decision in a row | `##deep` |\n", Misplacement::Cell),
        ("| `##deep` | A decision in a row |\n", Misplacement::Cell),
    ] {
        let e = table(vec![("docs/design.md", line)]);
        assert_eq!(e.len(), 0, "{line:?} must define nothing");
        let found = findings(vec![("docs/design.md", line)]);
        assert_eq!(found.len(), 1, "{line:?}: {found:#?}");
        assert!(
            matches!(
                &found[0].1,
                EntityFinding::MisplacedSlug { id, at, .. } if id == "deep" && *at == why
            ),
            "{line:?}: {found:#?}"
        );
        // The text the variant renders from its bricks names the slug and that it defines
        // nothing.
        let w = what(&found[0].1);
        assert!(
            w.contains("`##deep` is written") && w.contains("and defines nothing"),
            "{line:?}: {found:#?}"
        );
    }
}

#[test]
fn a_slug_is_judged_against_the_level_of_the_register_whose_home_holds_it() {
    // The same level-three heading defines in the design home and is misplaced in the
    // goals home, whose level is two; the reverse holds for a level-two heading.
    let e = table(vec![
        ("docs/design.md", "### A decision `##at-three`\n"),
        ("docs/goals.md", "## A goal `##at-two`\n"),
    ]);
    assert_eq!(e.len(), 2);
    assert!(e.definition_findings().is_empty(), "{:#?}", e.findings);
    let e = table(vec![("docs/goals.md", "### A goal `##at-three`\n")]);
    assert_eq!(e.len(), 0);
    let found = whats(&e);
    assert_eq!(found.len(), 1, "{found:#?}");
    let EntityFinding::MisplacedSlug { at, homes, .. } = &found[0] else {
        panic!("not a misplaced slug: {found:#?}");
    };
    assert_eq!(*at, Misplacement::Level(3), "{found:#?}");
    // The action names each home with the level its entries sit at.
    assert!(
        homes
            .iter()
            .any(|h| h.register == "goal" && h.level == Some(2)),
        "{found:#?}"
    );
}

#[test]
fn a_heading_at_the_register_level_with_no_slug_is_a_finding_and_no_other_is() {
    // The reproduction of the issue this closes: a tripwire written without a slug.
    let found = findings(vec![("docs/tripwires.md", "## Guarding it\n")]);
    assert_eq!(found.len(), 1, "{found:#?}");
    assert_eq!(
        found[0],
        (
            "docs/tripwires.md:1".to_string(),
            EntityFinding::UnsluggedEntry {
                level: 2,
                text: "Guarding it".to_string(),
                register: "tripwire".to_string(),
            }
        )
    );
    // The text the variant renders from its bricks names the heading and the register's home.
    let w = what(&found[0].1);
    assert!(
        w.contains("heading \"Guarding it\"") && w.contains("in a tripwire home carries no slug"),
        "{found:#?}"
    );
    assert_eq!(
        table(vec![("docs/tripwires.md", "## Guarding it\n")]).len(),
        0
    );
    // In the design home, level three owes a slug, and the title, a level-two grouping
    // and a level-four heading owe none.
    let found = findings(vec![(
        "docs/design.md",
        "# Decisions\n\n## A grouping\n\n### Lost its slug\n\n#### Detail\n",
    )]);
    assert_eq!(found.len(), 1, "{found:#?}");
    assert_eq!(
        found[0],
        (
            "docs/design.md:5".to_string(),
            EntityFinding::UnsluggedEntry {
                level: 3,
                text: "Lost its slug".to_string(),
                register: "design".to_string(),
            }
        )
    );
}

#[test]
fn an_indented_heading_is_judged_like_any_other() {
    // Markdown reads a heading indented by up to three spaces as a heading, so the
    // invariant holds of it: unslugged, it is reported.
    let found = findings(vec![("docs/design.md", "   ### Indented and unslugged\n")]);
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(
        matches!(
            &found[0].1,
            EntityFinding::UnsluggedEntry { level: 3, register, .. } if register == "design"
        ),
        "{found:#?}"
    );
}

#[test]
fn a_reference_on_an_unslugged_heading_is_not_its_slug() {
    // The shape a tripwire takes: its heading names what it guards. A reference span on
    // the line is no slug, so the heading is still unslugged.
    let found = findings(vec![(
        "docs/tripwires.md",
        "## Guarding `design@a-project@a-decision`\n",
    )]);
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(
        matches!(
            &found[0].1,
            EntityFinding::UnsluggedEntry { level: 2, register, .. } if register == "tripwire"
        ),
        "{found:#?}"
    );
}

#[test]
fn a_rust_file_under_a_directory_home_is_no_register_document() {
    // A home holds markdown. A doc comment's heading owes no slug, and a slug in one is
    // misplaced, whatever directory the file sits in.
    let e = table(vec![(
        "docs/design/example.rs",
        "//! ### A heading in a doc comment\n//! ### Another `##from-rust`\nfn f() {}\n",
    )]);
    assert_eq!(e.len(), 0, "{:#?}", e.defined);
    let found = whats(&e);
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(
        matches!(
            &found[0],
            EntityFinding::MisplacedSlug {
                at: Misplacement::NoHome { .. },
                ..
            }
        ),
        "{found:#?}"
    );
}

#[test]
fn the_findings_of_one_document_come_in_line_order() {
    // The unslugged-heading findings and the misplaced ones are produced by two passes,
    // and a reader walks the file top to bottom.
    let found = findings(vec![(
        "docs/design.md",
        "#### Deep `##a-deep-one`\n\n### No slug\n\n#### Deep `##another`\n",
    )]);
    let lines: Vec<&str> = found.iter().map(|(at, _)| at.as_str()).collect();
    assert_eq!(
        lines,
        vec!["docs/design.md:1", "docs/design.md:3", "docs/design.md:5"],
        "{found:#?}"
    );
}

#[test]
fn the_readme_of_a_directory_home_owes_no_slug() {
    // It is the head of the home: an introduction, not an entry.
    let found = findings(vec![
        ("docs/design/README.md", "# Design\n\n### How to read it\n"),
        (
            "docs/tripwires/README.md",
            "# Tripwires\n\n## How to read them\n",
        ),
    ]);
    assert!(found.is_empty(), "{found:#?}");
    // A file that is no home owes nothing either.
    assert!(findings(vec![("notes/a.md", "### A heading\n")]).is_empty());
}

#[test]
fn a_declared_register_is_judged_at_the_level_it_declares() {
    // Level five, which no built-in register uses, so the level is read from the
    // declaration and not compiled in, and a heading that deep is seen at all.
    let text =
        "[project]\nchecker-version = \"fixture\"\nname = \"a-project\"\ncomponents = []\n\n\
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
    // The deepest level markdown has: a heading there is observed, so an unslugged one
    // is reported and a slugged one defines.
    let text =
        "[project]\nchecker-version = \"fixture\"\nname = \"a-project\"\ncomponents = []\n\n\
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
    let e = table(vec![
        ("docs/design.md", "### A decision `##a-word`\n"),
        ("parts/a-part/docs/design.md", "### A decision `##a-word`\n"),
    ]);
    assert_eq!(e.len(), 2, "two anchors, two entities");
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
    // Mutation checked: iterating `sites.iter().take(1)` leaves one finding, and the
    // assertion on two fails.
    let found = findings(vec![
        (
            "docs/design.md",
            "### One `##twice-defined`\n\n### Two `##twice-defined`\n",
        ),
        ("docs/goals.md", "## A goal `##twice-defined`\n"),
    ]);
    // Each names the entity in the grammar, and the other site.
    let twice = |line: u32, other: u32| {
        (
            format!("docs/design.md:{line}"),
            EntityFinding::Duplicate {
                named: "design@a-project@twice-defined".to_string(),
                others: vec![Site {
                    file: PathBuf::from("docs/design.md"),
                    line: other,
                }],
            },
        )
    };
    assert_eq!(found, vec![twice(1, 3), twice(3, 1)]);
    // The repair names both causes, since two copies of one entry and two entries sharing
    // an id are repaired apart. Mutation checked: in the arm `Duplicate` of
    // `EntityFinding::texts`, the repair that keeps one definition alone.
    let e = table(vec![(
        "docs/design.md",
        "### One `##twice-defined`\n\n### Two `##twice-defined`\n",
    )]);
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
}

#[test]
fn a_misplaced_definition_does_not_count_toward_a_duplicate() {
    // It defines nothing, so it cannot collide with the one that does.
    let found = findings(vec![
        ("docs/design.md", "### One `##just-once`\n"),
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

/// The claim: a register the root alone carries is read with no anchor, at the root's anchor,
/// and its home under `register` too; each anchored spelling of either, and an empty id, is
/// malformed, its repair the form with no anchor. Mutations checked, each caught: in
/// `candidate`, the root-scoped arm made `if false {`; the `register` arm's no-anchor guard made
/// `None if false`, and its anchored guard `Some((_, id)) if false`; in
/// `root_register_candidate`, the empty-id arm made `if false {`, and the anchored arm
/// `if false {`.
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

/// The claim: `spelled` writes a register the root alone carries, and its home, with no
/// anchor, and every other reference as the table keys it. Mutations checked, each caught:
/// `root_register(kind) ||` removed, and `|| (kind == REGISTER_KIND && root_register(id))`
/// removed.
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
    // The old forms: a component, the generic and the escape anchor in kind position.
    for span in ["a-project@docs/x.md", "*@docs/x.md", "elsewhere@x"] {
        assert!(
            matches!(candidate(span, &a), Candidate::AnchorInKindPosition { .. }),
            "{span}"
        );
    }
    // An email, a remote, a placeholder-free typo in the kind, an annotation: silent.
    for span in [
        "user@example.test",
        "git@host:x/y.git",
        "desing@a-project@x",
        "@Test",
    ] {
        assert_eq!(candidate(span, &a), Candidate::NotOne, "{span}");
    }
    // An empty head in front of a path shape is a pointer that would otherwise leave
    // every check: the retired `@` escape, or a kind never typed.
    assert!(
        matches!(candidate("@docs/x.md", &a), Candidate::Malformed { .. }),
        "{:?}",
        candidate("@docs/x.md", &a)
    );
}

#[test]
fn a_declared_register_becomes_a_kind_the_candidate_rule_admits() {
    // Nothing about a kind is compiled in beyond `path`, `planned` and the built-in registers:
    // a project that declares a register makes its name spellable in kind position.
    let text =
        "[project]\nchecker-version = \"fixture\"\nname = \"a-project\"\ncomponents = []\n\n\
         [locations.notes]\npath = \"notes\"\nregisters = [\"reading\", \"tripwire\"]\n\n\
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
    // Its home is under the location's own path, not under a `docs/` it does not have.
    let e = table_under(vec![("notes/readings/a-reading.md", "# A reading\n")], &a);
    assert_eq!(
        e.resolve(&a, &Kind::new("reading"), "notes", "a-reading"),
        Resolution::Resolved
    );
    // The location carries those registers and no others, so a built-in one it does not
    // carry is refused there with the carriers named.
    assert_eq!(
        e.resolve(&a, &Kind::new("design"), "notes", "anything"),
        Resolution::AnchorLacksRegister {
            carriers: vec!["a-project".to_string()]
        }
    );
}

#[test]
fn a_location_inside_a_component_owns_the_documents_under_it() {
    // The location sits under the root component, so the deepest anchor is the location
    // and its heading home is its own. Read as the component's, the tripwire document
    // under the location is no register home of the root, and every entry in it is
    // reported as misplaced.
    // Mutation checked: filtering `owning` to components alone leaves this file with no
    // home and the entity count at zero.
    let text =
        "[project]\nchecker-version = \"fixture\"\nname = \"a-project\"\ncomponents = []\n\n\
         [locations.notes]\npath = \"notes\"\nregisters = [\"tripwire\"]\n\n\
         [walk]\nskip-dirs = []\nskip-files = []\n\n\
         ";
    let m = Manifest::parse(Path::new("/nowhere"), text).expect("a declaration");
    let a = Anchors::declared(&m);
    let e = table_under(
        vec![("notes/tripwires.md", "## Guarding it `##a-tripwire`\n")],
        &a,
    );
    assert!(
        e.definition_findings().is_empty(),
        "{:#?}",
        e.definition_findings()
    );
    assert_eq!(
        e.resolve(&a, &Kind::new("tripwire"), "notes", "a-tripwire"),
        Resolution::Resolved
    );
    // And not the root's: the two anchors are separate instances of one register.
    assert_eq!(
        e.resolve(&a, &Kind::new("tripwire"), "a-project", "a-tripwire"),
        Resolution::Undefined
    );
}

#[test]
fn segmentation_takes_three_segments_except_that_a_path_may_hold_an_at_sign() {
    // Mutation checked: dropping the `!kind.is_path()` guard makes the path case
    // malformed and the first assertion fails.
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
    // The fourth arm needs an anchor that exists and lacks the register, which no
    // component has: the anchor is stated directly, the shape a location takes.
    let base = anchors();
    let root = base.by_name("a-project").expect("the root").clone();
    let bare = Anchor::location("bare", Path::new("bare"), vec!["tripwire".to_string()]);
    let a = Anchors::from_list(vec![root, bare], base.registers().clone());
    let model = Model::from_documents(vec![(
        PathBuf::from("docs/design.md"),
        "### A decision `##a-word`\n".to_string(),
    )]);
    let e = Entities::build(&model, &a);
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
    // Every anchor but a milestone carries `path`, whatever its register list.
    assert!(a.by_name("bare").unwrap().carries(&Kind::path()));
}

#[test]
fn the_required_document_set_carries_each_shape_with_its_kind() {
    // The compiled-in files, and the issue register's README and index, which are files inside
    // its home. A register's home itself is no required `path` target: the `register` kind
    // names it. Mutation checked: the `shape != Shape::Heading` test removed, which accepts
    // a heading register's README again.
    let a = anchors();
    assert_eq!(a.required_kind("README.md"), Some(false));
    assert_eq!(a.required_kind("docs/rejected-alternatives.md"), None);
    assert_eq!(a.required_kind("docs/open-issues/README.md"), Some(false));
    assert_eq!(a.required_kind("docs/open-issues/index.md"), Some(false));
    for home in [
        "docs/rejected.md",
        "docs/rejected",
        "docs/tripwires.md",
        "docs/design",
        "docs/open-issues",
        "docs/tripwires/README.md",
    ] {
        assert_eq!(a.required_kind(home), None, "{home}");
        assert!(a.generic_home_target(home).is_some(), "{home}");
    }
    // The root alone carries the goals home, and its `*` copy is the root's, so a path to it is
    // a home target under `*` as every component's home is. Mutation checked: the filter of
    // `generic_home_target`, `r.scope != Scope::OptIn ||` made `r.scope == Scope::Component ||`,
    // which leaves the goals home out.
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
    // Deepest, not shallowest: the nested component owns its own documents. The tie is
    // a declaration `manifest::collides` refuses, and until it is repaired the component
    // keeps its documents rather than every slug in them reading as misplaced.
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
        "[project]\nchecker-version = \"fixture\"\nname = \"a-project\"\ncomponents = []\n\n\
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

// The harness kinds, per `design@model@harness-kinds`.

/// A model of walked documents and installed copies, and its table under the anchors of a
/// project serving the `claude` harness, which the fixture manifest does by default.
fn harness_table(walked: Vec<(&str, &str)>, installed: Vec<(&str, &str)>) -> Entities {
    let mut model = Model::from_documents(
        walked
            .into_iter()
            .map(|(p, t)| (PathBuf::from(p), t.to_string()))
            .collect(),
    );
    model.set_installed(
        installed
            .into_iter()
            .map(|(p, t)| (PathBuf::from(p), t.to_string()))
            .collect(),
    );
    Entities::build(&model, &anchors())
}

fn whats(e: &Entities) -> Vec<EntityFinding> {
    e.definition_findings()
        .iter()
        .map(|f| entity(f).clone())
        .collect()
}

/// The claim: a skill or an agent is defined from a walked file and from an installed copy
/// alike, and each of its level-two headings' slugs defines a section under it. Mutation
/// checked: dropping `model.installed()` from the documents `harness_definitions` reads
/// leaves the installed skill and its section undefined.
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

/// The claim: an agent is a Markdown file at any depth under the agents directory whose
/// frontmatter sets `name`, and a file there with no `name` is no agent. Mutation checked:
/// matching only a file directly under the directory leaves the nested agent undefined.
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

/// The claim: the primer and the root instructions define their sections with no owner.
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

/// The claim: every level-two heading of a section home owes a slug, its finding names the
/// repair, a slug at another level there defines nothing, and a fenced heading owes nothing.
/// Mutation checked: the rule applied at level three reports neither case.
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
    // The text each variant renders from its bricks names its heading or its slug.
    assert!(what(&found[0]).contains("heading \"Bare\""), "{found:#?}");
    assert!(
        what(&found[1]).contains("`##too-deep` is written")
            && what(&found[1]).contains("and defines nothing"),
        "{found:#?}"
    );
    assert!(!e.defines(&Kind::new(SKILL_KIND), "a-skill", "too-deep"));
}

/// The claim: a frontmatter `name` that differs from the skill's directory, or from the
/// agent's file, is a finding, and so is `name` written twice; a skill with no `name` is
/// accepted. Mutation checked: comparing the name only for agents misses the skill's.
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

/// The claim: a skill or an agent whose name a reference cannot spell is a finding, and
/// defines nothing. Mutation checked: deleting the grammar test defines `My_Skill`.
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

/// The claim: only the `name:` line is read, so a frontmatter the subset refuses, with a list
/// or an indented continuation, still names its file; quotes are removed.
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
    // A blank line is part of a YAML block; an indented `name:` is a nested mapping's; an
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

/// The claim: each harness kind takes the arities of the milestone's mapping table, and any
/// other is malformed with the kind's forms as its repair; under no harness the four words
/// are no kind, and a span headed by one is silent. Mutation checked: segmenting a harness
/// kind as a register kind makes a two-segment span malformed.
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
    let quiet = Anchors::declared(
        &Manifest::parse_legacy(Path::new("/nowhere"), none).expect("a declaration"),
    );
    for span in [
        "skill@x",
        "agent@y@part",
        "primer@part",
        "instructions@part",
    ] {
        assert_eq!(candidate(span, &quiet), Candidate::NotOne, "{span}");
    }
}

/// The claim: every kind name is refused as a plan's name, per
/// `design@model@a-placed-name-reads-as-nothing-else`. A built-in kind's name is one segment,
/// so the id grammar refuses it first; a declared register's name of two segments reaches the
/// kind test. Mutation checked: deleting the kind test passes `work-item`.
#[test]
fn a_kind_name_is_no_plan_name() {
    let text =
        "[project]\nchecker-version = \"fixture\"\nname = \"a-project\"\ncomponents = []\n\n\
                [locations.notes]\npath = \"notes\"\nregisters = [\"work-item\"]\n\n\
                [registers.work-item]\nscope = \"opt-in\"\nshape = \"file\"\ndir = \"work-items\"\n\n\
                [walk]\nskip-dirs = []\nskip-files = []\n\n";
    let m = Manifest::parse(Path::new("/nowhere"), text).expect("a declaration");
    for name in [
        "skill",
        "agent",
        "primer",
        "instructions",
        "design",
        "issue",
        "path",
        "planned",
    ] {
        assert!(milestone_refusal(name, &m).is_some(), "{name}");
    }
    assert_eq!(
        milestone_refusal("work-item", &m),
        Some(EntryRefusal::KindName)
    );
    assert_eq!(milestone_refusal("a-plan", &m), None);
}

/// The claim: an installed copy defines its entities and reports nothing, since it is never the
/// project's to repair. Mutation checked: reporting the installed copies' findings fails it.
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

/// The claim: an installed copy that defines one slug twice reports nothing either, so a stale
/// copy cannot stop a run before the finding that names the install. A walked file colliding
/// with a copy is still told. Mutation checked: leaving out the filter of `report_duplicates`
/// reports the copy's two sites.
#[test]
fn a_slug_an_installed_copy_defines_twice_reports_nothing() {
    let twice = "---\nname: knowledge-architect-old\n---\n# Old\n\n\
                 ## One `##twice-over`\n\n## Two `##twice-over`\n";
    let path = ".claude/skills/knowledge-architect-old/SKILL.md";
    let e = harness_table(vec![], vec![(path, twice)]);
    assert!(e.definition_findings().is_empty(), "{:#?}", whats(&e));
}

/// The claim: a frontmatter line that reads as a heading, inside a block holding a blank line,
/// is no heading of the section home. Mutation checked: reading observations from the first
/// line reports the comment line as an unslugged heading.
#[test]
fn a_frontmatter_line_is_no_section_heading() {
    let agent = "---\nname: my-agent\n\n## The tools it may use\ntools: Read\n---\n# A\n";
    let e = harness_table(vec![(".claude/agents/my-agent.md", agent)], vec![]);
    assert!(e.definition_findings().is_empty(), "{:#?}", whats(&e));
    assert!(e.defines(&Kind::new(AGENT_KIND), "", "my-agent"));
}

/// The claim: an agent's id is its file's name without one `.md`, so `dup.md.md` is an agent
/// named `dup.md`, which no reference can spell. Mutation checked: stripping every trailing
/// `.md` defines `dup`.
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

/// The claim: under `harness = []` a section home is an ordinary document, so a slug in the
/// root CLAUDE.md or a skill is a misplaced definition, per `design@model@harness-kinds`; the
/// harness kinds are listed as kinds only
/// under the harness. Mutation checked: skipping section homes whatever the harness passes
/// both; the harness kinds left out of the listing.
#[test]
fn under_no_harness_a_section_home_is_an_ordinary_document() {
    let none =
        "[project]\nchecker-version = \"fixture\"\nname = \"a-project\"\ncomponents = []\n\n\
                [walk]\nskip-dirs = []\nskip-files = []\n\n[agents]\nharness = []\n";
    let quiet = Anchors::declared(
        &Manifest::parse_legacy(Path::new("/nowhere"), none).expect("a declaration"),
    );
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

/// The claim: only the root CLAUDE.md and a `SKILL.md` directly in a skills directory are
/// section homes. Mutation checked: a nested CLAUDE.md, or a nested `SKILL.md`, read as one.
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

/// The claim: two agents of one name, in two directories, are the duplicate finding.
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

/// The claim: the message names the file the way a reader knows it.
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
    // The text the variant renders from its bricks names the heading.
    assert!(what(&found[0]).contains("heading \"Bare\""), "{found:#?}");
}

/// The claim: a skill the harness does not load, `synced` or a name beginning
/// `anthropic-skills`, is a finding, per `design@model@unusable-harness-name-is-a-finding`.
/// Mutation checked: testing only `synced` passes the second.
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

/// The definition findings of a project serving the `claude` harness, so the root CLAUDE.md
/// is a section home, over the documents given. The table reads the documents alone: no walk
/// and no file system, since a misplaced slug and the entity it names are both in the model.
fn misplaced(docs: Vec<(&str, &str)>) -> Vec<ModelFinding> {
    let (e, _) = plan_table(docs);
    e.definition_findings().to_vec()
}

/// The id and the reference forms of a misplaced slug, of any of the four kinds that offer
/// forms; `None` for another kind.
fn slug_and_forms(k: &EntityFinding) -> Option<(&str, &[String])> {
    match k {
        EntityFinding::MisplacedSlug { id, forms, .. }
        | EntityFinding::MisplacedItemLevel { id, forms, .. }
        | EntityFinding::MisplacedItem { id, forms, .. }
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

/// The claim: a `##<slug>` in a plan document's prose naming a section of the root CLAUDE.md
/// is told the section's reference form beside the move, per
/// `principle@finding-names-the-repair`. Mutation checked, and caught: in
/// `Entities::build`, `out.name_pointer_forms(anchors);` removed.
#[test]
fn a_slug_in_a_plan_naming_a_section_of_the_root_instructions_names_its_reference() {
    let found = misplaced(vec![
        (
            "CLAUDE.md",
            "# The project\n\n## Git `##git-workflow`\n\nAll work happens on a branch.\n",
        ),
        (
            "docs/plans/specs/a-spec/README.md",
            "# A spec\n\nThe branch follows `##git-workflow` of the root CLAUDE.md.\n",
        ),
    ]);
    let f = one_finding(&found, "git-workflow");
    assert_eq!(
        f.path().expect("a path"),
        Path::new("docs/plans/specs/a-spec/README.md")
    );
    assert!(
        matches!(
            entity(&f),
            EntityFinding::MisplacedItem { at: SlugSite::Inline, plan, .. } if plan == "a-spec"
        ),
        "{f:#?}"
    );
    assert_eq!(forms(&f), vec!["instructions@git-workflow"], "{f:#?}");
}

/// The claim: an item cited in prose in its definition form, inside an item section of its
/// own plan, is told where it stands, in the middle of a line rather than outside the item
/// sections, and is told the item's reference form. Mutations checked, each caught: in the
/// arm `MisplacedItem` of `EntityFinding::texts`, `SlugSite::Inline => "in the middle of a
/// line",` made `SlugSite::Inline => "outside the item sections",`; in
/// `Entities::sort_from`, `m.index = *to;` made `let _ = to;`.
#[test]
fn an_item_cited_in_its_definition_form_names_the_item_s_reference() {
    let spec = "# A spec\n\n## Arguments\n\n### The argument `##the-argument`\n\nBody.\n\n\
                ## Threads\n\n### A thread `##a-thread`\n\nIt rests on `##the-argument`.\n\n\
                ### A thread with no slug\n";
    let found = misplaced(vec![("docs/plans/specs/a-spec/README.md", spec)]);
    // The heading's finding is found first and put after the slug's in line order, so the
    // form follows the slug's finding through that sort: the heading's kind offers none.
    let headings: Vec<&EntityFinding> = found
        .iter()
        .map(entity)
        .filter(|k| matches!(k, EntityFinding::UnsluggedItem { .. }))
        .collect();
    assert_eq!(
        headings,
        vec![&EntityFinding::UnsluggedItem {
            text: "A thread with no slug".to_string(),
            section: "Threads".to_string(),
            register: "thread".to_string(),
        }],
        "{found:#?}"
    );
    // The text the variant renders from its bricks names the heading and the slug it lacks.
    let w = what(headings[0]);
    assert!(
        w.contains("heading \"A thread with no slug\"") && w.contains("carries no slug"),
        "{w}"
    );
    let f = one_finding(&found, "the-argument");
    let k = entity(&f);
    assert!(
        matches!(
            k,
            EntityFinding::MisplacedItem { at: SlugSite::Inline, plan, .. } if plan == "a-spec"
        ),
        "{f:#?}"
    );
    assert_eq!(
        what(k),
        "`##the-argument` is written in the middle of a line of the plan `a-spec` and defines \
         nothing"
    );
    assert_eq!(forms(&f), vec!["argument@a-spec@the-argument"], "{f:#?}");
}

/// The claim: a slug at the wrong heading level in an item section, whose id names an item of
/// the plan, is told the item's reference form. Mutation checked, and caught: in
/// `EntityFinding::forms_mut`, the arm `MisplacedItemLevel` removed.
#[test]
fn a_slug_at_the_wrong_level_of_an_item_section_names_the_item_s_reference() {
    let spec = "# A spec\n\n## Arguments\n\n### The argument `##the-argument`\n\n\
                #### Again `##the-argument`\n";
    let found = misplaced(vec![("docs/plans/specs/a-spec/README.md", spec)]);
    let f = one_finding(&found, "the-argument");
    assert!(
        matches!(entity(&f), EntityFinding::MisplacedItemLevel { .. }),
        "{f:#?}"
    );
    assert_eq!(forms(&f), vec!["argument@a-spec@the-argument"], "{f:#?}");
}

/// The claim: an item of another plan is not offered, since an item is cited only from inside
/// its own plan, and a slug that names nothing keeps its repair as it was. Mutation checked,
/// and caught: in `Entities::name_pointer_forms`,
/// `!item || m.plan.as_deref() == Some(anchor.as_str())` made `!item || !m.id.is_empty()`.
#[test]
fn an_item_of_another_plan_and_a_slug_naming_nothing_keep_the_move_alone() {
    let found = misplaced(vec![
        (
            "docs/plans/specs/a-spec/README.md",
            "# A spec\n\n## Arguments\n\n### The argument `##the-argument`\n",
        ),
        (
            "docs/plans/specs/another-spec/README.md",
            "# Another spec\n\nIt reads `##the-argument` and `##names-nothing`.\n",
        ),
    ]);
    for slug in ["the-argument", "names-nothing"] {
        let f = one_finding(&found, slug);
        assert_eq!(
            f.path().expect("a path"),
            Path::new("docs/plans/specs/another-spec/README.md")
        );
        assert!(forms(&f).is_empty(), "{f:#?}");
    }
}

/// The claim: outside a plan, a slug naming entries of several registers names every form,
/// and a slug in a section home of the harness names a section's. Mutations checked, each
/// caught: in `Entities::name_pointer_forms`, `.take(1)` added before the `.map` that spells
/// each form; in `Entities::section_home`, `misplaced.push((findings.len(), id.clone()));`
/// removed.
#[test]
fn a_slug_naming_several_entities_names_each_form() {
    let found = misplaced(vec![
        (
            "CLAUDE.md",
            "# The project\n\n## Git `##git-workflow`\n\nAs `##git-workflow` says.\n",
        ),
        (
            "docs/design.md",
            "# Design\n\n### A decision `##one-subject`\n\nSee `##one-subject` below.\n",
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

/// Shared entry trees reject retired citations without offering a same-named
/// surviving design. Mutation checked by bypassing retired kind recognition
/// and by enabling the historical namespace for Claude workers.
#[test]
fn retired_citations() {
    for agents in [
        "",
        "[]",
        r#"["claude"]"#,
        r#"["codex"]"#,
        r#"["claude","codex"]"#,
    ] {
        let mut text=String::from("[project]\nchecker-version = \"fixture\"\nname = \"example\"\ncomponents = []\n[walk]\nskip-dirs = []\nskip-files = []\n");
        if !agents.is_empty() {
            text.push_str(&format!("[agents]\nharness = {agents}\n"));
        }
        let m = Manifest::parse(Path::new("/nowhere"), &text).unwrap();
        assert!(m.complaints().is_empty());
        assert_eq!(m.required_documents(), ["README.md"]);
        assert!(!m.owned(Path::new(PRIMER_PATH)));
        let a = Anchors::declared(&m);
        let e = table_under(
            vec![
                ("docs/design.md", "### Kept `##same-name`\n"),
                (".claude/skills/same-name/SKILL.md", "# Project skill\n"),
            ],
            &a,
        );
        assert_eq!(e.len(), 1);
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
            assert!(repair.contains("activity") && !repair.contains("same-name"));
        }
    }
}
