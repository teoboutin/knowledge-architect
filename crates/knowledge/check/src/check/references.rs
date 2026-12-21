//! Every reference is judged against what the resolver says of it, and every relative markdown link
//! is a navigation row that resolves beside its file.
//!
//! The resolver is `model::resolve`, which says what a reference names or why it names nothing.
//! This module turns each cause into a finding at its site, and adds the lints over what the
//! reference form leaves out.
//!
//! **Nothing that points into this project passes unregistered.** A span with no `@` that is
//! shaped like a path, and whose first segment names a file or a directory of this tree, is
//! reported as unanchored, per `design@check@unanchored-path-first-segment-here`; a span whose
//! first segment names nothing here is another tool's notation, and is silent. The candidate rule
//! is `design@model@at-span-candidate-rule`. A slug with a hash sign in backticks,
//! `` `<word>#<word>` ``, is read by no lint, per `design@check@hash-slug-span-read-by-no-lint`.
//!
//! **A defined id is written as its reference, or it is a finding.** Three lints read what the
//! reference form leaves out: a reference-shaped token outside backticks, per
//! `design@check@reference-shape-outside-span`, and an id the entity table defines written in
//! backticks alone, per `design@check@backticked-bare-id`, or as a plain word, per
//! `design@check@plain-word-lint`. Each matches
//! this project's ids only, so another project's id, or one whose entry has left, is silent.
//!
//! **A file `[walk.citation-free]` matches is judged at its level**, `all` or `entries`: the level
//! is asked in [`judge_part`] before a span is resolved and after each observation is judged, and
//! its rule is `super::citation_free`'s, as the goals home's rule is asked here and held apart.
//!
//! **A `rejected` entry that no design entry, no principle and no assumption cites is reported**, per
//! `design@check@orphan-rejected-entry`: the one finding of this family raised over the entities
//! rather than over a span, and over a tree only, since a commit message holds no design entry.
//!
//! **The definition-site findings are not this family's.** Misplaced, malformed and duplicate
//! definitions are found while the table is built, and `model`'s `foundation` reports them: where a
//! definition may sit is a question about a register's shape.

pub(crate) mod finding;
mod goals;
mod ids;
mod paths;
use goals::{
    admitted_in_goals_home, goals_home_citation, goals_home_owner, names_a_goal_form, reported_in,
};
use ids::id_lint;
pub(crate) use ids::{judge_ids, IdTable};
use paths::{followed, link, names_this_tree};

use crate::model::declared::{
    ASSUMPTION_REGISTER, GOAL_REGISTER, PRINCIPLE_REGISTER, REJECTED_REGISTER,
};
use std::path::Path;

use crate::model::document::Observation;
use crate::model::table::{self, Anchors, Candidate, Entities, Kind};
use crate::model::Manifest;
use crate::model::{Found, Model};
use crate::Finding;
use finding::{IdForm, LinkRepair, ReferencesFinding};

use super::citation_free;
use super::Inputs;
use crate::model::declared::CitationFree;
use crate::model::resolve::{self, assert_target, in_plans_directory, is_navigation, refused};

/// The finding at a site for a reference the resolver refuses, in the two texts of its cause as
/// they read at `rel`, so a repair names a form legal at that site alone where one completes it.
fn reported(cause: &resolve::Cause, rel: &Path, line: u32, span: &str) -> Finding {
    unresolved(cause, rel, line, span, false)
}

/// The finding of a reference the resolver refuses, its repair the goals home's where
/// `goals_home`.
fn unresolved(
    cause: &resolve::Cause,
    rel: &Path,
    line: u32,
    span: &str,
    goals_home: bool,
) -> Finding {
    let kind = ReferencesFinding::Unresolved {
        span: span.to_string(),
        cause: cause.clone(),
        file: rel.to_path_buf(),
        goals_home,
        level: Default::default(),
    };
    Found::at(kind, rel, line).into()
}

/// A finding of this family at a line of `rel`.
fn at(kind: ReferencesFinding, rel: &Path, line: u32) -> Finding {
    Found::at(kind, rel, line).into()
}

/// What the check looked at: the entities the table holds, the reference occurrences it
/// judged (every kind, the escape and generic forms included), and the relative markdown links
/// it resolved.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Counts {
    pub entities: usize,
    pub references: usize,
    pub links: usize,
}

pub(crate) fn check(model: &Model, manifest: &Manifest, inputs: &Inputs) -> (Vec<Finding>, Counts) {
    let anchors = Anchors::of(manifest, inputs.present);
    let free = manifest.citation_free();
    let (mut out, counts) = check_under(model, inputs, &anchors, free);
    out.extend(super::citation_free::installed(model, free, &anchors));
    (out, counts)
}

