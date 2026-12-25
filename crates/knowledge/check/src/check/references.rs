//! Turn what the resolver says of each reference and link into findings, and report pointers that
//! are not written as references.
//!
//! `model::resolve` decides what a reference names, or why it names nothing. The lints look for
//! what it never sees.
//!
//! | Written | Design |
//! | --- | --- |
//! | A path without an anchor | `design@check@unanchored-path-first-segment-here` |
//! | A reference without backticks | `design@check@reference-shape-outside-span` |
//! | An entry's id alone in backticks | `design@check@backticked-bare-id` |
//! | An entry's id as a plain word | `design@check@plain-word-lint` |
//!
//! A name that this project does not know is ignored, since it may belong to another tool or
//! project. So is a slug with one hash sign, per `design@check@hash-slug-span-read-by-no-lint`.
//!
//! Misplaced, malformed and duplicate definitions are reported in phase 3, when `model` builds the
//! entity table.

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

use crate::model::declared::GOAL_REGISTER;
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
use crate::model::resolve::{self, assert_target, in_work_directory, is_navigation, refused};

/// The finding on a reference that the resolver refuses. It keeps `rel`, because some repairs are
/// legal in that document only.
fn reported(cause: &resolve::Cause, rel: &Path, line: u32, span: &str) -> Finding {
    unresolved(cause, rel, line, span, false)
}

/// The same, with the goals home's repair if `goals_home`.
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

fn at(kind: ReferencesFinding, rel: &Path, line: u32) -> Finding {
    Found::at(kind, rel, line).into()
}

/// What the check looked at, for the summary. `references` includes those at `elsewhere` and `*`.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Counts {
    pub entities: usize,
    pub references: usize,
    pub links: usize,
}

pub(crate) fn check(
    model: &Model,
    manifest: &Manifest,
    inputs: &Inputs,
    anchors: &Anchors,
    entities: &Entities,
) -> (Vec<Finding>, Counts) {
    let free = manifest.citation_free();
    let (mut out, counts) = check_entities(model, entities, inputs, anchors, free);
    out.extend(super::citation_free::installed(model, free, anchors));
    (out, counts)
}

/// `check`, with anchors and a citation-free table that the test states itself.
#[cfg(test)]
pub(crate) fn check_under(
    model: &Model,
    inputs: &Inputs,
    anchors: &Anchors,
    free: &CitationFree,
) -> (Vec<Finding>, Counts) {
    check_entities(
        model,
        &Entities::build(model, anchors),
        inputs,
        anchors,
        free,
    )
}

fn check_entities(
    model: &Model,
    entities: &Entities,
    inputs: &Inputs,
    anchors: &Anchors,
    free: &CitationFree,
) -> (Vec<Finding>, Counts) {
    judge(model.documents(), entities, anchors, inputs, free)
}

/// Judge these documents against a stated entity table. For a commit message the two differ, since
/// the tree of the commit defines the entries, per `design@check@a-commit-message-is-a-document`.
pub(crate) fn judge(
    docs: &[crate::model::Document],
    entities: &Entities,
    anchors: &Anchors,
    inputs: &Inputs,
    free: &CitationFree,
) -> (Vec<Finding>, Counts) {
    judge_part(docs, entities, anchors, inputs, free, Part::All)
}

/// Which findings to return. For a commit message, `commands::history` judges two trees and
/// combines the two parts in different ways, per
/// `design@check@message-references-resolve-in-either-tree`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Part {
    All,
    /// References, links and spans across a line break.
    References,
    /// Paths without an anchor. The lints on ids are missing here, because `commits` runs them once
    /// over both trees with [`judge_ids`].
    Lints,
}

/// The same, for one part of the findings.
///
/// Pass an empty `free` for a commit message. No glob of `[walk.citation-free]` may match it.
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
        let level = free.level(&doc.rel);
        for l in &doc.observations {
            let before = out.len();
            match &l.what {
                Observation::Span(span) if references => {
                    let candidate = table::candidate(span, anchors);
                    // Do not resolve a span that the level refuses. Its repair is to rewrite the
                    // sentence.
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
                                // The citation check refused it above, whatever it names. The
                                // resolver's repair would propose another form that a goals home
                                // refuses.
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
                        Candidate::UnknownKind { head } => out.push(at(
                            ReferencesFinding::UnknownKind {
                                span: span.clone(),
                                head: head.to_string(),
                                kinds: anchors.kinds_listed(),
                                goals_home: goals_of.is_some(),
                                level: Default::default(),
                            },
                            &doc.rel,
                            l.line,
                        )),
                        Candidate::NotOne => {}
                    }
                }
                Observation::UnanchoredPath(span) if lints => {
                    if !names_this_tree(span, &doc.rel, anchors, inputs) {
                        continue;
                    }
                    // In a working document, a path that does not exist is usually one that the
                    // work will create, so offer the planned form. Look for it from every anchor
                    // and from the document's own directory. `names_this_tree` leaves out the
                    // working documents.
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
                    let planned = !exists && in_work_directory(&doc.rel);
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
                // Only in Markdown. In a Rust comment a link is rustdoc's, and every link to an
                // item would be reported.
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
                // Any other observation ends here without a finding. A lint for a new one needs an
                // arm above.
                _ => {}
            }
            // Every finding has to pass here, or a citation-free file proposes a form that it
            // refuses. An arm that raises a finding must not `continue`, unless the finding carries
            // no `level`.
            citation_free::repairs_at(level, &l.what, anchors, &mut out[before..]);
        }
    }
    (out, counts)
}

#[cfg(test)]
mod tests;
