//! The reference cases are too large to review in one read. Keep each family with
//! its fixtures and share the checks here so every family exercises the same resolver.

mod entities;
mod goals;
mod harness;
mod links;
mod paths;
mod planned;
mod registers;
mod rejected;

use super::finding::GOALS_HOME_REPAIR;
use super::*;

/// A finding of this family at a line of `file`, with no fix, as a run collects it.
fn found_at(kind: ReferencesFinding, file: &str, line: u32) -> Finding {
    Finding::References(Found {
        kind,
        source: Some(crate::model::Source::file(
            PathBuf::from(file),
            Some(crate::model::Region::line(line)),
        )),
        fix: None,
    })
}

/// The claim: a reference the resolver refuses is the variant carrying its cause, its span and
/// its document, at its line; it renders the two texts the cause gives at that document, each
/// in its own place, and in a goals home the cause's statement with the goals home's repair.
/// Each text is told by a fragment only it holds and by the values it carries, per
/// `design@knowledge-architect@cause-text-by-fragment-unless-absence`. That the brick `file`
/// reaches the cause's texts is the claim of
/// `a_path_at_a_plan_refused_in_its_readme_names_the_relative_link`. Mutation checked: the
/// goals home's arm of `Unresolved` given `cause.texts_at(span, Some(file))`.
#[test]
fn a_reported_cause_writes_its_two_texts_in_a_finding() {
    let cause = resolve::Cause::Missing {
        target: std::path::PathBuf::from("a/b.rs"),
    };
    let (what, action) = cause.texts("path@x@b.rs");
    assert!(what.starts_with("`path@x@b.rs` does not exist"), "{what}");
    assert!(what.contains("`a/b.rs`"), "{what}");
    assert!(action.starts_with("repair the pointer"), "{action}");
    let finding = reported(&cause, Path::new("r.md"), 3, "path@x@b.rs");
    let kind = |goals_home| ReferencesFinding::Unresolved {
        span: "path@x@b.rs".to_string(),
        cause: cause.clone(),
        file: PathBuf::from("r.md"),
        goals_home,
        level: Default::default(),
    };
    assert_eq!(finding, found_at(kind(false), "r.md", 3));
    let context = crate::model::RenderContext::default();
    assert_eq!(finding.texts(&context), (what.clone(), action));
    let in_home = reported_in(&cause, Path::new("r.md"), 3, "path@x@b.rs", true, false);
    assert_eq!(in_home, found_at(kind(true), "r.md", 3));
    assert_eq!(
        in_home.texts(&context),
        (what, GOALS_HOME_REPAIR.to_string())
    );
}