/// The same, over a stated anchor list.
///
/// What `check` derives from the manifest, a test states directly: every component carries
/// every register, so the anchor-lacks-register arm is reachable only through an anchor with a
/// declared register subset, the shape a location takes.
pub(crate) fn check_under(
    model: &Model,
    inputs: &Inputs,
    anchors: &Anchors,
    free: &CitationFree,
) -> (Vec<Finding>, Counts) {
    let entities = Entities::build(model, anchors);
    let (mut out, counts) = judge(model.documents(), &entities, anchors, inputs, free);
    out.extend(orphans(model, &entities, anchors));
    (out, counts)
}

/// Every `rejected` entry that no design entry, no principle and no assumption cites, one finding at its
/// definition site.
///
/// Raised here, over a tree, and not in [`judge_part`], which `commits` also runs over each
/// commit message: a message holds no design entry, so the question is only the tree's. A
/// citation counts only inside a design entry's, a principle's or an assumption's section, per
/// `table::cited_within`, so a reference from a goal, an issue, a tripwire or another `rejected`
/// entry leaves the entry reported, per `design@check@orphan-rejected-entry`. A principle or an
/// assumption counts as a design entry does, since it stands on its argument like a head and its
/// rejected rivals are cited from it; several may support the same entry.
fn orphans(model: &Model, entities: &Entities, anchors: &Anchors) -> Vec<Finding> {
    let rejected = Kind::new(REJECTED_REGISTER);
    let mut cited = table::cited_within(model, anchors, entities, &Kind::new("design"), &rejected);
    for supporter in [PRINCIPLE_REGISTER, ASSUMPTION_REGISTER] {
        cited.extend(table::cited_within(
            model,
            anchors,
            entities,
            &Kind::new(supporter),
            &rejected,
        ));
    }
    let mut out = Vec::new();
    for (anchor, id, sites) in entities.of_kind(&rejected) {
        if cited.contains(&(anchor.to_string(), id.to_string())) {
            continue;
        }
        let Some(site) = sites.first() else { continue };
        out.push(at(
            ReferencesFinding::OrphanRejected {
                id: id.to_string(),
                anchor: anchor.to_string(),
            },
            &site.file,
            site.line,
        ));
    }
    out
}

/// The same, over a stated document list and a stated entity table.
///
/// **The two are separated because a commit message is judged against a table it is no part
/// of.** A message is a document under the regime, per
/// `design@check@a-commit-message-is-a-document`, and the entities it names are defined by the
/// tree it commits — so the table is built from that tree's model and the documents judged
/// against it are these. `check_under` is the case where the two coincide.
pub(crate) fn judge(
    docs: &[crate::model::Document],
    entities: &Entities,
    anchors: &Anchors,
    inputs: &Inputs,
    free: &CitationFree,
) -> (Vec<Finding>, Counts) {
    judge_part(docs, entities, anchors, inputs, free, Part::All)
}

/// Which findings a judgement writes.
///
/// A commit message is judged against two trees, and the two families combine differently there,
/// per `design@check@message-references-resolve-in-either-tree`: a reference finding survives where
/// both trees refuse it, a lint finding where either tree holds what its span names.
/// `commands::history` asks for each family apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Part {
    All,
    /// The references, the links and the wrapped spans.
    References,
    /// The unanchored path. The three lints on a defined id
    /// written outside its reference form are not this part's: a judgement against two trees
    /// runs them once over both, through [`judge_ids`].
    Lints,
}

