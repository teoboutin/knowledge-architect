//! What the writer and the judge of `worklist` both read: the names of the files a work list holds,
//! the formats of `agents.txt`, `work.txt` and the snapshot, each with its writer and its parser,
//! the marks, the verdicts and actions each role admits, and `QUOTE_WORDS`. A format changes here,
//! on both of its sides at once.

use crate::graph::{Graph, Role};
use crate::model::table::Anchors;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// The file listing every agent's entries, one per line: `<agent> <role> <reference>`, then the
/// seed mark where one applies. `--verify` also reads a changed-since mark, after the seed mark,
/// and carries it into the verdict files.
pub(super) const AGENTS_FILE: &str = "agents.txt";
/// The skeleton an agent fills.
pub(super) const REPORT_FILE: &str = "report.md";
/// The text of every entry of the record, its own text and its inbound list as two fenced blocks,
/// for `--verify` to check the quotations against and to write its outputs from; no agent is
/// given it, so an agent's load is its entries file alone.
pub(super) const SHOWN_FILE: &str = "shown.md";
/// The work of the search and its subjects, for the searchers, the session that dispatches them
/// and `--verify`, which takes the subjects from it; at a design audit, the plan document; and,
/// wherever `--since` is given, the subject of the commit it names; as [`work_text`] writes it.
pub(super) const WORK_FILE: &str = "work.txt";
/// The one subject of a work for which no subject is named.
pub(super) const WHOLE_WORK: &str = "whole-work";
/// The two sections every report closes with: the skeleton writes them in this order, per
/// session guidance, and `--verify` owes both, in either order, its verdict lines
/// stopping at the first of them.
pub(super) const DECIDED: &str = "## Decided";
pub(super) const MET_OUTSIDE: &str = "## Met outside the task";
/// A report line that names an entry graded under an earlier cluster of the same agent.
pub(super) const GRADED_ABOVE: &str = "graded above";
/// The mark of a seed that is itself an entry of the agent, and of an entry that cites a seed.
pub(super) const SEED_MARK: &str = "seed";
pub(super) const CITES_SEED_MARK: &str = "cites-seed";
/// The mark of an entry whose file changed since a commit the run names.
pub(super) const CHANGED_MARK: &str = "changed-since";
/// The words a quotation holds at least, or the whole of an entry's own body where it is shorter.
pub(super) const QUOTE_WORDS: usize = 8;

/// `work.txt`: a line `work <path>` per file of the work, as `write` lists them, then a line
/// `subject <id>` per subject, each once, in the order given, `whole-work` where none is given;
/// then, at a design audit, a line `spec <citation> <path>`, the citation of the plan enclosing the
/// selected document and that document's real path; then, where `--since` names a commit, a line `since <subject>`, that commit's
/// subject. The shape is this function's, read by the searcher, the session and `--verify`, which
/// takes the subjects from it, tells an audit by its `spec` line and names the commit of the fit
/// lines by the `since` line; the file and its lines are internal, per
/// `design@knowledge-architect@printed-output-internal-unless-named`.
/// The citation holds no space, so the path is the rest of its line, and the subject is the rest of
/// its own.
pub(super) fn work_text(
    work: &[PathBuf],
    subjects: &[String],
    plan: Option<(&str, &Path)>,
    since: Option<&str>,
) -> String {
    let mut out = String::new();
    for path in work {
        out.push_str(&format!("work {}\n", path.display()));
    }
    for subject in work_subjects(subjects) {
        out.push_str(&format!("subject {subject}\n"));
    }
    if let Some((citation, path)) = plan {
        out.push_str(&format!("spec {citation} {}\n", path.display()));
    }
    if let Some(subject) = since {
        out.push_str(&format!("since {subject}\n"));
    }
    out
}

/// The subjects of the work: each one given once, in the order given, or `whole-work` alone.
pub(super) fn work_subjects(subjects: &[String]) -> Vec<&str> {
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    let named: Vec<&str> = subjects
        .iter()
        .map(String::as_str)
        .filter(|s| seen.insert(s))
        .collect();
    if named.is_empty() {
        vec![WHOLE_WORK]
    } else {
        named
    }
}

