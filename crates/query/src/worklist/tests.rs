//! The tests of `worklist`'s writer, judge and format, each over a project stated in memory.

use crate::graph::{self, Graph, Role};
use crate::model::table::{Anchors, Entities};
use crate::Manifest;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use super::format::*;
use super::inputs::*;
use super::judge::*;
use super::scope::*;
use super::write::*;
use crate::Model;

fn group(kind: graph::GroupKind) -> graph::Group {
    graph::Group {
        name: "a-unit :: A subject".to_string(),
        key: (String::new(), String::new(), String::new()),
        unit: "a-unit".to_string(),
        kind,
        entries: Vec::new(),
        prose: String::new(),
        sections: Default::default(),
        home_prose: String::new(),
    }
}

/// The manifest `table_of` reads its documents under.
fn table_manifest() -> Manifest {
    let text =
        "[project]\nlegacy-records = true\nchecker-version = \"fixture\"\nname = \"a-project\"\ncomponents = []\n\n\
         [locations.notes]\npath = \"notes\"\nregisters = [\"rule\"]\n\n\
         [registers.rule]\nscope = \"opt-in\"\nshape = \"heading\"\ndir = \"rules\"\nlevel = 2\n\n\
         [agents]\nharness = []\n\n[walk]\nskip-dirs = []\nskip-files = []\n";
    Manifest::parse(Path::new("/nowhere"), text).expect("a declaration")
}

/// A model of `docs`, by path and text, with the anchors and entities of the manifest of one
/// Component, `a-project`, which declares a heading register `rule` in a location `notes` and keeps
/// the legacy records, so a `tripwire` home among `docs` is a register.
fn table_of(docs: &[(&str, &str)]) -> (Model, Anchors, Entities) {
    let manifest = table_manifest();
    let model = Model::from_documents(
        docs.iter()
            .map(|(p, t)| (PathBuf::from(p), t.to_string()))
            .collect(),
    );
    let paths: Vec<PathBuf> = docs.iter().map(|(p, _)| PathBuf::from(p)).collect();
    let anchors = Anchors::of(&manifest, &paths);
    let entities = Entities::build(&model, &anchors);
    (model, anchors, entities)
}

/// The record of `table_of`'s manifest used by the tests of the seeds, the marks and the
/// rendering: two heads under two subjects, the second citing the first, a goal and a rule.
fn small_graph() -> (Graph, BTreeMap<String, usize>) {
    let (model, anchors, entities) = table_of(&[
        (
            "docs/design.md",
            "# Design\n\n## First\n\n### One head `##h-one`\n\nOne.\n\n## Second\n\n\
             ### Two head `##h-two`\n\nIt cites `design@a-project@h-one`.\n",
        ),
        (
            "docs/goals.md",
            "# Goals\n\n### A goal `##a-goal`\n\nThe goal.\n",
        ),
        (
            "notes/rules.md",
            "# Rules\n\n## A rule `##a-rule`\n\nThe rule.\n",
        ),
    ]);
    let graph = graph::graph(&model, &anchors, &entities, "cargo klarch");
    let index = graph
        .entries
        .iter()
        .enumerate()
        .map(|(i, e)| (e.reference(), i))
        .collect();
    (graph, index)
}

/// The references of `set`, sorted.
fn references_of(graph: &Graph, set: &BTreeSet<usize>) -> Vec<String> {
    let mut out: Vec<String> = set.iter().map(|&i| graph.entries[i].reference()).collect();
    out.sort();
    out
}

/// An entry of `role` that is no seed, cites none, and did not change.
fn plain(role: Role) -> Listed {
    Listed {
        role,
        seed: false,
        cites_seed: false,
        changed: false,
    }
}

/// A body of eleven words, and a quotation of its second to ninth.
const BODY: &str = "### A head `##a-head`\n\nIt serves the work\nof the project.";
const QUOTE: &str = "A head `##a-head` It serves the work of";

fn line(verdict: &str, against: &str, action: &str, quote: &str, reason: &str) -> Verdict {
    parse_fields(&format!(
        "verdict: {verdict} | against: {against} | action: {action} | owner-question: | \
         quote: {quote} | reason: {reason}"
    ))
    .expect("a verdict line")
}

fn findings(role: Role, fields: &Verdict) -> Vec<String> {
    judge(
        "r:1",
        "x@a@b",
        &plain(role),
        fields,
        &["one-thread".to_string()],
        BODY,
    )
}

/// A report of `lines`, closed by `closing`.
fn report(lines: &str, closing: &str) -> String {
    format!("# The report of agent-1\n\nIntro.\n\n{lines}\n{closing}")
}

/// The snapshot of the entries `a@x@one` and `a@x@two`, each with `BODY`.
fn shown_ab() -> BTreeMap<String, Shown> {
    ["a@x@one", "a@x@two"]
        .map(|r| {
            (
                r.to_string(),
                Shown {
                    own: format!("{r}  docs/x.md:1\n\n{BODY}"),
                    inbound: "referenced by nothing".to_string(),
                },
            )
        })
        .into_iter()
        .collect()
}

