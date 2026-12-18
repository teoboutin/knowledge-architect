//! What a record search reads, resolved from what its caller asks: the seeds, with those a plan
//! document's section gives, the pull-ins, the planned files and the Components they touch, and the
//! selection of `path@query@src/selection.rs` they give, with the refusal of each.
//!
//! Apart from the `--out` writer of `path@query@src/worklist/write.rs`, because two decisions bind
//! it, `design@query@seeded-selection` and `design@query@seeds-from-the-plan-s-decided-section`,
//! which `--titles` applies as `--out` does, where the writer also changes with the packing and
//! with the files an agent is given. The two stay together: the seeds a plan document's section
//! gives are seeds of the selection, refused and selected as a seed given by hand is, so a change
//! of either is read beside the other.

use super::format::WORK_FILE;
use super::inputs::{absolute, refuse_a_line_break, touched};
use crate::graph::{self, Graph, Role};
use crate::model::declared::{MILESTONE_REGISTER, SPEC_REGISTER};
use crate::model::document::Observation;
use crate::model::table::{Anchors, Candidate, Entities, Kind};
use crate::model::Document;
use crate::selection::{self, Selection};
use crate::{Manifest, Model};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// The section of a plan document whose design and declared-register references `--seeds-from`
/// takes as seeds, a level-two heading.
pub(super) const DECIDED_SECTION: &str = "What is already decided";

/// The record a search selects from.
pub(super) struct Record<'a> {
    pub(super) model: &'a Model,
    pub(super) anchors: Anchors,
    pub(super) entities: Entities,
    /// The whole record, grouped.
    pub(super) graph: Graph,
    /// Each entry's index into the graph, by its reference.
    pub(super) index: BTreeMap<String, usize>,
}

impl<'a> Record<'a> {
    pub(super) fn of(manifest: &Manifest, model: &'a Model) -> Self {
        let anchors = Anchors::of(manifest, model.listing());
        let entities = Entities::build(model, &anchors);
        let graph = graph::graph(model, &anchors, &entities, manifest.command());
        let index = graph
            .entries
            .iter()
            .enumerate()
            .map(|(i, e)| (e.reference(), i))
            .collect();
        Record {
            model,
            anchors,
            entities,
            graph,
            index,
        }
    }
}

/// What a search asks of its scope, as `WorklistMode::Write` takes each.
pub(super) struct ScopeAsked<'a> {
    pub(super) seeds: &'a [String],
    pub(super) pull_ins: &'a [String],
    pub(super) planned: &'a [PathBuf],
    pub(super) components: &'a [String],
    pub(super) seeds_from: Option<&'a Path>,
}

/// What a search reads: its seeds and its pull-ins, by index, the planned files, project-relative,
/// the Components the work touches, and the selection they give.
pub(super) struct Scope {
    pub(super) seeds: BTreeSet<usize>,
    pub(super) pull_ins: BTreeSet<usize>,
    pub(super) planned: Vec<PathBuf>,
    pub(super) touched: BTreeSet<String>,
    /// The plan document of a design audit, where `seeds_from` names one.
    pub(super) audit: Option<Audit>,
    pub(super) selected: Selection,
}

impl Scope {
    /// What a run prints of its scope, one line each: the selection's size against that of
    /// `graph`, the whole record, in entries and in the words a searcher is given of them, an issue
    /// counted up to its supplement with the line that stands for the rest, so that a seed list
    /// that inflates it is seen at once, per
    /// `design@query@seeded-selection`; the Components the work touches; the seeds a design
    /// audit's plan document gave; and each principle or assumption selected because its
    /// applicability could not be read, as `selection::uncertain_notices` names it.
    pub(super) fn summary(&self, graph: &Graph) -> Vec<String> {
        let words = |set: &mut dyn Iterator<Item = usize>| -> usize {
            set.map(|i| graph.entries[i].words).sum()
        };
        let mut lines = vec![format!(
            "the selection holds {} of the record's {} entries, {} of its {} words",
            self.selected.graded.len(),
            graph.entries.len(),
            words(&mut self.selected.graded.keys().copied()),
            words(&mut (0..graph.entries.len()))
        )];
        if !self.touched.is_empty() {
            lines.push(format!(
                "the work touches the Components {}",
                self.touched.iter().cloned().collect::<Vec<_>>().join(", ")
            ));
        }
        if let Some(Audit {
            citation,
            has_section,
            taken,
            ..
        }) = &self.audit
        {
            lines.push(if *has_section {
                let noun = if *taken == 1 { "seed" } else { "seeds" };
                format!("{citation}: {taken} {noun} from its section \"{DECIDED_SECTION}\"")
            } else {
                format!("{citation}: no section \"{DECIDED_SECTION}\", so no seed from it")
            });
        }
        lines.extend(selection::uncertain_notices(graph));
        lines
    }
}

