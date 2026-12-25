//! The tests of references, with one file for each family of cases. They share the fixtures below.

mod entities;
mod goals;
mod harness;
mod links;
mod paths;
mod planned;
mod registers;

use super::finding::GOALS_HOME_REPAIR;
use super::*;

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

/// Each text is recognised by a part that only it contains, per
/// `design@knowledge-architect@cause-text-by-fragment-unless-absence`. The document reaches the
/// finding as well, because some repairs are legal only there.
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

/// A link, a plain word and a refused reference each need a different repair, and the unmatched
/// file keeps its own.
#[test]
fn a_citation_free_level_sets_its_repair_on_each_finding_as_a_brick() {
    let text = "[project]\nhandbook = 'v1'\nchecker-version = \"fixture\"\nname = \"a-project\"\n\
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

// Write each reference inline. The checker does not read the strings of its own source, per
// `design@check@checker-source-literals-are-data`.

/// The manifest of a project without a handbook, with one component beside the root.
fn manifest() -> Manifest {
    let text = "[project]\nchecker-version = \"fixture\"\nname = \"a-project\"\ncomponents = [\"parts/a-part\"]\n\n\
             [walk]\nskip-dirs = []\nskip-files = []\n\n\
             ";
    Manifest::parse(std::path::Path::new("/nowhere"), text).expect("a declaration")
}

/// The same, with two registers of its own.
fn declaring_manifest() -> Manifest {
    let text = "[project]\nchecker-version = \"fixture\"\nname = \"a-project\"\ncomponents = [\"parts/a-part\"]\n\
             \n\
             [registers.alarm]\nscope = \"component\"\nshape = \"heading\"\ndir = \"alarms\"\nlevel = 2\n\n[registers.refusal]\nscope = \"component\"\nshape = \"heading\"\ndir = \"refusals\"\nlevel = 3\n\n\
             [walk]\nskip-dirs = []\nskip-files = []\n\n\
             ";
    Manifest::parse(std::path::Path::new("/nowhere"), text).expect("a declaration")
}

/// The anchors of `manifest` over the paths of `docs`.
fn observed(manifest: &Manifest, docs: &[(&str, &str)]) -> Anchors {
    let paths: Vec<PathBuf> = docs.iter().map(|(p, _)| PathBuf::from(p)).collect();
    Anchors::of(manifest, &paths)
}

/// Judge documents under [`declaring_manifest`].
fn checked_declaring(docs: Vec<(&str, &str)>, present: &[String]) -> (Vec<String>, Counts) {
    let anchors = observed(&declaring_manifest(), &docs);
    checked_under(docs, present, &anchors)
}

/// Judge documents in a tree that holds `present`.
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

/// The same, with stated anchors.
fn checked_under(
    docs: Vec<(&str, &str)>,
    present: &[String],
    anchors: &Anchors,
) -> (Vec<String>, Counts) {
    checked_ignoring_under(docs, present, &[], anchors)
}

/// The same, with the spellings that Git would report as ignored, as `git::ignore_query` writes
/// them.
fn checked_ignoring_under(
    docs: Vec<(&str, &str)>,
    present: &[String],
    ignored: &[&str],
    anchors: &Anchors,
) -> (Vec<String>, Counts) {
    let (found, counts) = found_under(docs, present, ignored, anchors, &CitationFree::default());
    (found.iter().map(|f| f.to_string()).collect(), counts)
}

/// The findings before they are rendered.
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

/// Judge one document under `notes/`, where links are not allowed.
fn checked(manifest: &Manifest, text: &str, present: &[String]) -> (Vec<String>, Counts) {
    checked_in(manifest, "notes/prose.md", text, present)
}

/// The same, with the spellings that Git would report as ignored.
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

/// The same, with the document at a chosen path.
fn checked_in(
    manifest: &Manifest,
    at: &str,
    text: &str,
    present: &[String],
) -> (Vec<String>, Counts) {
    checked_docs(manifest, vec![(at, text)], present)
}

/// The component's tree, with the directories above each file.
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

/// Another manifest without a handbook, with the root and one component.
fn root_and_part_manifest() -> Manifest {
    let text = "[project]\nchecker-version = \"fixture\"\nname = \"a-project\"\n\
             components = [\"parts/a-part\"]\n\n\
             [walk]\nskip-dirs = []\nskip-files = []\n\n";
    Manifest::parse(std::path::Path::new("/nowhere"), text).expect("a declaration")
}

/// An area may be named with ordinary words, so its name alone must not count as a pointer.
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

/// A premise that no longer exists must be reported where the argument relies on it, or nobody
/// would look at that argument again.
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
