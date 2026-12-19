//! What a record search reads, resolved from what its caller asks: the seeds, with those a selected
//! plan document gives, the pull-ins, the planned files and the Components they touch, and the
//! selection of `path@query@src/selection.rs` they give, with the refusal of each.
//!
//! Apart from the `--out` writer of `path@query@src/worklist/write.rs`, because two decisions bind
//! it, `design@query@seeded-selection` and the seeds a design audit takes from a plan document,
//! which `--titles` applies as `--out` does, where the writer also changes with the packing and
//! with the files an agent is given. The two stay together: the seeds a plan document gives are
//! seeds of the selection, refused and selected as a seed given by hand is, so a change of either
//! is read beside the other.

use super::format::WORK_FILE;
use super::inputs::{absolute, refuse_a_line_break, touched};
use crate::graph::{self, Graph, Role};
use crate::model::declared::PLAN_REGISTER;
use crate::model::document::Observation;
use crate::model::foundation::CheckedStructure;
use crate::model::table::{Anchors, Candidate, Entities, Kind};
use crate::model::Document;
use crate::selection::{self, Selection};
use crate::Manifest;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// The record a search selects from.
pub(super) struct Record<'a> {
    checked: &'a CheckedStructure<'a>,
    /// The whole record, grouped.
    pub(super) graph: Graph,
    /// Each entry's index into the graph, by its reference.
    pub(super) index: BTreeMap<String, usize>,
}

impl<'a> Record<'a> {
    pub(super) fn of(checked: &'a CheckedStructure<'a>) -> Self {
        let graph = graph::graph(
            checked.model(),
            checked.anchors(),
            checked.entities(),
            checked.manifest().command(),
        );
        let index = graph
            .entries
            .iter()
            .enumerate()
            .map(|(i, e)| (e.reference(), i))
            .collect();
        Record {
            checked,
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
            rel,
            taken,
            ..
        }) = &self.audit
        {
            let noun = if *taken == 1 { "seed" } else { "seeds" };
            lines.push(format!(
                "{citation}: {taken} {noun} from the references of {}",
                crate::model::slashed(rel)
            ));
        }
        lines.extend(selection::uncertain_notices(graph));
        lines
    }
}

/// The plan document `--seeds-from` names.
pub(super) struct Audit {
    /// The citation of the plan enclosing the document.
    pub(super) citation: String,
    /// The real path of the document, a directory's `README.md` where a directory was named.
    pub(super) real: PathBuf,
    /// The document's project-relative path.
    pub(super) rel: PathBuf,
    /// How many seeds its references give.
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
/// that lists each planned file on a line, cannot hold, and a `seeds_from` that is no authored
/// document of a plan, is plan material, or whose path holds a line break.
pub(super) fn scope<'a>(
    root: &Path,
    record: &'a Record,
    asked: &ScopeAsked,
    listing: &str,
) -> Result<Snapshot<'a>, String> {
    let manifest = record.checked.manifest();
    let named = |given, what| {
        named_entries(
            given,
            what,
            &record.index,
            record.checked.anchors(),
            manifest,
        )
    };
    let mut seeds = named(asked.seeds, "seed")?;
    let pull_ins = named(asked.pull_ins, "pull-in")?;
    let (planned, touched) = touched(manifest, root, asked.planned, asked.components, listing)?;

    // The plan document of a design audit: the citation of its plan and its real path for
    // `work.txt`, and the seeds its references give, a design entry or an entry of a declared
    // register, the role `unit`; a reference that names no entry of the record is the checker's
    // finding, and gives no seed.
    let audit = match asked.seeds_from {
        None => None,
        Some(path) => {
            let mut real = absolute(path)?;
            // Named as `--out`'s file in every mode: `--titles` writes none, and refuses what
            // `--out` would, so that a search is refused before its seed review.
            refuse_a_line_break("--seeds-from", &real, &format!("{WORK_FILE}` of `--out"))?;
            // A directory names its `README.md`, a plan's or a nested document's.
            if real.is_dir() {
                real = real.join("README.md");
            }
            let selected = selected_plan_document(
                manifest,
                record.checked.model().documents(),
                record.checked.entities(),
                real.strip_prefix(root).ok(),
            );
            let (citation, doc) = match selected {
                Ok(found) => found,
                Err(why) => return Err(format!("--seeds-from {}: {why}", path.display())),
            };
            let taken = decided_seeds(
                &record.graph,
                &record.index,
                &document_references(doc, record.checked.anchors()),
            );
            seeds.extend(&taken);
            Some(Audit {
                citation,
                real,
                rel: doc.rel.clone(),
                taken: taken.len(),
            })
        }
    };

    // The selection the seeds, the pull-ins and the touched Components give.
    let whole_for: BTreeMap<String, Vec<String>> = record
        .checked
        .anchors()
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
        project: record.checked.anchors().root_name(),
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

