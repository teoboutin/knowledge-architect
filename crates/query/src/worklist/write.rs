//! `worklist --out`: the work list written into a directory, one directory per agent, with the
//! snapshot and `work.txt`, from the clusters and the packing of `path@query@src/graph.rs`.

use super::format::{
    fenced, snapshot, verdicts, work_subjects, work_text, AGENTS_FILE, CHANGED_MARK,
    CITES_SEED_MARK, DECIDED, GRADED_ABOVE, MET_OUTSIDE, QUOTE_WORDS, REPORT_FILE, SEED_MARK,
    SHOWN_FILE, WORK_FILE,
};
use super::Asked;
use crate::graph::{self, Graph, Role};
use crate::model::declared::{MILESTONE_REGISTER, SPEC_REGISTER};
use crate::model::document::Observation;
use crate::model::table::{Anchors, Candidate, Entities, Kind};
use crate::model::Document;
use crate::output::outln;
use crate::Manifest;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Component, Path, PathBuf};
use std::process::ExitCode;

/// The file holding an agent's entries whole.
pub(super) const ENTRIES_FILE: &str = "entries.md";
/// The section of a plan document whose design and declared-register references `--seeds-from`
/// takes as seeds, a level-two heading.
pub(super) const DECIDED_SECTION: &str = "What is already decided";
/// Write the work list into `dir`.
///
/// Every refusal comes before the first write, so a refused run leaves `dir` as it found it: an
/// incomplete model, per `design@check@phases-gate-the-report`, a `dir` the walk would read or that
/// holds anything, a seed that names no entry of the record, a file of the work it cannot read, a
/// `since` git refuses, and a `seeds_from` that is no plan document or is a harvested slice.
pub(super) fn write(
    manifest: &Manifest,
    asked: &Asked,
    checker: &[&Path],
) -> Result<ExitCode, String> {
    let Asked {
        dir,
        bound,
        named,
        work,
        subjects,
        since,
        seeds_from,
    } = *asked;
    let model = crate::Model::build(manifest, checker).map_err(|e| e.to_string())?;
    crate::model::foundation::complete_working_tree(manifest, &model)?;
    let dir = absolute(dir)?;
    let root = manifest
        .root()
        .canonicalize()
        .unwrap_or_else(|_| manifest.root().to_path_buf());
    if dir.starts_with(&root) || dir.starts_with(manifest.root()) {
        return Err(format!(
            "{} is inside the project, whose walk would read the files written there: give a \
             directory outside {}. Nothing was written.",
            dir.display(),
            root.display()
        ));
    }
    if dir.exists() {
        let empty = std::fs::read_dir(&dir)
            .map_err(|e| format!("{}: {e}. Nothing was written.", dir.display()))?
            .next()
            .is_none();
        if !empty {
            return Err(format!(
                "{} exists and is not empty: give a new or empty directory. Nothing was written.",
                dir.display()
            ));
        }
    }

    let anchors = Anchors::of(manifest, model.listing());
    let entities = Entities::build(&model, &anchors);
    let mut graph = graph::graph(&model, &anchors, &entities);
    let index: BTreeMap<String, usize> = graph
        .entries
        .iter()
        .enumerate()
        .map(|(i, e)| (e.reference(), i))
        .collect();
    let mut seeds: BTreeSet<usize> = BTreeSet::new();
    for seed in named {
        let reference = seed.trim_matches('`');
        let found = match crate::model::table::candidate(reference, &anchors) {
            Candidate::Reference { .. } => index.get(reference),
            _ => None,
        };
        match found {
            Some(&i) => {
                seeds.insert(i);
            }
            None => {
                return Err(format!(
                    "the seed {reference} names no entry of the record: give the reference of a \
                     design entry or of another entry `{} show` prints, a goal at an intake. \
                     Nothing was written.",
                    manifest.command()
                ))
            }
        }
    }

    // The plan document of a design audit: its citation, its real path for `work.txt`, and the
    // seeds its section "What is already decided" gives, a design entry or an entry of a declared
    // register, the role `unit`; a reference there that names no entry of the record is the
    // checker's finding, and gives no seed.
    let audit = match seeds_from {
        None => None,
        Some(path) => {
            let mut real = absolute(path)?;
            refuse_a_line_break("--seeds-from", &real)?;
            // A plan document is its directory and its `README.md` alike: the directory names
            // the `README.md`, which holds the section the seeds come from.
            if real.is_dir() {
                real = real.join("README.md");
            }
            let found = real
                .strip_prefix(&root)
                .ok()
                .and_then(|rel| Some((plan_citation(&entities, rel)?, rel)));
            let Some((citation, rel)) = found else {
                return Err(format!(
                    "--seeds-from {}: no plan document of the project, a spec's, a slice's or a \
                     milestone's directory or its README.md, is at that path. Nothing was \
                     written.",
                    path.display()
                ));
            };
            // A harvested slice landed, and its design audit was run while it was live: its
            // files are frozen, out of the walk, and a later audit would judge them against a
            // tree they were never written for.
            if crate::model::listing::frozen_file(manifest, rel) {
                return Err(format!(
                    "--seeds-from {}: a harvested slice, under its milestone's harvested/, is \
                     landed, and its design audit was done while it was live: give a live plan \
                     document, a spec's, a live slice's or a milestone's directory or its \
                     README.md. Nothing was written.",
                    path.display()
                ));
            }
            let decided = model
                .documents()
                .iter()
                .find(|d| d.rel == rel)
                .and_then(|d| decided_references(d, &anchors));
            let taken = decided_seeds(&graph, &index, decided.as_deref().unwrap_or_default());
            seeds.extend(&taken);
            Some((citation, real, decided.is_some(), taken.len()))
        }
    };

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
    let mut work_files: Vec<(PathBuf, String)> = Vec::new();
    for path in work {
        let text = std::fs::read_to_string(path).map_err(|e| {
            format!(
                "the file of the work {}: {e}. Nothing was written.",
                path.display()
            )
        })?;
        let real = absolute(path)?;
        refuse_a_line_break("the file of the work", &real)?;
        work_files.push((real, text));
    }
    let (work_paths, work_words, bound_left) = work_load(&work_files, bound);

    let plan = graph::plan(&mut graph, bound_left);
    let agent_groups: Vec<Vec<usize>> = plan.agents.iter().map(|a| a.groups.clone()).collect();
    let mut files = render(
        &graph,
        &agent_groups,
        &seeds,
        &changed,
        &work_subjects(subjects),
    );
    files.push((
        PathBuf::from(SHOWN_FILE),
        snapshot(&graph, &anchors, &model),
    ));
    files.push((
        PathBuf::from(WORK_FILE),
        work_text(
            &work_paths,
            subjects,
            audit.as_ref().map(|(c, p, ..)| (c.as_str(), p.as_path())),
            since_subject.as_deref(),
        ),
    ));

    std::fs::create_dir_all(&dir)
        .map_err(|e| format!("{}: {e}. Nothing was written.", dir.display()))?;
    for (rel, text) in &files {
        let path = dir.join(rel);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
        }
        std::fs::write(&path, text).map_err(|e| format!("{}: {e}", path.display()))?;
    }

    if !work_paths.is_empty() {
        outln!("the work holds {work_words} words, which leaves {bound_left} of the {bound}-word bound");
    }
    if let Some((citation, _, has_section, taken)) = &audit {
        if *has_section {
            let noun = if *taken == 1 { "seed" } else { "seeds" };
            outln!("{citation}: {taken} {noun} from its section \"{DECIDED_SECTION}\"");
        } else {
            outln!("{citation}: no section \"{DECIDED_SECTION}\", so no seed from it");
        }
    }
    if since.is_some() {
        let noun = if changed.len() == 1 {
            "entry"
        } else {
            "entries"
        };
        outln!(
            "{} {noun} changed since the commit \"{}\", marked `{CHANGED_MARK}`",
            changed.len(),
            since_subject.as_deref().unwrap_or_default()
        );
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
        outln!(
            "agent-{}  {} words  {}",
            n + 1,
            graph.load(&agent.groups),
            names.join("; ")
        );
    }
    for &g in &plan.above {
        if let Some(line) = notice(&graph.groups[g], graph.own_words(g), bound_left) {
            outln!("{line}");
        }
    }
    outln!(
        "{} agents in {}; run `{} worklist --verify {}` on their reports",
        plan.agents.len(),
        dir.display(),
        manifest.command(),
        dir.display()
    );
    Ok(ExitCode::SUCCESS)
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
    })
}

