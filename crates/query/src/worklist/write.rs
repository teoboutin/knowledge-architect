//! `worklist --out`: the work list written into a directory, one directory per agent, with the
//! snapshot and `work.txt`, from the clusters and the packing of `path@query@src/graph.rs`.

use super::format::{
    agents_line, fenced, snapshot, verdicts, work_subjects, work_text, Listed, Searched,
    AGENTS_FILE, CHANGED_MARK, DECIDED, GRADED_ABOVE, MET_OUTSIDE, QUOTE_WORDS, REPORT_FILE,
    SHOWN_FILE, WORK_FILE,
};
use super::inputs::{output_dir, read_work, work_load};
use super::scope::{scope, Record, Scope, ScopeAsked};
use super::{PreparedSearch, SearchRequest};
use crate::graph::{self, Graph, Role};
use crate::model::slashed;
use crate::output::outln;
use crate::selection;
use crate::Manifest;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// The file holding the entries an agent grades, an issue up to its supplement, and its read-only
/// context.
pub(super) const ENTRIES_FILE: &str = "entries.md";

/// Write the work list into `dir`.
///
/// Every refusal comes before the first write, so a refused run leaves `dir` as it found it: an
/// incomplete model, per `design@knowledge-architect@a-writer-refuses-over-an-incomplete-model`, a
/// `dir` the walk would read or that holds anything, a seed or a pull-in that names no entry of
/// the record, a Component named that is none, a planned file outside the project or whose path
/// holds a line break, a `seeds_from` that is no authored document of a plan, a `since`
/// git refuses, and a file of the work it cannot read or whose path holds a line break.
pub(super) fn write(
    manifest: &Manifest,
    dir: &Path,
    asked: &SearchRequest,
    checker: &[&Path],
) -> Result<ExitCode, String> {
    let model = crate::Model::build(manifest, checker).map_err(|e| e.to_string())?;
    let (_, checked) = crate::model::foundation::complete_working_tree(manifest, &model)?;
    let (dir, root) = output_dir(manifest, dir)?;

    let prepared = assemble(&checked, &root, asked)?;
    let files = prepared.files;
    std::fs::create_dir_all(&dir)
        .map_err(|e| format!("{}: {e}. Nothing was written.", dir.display()))?;
    for (rel, text) in &files {
        let path = dir.join(rel);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
        }
        std::fs::write(&path, text).map_err(|e| format!("{}: {e}", path.display()))?;
    }

    for line in prepared.summary {
        outln!("{line}");
    }
    outln!(
        "{} agents in {}; run `{} worklist --verify {}` on their reports",
        prepared.agents,
        dir.display(),
        manifest.command(),
        dir.display()
    );
    Ok(ExitCode::SUCCESS)
}