/// The claim: in a file `[walk.citation-free]` matches, every finding an observation raises
/// carries the repair its level gives, as a brick `repairs_at` sets, a link's the level's link
/// repair and a plain word's with the advice to rename; a reference the level refuses is the
/// variant of the refusal, unresolved; and a file no glob matches keeps every repair its own.
/// The texts read the brick in place of the variant's own repair. Mutations checked: in
/// `repairs_at`, `matches!(what, Observation::PlainWord(_))` made `false`; the arm
/// `(Level::Entries, Observation::Link(_))` given `CitationFreeRepair::Entries`; and in
/// `ReferencesFinding::texts`, the brick's text ignored.
#[test]
fn a_citation_free_level_sets_its_repair_on_each_finding_as_a_brick() {
    let text = "[project]\nchecker-version = \"fixture\"\nname = \"a-project\"\n\
             components = [\"parts/a-part\"]\n\n[walk]\nskip-dirs = []\nskip-files = []\n\n\
             [walk.citation-free]\nall = [\"free/all-*.md\"]\nentries = [\"free/entries-*.md\"]\n";
    let m = Manifest::parse(std::path::Path::new("/nowhere"), text).expect("a declaration");
    let anchors = Anchors::of(&m, &[] as &[std::path::PathBuf]);
    let (found, _) = found_under(
        vec![
            ("docs/design/decisions.md", head()),
            (
                "free/entries-a.md",
                "The a-decision word.\n\nSee [it](gone.md).\n\n`design@a-project@a-decision`\n",
            ),
            ("free/all-a.md", "The bare `a-decision`.\n"),
            ("notes/prose.md", "The a-decision word.\n"),
        ],
        &[],
        &[],
        &anchors,
        m.citation_free(),
    );
    use crate::check::citation_free::{
        CitationFreeRepair, EntriesRefusal, LevelRefusal, LevelRepair,
    };
    let form = vec!["design@a-project@a-decision".to_string()];
    let plain = |level| ReferencesFinding::IdOutsideForm {
        id: "a-decision".to_string(),
        how: IdForm::Plain,
        forms: form.clone(),
        level,
    };
    assert_eq!(
        found,
        [
            found_at(
                plain(LevelRepair {
                    repair: CitationFreeRepair::Entries,
                    rename: true,
                }),
                "free/entries-a.md",
                1
            ),
            found_at(
                ReferencesFinding::LinkOutsideNavigation {
                    target: "gone.md".to_string(),
                    goals_home: false,
                    level: LevelRepair {
                        repair: CitationFreeRepair::EntriesLink,
                        rename: false,
                    },
                },
                "free/entries-a.md",
                3
            ),
            found_at(
                ReferencesFinding::RefusedByLevel {
                    span: "design@a-project@a-decision".to_string(),
                    refusal: LevelRefusal::Entries(EntriesRefusal::ProjectEntry),
                },
                "free/entries-a.md",
                5
            ),
            found_at(
                ReferencesFinding::IdOutsideForm {
                    id: "a-decision".to_string(),
                    how: IdForm::Bare,
                    forms: form.clone(),
                    level: LevelRepair {
                        repair: CitationFreeRepair::All,
                        rename: false,
                    },
                },
                "free/all-a.md",
                1
            ),
            found_at(plain(LevelRepair::default()), "notes/prose.md", 1),
        ]
    );
    let context = crate::model::RenderContext::default();
    let action = |f: &Finding| f.texts(&context).1;
    assert!(
        action(&found[0]).starts_with("rewrite the sentence in words, naming what it points at with no reference, or cite only")
            && action(&found[0]).ends_with("rename what it names so that its slug is not an ordinary word, a goal through its project's goal-setting"),
        "{found:#?}"
    );
    assert!(
        action(&found[1]).starts_with("rewrite the link in words")
            && action(&found[1]).contains("entries declares"),
        "{found:#?}"
    );
    assert!(
        action(&found[3]).contains("[walk.citation-free] all declares this file free"),
        "{found:#?}"
    );
    assert_eq!(
        action(&found[4]),
        "write `design@a-project@a-decision`; where the word is meant as an ordinary term, \
             rename what it names so that its slug is not an ordinary word"
    );
}

use crate::model::Model;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

// Every fixture spells its reference inline: the checker reads no string literal of its
// own source, per `design@check@checker-source-literals-are-data`.

/// A historical manifest declaring one component beside the root, against a root nothing reads.
fn manifest() -> Manifest {
    let text = "[project]\nchecker-version = \"fixture\"\nname = \"a-project\"\ncomponents = [\"parts/a-part\"]\n\n\
             [walk]\nskip-dirs = []\nskip-files = []\n\n\
             ";
    Manifest::parse_legacy(std::path::Path::new("/nowhere"), text).expect("a declaration")
}

/// The same historical manifest, opting into the record migration window, so its legacy
/// registers exist wherever their homes are observed.
fn legacy_manifest() -> Manifest {
    let text = "[project]\nchecker-version = \"fixture\"\nname = \"a-project\"\ncomponents = [\"parts/a-part\"]\n\
             legacy-records = true\n\n\
             [walk]\nskip-dirs = []\nskip-files = []\n\n\
             ";
    Manifest::parse_legacy(std::path::Path::new("/nowhere"), text).expect("a declaration")
}