/// The citation of the plan whose directory holds the file `rel`, project-relative, and is not
/// `rel` itself: an entry of `plan`, defined by its directory or by its `README.md`; `None` for a
/// path in no plan.
pub(super) fn plan_citation(entities: &Entities, rel: &Path) -> Option<String> {
    entities
        .of_kind(&Kind::new(PLAN_REGISTER))
        .into_iter()
        .find(|(_, _, sites)| {
            sites.first().is_some_and(|s| {
                let dir = if s.file.file_name().is_some_and(|n| n == "README.md") {
                    s.file.parent().unwrap_or(Path::new(""))
                } else {
                    s.file.as_path()
                };
                !dir.as_os_str().is_empty() && rel != dir && rel.starts_with(dir)
            })
        })
        .map(|(anchor, id, _)| crate::model::table::spelled(PLAN_REGISTER, anchor, id))
}

/// The authored document of a plan `rel` names, project-relative, with the citation of its plan:
/// a walked Markdown document inside a plan's directory and outside its `material/`. `Err` gives
/// why `rel` is none, in words to follow the path that was given.
pub(super) fn selected_plan_document<'d>(
    manifest: &Manifest,
    documents: &'d [Document],
    entities: &Entities,
    rel: Option<&Path>,
) -> Result<(String, &'d Document), String> {
    const NONE: &str = "no authored document of a plan of the project, a Markdown document in a \
                        plan's directory or a directory holding its README.md, is at that path. \
                        Nothing was written.";
    let rel = rel.ok_or_else(|| NONE.to_string())?;
    // Material is evidence kept beside a plan: it defines nothing and is outside the checks, so
    // an audit seeded from it would take citations nobody maintains.
    if crate::model::listing::plan_material(manifest, rel) {
        return Err(
            "the file is plan material, under a plan's material/, which is evidence and not a \
             maintained document: give an authored document of the plan. Nothing was written."
                .to_string(),
        );
    }
    let citation = plan_citation(entities, rel).ok_or_else(|| NONE.to_string())?;
    let doc = documents
        .iter()
        .filter(|d| d.rel.extension().is_some_and(|e| e == "md"))
        .find(|d| d.rel == rel)
        .ok_or_else(|| NONE.to_string())?;
    Ok((citation, doc))
}

/// Every reference `doc` writes, in the order written, as `spelled` writes it.
///
/// A span that is no reference of the project's kinds is left out; whether a reference names an
/// entry is the caller's to ask.
pub(super) fn document_references(doc: &Document, anchors: &Anchors) -> Vec<String> {
    doc.observations
        .iter()
        .filter_map(|l| match &l.what {
            Observation::Span(span) => match crate::model::table::candidate(span, anchors) {
                Candidate::Reference { kind, anchor, id } => {
                    Some(crate::model::table::spelled(kind.name(), anchor, id))
                }
                _ => None,
            },
            _ => None,
        })
        .collect()
}
