//! `worklist --titles`: the title listing the seed review reads before `--out`, per
//! `design@methodology@seed-review`.
//!
//! The listing gives the one seed reviewer what it judges on, since it opens no entry: what the
//! search already reads, so that it contests a seed, and what the search leaves out, so that it
//! names an entry that bears on the work.
//!
//! - **The seeds**, numbered, each with its title.
//! - **The entries the search reads**, each with its title and, in brackets, the numbers of the
//!   seeds that select it, and `in scope` where the search reads it whatever the seeds: a goal, a
//!   principle or an assumption whose applicability is universal, names a Component the work
//!   touches or cannot be read, or an entry of a register read whole for a touched Component. An entry whose brackets hold one number alone is what the
//!   search loses with that seed. A title, not a slug alone, because the reviewer names which of
//!   them still bear on the work once the seed is dropped.
//! - **The entries it does not read**, each with its title and what a title does not show: an
//!   issue's trigger and re-entry point, and a tripwire's firing clause.
//!
//! The goals are in none of the last two, since the goal agents grade each goal at every search.
//! The selection is the one `--out` computes from the same seeds, by the same function, so the
//! listing never calls read an entry the work list leaves out.

use super::inputs::output_dir;
use super::scope::{scope, Record, Scope, ScopeAsked};
use crate::graph::{Entry, Graph, Role};
use crate::model::slashed;
use crate::output::outln;
use crate::Manifest;
use std::collections::BTreeMap;
use std::path::Path;
use std::process::ExitCode;

/// The listing.
pub(super) const TITLES_FILE: &str = "titles.md";

/// The issue subsection that holds its trigger, at level three.
const TRIGGER: &str = "Trigger";
/// The issue subsections that hold its re-entry point, at level three, in any case; the phrase a
/// paragraph that holds it otherwise names, in lower case; and the words of the labels that open
/// such a paragraph, before their colon, which the listing drops, since it writes its own.
const RE_ENTRY: [&str; 2] = ["Re-entry", "Re-entry point"];
const RE_ENTRY_PHRASE: &str = "re-entry point";
const RE_ENTRY_LABELS: [&str; 2] = ["The re-entry point", "Re-entry point"];
/// The opening of a tripwire's firing clause.
const FIRES_WHEN: &str = "**Fires when:**";

/// Write the title listing into `dir`, per `WorklistMode::Titles`.
///
/// Every refusal comes before the first write, as `--out`'s do: an incomplete model, a `dir` the
/// walk would read or that holds anything, and those of [`scope`], which `--out` applies too.
pub(super) fn titles(
    manifest: &Manifest,
    dir: &Path,
    asked: &ScopeAsked,
    checker: &[&Path],
) -> Result<ExitCode, String> {
    let model = crate::Model::build(manifest, checker).map_err(|e| e.to_string())?;
    let (_, checked) = crate::model::foundation::complete_working_tree(manifest, &model)?;
    let (dir, root) = output_dir(manifest, dir)?;
    let record = Record::of(&checked);
    let snapshot = scope(&root, &record, asked, TITLES_FILE)?;
    let text = listing(snapshot.graph, &snapshot.scope);
    std::fs::create_dir_all(&dir)
        .map_err(|e| format!("{}: {e}. Nothing was written.", dir.display()))?;
    let path = dir.join(TITLES_FILE);
    std::fs::write(&path, &text).map_err(|e| format!("{}: {e}", path.display()))?;
    for line in snapshot.scope.summary(snapshot.graph) {
        outln!("{line}");
    }
    outln!(
        "{}  {} words",
        path.display(),
        text.split_whitespace().count()
    );
    Ok(ExitCode::SUCCESS)
}

/// The text of the listing, as the module's documentation states it, under the planned files and
/// the Components the work touches. A section with nothing to hold is left out.
pub(super) fn listing(graph: &Graph, scope: &Scope) -> String {
    let mut out = String::from("# The titles of the record\n\n");
    if !scope.planned.is_empty() {
        out.push_str("The planned files:\n\n");
        for file in &scope.planned {
            out.push_str(&format!("- {}\n", slashed(file)));
        }
        out.push('\n');
    }
    if !scope.touched.is_empty() {
        out.push_str(&format!(
            "The Components the work touches: {}.\n\n",
            scope.touched.iter().cloned().collect::<Vec<_>>().join(", ")
        ));
    }
    let numbers: BTreeMap<usize, usize> = scope.seeds.iter().copied().zip(1..).collect();
    // The seeds that select `i`, but `i` itself, then `in scope`, in brackets; empty where neither
    // does, as for a seed no other seed selects.
    let selected_by = |i: usize| -> String {
        let causes = &scope.selected.graded[&i];
        let mut by: Vec<String> = causes
            .through
            .iter()
            .filter(|&&seed| seed != i)
            .map(|seed| numbers[seed].to_string())
            .collect();
        if causes.in_scope.is_some() {
            by.push("in scope".to_string());
        }
        if by.is_empty() {
            String::new()
        } else {
            format!("  [{}]", by.join(", "))
        }
    };
    let titled = |i: usize| -> String {
        let entry = &graph.entries[i];
        format!(
            "{}  {}{}\n",
            entry.reference(),
            entry.record.title,
            selected_by(i)
        )
    };
    out.push_str(
        "In the first two lists below, the brackets after a title hold the numbers of the seeds \
         that select the entry, other than itself, and `in scope` where the search reads it \
         whatever the seeds: a goal, a principle or an assumption whose applicability is universal, \
         names a Component the work touches or cannot be read, or an entry of a register read \
         whole for a touched Component. An entry of the \
         second list whose brackets hold one number alone leaves the search with that seed.\n\n",
    );
    if !numbers.is_empty() {
        out.push_str("## The seeds\n\n");
        for (&i, n) in &numbers {
            out.push_str(&format!("{n}. {}", titled(i)));
        }
        out.push('\n');
    }
    let read = |i: usize| {
        matches!(
            scope.selected.coverage(i),
            crate::selection::Coverage::Graded(_)
        )
    };
    section(
        &mut out,
        graph,
        "## The entries the search reads",
        &|i| read(i) && !numbers.contains_key(&i),
        &|i| format!("- {}", titled(i)),
    );
    section(
        &mut out,
        graph,
        "## The entries the search does not read",
        &|i| !read(i),
        &|i| line(&graph.entries[i]),
    );
    out
}