/// The snapshot: what the search was given and what it selected, as [`searched_text`] writes it,
/// then every entry of the record, in the graph's order, as a line `=== <reference>`, a blank
/// line, the entry's own text in a fence, a blank line, and its inbound list in a fence, each fence
/// longer than any run of backticks its block holds.
///
/// The two blocks are `show`'s own text, from [`crate::show::record_text`], and its inbound list,
/// from [`crate::show::cited_at`] and [`crate::show::inbound_text`], over one
/// [`crate::model::table::Inbound`] built for every entry at once: `show` prints the first, a
/// blank line, then the second. They are apart so that `--verify` checks a quotation against the
/// entry's own body alone, never against the sites that cite it. `--verify` finds an entry by the
/// reference on its `===` line, and reads each block up to the line that is its fence alone,
/// which no line of the block can be.
pub(super) fn snapshot(
    graph: &Graph,
    anchors: &Anchors,
    model: &crate::Model,
    searched: &Searched,
) -> String {
    let index = crate::model::table::Inbound::build(model, anchors);
    let mut out = searched_text(searched);
    for entry in graph.entries.iter() {
        let reference = entry.reference();
        let crate::graph::Key { kind, anchor, id } = entry.key();
        let own = crate::show::record_text(&reference, &entry.record);
        let inbound =
            crate::show::inbound_text(&crate::show::cited_at(&index, anchors, kind, anchor, id));
        out.push_str(&format!(
            "=== {reference}\n\n{}\n{}\n",
            fenced("text", &own),
            fenced("text", &inbound)
        ));
    }
    out
}

/// What the snapshot records of a search beside the record's text: the planned files, the
/// Components named at an intake, the seeds, the pull-ins and every entry an agent grades, so that
/// a reviewer computes from the snapshot alone what the search left out, per
/// `design@methodology@verdicts-reach-the-conformance-review`.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Searched {
    /// Each planned file, project-relative, with slashes.
    pub(super) planned: Vec<String>,
    /// Each Component named by `--component`.
    pub(super) components: Vec<String>,
    /// Each seed, by reference.
    pub(super) seeds: Vec<String>,
    /// Each pull-in, by reference.
    pub(super) pull_ins: Vec<String>,
    /// Every entry an agent grades, by reference, in the graph's order.
    pub(super) selected: Vec<String>,
}

/// The words that open each line of the snapshot's account of the search, in the order
/// [`searched_text`] writes them.
const PLANNED_LINE: &str = "planned";
const COMPONENT_LINE: &str = "component";
const SEED_LINE: &str = "seed";
const PULL_IN_LINE: &str = "pull-in";
const SELECTED_LINE: &str = "selected";

/// The snapshot's account of the search: a line `planned <path>` per planned file, `component
/// <name>` per Component named, `seed <reference>` per seed, `pull-in <reference>` per pull-in and
/// `selected <reference>` per entry an agent grades, then a blank line. No line opens with `=== `,
/// so a reader of the entries passes over them.
pub(super) fn searched_text(searched: &Searched) -> String {
    let mut out = String::new();
    for (word, items) in [
        (PLANNED_LINE, &searched.planned),
        (COMPONENT_LINE, &searched.components),
        (SEED_LINE, &searched.seeds),
        (PULL_IN_LINE, &searched.pull_ins),
        (SELECTED_LINE, &searched.selected),
    ] {
        for item in items {
            out.push_str(&format!("{word} {item}\n"));
        }
    }
    out.push('\n');
    out
}

