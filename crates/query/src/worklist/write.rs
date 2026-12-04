//! `worklist --out`: the work list written into a directory, one directory per agent, with the
//! snapshot and `work.txt`, from the clusters and the packing of `path@query@src/graph.rs`.

use super::format::{
    agents_line, fenced, snapshot, verdicts, work_subjects, work_text, Listed, Searched,
    AGENTS_FILE, CHANGED_MARK, DECIDED, GRADED_ABOVE, MET_OUTSIDE, QUOTE_WORDS, REPORT_FILE,
    SHOWN_FILE, WORK_FILE,
};
use super::Asked;
use crate::graph::{self, Graph, Role};
use crate::model::declared::{Components, MILESTONE_REGISTER, SPEC_REGISTER};
use crate::model::document::Observation;
use crate::model::slashed;
use crate::model::table::{Anchors, Candidate, Entities, Kind};
use crate::model::Document;
use crate::output::outln;
use crate::selection;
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
/// holds anything, a seed or a pull-in that names no entry of the record, a Component named that
/// is none, a planned file outside the project or whose path holds a line break, a `seeds_from`
/// that is no plan document or is a harvested slice, a `since` git refuses, and a file of the work
/// it cannot read or whose path holds a line break.
pub(super) fn write(
    manifest: &Manifest,
    asked: &Asked,
    checker: &[&Path],
) -> Result<ExitCode, String> {
    let Asked {
        dir,
        bound,
        named,
        pull_ins: pulled,
        planned,
        components: named_components,
        work,
        subjects,
        since,
        seeds_from,
    } = *asked;
    let model = crate::Model::build(manifest, checker).map_err(|e| e.to_string())?;
    crate::model::foundation::complete_working_tree(manifest, &model)?;
    let (dir, root) = output_dir(manifest, dir)?;

    let anchors = Anchors::of(manifest, model.listing());
    let entities = Entities::build(&model, &anchors);
    let whole = graph::graph(&model, &anchors, &entities);
    let index: BTreeMap<String, usize> = whole
        .entries
        .iter()
        .enumerate()
        .map(|(i, e)| (e.reference(), i))
        .collect();
    let mut seeds = named_entries(named, "seed", &index, &anchors, manifest)?;
    let pull_ins = named_entries(pulled, "pull-in", &index, &anchors, manifest)?;
    let (planned_files, touched) = touched(manifest, &root, planned, named_components, SHOWN_FILE)?;

    // The plan document of a design audit: its citation, its real path for `work.txt`, and the
    // seeds its section "What is already decided" gives, a design entry or an entry of a declared
    // register, the role `unit`; a reference there that names no entry of the record is the
    // checker's finding, and gives no seed.
    let audit = match seeds_from {
        None => None,
        Some(path) => {
            let mut real = absolute(path)?;
            refuse_a_line_break("--seeds-from", &real, WORK_FILE)?;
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
            let taken = decided_seeds(&whole, &index, decided.as_deref().unwrap_or_default());
            seeds.extend(&taken);
            Some((citation, real, decided.is_some(), taken.len()))
        }
    };

    // The selection the seeds, the pull-ins and the touched Components give, and the grouping
    // restricted to it.
    let whole_for: BTreeMap<String, Vec<String>> = anchors
        .registers()
        .all()
        .iter()
        .map(|r| (r.name.clone(), r.search_whole_for.clone()))
        .collect();
    let selected = selection::select(
        &whole,
        &selection::Asked {
            seeds: &seeds,
            pull_ins: &pull_ins,
            touched: &touched,
            whole_for: &whole_for,
        },
    );
    let mut graph = selection::restrict(&whole, &selected);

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
    let (work_paths, work_words, bound_left) = work_load(&read_work(work)?, bound);

    let plan = graph::plan(&mut graph, bound_left);
    let agent_groups: Vec<Vec<usize>> = plan.agents.iter().map(|a| a.groups.clone()).collect();
    let mut files = render(
        &graph,
        &agent_groups,
        &seeds,
        &changed,
        &work_subjects(subjects),
    );
    let by_index = |set: &BTreeSet<usize>| -> Vec<String> {
        set.iter().map(|&i| graph.entries[i].reference()).collect()
    };
    let searched = Searched {
        planned: planned_files.iter().map(|p| slashed(p)).collect(),
        components: named_components.to_vec(),
        seeds: by_index(&seeds),
        pull_ins: by_index(&pull_ins),
        selected: by_index(&graph.held),
    };
    files.push((
        PathBuf::from(SHOWN_FILE),
        snapshot(&graph, &anchors, &model, &searched),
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
    // The selection's size against the whole record's, so a seed list that inflates it is seen
    // at once, per premortem P4 of `spec@plans@scoped-record-search`.
    let words = |set: &mut dyn Iterator<Item = usize>| -> usize {
        set.map(|i| graph.entries[i].words).sum()
    };
    outln!(
        "the selection holds {} of the record's {} entries, {} of its {} words",
        graph.held.len(),
        graph.entries.len(),
        words(&mut graph.held.iter().copied()),
        words(&mut (0..graph.entries.len()))
    );
    if !touched.is_empty() {
        outln!(
            "the work touches the Components {}",
            touched.iter().cloned().collect::<Vec<_>>().join(", ")
        );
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
    for line in notices(&whole, &graph, &plan.above, bound_left) {
        outln!("{line}");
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

/// The directory a work list or a title listing is written into, as an absolute path, and the
/// project's root, by its real path; or `Err` refusing a directory inside the project, whose files
/// the walk would read, and one that exists and holds anything.
pub(super) fn output_dir(manifest: &Manifest, dir: &Path) -> Result<(PathBuf, PathBuf), String> {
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
    Ok((dir, root))
}

/// The planned files, project-relative, each once in the order first given, and the Components
/// the work touches by name, per [`touched_components`]; or `Err` refusing a Component named that
/// is none, and a planned file outside the project, whose real root is `root`, or whose path holds
/// a line break, which `listing`, the file that lists each planned file on a line, cannot hold.
pub(super) fn touched(
    manifest: &Manifest,
    root: &Path,
    planned: &[PathBuf],
    named: &[String],
    listing: &str,
) -> Result<(Vec<PathBuf>, BTreeSet<String>), String> {
    let components = manifest.components();
    for name in named {
        if !components.all().iter().any(|c| &c.name == name) {
            return Err(format!(
                "--component {name}: no Component of the project has that name: give a \
                 Component's name as a reference names it, one of {}. Nothing was written.",
                components
                    .all()
                    .iter()
                    .map(|c| c.name.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
    }
    let mut files: Vec<PathBuf> = Vec::new();
    for path in planned {
        let real = absolute(path)?;
        refuse_a_line_break("the planned file", &real, listing)?;
        let Some(rel) = real
            .strip_prefix(root)
            .ok()
            .or_else(|| real.strip_prefix(manifest.root()).ok())
        else {
            return Err(format!(
                "the planned file {}: it is outside the project, so no Component holds it: give \
                 a file of the project, existing or to be created. Nothing was written.",
                path.display()
            ));
        };
        // The root itself is spelled `.`, as a file of the snapshot's account names something.
        let rel = if rel.as_os_str().is_empty() {
            Path::new(".")
        } else {
            rel
        };
        if !files.iter().any(|p| p == rel) {
            files.push(rel.to_path_buf());
        }
    }
    let touched = touched_components(&components, &files, named);
    Ok((files, touched))
}

/// The entries `named` names, by index, each a reference of the record, written with or without
/// backticks and the whitespace around them, or `Err` refusing the first that names none, as
/// `what`.
fn named_entries(
    named: &[String],
    what: &str,
    index: &BTreeMap<String, usize>,
    anchors: &Anchors,
    manifest: &Manifest,
) -> Result<BTreeSet<usize>, String> {
    let mut out = BTreeSet::new();
    for given in named {
        let reference = given.trim().trim_matches('`');
        let found = match crate::model::table::candidate(reference, anchors) {
            Candidate::Reference { .. } => index.get(reference),
            _ => None,
        };
        match found {
            Some(&i) => {
                out.insert(i);
            }
            None => {
                return Err(format!(
                    "the {what} {reference} names no entry of the record: give the reference of a \
                     design entry or of another entry `{} show` prints, a goal at an intake. \
                     Nothing was written.",
                    manifest.command()
                ))
            }
        }
    }
    Ok(out)
}

/// The Components a work touches, by name: for each planned file, project-relative, the deepest
/// Component whose directory holds it and every Component enclosing that one, the root included;
/// and each Component `named`, alone, per the table "A planned file and the Components it
/// touches" of `spec@plans@scoped-record-search`.
pub(super) fn touched_components(
    components: &Components,
    planned: &[PathBuf],
    named: &[String],
) -> BTreeSet<String> {
    let mut out: BTreeSet<String> = named.iter().cloned().collect();
    for file in planned {
        let deepest = components.owning(file);
        out.extend(
            components
                .all()
                .iter()
                .filter(|c| deepest.path.starts_with(&c.path))
                .map(|c| c.name.clone()),
        );
    }
    out
}

/// The notices of a run whose whole record is `whole`, whose selection is `graph`, and whose groups
/// above the bound `bound` are `above`, indices into `graph`'s groups.
///
/// A subject's notice weighs the whole subject, as `whole` holds it, wherever the selection holds
/// one of its heads, per #subject-notice of `spec@plans@scoped-record-search`: a split of the
/// subject answers the bound of a search that reaches it whole, whatever this one reached, and a
/// subject the selection reaches through an issue or a `rejected` entry alone is reached by no head
/// of it. A cluster above the bound in the selection is that subject in part, so its notice is the
/// whole one's and it gets none of its own. The other groups, a remainder, a goals file and a
/// principles file, are weighed as they are packed.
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
    })
}

/// Each file of the work, by the real path `absolute` gives it, and its text, in the order given,
/// a file given twice included; or `Err` refusing the first that cannot be read, or whose path
/// holds a line break, which `work.txt` cannot list.
pub(super) fn read_work(work: &[PathBuf]) -> Result<Vec<(PathBuf, String)>, String> {
    let mut files: Vec<(PathBuf, String)> = Vec::new();
    for path in work {
        let text = std::fs::read_to_string(path).map_err(|e| {
            format!(
                "the file of the work {}: {e}. Nothing was written.",
                path.display()
            )
        })?;
        let real = absolute(path)?;
        refuse_a_line_break("the file of the work", &real, WORK_FILE)?;
        files.push((real, text));
    }
    Ok(files)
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

/// Refuse a path `work.txt` or the snapshot would write that holds a line break, named as `what`,
/// the file that would list it being `file`.
///
/// Both files are one line per item, a path being the rest of its line, and are read as they are
/// by the searchers, the reviewers and the session as well as by `--verify` and `--left-out`: a
/// line break in a path would end its line early, and an escaped form would give a reader a path
/// that names no file unless it undoes the escape. So such a path is refused before anything is
/// written, where an escape would be owed by every reader.
pub(super) fn refuse_a_line_break(what: &str, path: &Path, file: &str) -> Result<(), String> {
    if path.as_os_str().to_string_lossy().contains(['\n', '\r']) {
        return Err(format!(
            "{what} {}: its path holds a line break, which `{file}` cannot list, one item per \
             line. Nothing was written.",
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
/// Each agent's `entries.md` holds, group by group, the entries it grades; a goals or a principles
/// file's group opens with the file's prose above its first entry. An agent's file then holds its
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
                graph::GroupKind::Principles => "Principles",
                _ => "Cluster",
            };
            entries.push_str(&format!("\n## {heading}: {}\n", group.name));
            report.push_str(&format!("\n## {heading}: {}\n\n", group.name));
            let prose = group.prose.trim();
            if !prose.is_empty() {
                let file = if group.kind == graph::GroupKind::Principles {
                    "The principles file above its first principle"
                } else {
                    "The goals file above its first goal"
                };
                entries.push_str(&format!("\n{file}:\n\n{}", fenced("markdown", prose)));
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
                 principle, or an entry no agent of this search grades. Read only, and named in no \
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