/// The programmatic route and file command share selection, packing and rendering.
pub(super) fn assemble(
    checked: &crate::model::foundation::CheckedStructure<'_>,
    root: &Path,
    asked: &SearchRequest,
) -> Result<PreparedSearch, String> {
    let SearchRequest {
        bound,
        seeds: named,
        pull_ins: pulled,
        planned,
        components: named_components,
        work,
        subjects,
        since,
        seeds_from,
    } = *asked;
    let manifest = checked.manifest();
    let record = Record::of(checked);
    let search = scope(
        root,
        &record,
        &ScopeAsked {
            seeds: named,
            pull_ins: pulled,
            planned,
            components: named_components,
            seeds_from,
        },
        SHOWN_FILE,
    )?;
    let whole = search.graph;
    let scope = &search.scope;
    let Scope {
        seeds,
        pull_ins,
        planned: planned_files,
        audit,
        selected,
        ..
    } = scope;

    // The grouping restricted to the selection.
    let mut graph = selection::restrict(whole, selected);

    // The entries whose file changed since the commit `--since` names, and that commit's subject,
    // which `work.txt` keeps for the fit lines. Only an entry's own file is compared, never code,
    // per `design@query@record-is-every-register-entry`.
    let mut changed: BTreeSet<usize> = BTreeSet::new();
    let mut since_subject: Option<String> = None;
    if let Some(commit) = since {
        let refused = |e: std::io::Error| format!("--since {commit}: {e}. Nothing was written.");
        // Every later question names the commit by its full object name, which git never reads
        // as a path, where the caller's revision may also name one.
        let sha = crate::git::commit_of(manifest.root(), commit).map_err(refused)?;
        let paths = crate::git::paths_changed_since(manifest.root(), &sha).map_err(refused)?;
        changed = changed_entries(&graph, &paths);
        let message = crate::git::commit_message(manifest.root(), &sha).map_err(refused)?;
        since_subject = Some(subject_of(&message));
    }

    // Each file of the work is read and refused in the order given, a file given twice included,
    // and known by the real path `absolute` gives an existing file; what the work weighs, and the
    // bound it leaves, is `work_load`'s.
    let sources = read_work(work)?;
    let (work_paths, work_words, bound_left) = work_load(&sources, bound);

    let plan = graph::plan(&mut graph, bound_left);
    let agent_groups: Vec<Vec<usize>> = plan.agents.iter().map(|a| a.groups.clone()).collect();
    let mut files = render(
        &graph,
        &agent_groups,
        seeds,
        &changed,
        &work_subjects(subjects),
    );
    let by_index = |set: &BTreeSet<usize>| -> Vec<String> {
        set.iter().map(|&i| graph.entries[i].reference()).collect()
    };
    let searched = Searched {
        planned: planned_files.iter().map(|p| slashed(p)).collect(),
        components: named_components.to_vec(),
        seeds: by_index(seeds),
        pull_ins: by_index(pull_ins),
        selected: search
            .rows()
            .filter(|(_, coverage)| matches!(coverage, selection::Coverage::Graded(_)))
            .map(|(revision, _)| revision.identity.reference())
            .collect(),
    };
    files.push((
        PathBuf::from(SHOWN_FILE),
        snapshot(&graph, checked.anchors(), checked.model(), &searched),
    ));
    files.push((
        PathBuf::from(WORK_FILE),
        work_text(
            &work_paths,
            subjects,
            audit
                .as_ref()
                .map(|a| (a.citation.as_str(), a.real.as_path())),
            since_subject.as_deref(),
        ),
    ));

    let mut summary = Vec::new();
    if !work_paths.is_empty() {
        summary.push(format!("the work holds {work_words} words, which leaves {bound_left} of the {bound}-word bound"));
    }
    for line in scope.summary(whole) {
        summary.push(line);
    }
    if since.is_some() {
        let noun = if changed.len() == 1 {
            "entry"
        } else {
            "entries"
        };
        summary.push(format!(
            "{} {noun} changed since the commit \"{}\", marked `{CHANGED_MARK}`",
            changed.len(),
            since_subject.as_deref().unwrap_or_default()
        ));
    }
    for (n, agent) in plan.agents.iter().enumerate() {
        // Each item carries the load it was packed by, a search unit packed whole or one group of
        // a split one, and their sum is the agent's summed load, which the packing keeps under the
        // bound; the agent's own load counts an entry or a title line two of its groups share once.
        let names: Vec<String> = agent
            .items
            .iter()
            .map(|(name, load)| format!("{name} ({load} words)"))
            .collect();
        summary.push(format!(
            "agent-{}  {} words  {}",
            n + 1,
            graph.load(&agent.groups),
            names.join("; ")
        ));
    }
    for line in notices(whole, &graph, &plan.above, bound_left) {
        summary.push(line);
    }
    Ok(PreparedSearch {
        titles: super::titles::listing(whole, scope),
        work: sources,
        files,
        summary,
        agents: plan.agents.len(),
    })
}