/// The anchors of `manifest` over the paths of `docs`, through which alone a legacy home is
/// observed.
fn observed(manifest: &Manifest, docs: &[(&str, &str)]) -> Anchors {
    let paths: Vec<PathBuf> = docs.iter().map(|(p, _)| PathBuf::from(p)).collect();
    Anchors::of(manifest, &paths)
}

/// The findings and counts over documents under the legacy manifest, its legacy homes
/// observed through the documents' paths.
fn checked_legacy(docs: Vec<(&str, &str)>, present: &[String]) -> (Vec<String>, Counts) {
    let anchors = observed(&legacy_manifest(), &docs);
    checked_under(docs, present, &anchors)
}

/// The findings themselves, and the counts, over documents under the legacy manifest, its
/// legacy homes observed through the documents' paths.
fn found_legacy(docs: Vec<(&str, &str)>, present: &[String]) -> (Vec<Finding>, Counts) {
    let anchors = observed(&legacy_manifest(), &docs);
    found_under(docs, present, &[], &anchors, &CitationFree::default())
}

/// The findings and counts over documents, against a listing.
fn checked_docs(
    manifest: &Manifest,
    docs: Vec<(&str, &str)>,
    present: &[String],
) -> (Vec<String>, Counts) {
    checked_under(
        docs,
        present,
        &Anchors::of(manifest, &[] as &[std::path::PathBuf]),
    )
}

/// The findings of an orphan `rejected` entry among `found`, in order.
fn orphans(found: &[Finding]) -> Vec<Finding> {
    found
        .iter()
        .filter(|f| {
            matches!(
                f,
                Finding::References(Found {
                    kind: ReferencesFinding::OrphanRejected { .. },
                    ..
                })
            )
        })
        .cloned()
        .collect()
}

/// The same, over a stated anchor list.
fn checked_under(
    docs: Vec<(&str, &str)>,
    present: &[String],
    anchors: &Anchors,
) -> (Vec<String>, Counts) {
    checked_ignoring_under(docs, present, &[], anchors)
}

/// The same, with a stated batch of ignore answers.
///
/// A spelling here is what `git::ignore_query` produces and what one `git check-ignore`
/// batch would have returned; no test spawns git, which is the same reason a check may not.
fn checked_ignoring_under(
    docs: Vec<(&str, &str)>,
    present: &[String],
    ignored: &[&str],
    anchors: &Anchors,
) -> (Vec<String>, Counts) {
    let (found, counts) = found_under(docs, present, ignored, anchors, &CitationFree::default());
    (found.iter().map(|f| f.to_string()).collect(), counts)
}

/// The findings themselves, and the counts, over documents judged under `free`.
fn found_under(
    docs: Vec<(&str, &str)>,
    present: &[String],
    ignored: &[&str],
    anchors: &Anchors,
    free: &CitationFree,
) -> (Vec<Finding>, Counts) {
    let model = Model::from_documents(
        docs.into_iter()
            .map(|(p, t)| (PathBuf::from(p), t.to_string()))
            .collect(),
    );
    let committed = HashMap::new();
    let present: HashSet<PathBuf> = present.iter().map(PathBuf::from).collect();
    let directories = crate::check::testing::implied_directories(&present);
    let outside = Vec::new();
    let inputs = Inputs {
        committed: &committed,
        configs: &HashMap::new(),
        configs_not_text: &std::collections::HashSet::new(),
        generated_unreadable: &std::collections::HashSet::new(),
        present: &present,
        directories: &directories,
        outside: &outside,
        ignored: &ignored.iter().map(|s| (*s).to_string()).collect(),
        tracked_and_ignored: &[],
        refused: &[],
        links: &[],
        worktrees_ignored: true,
        local_document_ignored: None,
        local_document_committed: false,
        compare_entry: true,
    };
    check_under(&model, &inputs, anchors, free)
}

/// The findings and counts over one document, placed under `notes/`.
fn checked(manifest: &Manifest, text: &str, present: &[String]) -> (Vec<String>, Counts) {
    checked_in(manifest, "notes/prose.md", text, present)
}

