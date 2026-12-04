//! `worklist --titles`: the title listing the seed review reads before `--out`, per
//! #seed-review and #seed-review-load of `spec@plans@scoped-record-search`.
//!
//! The listing holds what a title shows of every entry of the record but the goals, which the goal
//! agents grade whole at every search: the title of each design head, principle, `rejected` entry
//! and entry of a declared register; each issue's title with its trigger and its re-entry point,
//! which a title does not show; and each tripwire's title with its firing clause. It counts
//! against the bound as an agent's reading does: above it, the listing is cut by search unit, one
//! file per unit, so that one seed reviewer per file reads it.

use super::write::{output_dir, touched};
use crate::graph::{self, Entry, Graph, Role};
use crate::model::slashed;
use crate::model::table::{Anchors, Entities};
use crate::output::outln;
use crate::Manifest;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// The listing, where it holds no more words than the bound.
pub(super) const TITLES_FILE: &str = "titles.md";

/// The issue subsection that holds its trigger, at level three.
const TRIGGER: &str = "Trigger";
/// The issue subsections that hold its re-entry point, at level three, and the opening of the
/// paragraph that holds it otherwise: the three forms the issues of this repository use.
const RE_ENTRY: [&str; 2] = ["Re-entry", "Re-entry point"];
const RE_ENTRY_PARAGRAPH: &str = "Re-entry point:";
/// The opening of a tripwire's firing clause.
const FIRES_WHEN: &str = "**Fires when:**";