/// The notices of a run whose whole record is `whole`, whose selection is `graph`, and whose groups
/// above the bound `bound` are `above`, indices into `graph`'s groups.
///
/// A subject's notice weighs the whole subject, as `whole` holds it, wherever the selection holds
/// one of its heads, per `design@methodology@subject-split-standard`: a split of the
/// subject answers the bound of a search that reaches it whole, whatever this one reached, and a
/// subject the selection reaches through an issue or a `rejected` entry alone is reached by no head
/// of it. A cluster above the bound in the selection is that subject in part, so its notice is the
/// whole one's and it gets none of its own. The other groups, a remainder and a goals, principles
/// or assumptions file, are weighed as they are packed.
pub(super) fn notices(whole: &Graph, graph: &Graph, above: &[usize], bound: usize) -> Vec<String> {
    let mut out = Vec::new();
    for (g, group) in whole.groups.iter().enumerate() {
        let reached = group.kind == graph::GroupKind::Cluster
            && group
                .entries
                .iter()
                .any(|&i| whole.entries[i].role == Role::Unit && graph.held.contains(&i));
        if reached {
            out.extend(notice(group, whole.own_words(g), bound));
        }
    }
    for &g in above {
        if graph.groups[g].kind == graph::GroupKind::Cluster {
            continue;
        }
        out.extend(notice(&graph.groups[g], graph.own_words(g), bound));
    }
    out
}

/// The notice for a group alone on its agent above the bound, whose own entries hold `own` words,
/// or `None`.
///
/// A group is named where its own entries exceed the bound, which a split of its subject, of its
/// standing entries or of its goals home reduces; one above it by its context entries and title
/// lines alone has nothing of its own to split, and is named by nothing but its agent's load.
pub(super) fn notice(group: &graph::Group, own: usize, bound: usize) -> Option<String> {
    if own <= bound {
        return None;
    }
    Some(match group.kind {
        graph::GroupKind::Cluster => format!(
            "notice: the cluster \"{}\" holds {own} words, above the {bound}-word bound: split its \
             subject into subjects read apart",
            group.name,
        ),
        graph::GroupKind::Remainder => format!(
            "notice: the remainder of {} holds {own} words, above the {bound}-word bound: give its \
             issues group subdirectories, or have them cite the heads they concern",
            group.unit,
        ),
        graph::GroupKind::Goals => format!(
            "notice: the goals of \"{}\" hold {own} words, above the {bound}-word bound: split the \
             goals home into subdocuments",
            group.name,
        ),
        graph::GroupKind::Principles => format!(
            "notice: the principles of \"{}\" hold {own} words, above the {bound}-word bound: \
             split the principles home into subdocuments",
            group.name,
        ),
        graph::GroupKind::Assumptions => format!(
            "notice: the assumptions of \"{}\" hold {own} words, above the {bound}-word bound: \
             split the assumptions home into subdocuments",
            group.name,
        ),
    })
}