/// The account of the search a snapshot of text `text` opens with, as [`searched_text`] writes
/// it: every line before the first `=== ` line, or `Err` naming the first line of another shape,
/// which `--out` never writes there.
pub(super) fn parse_searched(text: &str) -> Result<Searched, String> {
    let mut searched = Searched::default();
    // `--out` writes the account, empty or not, closed by a blank line, so a snapshot that opens
    // with an entry was written before the account existed: its search's selection is unknown, and
    // reading it as empty would report every entry left out.
    if text.starts_with("=== ") {
        return Err(
            ":1: holds no account of the search before its first entry, so it was written \
                    by an `--out` that wrote none"
                .to_string(),
        );
    }
    for (n, line) in text.lines().enumerate() {
        if line.starts_with("=== ") {
            break;
        }
        if line.is_empty() {
            continue;
        }
        let (word, item) = line.split_once(' ').unwrap_or((line, ""));
        let list = match word {
            PLANNED_LINE => &mut searched.planned,
            COMPONENT_LINE => &mut searched.components,
            SEED_LINE => &mut searched.seeds,
            PULL_IN_LINE => &mut searched.pull_ins,
            SELECTED_LINE => &mut searched.selected,
            _ => {
                return Err(format!(
                    ":{}: not a line `{PLANNED_LINE}`, `{COMPONENT_LINE}`, `{SEED_LINE}`, \
                     `{PULL_IN_LINE}` or `{SELECTED_LINE}` followed by its item",
                    n + 1
                ))
            }
        };
        if item.is_empty() {
            return Err(format!(":{}: the line `{word}` names nothing", n + 1));
        }
        list.push(item.to_string());
    }
    Ok(searched)
}

/// `text` in a fence of three backticks or more, longer than any run of backticks `text` holds,
/// opening with `info`, and a newline after the closing fence.
pub(super) fn fenced(info: &str, text: &str) -> String {
    let fence = "`".repeat(longest_backtick_run(text).max(2) + 1);
    format!("{fence}{info}\n{text}\n{fence}\n")
}

/// The longest run of backticks in `text`.
pub(super) fn longest_backtick_run(text: &str) -> usize {
    let (mut best, mut run) = (0, 0);
    for c in text.chars() {
        run = if c == '`' { run + 1 } else { 0 };
        best = best.max(run);
    }
    best
}

/// One line of `agents.txt`.
#[derive(Debug, PartialEq)]
pub(super) struct Listed {
    pub(super) role: Role,
    pub(super) seed: bool,
    pub(super) cites_seed: bool,
    pub(super) changed: bool,
}

/// The verdicts an entry of a role admits, which are those of its register, a head and an entry
/// of a register the project declares sharing the role `unit`, and a principle and an assumption
/// taking the row of a head. The skeleton lists them on each
/// line, and `judge` refuses any other.
pub(super) fn verdicts(role: Role) -> &'static [&'static str] {
    match role {
        Role::Unit | Role::Goal | Role::Principle | Role::Assumption => {
            &["constrains", "conflicts", "unrelated"]
        }
        Role::Rejected => &["brings-back", "constrains", "unrelated"],
        Role::Issue => &[
            "closes",
            "touches",
            "worsens",
            "depends-on",
            "trigger-met",
            "constrains",
            "unrelated",
        ],
        Role::Tripwire => &["fires", "constrains", "unrelated"],
    }
}

/// The actions a verdict admits on an entry of a role: `conflicts` on a goal goes to goal-setting,
/// on any other entry, a design choice, a principle or an assumption's premise among them, to the
/// reversal check, which examines the choice or premise and what relies on it. A word that is no verdict admits none.
pub(super) fn actions(role: Role, verdict: &str) -> &'static [&'static str] {
    match verdict {
        "constrains" | "touches" | "worsens" => &["respect", "none"],
        "conflicts" if role == Role::Goal => &["goal-setting"],
        "conflicts" => &["check-reversal"],
        "brings-back" => &["new-argument-needed"],
        "closes" => &["close-with-the-work"],
        "depends-on" | "fires" | "trigger-met" => &["rule-before-work"],
        "unrelated" => &["none"],
        _ => &[],
    }
}

/// One line of `agents.txt`: `<agent> <role> <reference>`, then the seed mark, `seed` before
/// `cites-seed` where both apply, then the changed-since mark, each where it applies.
pub(super) fn agents_line(agent: &str, reference: &str, listed: &Listed) -> String {
    let mut mark = if listed.seed {
        format!(" {SEED_MARK}")
    } else if listed.cites_seed {
        format!(" {CITES_SEED_MARK}")
    } else {
        String::new()
    };
    if listed.changed {
        mark.push_str(&format!(" {CHANGED_MARK}"));
    }
    format!("{agent} {} {reference}{mark}\n", listed.role.word())
}