/// What the work weighs, given each of its files by its real path and its text, in the order
/// given: the real paths, each once, in the order first given; the words of the files so kept; and
/// the words of `bound` they leave.
///
/// Every agent reads the work beside its entries, so its words come out of every agent's bound. A
/// work longer than the bound leaves none, and every group then goes to an agent alone. A file
/// given twice, or by a relative and an absolute spelling, is one file of the work, since both
/// give one real path: it is counted and listed once.
pub(super) fn work_load(files: &[(PathBuf, String)], bound: usize) -> (Vec<PathBuf>, usize, usize) {
    let mut paths: Vec<PathBuf> = Vec::new();
    let mut words = 0;
    for (real, text) in files {
        if paths.contains(real) {
            continue;
        }
        words += text.split_whitespace().count();
        paths.push(real.clone());
    }
    (paths, words, bound.saturating_sub(words))
}

/// The directory as an absolute path, its `.` and `..` segments resolved without touching the
/// filesystem, since it may not exist yet.
pub(super) fn absolute(dir: &Path) -> Result<PathBuf, String> {
    let joined = if dir.is_absolute() {
        dir.to_path_buf()
    } else {
        std::env::current_dir()
            .map_err(|e| format!("cannot read the working directory: {e}"))?
            .join(dir)
    };
    let mut out = PathBuf::new();
    for part in joined.components() {
        match part {
            Component::ParentDir => {
                out.pop();
            }
            Component::CurDir => {}
            other => out.push(other),
        }
    }
    // The deepest existing ancestor is compared by its real path, so a link into the project, the
    // directory itself or any parent of it, is seen; the segments below it do not exist yet.
    let mut existing = out.clone();
    let mut rest: Vec<std::ffi::OsString> = Vec::new();
    while !existing.exists() {
        match (existing.file_name(), existing.parent()) {
            (Some(name), Some(parent)) => {
                rest.push(name.to_os_string());
                existing = parent.to_path_buf();
            }
            _ => break,
        }
    }
    let mut real = existing.canonicalize().unwrap_or(existing);
    for name in rest.into_iter().rev() {
        real.push(name);
    }
    Ok(real)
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

/// Refuse a path `work.txt` would write that holds a line break, named as `what`.
///
/// `work.txt` is one line per item, a path being the rest of its line, and is read as it is by the
/// searchers and the session as well as by `--verify`: a line break in a path would end its line
/// early, and an escaped form would give an agent a path that names no file unless it undoes the
/// escape. So such a path is refused before anything is written, where an escape would be owed by
/// every reader.
pub(super) fn refuse_a_line_break(what: &str, path: &Path) -> Result<(), String> {
    if path.as_os_str().to_string_lossy().contains(['\n', '\r']) {
        return Err(format!(
            "{what} {}: its path holds a line break, which `{WORK_FILE}` cannot list, one item \
             per line. Nothing was written.",
            path.display()
        ));
    }
    Ok(())
}

/// The entries `references` names that are seeds of a design audit: each that is an entry of the
/// record of the role `unit`, a design entry or an entry of a declared register, by index. A
/// reference that names no entry of the record, the checker's finding, gives none.
pub(super) fn decided_seeds(
    graph: &Graph,
    index: &BTreeMap<String, usize>,
    references: &[String],
) -> BTreeSet<usize> {
    references
        .iter()
        .filter_map(|r| index.get(r.as_str()).copied())
        .filter(|&i| graph.entries[i].role == Role::Unit)
        .collect()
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

/// The level and the text of a heading, or `None` for any other observation.
pub(super) fn heading(what: &Observation) -> Option<(u8, &str)> {
    match what {
        Observation::Heading { level, text } => Some((*level, text.trim())),
        _ => None,
    }
}

/// The citation of the plan document whose `README.md` is `rel`, project-relative, or whose
/// directory is: an entry of `spec`, a spec of the plans directory or a slice, or of `milestone`;
/// `None` for any other path.
pub(super) fn plan_citation(entities: &Entities, rel: &Path) -> Option<String> {
    let readme = rel.join("README.md");
    [SPEC_REGISTER, MILESTONE_REGISTER]
        .into_iter()
        .find_map(|register| {
            entities
                .of_kind(&Kind::new(register))
                .into_iter()
                .find(|(_, _, sites)| {
                    sites
                        .first()
                        .is_some_and(|s| s.file == rel || s.file == readme)
                })
                .map(|(anchor, id, _)| format!("{register}@{anchor}@{id}"))
        })
}

/// Every reference the section "What is already decided" of `doc` writes, in the order written,
/// as `spelled` writes it, or `None` where `doc` holds no level-two heading of that title.
///
/// The section runs from its heading to the next heading of level two or one, so its own
/// subsections are in it. A span that is no reference of the project's kinds is left out; whether
/// a reference names an entry is the caller's to ask.
pub(super) fn decided_references(doc: &Document, anchors: &Anchors) -> Option<Vec<String>> {
    let start = doc
        .observations
        .iter()
        .find(|l| heading(&l.what) == Some((2, DECIDED_SECTION)))?
        .line;
    let end = doc
        .observations
        .iter()
        .filter(|l| l.line > start)
        .find(|l| heading(&l.what).is_some_and(|(level, _)| level <= 2))
        .map_or(u32::MAX, |l| l.line);
    Some(
        doc.observations
            .iter()
            .filter(|l| l.line > start && l.line < end)
            .filter_map(|l| match &l.what {
                Observation::Span(span) => match crate::model::table::candidate(span, anchors) {
                    Candidate::Reference { kind, anchor, id } => {
                        Some(crate::model::table::spelled(kind.name(), anchor, id))
                    }
                    _ => None,
                },
                _ => None,
            })
            .collect(),
    )
}

/// One entry whole, as `entries.md` gives it: a line `=== <reference>  <site>`, followed by
/// `  changed-since` where `changed`, then its body in a fence longer than any run of backticks it
/// holds, so neither a line of it nor a heading of it reads as the start of another entry or
/// group.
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
        fenced("markdown", entry.record.body.trim_end())
    )
}