/// The same, writing only the findings of one part.
///
/// `free` is what `[walk.citation-free]` declares: a document a glob of it matches is judged at
/// that level, as `super::citation_free` says. A commit message is matched by no glob, so its
/// caller passes an empty table.
pub(crate) fn judge_part(
    docs: &[crate::model::Document],
    entities: &Entities,
    anchors: &Anchors,
    inputs: &Inputs,
    free: &CitationFree,
    part: Part,
) -> (Vec<Finding>, Counts) {
    let references = matches!(part, Part::All | Part::References);
    let lints = part != Part::References;
    let id_lints = part == Part::All;
    let tables = if id_lints {
        vec![IdTable::new(entities, anchors)]
    } else {
        Vec::new()
    };
    let mut out: Vec<Finding> = Vec::new();
    let mut counts = Counts {
        entities: entities.len(),
        ..Counts::default()
    };
    for doc in docs {
        let nav = is_navigation(&doc.rel);
        let goals_of = goals_home_owner(&doc.rel, anchors);
        // The file's level is asked twice per observation, both times through
        // `citation_free`: whether it refuses a span, before the span is resolved; and, once the
        // observation is judged, which repair each of its findings names.
        let level = free.level(&doc.rel);
        for l in &doc.observations {
            let before = out.len();
            match &l.what {
                Observation::Span(span) if references => {
                    let candidate = table::candidate(span, anchors);
                    // A span the file's level refuses is not resolved: its repair is to rewrite
                    // it, and at the level `all` no span is resolved.
                    if let Some(found) = citation_free::span_finding(
                        level, &candidate, &doc.rel, l.line, span, anchors,
                    ) {
                        counts.references += 1;
                        out.push(found);
                        continue;
                    }
                    match candidate {
                        Candidate::Reference { kind, anchor, id } => {
                            counts.references += 1;
                            let citation = goals_of.and_then(|owner| {
                                goals_home_citation(
                                    &doc.rel,
                                    l.line,
                                    span,
                                    owner,
                                    Some((&kind, anchor)),
                                )
                            });
                            let refused_here = citation.is_some();
                            out.extend(citation);
                            if goals_of.is_some() && (kind.is_path() || kind.is_planned()) {
                                // Refused by the citation check above, whatever it names: its own
                                // repairs would send the writer to another form refused here.
                            } else if let Err(cause) = resolve::reference(
                                &kind,
                                anchor,
                                id,
                                &doc.rel,
                                anchors,
                                entities,
                                &inputs.tree(),
                            ) {
                                out.push(reported_in(
                                    &cause,
                                    &doc.rel,
                                    l.line,
                                    span,
                                    goals_of.is_some(),
                                    refused_here,
                                ));
                            }
                        }
                        Candidate::Harness { kind, owner, id } => {
                            counts.references += 1;
                            if let Some(home_owner) = goals_of {
                                out.extend(goals_home_citation(
                                    &doc.rel, l.line, span, home_owner, None,
                                ));
                            }
                            if let Err(cause) = resolve::harness(&kind, owner, id, entities) {
                                // A harness reference is refused in a goals home whatever it names.
                                let in_home = goals_of.is_some();
                                out.push(reported_in(
                                    &cause, &doc.rel, l.line, span, in_home, in_home,
                                ));
                            }
                        }
                        Candidate::Malformed { why, repair } => out.push(at(
                            ReferencesFinding::Malformed {
                                span: span.clone(),
                                why,
                                repair,
                                goals_home: goals_of.is_some() && !names_a_goal_form(span, anchors),
                                level: Default::default(),
                            },
                            &doc.rel,
                            l.line,
                        )),
                        Candidate::AnchorInKindPosition { head } => out.push(at(
                            ReferencesFinding::AnchorInKindPosition {
                                span: span.clone(),
                                head: head.to_string(),
                                kinds: anchors.kinds_listed(),
                                goals_home: goals_of.is_some(),
                                level: Default::default(),
                            },
                            &doc.rel,
                            l.line,
                        )),
                        Candidate::LegacyInstruction(_) | Candidate::NotOne => {}
                    }
                }
                Observation::UnanchoredPath(span) if lints => {
                    if !names_this_tree(span, &doc.rel, anchors, inputs) {
                        continue;
                    }
                    // In a plan document a path that does not exist yet is usually one the
                    // plan's work will create, so the repair names the form for it there.
                    // A path that exists is cited as one, so the planned form is offered only
                    // when nothing at the span's file exists, read as `names_this_tree` reads it.
                    let file = span
                        .split_once([':', '#'])
                        .map_or(span.as_str(), |(f, _)| f);
                    let exists = anchors
                        .all()
                        .iter()
                        .map(|a| a.path.as_path())
                        .chain(doc.rel.parent())
                        .filter_map(|base| followed(base, file))
                        .any(|t| inputs.present.contains(&t));
                    let planned = !exists && in_plans_directory(&doc.rel, anchors);
                    out.push(at(
                        ReferencesFinding::UnanchoredPath {
                            span: span.clone(),
                            planned,
                            goals_home: goals_of.is_some(),
                            level: Default::default(),
                        },
                        &doc.rel,
                        l.line,
                    ));
                }
                Observation::BareName(_)
                | Observation::PlainWord(_)
                | Observation::UnquotedReference { .. }
                    if id_lints =>
                {
                    out.extend(id_lint(&doc.rel, l.line, &l.what, &tables));
                }
                Observation::WrappedSpan(span) if references => out.push(at(
                    ReferencesFinding::WrappedSpan {
                        span: span.clone(),
                        level: Default::default(),
                    },
                    &doc.rel,
                    l.line,
                )),
                // Markdown documents only: in Rust prose a markdown link is rustdoc's
                // mechanism, resolved by rustdoc against the crate namespace, and this
                // check reading those as index rows would report every intra-doc link.
                Observation::Link(target)
                    if references && doc.is_markdown() && !anchors.handbook_source(&doc.rel) =>
                {
                    let in_home = goals_of.is_some();
                    link(
                        &mut out,
                        &mut counts,
                        doc,
                        l.line,
                        target,
                        nav,
                        in_home,
                        anchors,
                        inputs,
                    );
                }
                _ => {}
            }
            citation_free::repairs_at(level, &l.what, anchors, &mut out[before..]);
        }
    }
    (out, counts)
}

#[cfg(test)]
mod tests;