/// The entries of `agents.txt`, by agent then by reference, and the `(agent, reference)` pairs in
/// the order of its lines, which the outputs keep: the map sorts `agent-10` before `agent-2`.
pub(super) struct Agents {
    pub(super) by_agent: BTreeMap<String, BTreeMap<String, Listed>>,
    pub(super) order: Vec<(String, String)>,
}

/// What an `agents.txt` of text `text` holds, as [`agents_line`] writes it, or `Err` with
/// `:<line>: ` and the shape a line takes, for the caller to put its path before.
pub(super) fn parse_agents(text: &str) -> Result<Agents, String> {
    let mut agents: BTreeMap<String, BTreeMap<String, Listed>> = BTreeMap::new();
    let mut order: Vec<(String, String)> = Vec::new();
    for (n, line) in text.lines().enumerate() {
        let parts: Vec<&str> = line.split(' ').collect();
        let role = parts.get(1).and_then(|w| role_of(w));
        let marks = parts.get(3..).unwrap_or_default();
        let (Some(agent), Some(reference), Some(listed)) = (
            parts.first(),
            parts.get(2),
            role.and_then(|r| listed(r, marks)),
        ) else {
            return Err(format!(
                ":{}: not a line `<agent> <role> <reference>`, then `{SEED_MARK}` or \
                 `{CITES_SEED_MARK}`, then `{CHANGED_MARK}`, each where it applies",
                n + 1
            ));
        };
        order.push((agent.to_string(), reference.to_string()));
        agents
            .entry(agent.to_string())
            .or_default()
            .insert(reference.to_string(), listed);
    }
    Ok(Agents {
        by_agent: agents,
        order,
    })
}

/// The marks of a line of `agents.txt` after its reference, as the entry they describe: a seed
/// mark, then a changed-since mark, each where it applies, or `None` for any other words.
pub(super) fn listed(role: Role, marks: &[&str]) -> Option<Listed> {
    let (seed_mark, changed) = match marks {
        [] => (None, false),
        [CHANGED_MARK] => (None, true),
        [mark] => (Some(*mark), false),
        [mark, CHANGED_MARK] => (Some(*mark), true),
        _ => return None,
    };
    if !matches!(seed_mark, None | Some(SEED_MARK) | Some(CITES_SEED_MARK)) {
        return None;
    }
    Some(Listed {
        role,
        seed: seed_mark == Some(SEED_MARK),
        cites_seed: seed_mark == Some(CITES_SEED_MARK),
        changed,
    })
}

/// What `--verify` reads of `work.txt`.
#[derive(Debug, Default, PartialEq)]
pub(super) struct Work {
    /// The subjects, in the order listed.
    pub(super) subjects: Vec<String>,
    /// The citation of the plan document of a design audit, from its `spec` line; `None` outside
    /// an audit.
    pub(super) spec: Option<String>,
    /// The subject of the commit `--since` named, from its `since` line.
    pub(super) since: Option<String>,
}