/// Append to `out` the section `heading`: the entries `held` admits, but the goals, by search unit,
/// each as `written` gives it; a head or an entry of a declared register first, then the
/// principles, the assumptions, the `rejected` entries, the issues and the tripwires, each role in the graph's
/// order. Nothing is appended where it holds no entry.
fn section(
    out: &mut String,
    graph: &Graph,
    heading: &str,
    held: &dyn Fn(usize) -> bool,
    written: &dyn Fn(usize) -> String,
) {
    let mut order: Vec<usize> = (0..graph.entries.len())
        .filter(|&i| graph.entries[i].role != Role::Goal && held(i))
        .collect();
    order.sort_by_key(|&i| graph.entries[i].role);
    let mut units: BTreeMap<&str, String> = BTreeMap::new();
    for i in order {
        units
            .entry(&graph.entries[i].unit)
            .or_default()
            .push_str(&written(i));
    }
    if units.is_empty() {
        return;
    }
    out.push_str(&format!("{heading}\n\n"));
    for (unit, text) in units {
        out.push_str(&format!("### {unit}\n\n{text}\n"));
    }
}

/// One entry the search does not read: `- <reference>  <title>`, then, indented under it, an issue's trigger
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

/// An issue's re-entry point stated in a paragraph rather than a subsection, outside a fenced
/// block, its lines joined by one space: the first paragraph that opens with a label that
/// `label_dropped` reads, without it, or the paragraph after it where the label stands alone, as
/// before a list; or else the first whose text, its bold marks removed, names a re-entry point in
/// any case. The issue entry prescribes no form for it, and the issues state it as
/// `Re-entry point:`, `The re-entry point:`, `**Re-entry point:**`, `**The re-entry point**:` or
/// `Its re-entry point is` in the middle of a paragraph. A labelled paragraph comes first, since a
/// summary can name the phrase in passing before it; the fallback reads the phrase wherever it
/// stands, which costs a line of the listing where a missed point would cost an unread issue. A
/// paragraph is read as `marked` reads the body, so a label inside a block `marked` takes for prose
/// is read as one, per
/// `issue@query@the-title-listing-reads-indented-code-html-blocks-and-a-mismatched-fence-as-prose`.
pub(super) fn re_entry_paragraph(body: &str) -> Option<String> {
    let found = paragraphs(&marked(body));
    let labelled = found
        .iter()
        .enumerate()
        .find_map(|(n, p)| label_dropped(p).map(|rest| (n, rest.trim())));
    let text = match labelled {
        Some((n, "")) => found.get(n + 1)?.clone(),
        Some((_, rest)) => rest.to_string(),
        None => found
            .into_iter()
            .find(|p| p.replace("**", "").to_lowercase().contains(RE_ENTRY_PHRASE))?,
    };
    // Never empty: `paragraphs` keeps no empty paragraph, and a labelled one with nothing after its
    // label gives the next paragraph.
    Some(text)
}

/// `paragraph` after its opening label, where it opens with one of `RE_ENTRY_LABELS`, in any case,
/// then a colon, the whole label bold or not: `Re-entry point:`, `**Re-entry point:**` or
/// `**Re-entry point**:`; `None` where it opens with none.
fn label_dropped(paragraph: &str) -> Option<&str> {
    let (bold, rest) = match paragraph.strip_prefix("**") {
        Some(rest) => (true, rest),
        None => (false, paragraph),
    };
    RE_ENTRY_LABELS.iter().find_map(|label| {
        let after = rest
            .get(..label.len())
            .filter(|words| words.eq_ignore_ascii_case(label))
            .map(|_| &rest[label.len()..])?;
        if bold {
            after
                .strip_prefix(":**")
                .or_else(|| after.strip_prefix("**:"))
        } else {
            after.strip_prefix(':')
        }
    })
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
/// the end of the line, as recording guidance states markdown's reading.
fn is_atx_heading(line: &str) -> bool {
    let indent = line.len() - line.trim_start_matches(' ').len();
    if indent > 3 {
        return false;
    }
    let rest = &line[indent..];
    let marks = rest.len() - rest.trim_start_matches('#').len();
    (1..=6).contains(&marks) && matches!(rest[marks..].chars().next(), None | Some(' ' | '\t'))
}