/// Every file of the work list, by path under its directory.
///
/// Each agent's `entries.md` holds, group by group, the entries it grades; a goals file's group
/// opens with the file's prose above its first goal. A cluster agent's file then holds its context
/// entries whole, under `## Context entries`, and its title lines, under `## Goal titles`, each the
/// goal's reference and its title: both are read only, and its report names neither.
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
             own text, or the whole of a shorter one; after `reason:`, one line. Under\n\
             `{DECIDED}`, the decisions the owner could have made, and under\n\
             `{MET_OUTSIDE}`, what was met outside the task, each empty where\n\
             there is none.\n",
            named.join(", ")
        );
        let mut given: BTreeSet<usize> = BTreeSet::new();
        for &g in groups {
            let group = &graph.groups[g];
            let heading = match group.kind {
                graph::GroupKind::Goals => "Goals",
                _ => "Cluster",
            };
            entries.push_str(&format!("\n## {heading}: {}\n", group.name));
            report.push_str(&format!("\n## {heading}: {}\n\n", group.name));
            let prose = group.prose.trim();
            if !prose.is_empty() {
                entries.push_str(&format!(
                    "\nThe goals file above its first goal:\n\n{}",
                    fenced("markdown", prose)
                ));
            }
            for &i in &group.entries {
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
                let mut mark = if seeds.contains(&i) {
                    format!(" {SEED_MARK}")
                } else if !cited.is_empty() {
                    format!(" {CITES_SEED_MARK}")
                } else {
                    String::new()
                };
                if changed.contains(&i) {
                    mark.push_str(&format!(" {CHANGED_MARK}"));
                }
                list.push_str(&format!(
                    "{agent} {} {reference}{mark}\n",
                    entry.role.word()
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