/// What a `work.txt` of text `text` holds, as [`work_text`] writes it, or `Err` with `:<line>: `
/// and what is wrong there.
///
/// A line is `work <path>`, which `--verify` does not read, `subject <id>`,
/// `spec <citation> <path>` or `since <subject>`. Any other line, a subject that is no id in the
/// grammar of an entry id, a subject listed twice, a `spec` line that is not a citation
/// `<kind>@<anchor>@<id>` then a path, and a second `spec` or `since` line are refused, since a
/// subject names a file `--verify` writes: a subject listed twice would name one file twice, whose
/// second write would hold none of the first's verdicts; and of two plan documents or two commits
/// neither could be told to be the audit's. `--out` writes each subject once, as an id `cli`
/// checked, and one line of each other kind at most, so a refused `work.txt` is one edited since.
pub(super) fn parse_work(text: &str) -> Result<Work, String> {
    let mut work = Work::default();
    for (n, line) in text.lines().enumerate() {
        let at = n + 1;
        if line.starts_with("work ") {
            continue;
        }
        if let Some(rest) = line.strip_prefix("spec ") {
            // A citation, `<kind>@<anchor>@<id>`, holding no space, then a path, as `work_text`
            // writes it; anything else is no line `--out` wrote.
            let citation = match rest.split_once(' ') {
                Some((c, path))
                    if c.split('@').count() == 3
                        && c.split('@').all(|part| !part.is_empty())
                        && !path.is_empty() =>
                {
                    c
                }
                _ => return Err(format!(":{at}: not a line `spec <citation> <path>`")),
            };
            if work.spec.is_some() {
                return Err(format!(":{at}: a second `spec` line"));
            }
            work.spec = Some(citation.to_string());
            continue;
        }
        if let Some(subject) = line.strip_prefix("since ") {
            if work.since.is_some() {
                return Err(format!(":{at}: a second `since` line"));
            }
            work.since = Some(subject.to_string());
            continue;
        }
        match line.strip_prefix("subject ") {
            Some(s) if work.subjects.iter().any(|t| t == s) => {
                return Err(format!(":{at}: the subject {s} is listed twice"))
            }
            Some(s) if crate::model::table::is_entry_id(s) => work.subjects.push(s.to_string()),
            _ => {
                return Err(format!(
                    ":{at}: not a line `work <path>`, `subject <id>`, `spec <citation> <path>` \
                     or `since <subject>`"
                ))
            }
        }
    }
    Ok(work)
}

/// One entry of the snapshot: its own text, which `show` prints first, and its inbound list.
pub(super) struct Shown {
    pub(super) own: String,
    pub(super) inbound: String,
}

/// The snapshot of text `text`, as each reference with its two blocks, or `Err` with what is
/// wrong in it.
///
/// An entry is a line `=== <reference>`, a blank line, a fence of three backticks or more
/// opening with `text`, the entry's own text up to the line that is that fence alone, a blank
/// line, and its inbound list in a fence of its own, as `snapshot` writes it.
pub(super) fn parse_snapshot(text: &str) -> Result<BTreeMap<String, Shown>, String> {
    Ok(snapshot_entries(text)?.into_iter().collect())
}

/// The entries of the snapshot of text `text`, as [`parse_snapshot`] reads them, in the order the
/// snapshot gives them: a line `=== ` inside an entry's fenced block is part of that block, never
/// an entry of its own.
pub(super) fn snapshot_entries(text: &str) -> Result<Vec<(String, Shown)>, String> {
    let mut out = Vec::new();
    let mut lines = text.lines();
    while let Some(line) = lines.next() {
        let Some(reference) = line.strip_prefix("=== ") else {
            continue;
        };
        let mut blocks: Vec<String> = Vec::new();
        for _ in 0..2 {
            let fence = lines
                .find(|l| !l.is_empty())
                .and_then(|l| l.strip_suffix("text"))
                .filter(|f| f.len() >= 3 && f.chars().all(|c| c == '`'))
                .ok_or_else(|| {
                    format!("the entry {reference} does not open its two fenced blocks")
                })?;
            let mut body: Vec<&str> = Vec::new();
            let mut closed = false;
            for line in lines.by_ref() {
                if line == fence {
                    closed = true;
                    break;
                }
                body.push(line);
            }
            // A fence never closed is a snapshot cut short, whose last entry would be read
            // truncated.
            if !closed {
                return Err(format!(
                    "the entry {reference} is cut short, its fence never closed"
                ));
            }
            blocks.push(body.join("\n"));
        }
        let inbound = blocks.pop().unwrap_or_default();
        let own = blocks.pop().unwrap_or_default();
        out.push((reference.to_string(), Shown { own, inbound }));
    }
    Ok(out)
}

pub(super) fn role_of(word: &str) -> Option<Role> {
    [
        Role::Unit,
        Role::Goal,
        Role::Principle,
        Role::Assumption,
        Role::Rejected,
        Role::Issue,
        Role::Tripwire,
    ]
    .into_iter()
    .find(|r| r.word() == word)
}