/// Write the title listing into `dir`, per `WorklistMode::Titles`.
///
/// Every refusal comes before the first write, as `--out`'s do: an incomplete model, a `dir` the
/// walk would read or that holds anything, a Component named that is none, and a planned file
/// outside the project or whose path holds a line break.
pub(super) fn titles(
    manifest: &Manifest,
    dir: &Path,
    bound: usize,
    planned: &[PathBuf],
    components: &[String],
    checker: &[&Path],
) -> Result<ExitCode, String> {
    let model = crate::Model::build(manifest, checker).map_err(|e| e.to_string())?;
    crate::model::foundation::complete_working_tree(manifest, &model)?;
    let (dir, root) = output_dir(manifest, dir)?;
    let (planned, touched) = touched(manifest, &root, planned, components, TITLES_FILE)?;
    let anchors = Anchors::of(manifest, model.listing());
    let entities = Entities::build(&model, &anchors);
    let graph = graph::graph(&model, &anchors, &entities);
    let files = listings(&graph, &planned, &touched, bound);
    std::fs::create_dir_all(&dir)
        .map_err(|e| format!("{}: {e}. Nothing was written.", dir.display()))?;
    for (name, text) in &files {
        let path = dir.join(name);
        std::fs::write(&path, text).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    if files.len() > 1 {
        let whole: usize = files.iter().map(|(_, t)| words(t)).sum();
        outln!(
            "the listing holds about {whole} words, above the {bound}-word bound: one listing \
             per search unit"
        );
    }
    for (name, text) in &files {
        outln!("{}  {} words", dir.join(name).display(), words(text));
    }
    Ok(ExitCode::SUCCESS)
}

fn words(text: &str) -> usize {
    text.split_whitespace().count()
}

/// The files of the listing, each its name and its text: `titles.md` where the whole listing holds
/// at most `bound` words, or else one `titles-<search unit>.md` per search unit that holds an entry
/// of the listing, each under the same opening lines, which name the planned files and the
/// Components the work touches.
pub(super) fn listings(
    graph: &Graph,
    planned: &[PathBuf],
    touched: &BTreeSet<String>,
    bound: usize,
) -> Vec<(String, String)> {
    let mut opening = String::new();
    if !planned.is_empty() {
        opening.push_str("The planned files:\n\n");
        for file in planned {
            opening.push_str(&format!("- {}\n", slashed(file)));
        }
        opening.push('\n');
    }
    if !touched.is_empty() {
        opening.push_str(&format!(
            "The Components the work touches: {}.\n\n",
            touched.iter().cloned().collect::<Vec<_>>().join(", ")
        ));
    }
    let units = by_unit(graph);
    let whole: String = std::iter::once(format!("# The titles of the record\n\n{opening}"))
        .chain(
            units
                .iter()
                .map(|(unit, text)| format!("## {unit}\n\n{text}\n")),
        )
        .collect();
    if words(&whole) <= bound {
        return vec![(TITLES_FILE.to_string(), whole)];
    }
    units
        .iter()
        .map(|(unit, text)| {
            (
                format!("titles-{unit}.md"),
                format!("# The titles of {unit}\n\n{opening}## {unit}\n\n{text}\n"),
            )
        })
        .collect()
}

/// The listing of each search unit that holds an entry of it, by name: every entry but the goals,
/// a head or an entry of a declared register first, then the principles, the `rejected` entries,
/// the issues and the tripwires, each role in the graph's order.
fn by_unit(graph: &Graph) -> BTreeMap<String, String> {
    let mut order: Vec<usize> = (0..graph.entries.len())
        .filter(|&i| graph.entries[i].role != Role::Goal)
        .collect();
    order.sort_by_key(|&i| graph.entries[i].role);
    let mut out: BTreeMap<String, String> = BTreeMap::new();
    for i in order {
        let entry = &graph.entries[i];
        out.entry(entry.unit.clone())
            .or_default()
            .push_str(&line(entry));
    }
    out
}

/// One entry of the listing: `- <reference>  <title>`, then, indented under it, an issue's trigger
/// and re-entry point and a tripwire's firing clause, each where the entry states it.
pub(super) fn line(entry: &Entry) -> String {
    let mut out = format!("- {}  {}\n", entry.reference(), entry.record.title);
    let body = &entry.record.body;
    let mut add = |name: &str, text: Option<String>| {
        if let Some(text) = text {
            out.push_str(&format!("  {name}: {text}\n"));
        }
    };
    match entry.role {
        Role::Issue => {
            add(TRIGGER, subsection(body, &[TRIGGER]));
            add(
                "Re-entry point",
                subsection(body, &RE_ENTRY).or_else(|| paragraph(body, RE_ENTRY_PARAGRAPH)),
            );
        }
        Role::Tripwire => add("Fires when", paragraph(body, FIRES_WHEN)),
        _ => {}
    }
    out
}

/// The text of the first level-three subsection of `body` whose heading is one of `names`, its
/// lines up to the next heading joined by one space; `None` where `body` holds none, or holds it
/// empty. A line inside a fenced block is no heading and is read as text.
pub(super) fn subsection(body: &str, names: &[&str]) -> Option<String> {
    let lines = marked(body);
    let start = lines.iter().position(|(heading, l)| {
        *heading
            && l.strip_prefix("### ")
                .is_some_and(|t| names.contains(&t.trim()))
    })?;
    let text: Vec<&str> = lines[start + 1..]
        .iter()
        .take_while(|(heading, _)| !heading)
        .map(|(_, l)| l.trim())
        .filter(|l| !l.is_empty())
        .collect();
    (!text.is_empty()).then(|| text.join(" "))
}

/// The paragraph of `body` that opens with `opener`, outside a fenced block, without the opener,
/// its lines joined by one space; `None` where `body` holds none.
pub(super) fn paragraph(body: &str, opener: &str) -> Option<String> {
    let lines = marked(body);
    let start = lines
        .iter()
        .position(|(heading, l)| !heading && l.trim_start().starts_with(opener))?;
    let mut text: Vec<&str> = Vec::new();
    for (n, (heading, l)) in lines[start..].iter().enumerate() {
        let l = l.trim();
        if *heading || l.is_empty() {
            break;
        }
        text.push(if n == 0 {
            l.strip_prefix(opener).unwrap_or(l).trim()
        } else {
            l
        });
    }
    let text = text.join(" ").trim().to_string();
    (!text.is_empty()).then_some(text)
}

/// Each line of `body`, and whether it is a heading: a line opening with `#` outside a fenced
/// block, which a line opening with three backticks or three tildes opens and closes.
fn marked(body: &str) -> Vec<(bool, &str)> {
    let mut fenced = false;
    body.lines()
        .map(|l| {
            let opened = l.trim_start();
            if opened.starts_with("```") || opened.starts_with("~~~") {
                fenced = !fenced;
                return (false, l);
            }
            (!fenced && l.starts_with('#'), l)
        })
        .collect()
}