/// A verdict line of `reference` that passes `judge`.
fn passing(reference: &str) -> String {
    format!(
        "- {reference} | verdict: unrelated | against: - | action: none | owner-question: | \
         quote: {QUOTE} | reason: r\n"
    )
}

/// An issue, a tripwire, a head, a goal and a rule, each with what the title listing reads of it,
/// in a project of `table_of`'s manifest. The tripwire's clauses are lines of one paragraph, as the
/// tripwire standard writes them; a trigger wraps onto a line opening `#<id>`, which is no heading.
fn titled_graph() -> Graph {
    let (model, anchors, entities) = table_of(&[
        (
            "docs/design.md",
            "# Design\n\n## A subject\n\n### A head `##a-head`\n\nIts argument.\n",
        ),
        ("docs/goals.md", "# Goals\n\n### A goal `##a-goal`\n\nx\n"),
        (
            "docs/tripwires.md",
            "# Tripwires\n\n## Guarding the head `##a-wire`\n\n**Fires when:** a first line\n\
             and a second.\n**Response:** a response.\n**Watches until:** x.\n",
        ),
        (
            "docs/open-issues/by-subsection.md",
            "---\nkind: deferred\n---\n# By subsection\n\n## Summary\n\n\
             ```text\n### Re-entry point\nfenced\n```\n\n## Details\n\n\
             ### Trigger\n\nThe trigger\n#a-thread whole.\n\n\
             ### Re-entry point\n\nThe point.\n\n### Why it matters\n\nx\n",
        ),
        (
            "docs/open-issues/by-short-subsection.md",
            "---\nkind: todo\n---\n# By short subsection\n\n## Details\n\n### Re-entry\n\n\
             The short one.\n",
        ),
        (
            "docs/open-issues/by-paragraph.md",
            "---\nkind: todo\n---\n# By paragraph\n\n## Details\n\nRe-entry point: the next\n\
             change.\n### Why it matters\nAnother paragraph.\n",
        ),
        (
            "docs/open-issues/by-the-point.md",
            "---\nkind: design\n---\n# By the point\n\n## Details\n\nx\n\n\
             The re-entry point: a discussion.\n",
        ),
        (
            "docs/open-issues/by-a-bold-point.md",
            "---\nkind: design\n---\n# By a bold point\n\n## Details\n\nx\n\n\
             **The re-entry point**: the next audit.\n",
        ),
        (
            "docs/open-issues/by-its-point.md",
            "---\nkind: design\n---\n# By its point\n\n## Details\n\nx\n\n\
             The issue waits. Its Re-entry point is the next change\nof the parser.\n",
        ),
        (
            "docs/open-issues/by-a-later-label.md",
            "---\nkind: design\n---\n# By a later label\n\n## Summary\n\n\
             A summary that names a re-entry point in passing.\n\n## Details\n\n\
             Re-entry point: the next\nrelease.\n",
        ),
        (
            "docs/open-issues/by-a-bold-label.md",
            "---\nkind: design\n---\n# By a bold label\n\n## Details\n\nx\n\n\
             **Re-entry point:** the next pass.\n",
        ),
        (
            "docs/open-issues/by-a-lower-case-label.md",
            "---\nkind: design\n---\n# By a lower-case label\n\n## Details\n\n\
             re-entry point: the next tag.\n",
        ),
        (
            "docs/open-issues/by-label-words-with-no-colon.md",
            "---\nkind: design\n---\n# By label words with no colon\n\n## Details\n\n\
             The re-entry point is met by later work.\n\nNothing else.\n",
        ),
        (
            "docs/open-issues/by-two-labels.md",
            "---\nkind: design\n---\n# By two labels\n\n## Details\n\n\
             Re-entry point: the first.\n\nRe-entry point: the second.\n",
        ),
        (
            "docs/open-issues/by-a-label-alone.md",
            "---\nkind: design\n---\n# By a label alone\n\n## Summary\n\n\
             A summary that names a re-entry point in passing.\n\n## Details\n\n\
             Re-entry point:\n\n- the next release.\n",
        ),
        (
            "docs/open-issues/by-a-label-alone-at-the-end.md",
            "---\nkind: design\n---\n# By a label alone at the end\n\n## Details\n\n\
             x\n\n**Re-entry point:**\n",
        ),
        ("notes/rules.md", "# Rules\n\n## A rule `##a-rule`\n\nx\n"),
    ]);
    graph::graph(&model, &anchors, &entities, "cargo klarch")
}

/// The line `titles::line` writes for the entry of `g` whose reference is `reference`.
fn title_line(g: &Graph, reference: &str) -> String {
    let entry = g
        .entries
        .iter()
        .find(|e| e.reference() == reference)
        .expect("the entry");
    super::titles::line(entry)
}

mod judgements;
mod reports;
mod selection;
mod titles;
mod writing;
