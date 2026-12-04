//! `worklist --titles`: the title listing the seed review reads before `--out`, per
//! #seed-review and #seed-review-load of `spec@plans@scoped-record-search`.
//!
//! The listing holds what a title shows of every entry of the record but the goals, which the goal
//! agents grade whole at every search: the title of each design head, principle, `rejected` entry
//! and entry of a declared register; each issue's title with its trigger and its re-entry point,
//! which a title does not show; and each tripwire's title with its firing clause. It counts
//! against the bound as an agent's reading does, less the words of the work each seed reviewer
//! reads beside it: above it, the listing is cut by search unit, one file per unit, so that one
//! seed reviewer per file reads it.

use super::write::{output_dir, read_work, touched, work_load};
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
/// The issue subsections that hold its re-entry point, at level three, in any case; the phrase a
/// paragraph that holds it otherwise names, in lower case; and the label that opens such a
/// paragraph, which the listing drops, since it writes its own.
const RE_ENTRY: [&str; 2] = ["Re-entry", "Re-entry point"];
const RE_ENTRY_PHRASE: &str = "re-entry point";
const RE_ENTRY_PARAGRAPH: &str = "Re-entry point:";
/// The opening of a tripwire's firing clause.
const FIRES_WHEN: &str = "**Fires when:**";

/// What `WorklistMode::Titles` asks, borrowed.
pub(super) struct TitlesAsked<'a> {
    pub(super) dir: &'a Path,
    pub(super) bound: usize,
    pub(super) work: &'a [PathBuf],
    pub(super) planned: &'a [PathBuf],
    pub(super) components: &'a [String],
}

/// Write the title listing into `dir`, per `WorklistMode::Titles`.
///
/// Every refusal comes before the first write, as `--out`'s do: an incomplete model, a `dir` the
/// walk would read or that holds anything, a Component named that is none, a planned file outside
/// the project or whose path holds a line break, and a file of the work it cannot read or whose
/// path holds a line break.
pub(super) fn titles(
    manifest: &Manifest,
    asked: &TitlesAsked,
    checker: &[&Path],
) -> Result<ExitCode, String> {
    let TitlesAsked {
        dir,
        bound,
        work,
        planned,
        components,
    } = *asked;
    let model = crate::Model::build(manifest, checker).map_err(|e| e.to_string())?;
    crate::model::foundation::complete_working_tree(manifest, &model)?;
    let (dir, root) = output_dir(manifest, dir)?;
    let (planned, touched) = touched(manifest, &root, planned, components, TITLES_FILE)?;
    // Each seed reviewer reads the work beside its listing, so the work's words come out of the
    // bound the listing is cut by, as they come out of every agent's bound under `--out`.
    let (work_paths, work_words, bound_left) = work_load(&read_work(work)?, bound);
    let anchors = Anchors::of(manifest, model.listing());
    let entities = Entities::build(&model, &anchors);
    let graph = graph::graph(&model, &anchors, &entities);
    let files = listings(&graph, &planned, &touched, bound_left);
    std::fs::create_dir_all(&dir)
        .map_err(|e| format!("{}: {e}. Nothing was written.", dir.display()))?;
    for (name, text) in &files {
        let path = dir.join(name);
        std::fs::write(&path, text).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    if !work_paths.is_empty() {
        outln!("the work holds {work_words} words, which leaves {bound_left} of the {bound}-word bound");
    }
    if files.len() > 1 {
        let whole: usize = files.iter().map(|(_, t)| words(t)).sum();
        outln!(
            "the listing holds about {whole} words, above the {bound_left}-word bound the work \
             leaves: one listing per search unit"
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
                subsection(body, &RE_ENTRY).or_else(|| re_entry_paragraph(body)),
            );
        }
        Role::Tripwire => add("Fires when", firing_clause(body)),
        _ => {}
    }
    out
}

/// What a line of an entry's body is, to the listing.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// An ATX heading outside a fenced block.
    Heading,
    /// A line of a fenced block, its fences included.
    Fenced,
    /// Any other line.
    Prose,
}

/// The text of the first level-three subsection of `body` whose heading is one of `names`, in any
/// case, its lines up to the next heading joined by one space; `None` where `body` holds none, or
/// holds it empty. A line inside a fenced block is no heading and is read as text.
pub(super) fn subsection(body: &str, names: &[&str]) -> Option<String> {
    let lines = marked(body);
    let start = lines.iter().position(|&(kind, l)| {
        kind == Kind::Heading
            && l.trim_start()
                .strip_prefix("### ")
                .is_some_and(|t| names.iter().any(|n| t.trim().eq_ignore_ascii_case(n)))
    })?;
    let text: Vec<&str> = lines[start + 1..]
        .iter()
        .take_while(|(kind, _)| *kind != Kind::Heading)
        .map(|(_, l)| l.trim())
        .filter(|l| !l.is_empty())
        .collect();
    (!text.is_empty()).then(|| text.join(" "))
}