/// The plan document `--seeds-from` names.
pub(super) struct Audit {
    pub(super) citation: String,
    /// The real path of its `README.md`.
    pub(super) real: PathBuf,
    /// Whether it holds the section [`DECIDED_SECTION`].
    pub(super) has_section: bool,
    /// How many seeds that section gives.
    pub(super) taken: usize,
}

/// Keep the selection with the exact source graph that gave its indices meaning.
pub(super) struct Snapshot<'a> {
    pub(super) graph: &'a Graph,
    pub(super) scope: Scope,
    project: &'a str,
}

impl Snapshot<'_> {
    pub(super) fn rows(
        &self,
    ) -> impl Iterator<Item = (selection::Revision<'_>, selection::Coverage<'_>)> {
        self.scope.selected.rows(self.project, &self.graph.entries)
    }
}

/// The scope `asked` gives over `record`, of the project whose real root is `root`; or `Err`
/// refusing a seed or a pull-in that names no entry of the record, a Component named that is none,
/// a planned file outside the project or whose path holds a line break, which `listing`, the file
/// that lists each planned file on a line, cannot hold, and a `seeds_from` that is no plan
/// document, is a harvested slice, or whose path holds a line break.
pub(super) fn scope<'a>(
    manifest: &Manifest,
    root: &Path,
    record: &'a Record,
    asked: &ScopeAsked,
    listing: &str,
) -> Result<Snapshot<'a>, String> {
    let named = |given, what| named_entries(given, what, &record.index, &record.anchors, manifest);
    let mut seeds = named(asked.seeds, "seed")?;
    let pull_ins = named(asked.pull_ins, "pull-in")?;
    let (planned, touched) = touched(manifest, root, asked.planned, asked.components, listing)?;

    // The plan document of a design audit: its citation, its real path for `work.txt`, and the
    // seeds its section "What is already decided" gives, a design entry or an entry of a declared
    // register, the role `unit`; a reference there that names no entry of the record is the
    // checker's finding, and gives no seed.
    let audit = match asked.seeds_from {
        None => None,
        Some(path) => {
            let mut real = absolute(path)?;
            // Named as `--out`'s file in every mode: `--titles` writes none, and refuses what
            // `--out` would, so that a search is refused before its seed review.
            refuse_a_line_break("--seeds-from", &real, &format!("{WORK_FILE}` of `--out"))?;
            // A plan document is its directory and its `README.md` alike: the directory names
            // the `README.md`, which holds the section the seeds come from.
            if real.is_dir() {
                real = real.join("README.md");
            }
            let found = real
                .strip_prefix(root)
                .ok()
                .and_then(|rel| Some((plan_citation(&record.entities, rel)?, rel)));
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
            let decided = record
                .model
                .documents()
                .iter()
                .find(|d| d.rel == rel)
                .and_then(|d| decided_references(d, &record.anchors));
            let taken = decided_seeds(
                &record.graph,
                &record.index,
                decided.as_deref().unwrap_or_default(),
            );
            seeds.extend(&taken);
            Some(Audit {
                citation,
                real,
                has_section: decided.is_some(),
                taken: taken.len(),
            })
        }
    };

    // The selection the seeds, the pull-ins and the touched Components give.
    let whole_for: BTreeMap<String, Vec<String>> = record
        .anchors
        .registers()
        .all()
        .iter()
        .map(|r| (r.name.clone(), r.search_whole_for.clone()))
        .collect();
    let selected = selection::select(
        &record.graph,
        &selection::Asked {
            seeds: &seeds,
            pull_ins: &pull_ins,
            touched: &touched,
            whole_for: &whole_for,
        },
    );
    Ok(Snapshot {
        graph: &record.graph,
        project: record.anchors.root_name(),
        scope: Scope {
            seeds,
            pull_ins,
            planned,
            touched,
            audit,
            selected,
        },
    })
}

/// The entries `named` names, by index, each a reference of the record, written with or without
/// backticks and the whitespace around them, or `Err` refusing the first that names none, as
/// `what`.
pub(super) fn named_entries(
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