/// A commit's subject: the message's first paragraph, its lines joined by one space, as git's `%s`
/// joins them, each line trimmed, where `%s` keeps a line's leading whitespace. The subject is
/// written into one line of `work.txt` and quoted in `fit-lines.md`, where that whitespace would
/// carry nothing a reader can see in the commit's log line.
pub(super) fn subject_of(message: &str) -> String {
    message
        .lines()
        .map(str::trim)
        .skip_while(|l| l.is_empty())
        .take_while(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// The entries whose own file is one of `paths`, by index: an entry's file alone is compared,
/// never code, per `design@query@record-is-every-register-entry`.
pub(super) fn changed_entries(graph: &Graph, paths: &[PathBuf]) -> BTreeSet<usize> {
    let paths: BTreeSet<&PathBuf> = paths.iter().collect();
    graph
        .entries
        .iter()
        .enumerate()
        .filter(|(_, e)| paths.contains(&e.record.site.file))
        .map(|(i, _)| i)
        .collect()
}

/// One entry, as `entries.md` gives it: a line `=== <reference>  <site>`, followed by
/// `  changed-since` where `changed`, then the text a searcher is given of it, an issue's up to its
/// supplement, in a fence longer than any run of backticks it holds, so neither a line of it nor a
/// heading of it reads as the start of another entry or group.
pub(super) fn entry_block(entry: &graph::Entry, changed: bool) -> String {
    format!(
        "\n=== {}  {}{}\n\n{}",
        entry.reference(),
        entry.record.site,
        if changed {
            format!("  {CHANGED_MARK}")
        } else {
            String::new()
        },
        fenced("markdown", &entry.given)
    )
}

/// Every file of the work list, by path under its directory.
///
/// Each agent's `entries.md` holds, group by group, the entries it grades; a goals, principles or
/// assumptions file's group opens with the file introduction, and the first group
/// of each such register in an agent opens, under its heading and before that prose, with its
/// home's `README.md`, labelled by the register, where the home is a directory. An agent's file then holds its
/// context entries whole, under `## Context entries`, the title lines of the other entries its
/// graded entries cite, under `## Cited titles`, and, for a cluster agent, the goals' title lines,
/// under `## Goal titles`, each title line the entry's reference and its title: all are read only,
/// and its report names none of them.
///
/// An entry of `changed` is marked `changed-since`: in `agents.txt`, after its seed mark, and on its
/// `===` line wherever an entries file gives it whole, as an entry graded or as a context entry.
///
/// Each agent's `report.md` names the subjects of the work, then gives one line per entry it
/// grades, whose `verdict:` field lists the verdicts the entry's register admits, for the searcher
/// to replace by one, and closes with `## Decided` and `## Met outside the task`.
pub(super) fn render(
    graph: &Graph,
    agents: &[Vec<usize>],
    seeds: &BTreeSet<usize>,
    changed: &BTreeSet<usize>,
    subjects: &[&str],
) -> Vec<(PathBuf, String)> {
    let mut list = String::new();
    let mut files = Vec::new();
    let named: Vec<String> = subjects.iter().map(|s| format!("`{s}`")).collect();
    for (n, groups) in agents.iter().enumerate() {
        let agent = format!("agent-{}", n + 1);
        let mut entries = format!("# The entries of {agent}\n");
        let mut report = format!(
            "# The report of {agent}\n\n\
             The subjects of the work: {}.\n\n\
             On each line, replace the verdicts after `verdict:` by one of them. After `against:`,\n\
             the subjects the verdict is against, comma-separated, or `-`; after `action:`, one\n\
             action the verdict admits; after `owner-question:`, what only the owner can answer,\n\
             or nothing; after `quote:`, at least {QUOTE_WORDS} words copied verbatim from the entry's\n\
             own text, or the whole of a shorter one; after `reason:`, one line. `conflicts` on a\n\
             goal calls for goal-setting; on a design entry, a principle or an assumption, it calls\n\
             for `check-reversal`, examining the choice or the premise and what relies on it. If\n\
             a principle or assumption is outside scope and otherwise unrelated, use\n\
             `unrelated` except for seeds and entries citing a seed. For those give\n\
             `constrains`, action `none` and `against: -`. Explain the connection. Under\n\
             `{DECIDED}`, the decisions the owner could have made, and under\n\
             `{MET_OUTSIDE}`, what was met outside the task, each empty where\n\
             there is none.\n",
            named.join(", ")
        );
        let mut given: BTreeSet<usize> = BTreeSet::new();
        // Each home by its source, the register the group's kind names, never by its text.
        let mut homes_given: BTreeSet<graph::GroupKind> = BTreeSet::new();
        for &g in groups {
            let group = &graph.groups[g];
            let heading = group.kind.heading();
            entries.push_str(&format!("\n## {heading}: {}\n", group.name));
            report.push_str(&format!("\n## {heading}: {}\n\n", group.name));
            let home = group.home_prose.trim();
            let plural = match group.kind {
                graph::GroupKind::Principles => "principles",
                graph::GroupKind::Assumptions => "assumptions",
                _ => "goals",
            };
            if !home.is_empty() && homes_given.insert(group.kind) {
                entries.push_str(&format!(
                    "\nThe {plural} home's README.md, which every {plural} file shares:\n\n{}",
                    fenced("markdown", home)
                ));
            }
            let prose = group.prose.trim();
            if !prose.is_empty() {
                let file = format!("The {plural} file introduction");
                entries.push_str(&format!("\n{file}:\n\n{}", fenced("markdown", prose)));
            }
            for (i, intro) in group.reading_order(&graph.entries) {
                if let Some(text) = intro {
                    entries.push_str(&format!(
                        "\nSection introduction:\n\n{}",
                        fenced("markdown", text.trim())
                    ));
                }
                let entry = &graph.entries[i];
                let reference = entry.reference();
                if !given.insert(i) {
                    entries.push_str(&format!("\n=== {reference}  {GRADED_ABOVE}\n"));
                    report.push_str(&format!("- {reference} | {GRADED_ABOVE}\n"));
                    continue;
                }
                let cited: Vec<String> = graph
                    .cites
                    .get(&i)
                    .into_iter()
                    .flatten()
                    .filter(|c| seeds.contains(c))
                    .map(|&c| graph.entries[c].reference())
                    .collect();
                list.push_str(&agents_line(
                    &agent,
                    &reference,
                    &Listed {
                        role: entry.role,
                        seed: seeds.contains(&i),
                        cites_seed: !cited.is_empty(),
                        changed: changed.contains(&i),
                    },
                ));
                entries.push_str(&entry_block(entry, changed.contains(&i)));
                let seed_field = if seeds.contains(&i) {
                    " | is a seed".to_string()
                } else if cited.is_empty() {
                    String::new()
                } else {
                    format!(" | cites seed: {}", cited.join(", "))
                };
                report.push_str(&format!(
                    "- {reference}{seed_field} | verdict: {} | against: | action: | \
                     owner-question: | quote: | reason:\n",
                    verdicts(entry.role).join(", ")
                ));
            }
        }
        let context = graph.context(groups);
        if !context.is_empty() {
            entries.push_str(
                "\n## Context entries\n\nCited by an entry above, graded by another agent: read only, \
                 and named in no line of the report.\n",
            );
            for &i in &context {
                entries.push_str(&entry_block(&graph.entries[i], changed.contains(&i)));
            }
        }
        let cited = graph.cited_titles(groups);
        if !cited.is_empty() {
            entries.push_str(
                "\n## Cited titles\n\nCited by an entry above, and given by its title alone: a \
                 principle, an assumption, or an entry no agent of this search grades. Read only, and named in no \
                 line of the report.\n\n",
            );
            for &i in &cited {
                let entry = &graph.entries[i];
                entries.push_str(&format!(
                    "- {}  {}\n",
                    entry.reference(),
                    entry.record.title
                ));
            }
        }
        let titles = graph.title_lines(groups);
        if !titles.is_empty() {
            entries.push_str(
                "\n## Goal titles\n\nGraded by a goal agent: read only, and named in no line of the \
                 report.\n\n",
            );
            for &i in &titles {
                let goal = &graph.entries[i];
                entries.push_str(&format!("- {}  {}\n", goal.reference(), goal.record.title));
            }
        }
        report.push_str(&format!("\n{DECIDED}\n\n{MET_OUTSIDE}\n\n"));
        files.push((PathBuf::from(&agent).join(ENTRIES_FILE), entries));
        files.push((PathBuf::from(&agent).join(REPORT_FILE), report));
    }
    files.insert(0, (PathBuf::from(AGENTS_FILE), list));
    files
}