/// An issue's re-entry point stated in a paragraph rather than a subsection: the first paragraph
/// outside a fenced block whose text, its bold marks removed, names a re-entry point in any case,
/// its lines joined by one space, an opening `Re-entry point:` dropped. The issue entry prescribes
/// no form for it, and the issues state it as `Re-entry point:`, `The re-entry point:`,
/// `**The re-entry point**:` or `Its re-entry point is` in the middle of a paragraph, so the
/// phrase is read wherever it stands; a paragraph that names the phrase in passing is read too,
/// which costs a line of the listing where a missed point would cost an unread issue.
pub(super) fn re_entry_paragraph(body: &str) -> Option<String> {
    let found = paragraphs(&marked(body))
        .into_iter()
        .find(|p| p.replace("**", "").to_lowercase().contains(RE_ENTRY_PHRASE))?;
    let opened = match found.get(..RE_ENTRY_PARAGRAPH.len()) {
        Some(label) if label.eq_ignore_ascii_case(RE_ENTRY_PARAGRAPH) => {
            &found[RE_ENTRY_PARAGRAPH.len()..]
        }
        _ => found.as_str(),
    };
    let text = opened.trim().to_string();
    (!text.is_empty()).then_some(text)
}

/// A tripwire's firing clause: from the line that opens with `**Fires when:**`, outside a fenced
/// block, without that label, to the blank line, the heading, the fenced block or the next line
/// that opens with a bold label of the entry, `**Response:**`, `**Re-entry:**` or
/// `**Watches until:**`, which the tripwire standard writes as the next lines of the same
/// paragraph; its lines joined by one space.
pub(super) fn firing_clause(body: &str) -> Option<String> {
    let lines = marked(body);
    let start = lines
        .iter()
        .position(|&(kind, l)| kind == Kind::Prose && l.trim_start().starts_with(FIRES_WHEN))?;
    let mut text: Vec<&str> = Vec::new();
    for (n, &(kind, l)) in lines[start..].iter().enumerate() {
        let l = l.trim();
        if kind != Kind::Prose || l.is_empty() || (n > 0 && opens_a_bold_label(l)) {
            break;
        }
        text.push(if n == 0 {
            l.strip_prefix(FIRES_WHEN).unwrap_or(l).trim()
        } else {
            l
        });
    }
    let text = text.join(" ").trim().to_string();
    (!text.is_empty()).then_some(text)
}

/// Whether `line` opens with a bold label, `**<words>:**`, as each clause of a tripwire does.
fn opens_a_bold_label(line: &str) -> bool {
    line.strip_prefix("**")
        .and_then(|rest| rest.find(":**").map(|at| &rest[..at]))
        .is_some_and(|words| !words.is_empty() && !words.contains("**"))
}

/// The paragraphs of `lines`, each its lines trimmed and joined by one space: a run of prose lines
/// none of which is blank.
fn paragraphs(lines: &[(Kind, &str)]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut current: Vec<&str> = Vec::new();
    for &(kind, l) in lines {
        if kind == Kind::Prose && !l.trim().is_empty() {
            current.push(l.trim());
        } else if !current.is_empty() {
            out.push(current.join(" "));
            current.clear();
        }
    }
    if !current.is_empty() {
        out.push(current.join(" "));
    }
    out
}

/// Each line of `body`, and what it is: a fenced line, inside a block that a line opening with
/// three backticks or three tildes opens and closes, that line included; an ATX heading, as
/// markdown reads one; or prose. A line opening `#<id>`, as a plan item is named in prose, is no
/// heading, so a paragraph wrapped onto such a line goes on.
fn marked(body: &str) -> Vec<(Kind, &str)> {
    let mut fenced = false;
    body.lines()
        .map(|l| {
            let opened = l.trim_start();
            if opened.starts_with("```") || opened.starts_with("~~~") {
                fenced = !fenced;
                return (Kind::Fenced, l);
            }
            let kind = if fenced {
                Kind::Fenced
            } else if is_atx_heading(l) {
                Kind::Heading
            } else {
                Kind::Prose
            };
            (kind, l)
        })
        .collect()
}

/// Whether `line` is an ATX heading: at most three spaces, one to six `#`, then a space, a tab or
/// the end of the line, as `primer@where-knowledge-goes` states markdown's reading.
fn is_atx_heading(line: &str) -> bool {
    let indent = line.len() - line.trim_start_matches(' ').len();
    if indent > 3 {
        return false;
    }
    let rest = &line[indent..];
    let marks = rest.len() - rest.trim_start_matches('#').len();
    (1..=6).contains(&marks) && matches!(rest[marks..].chars().next(), None | Some(' ' | '\t'))
}