/// The same, with a stated batch of ignore answers.
fn checked_ignoring(
    manifest: &Manifest,
    text: &str,
    present: &[String],
    ignored: &[&str],
) -> (Vec<String>, Counts) {
    checked_ignoring_under(
        vec![("notes/prose.md", text)],
        present,
        ignored,
        &Anchors::of(manifest, &[] as &[std::path::PathBuf]),
    )
}

/// The same, with the document at a chosen path — what the navigation rule reads.
fn checked_in(
    manifest: &Manifest,
    at: &str,
    text: &str,
    present: &[String],
) -> (Vec<String>, Counts) {
    checked_docs(manifest, vec![(at, text)], present)
}

/// The mock component's tree: the document, and the directory chain above it.
fn tree() -> Vec<String> {
    vec![
        "parts/a-part/notes/real/a.md".to_string(),
        "parts/a-part/notes/real".to_string(),
        "parts/a-part/notes".to_string(),
        "parts/a-part".to_string(),
        "parts".to_string(),
    ]
}

/// A design area defining the subject `a-decision`.
fn head() -> &'static str {
    "# Decisions\n\n## The decision `subject:a-decision`\n\n### Why\n\nIt holds.\n"
}

/// A historical manifest with the root and one Component beside it.
fn root_and_part_manifest() -> Manifest {
    let text = "[project]\nchecker-version = \"fixture\"\nname = \"a-project\"\n\
             components = [\"parts/a-part\"]\n\n\
             [walk]\nskip-dirs = []\nskip-files = []\n\n";
    Manifest::parse_legacy(std::path::Path::new("/nowhere"), text).expect("a declaration")
}

/// The claim: an area is cited by its path in its register, and the words naming it are ordinary
/// prose elsewhere. A path no area has is one finding.
#[test]
fn an_area_name_only_points_when_explicitly_cited() {
    let area = ("docs/design/storage/slow-path.md", head());
    let cited = |note: &str| {
        let docs = vec![area, ("docs/notes.md", note)];
        checked_docs(&manifest(), docs, &[]).0
    };
    let found = cited("The slow-path costs are in `design-area@a-project@storage/slow-path`.\n");
    assert!(found.is_empty(), "{found:?}");
    let found = cited("`design-area@a-project@slow-path`\n");
    assert_eq!(found.len(), 1, "{found:?}");
}

/// The claim: a premise declared with `relies-on` is a citation like any other, so a missing
/// target is one finding at the declaration, from a design or a grounding subject and from a
/// principle embedded in one. An existing target is none.
#[test]
fn a_reliance_on_a_missing_target_is_reported_at_its_declaration() {
    let design = "# Decisions\n\n## The decision `subject:a-decision`\n\n\
                  ### A rule `principle:a-rule`\n\n\
                  - `relies-on` `design@a-part@gone-decision`\n\n\
                  ### Why\n\n- `relies-on` `principle@a-rule`\n\
                  - `relies-on` `assumption@gone-premise`\n";
    let grounding = "# Runs\n\n## A finding `subject:a-finding`\n\n### Observed\n\n\
                     - `relies-on` `design@a-project@a-decision`\n\
                     - `relies-on` `grounding@a-project@gone-finding`\n";
    let (found, _) = checked_docs(
        &manifest(),
        vec![
            ("docs/design/decisions.md", design),
            ("docs/grounding/runs.md", grounding),
        ],
        &[],
    );
    assert_eq!(found.len(), 3, "{found:#?}");
    for (site, id) in [
        ("docs/design/decisions.md:7 ", "`gone-decision`"),
        ("docs/design/decisions.md:12 ", "`gone-premise`"),
        ("docs/grounding/runs.md:8 ", "`gone-finding`"),
    ] {
        assert!(
            found.iter().any(|f| f.starts_with(site) && f.contains(id)),
            "{site}{id}: {found:#?}"
        );
    }
}
