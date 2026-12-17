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
//! **A `rejected` entry that no design entry and no principle cites is reported**, per
//! `design@check@orphan-rejected-entry`: the one finding of this family raised over the entities
//! rather than over a span, and over a tree only, since a commit message holds no design entry.
//!
//! **The definition-site findings are not this family's.** Misplaced, malformed and duplicate
//! definitions are found while the table is built, and `model`'s `foundation` reports them: where a
//! definition may sit is a question about a register's shape.

pub(crate) mod finding;

use crate::model::declared::{GOAL_REGISTER, PRINCIPLE_REGISTER, REJECTED_REGISTER};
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

/// Every `rejected` entry that no design entry and no principle cites, one finding at its
/// definition site.
///
/// Raised here, over a tree, and not in [`judge_part`], which `commits` also runs over each
/// commit message: a message holds no design entry, so the question is only the tree's. A
/// citation counts only inside a design entry's or a principle's section, per
/// `table::cited_within`, so a reference from a goal, an issue, a tripwire or another `rejected`
/// entry leaves the entry reported, per `design@check@orphan-rejected-entry`. A principle counts as
/// a design entry does, since it stands on its argument like a head and its rejected rivals are
/// cited from it.
fn orphans(model: &Model, entities: &Entities, anchors: &Anchors) -> Vec<Finding> {
    let rejected = Kind::new(REJECTED_REGISTER);
    let mut cited = table::cited_within(model, anchors, entities, &Kind::new("design"), &rejected);
    cited.extend(table::cited_within(
        model,
        anchors,
        entities,
        &Kind::new(PRINCIPLE_REGISTER),
        &rejected,
    ));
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
                        Candidate::NotOne => {}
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
                Observation::Link(target) if references && doc.is_markdown() => {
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

/// The anchor whose goals home holds `rel`, or `None` where `rel` is in no goals home: the
/// home's single file, or any file under its directory shape, the `README.md` head included.
fn goals_home_owner<'a>(rel: &Path, anchors: &'a Anchors) -> Option<&'a table::Anchor> {
    let owner = anchors.owning(rel);
    let home = anchors.home(owner, &Kind::new(GOAL_REGISTER))?;
    (rel == home.file || rel.starts_with(&home.dir)).then_some(owner)
}

/// The finding on a reference written in the goals home that is not a goal or a register's home
/// of the root, per `design@check@goals-home-cites-only-goals-and-root-homes`.
///
/// `target` is the reference's kind and the anchor it names, and `None` for a harness reference,
/// which names no anchor and is refused whatever it names. The project's root alone carries the
/// register `goal`, so the home's owner is the root, and a goal's reference, which names no anchor,
/// is read at it. A reference that resolves to nothing is reported apart, as its repair, so this
/// judges the anchor as written, except a `path` or a `planned` reference, which `judge_part` does
/// not resolve in a goals home and which gets this finding alone.
fn goals_home_citation(
    rel: &Path,
    line: u32,
    span: &str,
    owner: &table::Anchor,
    target: Option<(&Kind, &str)>,
) -> Option<Finding> {
    if let Some((kind, anchor)) = target {
        if admitted_in_goals_home(owner, kind.name(), anchor) {
            return None;
        }
    }
    Some(at(
        ReferencesFinding::GoalsHomeCitation {
            span: span.to_string(),
            owner: owner.name.clone(),
            level: Default::default(),
        },
        rel,
        line,
    ))
}

/// Whether a reference of `kind` naming `anchor` may stand in the goals home `owner` keeps, the
/// root's: a goal, which every goal is of the root, or a register's home of the root.
fn admitted_in_goals_home(owner: &table::Anchor, kind: &str, anchor: &str) -> bool {
    kind == GOAL_REGISTER || (kind == table::REGISTER_KIND && anchor == owner.name)
}

/// The finding at a site for a reference the resolver refuses, as [`reported`] writes it, except
/// in a goals home, where its repair is `GOALS_HOME_REPAIR` unless that would lose a repair the
/// citation check admits there, per `design@check@goals-home-cites-only-goals-and-root-homes`.
///
/// `refused_here` is whether the citation check refuses the reference itself: any repair that
/// keeps the reference then keeps a citation that check refuses. On an admitted one, a goal or a
/// register's home of the root, the causes [`names_an_admitted_form`] answers keep their repair.
/// Every other cause an admitted reference can meet names a form the goals home refuses: a plan
/// document for an item register, an entry for a register its entries carry, or another anchor
/// for a register the root does not carry.
fn reported_in(
    cause: &resolve::Cause,
    rel: &Path,
    line: u32,
    span: &str,
    in_goals_home: bool,
    refused_here: bool,
) -> Finding {
    let goals_home = in_goals_home && (refused_here || !names_an_admitted_form(cause));
    unresolved(cause, rel, line, span, goals_home)
}

/// Whether the repair of `cause`, met by a reference the goals home admits, names that reference
/// or no form at all, so the goals home admits what it asks for: an undefined goal, defined in the
/// goals home; a register name the project does not know, repaired by naming one it does; a
/// reference that resolves once its line suffix or fragment is dropped, whose form keeps the
/// written kind and anchor; and a suffixed reference whose form without the suffix meets one of
/// the first two, whose repair adds the suffix's removal.
fn names_an_admitted_form(cause: &resolve::Cause) -> bool {
    match cause {
        resolve::Cause::Undefined { .. }
        | resolve::Cause::NoRegister { .. }
        | resolve::Cause::Located { .. } => true,
        resolve::Cause::Suffixed(inner) => names_an_admitted_form(inner),
        _ => false,
    }
}

/// Whether a malformed span's own repair names a form the goals home admits: the span's kind is
/// `goal`, or it is a `register` span naming a register the project's root alone carries after an
/// anchor. These are the two shapes `table::candidate` repairs with a form the goals home admits,
/// `goal@<id>` and `register@<register>`; every other malformed span is repaired with a form that
/// names an anchor, a harness kind or an entry of another register, all refused in a goals home.
///
/// The first branch names `goal` alone, not every root register: a malformed `principle` span is
/// repaired with `principle@<id>`, a principle, which a goals home refuses, per
/// `design@check@goals-home-cites-only-goals-and-root-homes`. The second keeps every root
/// register, since the home of each is a register's home of the root, which the goals home admits.
fn names_a_goal_form(span: &str, anchors: &Anchors) -> bool {
    let Some((head, rest)) = span.split_once('@') else {
        return false;
    };
    let root_register = |name: &str| anchors.registers().is_root_register(name);
    head == GOAL_REGISTER
        || (head == table::REGISTER_KIND
            && rest
                .split_once('@')
                .is_some_and(|(_, id)| root_register(id)))
}

/// The path `path` names read from the directory `base`, a `.` passed over and a `..` climbing
/// from it, a leading `/` read from the root; `None` where a `..` climbs past the root.
fn followed(base: &Path, path: &str) -> Option<std::path::PathBuf> {
    let mut at = if path.starts_with('/') {
        std::path::PathBuf::new()
    } else {
        base.to_path_buf()
    };
    for segment in path.split('/').filter(|s| !s.is_empty()) {
        match segment {
            "." => {}
            ".." => {
                if !at.pop() {
                    return None;
                }
            }
            name => at.push(name),
        }
    }
    Some(at)
}

/// One tree's entity table and anchors, with its ids indexed, as the lints on ids read them.
pub(crate) struct IdTable<'a> {
    entities: &'a Entities,
    anchors: &'a Anchors,
    ids: std::collections::HashMap<&'a str, Vec<(&'a Kind, &'a str)>>,
}

impl<'a> IdTable<'a> {
    pub(crate) fn new(entities: &'a Entities, anchors: &'a Anchors) -> Self {
        Self {
            entities,
            anchors,
            ids: entities.by_id(),
        }
    }
}

/// The lints on ids over documents judged against several trees at once: a commit message against
/// its commit's tree and its first parent's, per
/// `design@check@message-references-resolve-in-either-tree`. An id the two trees define under
/// different kinds or anchors gets one finding listing every candidate, as in one tree.
pub(crate) fn judge_ids(docs: &[crate::model::Document], tables: &[IdTable]) -> Vec<Finding> {
    let mut out = Vec::new();
    for doc in docs {
        for l in &doc.observations {
            out.extend(id_lint(&doc.rel, l.line, &l.what, tables));
        }
    }
    out
}

/// The finding of a lint on ids on one observation, or `None`.
///
/// The three lints are exact against the tables, so a name that no longer exists, or that
/// another project defines, is silent: each reports a pointer written without its reference form,
/// and a word that names nothing here is no pointer. An id several entries define lists every one
/// and chooses none, so the checker supplies no meaning the writer did not write.
fn id_lint(rel: &Path, line: u32, what: &Observation, tables: &[IdTable]) -> Option<Finding> {
    // In a goals home only the forms the citation check admits there are offered, and where none
    // is, the finding names the citation check's repair, per
    // `design@check@goals-home-cites-only-goals-and-root-homes`.
    // A commit message, the one document judged against two tables, is in no goals home, so the
    // first table's anchors decide for every document that can be.
    let goals_home = tables
        .first()
        .and_then(|t| goals_home_owner(rel, t.anchors).map(|o| (o, t.anchors)));
    let in_goals_home = |id: &str, how: IdForm| {
        let pairs = defined_pairs(id, tables, rel);
        let Some((owner, _)) = goals_home else {
            return id_finding(rel, line, id, &render_forms(id, pairs), how);
        };
        let defined = !pairs.is_empty();
        let admitted: Vec<(String, String)> = pairs
            .into_iter()
            .filter(|(kind, anchor)| admitted_in_goals_home(owner, kind, anchor))
            .collect();
        if admitted.is_empty() && defined {
            return Some(at(
                ReferencesFinding::UncitableId {
                    id: id.to_string(),
                    level: Default::default(),
                },
                rel,
                line,
            ));
        }
        id_finding(rel, line, id, &render_forms(id, admitted), how)
    };
    match what {
        Observation::BareName(id) => in_goals_home(id, IdForm::Bare),
        Observation::PlainWord(id) => in_goals_home(id, IdForm::Plain),
        // Beside a backticked reference to an issue entry, a token is the pointer no checked form
        // expresses, which `design@agent-skills@plain-text-exceptions` lets a writer put in
        // plain text beside the issue that records the gap.
        Observation::UnquotedReference {
            token,
            beside_issue: false,
        } if tables.iter().any(|t| written_reference(token, t.anchors)) => {
            // In a goals home, backticks only turn a form the citation check refuses into its
            // finding, so the lint names that check's repair instead.
            let refused =
                goals_home.is_some_and(|(owner, anchors)| match table::candidate(token, anchors) {
                    Candidate::Reference { kind, anchor, .. } => {
                        !admitted_in_goals_home(owner, kind.name(), anchor)
                    }
                    _ => true,
                });
            Some(at(
                ReferencesFinding::UnquotedReference {
                    token: token.clone(),
                    goals_home: refused,
                    level: Default::default(),
                },
                rel,
                line,
            ))
        }
        _ => None,
    }
}

/// Each form `id` is written as, rendered as `spelled` renders it, sorted and with no repeat.
fn render_forms(id: &str, pairs: Vec<(String, String)>) -> Vec<String> {
    let mut forms: Vec<String> = pairs
        .into_iter()
        .map(|(kind, anchor)| crate::model::table::spelled(&kind, &anchor, id))
        .collect();
    forms.sort();
    forms.dedup();
    forms
}

/// The kind and the anchor of each entity that defines `id` and that a reference from `rel` would
/// resolve to: an item of a plan only from inside that plan, as its reference resolves, per
/// `design@model@plan-item-scope`.
fn defined_pairs(id: &str, tables: &[IdTable], rel: &Path) -> Vec<(String, String)> {
    tables
        .iter()
        .flat_map(|t| {
            t.ids
                .get(id)
                .into_iter()
                .flatten()
                .filter(move |(kind, anchor)| {
                    kind.is_harness()
                        || t.entities
                            .resolve_from(t.anchors, kind, anchor, id, Some(rel))
                            == table::Resolution::Resolved
                })
        })
        .map(|(kind, anchor)| (kind.name().to_string(), anchor.to_string()))
        .collect()
}

/// The finding on an id written outside its reference form, or `None` where no entity this
/// document may cite has that id.
fn id_finding(rel: &Path, line: u32, id: &str, forms: &[String], how: IdForm) -> Option<Finding> {
    if forms.is_empty() {
        return None;
    }
    Some(at(
        ReferencesFinding::IdOutsideForm {
            id: id.to_string(),
            how,
            forms: forms.to_vec(),
            level: Default::default(),
        },
        rel,
        line,
    ))
}

/// Whether a token outside backticks is a reference: a kind, and the segments that kind takes,
/// each in its grammar, so an address whose head is a kind, as `<kind>@example.test`, is none.
fn written_reference(token: &str, anchors: &Anchors) -> bool {
    let anchor_ok = |a: &str| a == "*" || table::is_anchor_name(a);
    match table::candidate(token, anchors) {
        Candidate::Reference { kind, anchor, id } => {
            anchor_ok(anchor)
                && (kind.takes_a_path()
                    || if kind.is_register() {
                        table::is_entity_id(id)
                    } else {
                        table::is_entry_id(id)
                    })
        }
        Candidate::Harness { owner, id, .. } => {
            (owner.is_empty() || table::is_entry_id(owner)) && table::is_entry_id(id)
        }
        _ => false,
    }
}

/// Whether an unanchored path-shaped span names a file or a directory of this tree.
///
/// Only its first segment is asked: a pointer whose first segment is here and whose rest is
/// not is a dangling pointer, which the anchored form would report, so it is a finding.
///
/// **The places it is read from are the root, every anchor that is a directory, and the
/// document's own directory**: a path written in a component's README is often relative to that
/// component, and one written beside a file relative to it. **A plan document's directory, a
/// spec's or a milestone's, and every directory under it, is no place**: a plan anchor carries no
/// `path` kind, so the finding would name a form the resolver refuses, and the names of its
/// layout, `search/discussion-1.txt` or `harvested/`, are written in every text that describes the
/// layout; a `README.md` reaches the files beside it by a relative link, which the link check
/// judges. A `.` segment is passed over and a `..` climbs from the place; one that climbs
/// past the root names nothing from there. A leading slash is read from the root alone. The
/// suffix, a line number or a fragment, is no part of the path.
///
/// **The listing alone answers, and the ignore rules are not asked.** A pointer into an ignored
/// directory is silent: asking git would cost one spelling per span and place, would make every
/// root name a pointer under a whitelist `.gitignore`, and fails outright on a spelling through
/// a symlink.
fn names_this_tree(span: &str, rel: &Path, anchors: &Anchors, inputs: &Inputs) -> bool {
    let path = span.split([':', '#']).next().unwrap_or(span);
    let segments: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
    let mut bases: Vec<&Path> = vec![Path::new("")];
    if !path.starts_with('/') {
        bases.extend(
            anchors
                .all()
                .iter()
                .map(|a| a.path.as_path())
                .filter(|p| inputs.directories.contains(*p)),
        );
        bases.push(rel.parent().unwrap_or(Path::new("")));
    }
    let plans: Vec<&Path> = anchors
        .all()
        .iter()
        .filter(|a| a.is_plan())
        .map(|a| a.path.as_path())
        .collect();
    bases.retain(|base| !plans.iter().any(|plan| base.starts_with(plan)));
    bases.into_iter().any(|base| {
        let mut at = base.to_path_buf();
        for segment in &segments {
            match *segment {
                "." => {}
                ".." => {
                    if !at.pop() {
                        return false;
                    }
                }
                name => {
                    at.push(name);
                    return inputs.present.contains(&at);
                }
            }
        }
        false
    })
}

#[allow(clippy::too_many_arguments)]
fn link(
    out: &mut Vec<Finding>,
    counts: &mut Counts,
    doc: &crate::model::Document,
    line: u32,
    target: &str,
    nav: bool,
    in_goals_home: bool,
    anchors: &Anchors,
    inputs: &Inputs,
) {
    // A bare fragment stays on the page; on a file target a fragment rides along and is
    // dropped before resolution. A scheme leaves the project and is not this check's to
    // resolve; an absolute path is NOT passed over — it reaches `refused` below, under the
    // same leading-slash arm an anchored path meets.
    if target.starts_with('#') {
        return;
    }
    let file_part = target.split('#').next().unwrap_or(target);
    if resolve::has_scheme(file_part) {
        return;
    }
    counts.links += 1;
    if !nav {
        out.push(at(
            ReferencesFinding::LinkOutsideNavigation {
                target: target.to_string(),
                goals_home: in_goals_home,
                level: Default::default(),
            },
            &doc.rel,
            line,
        ));
        return;
    }
    let dir = doc.rel.parent().unwrap_or(Path::new(""));
    if let Some(why) = refused(file_part) {
        // A link reaches a target under its file's directory alone, per
        // `primer@where-knowledge-goes`, so the repair depends on where the refused spelling
        // lands: under that directory, the same target written plain; anywhere else, or past the
        // root, no link can name it.
        let beside = followed(dir, file_part)
            .and_then(|t| t.strip_prefix(dir).ok().map(Path::to_path_buf))
            .filter(|t| !t.as_os_str().is_empty());
        // A target ending in `.` or `..` names a directory as surely as one ending in `/`, and
        // the plain spelling keeps that claim, or it is the finding a directory claimed as a file
        // raises.
        let names_a_directory =
            file_part.ends_with('/') || matches!(file_part.rsplit('/').next(), Some("." | ".."));
        let repair = match beside {
            Some(plain) => LinkRepair::Beside {
                plain,
                directory: names_a_directory,
            },
            None if in_goals_home => LinkRepair::GoalsHome,
            None => LinkRepair::Outside,
        };
        out.push(at(
            ReferencesFinding::LinkRefused {
                target: target.to_string(),
                why,
                repair,
                level: Default::default(),
            },
            &doc.rel,
            line,
        ));
        return;
    }
    let resolved = dir.join(file_part.trim_end_matches('/'));
    // A harvested slice is cited from inside its milestone's directory only, by a link as by a
    // reference: from anywhere else the link is refused as the reference is, its repair naming
    // the milestone, which resolves from anywhere. So is any other target into `harvested/`, and
    // `harvested/` itself, which name no slice. A directory is placed by the head it holds, its
    // `README.md`: a slice's directory has three components under milestones/, as a file directly
    // under `harvested/` has, and only its head places it in its slice.
    let as_directory = file_part.ends_with('/') || inputs.directories.contains(&resolved);
    let placed = if as_directory {
        resolved.join("README.md")
    } else {
        resolved.clone()
    };
    let harvested = crate::model::listing::Frozen::of(&placed).filter(|f| {
        anchors
            .by_name(&f.milestone)
            .is_some_and(|a| a.is_milestone())
            && !doc.rel.starts_with(&f.milestone_dir)
    });
    if let Some(frozen) = harvested {
        let cause = resolve::Cause::Harvested {
            form: format!(
                "milestone@{}@{}",
                anchors
                    .all()
                    .iter()
                    .find(|a| a.constructed == Some(table::Constructed::Plans))
                    .map_or("plans", |a| a.name.as_str()),
                frozen.milestone
            ),
            milestone: frozen.milestone,
            id: frozen.slice,
        };
        out.push(reported(&cause, &doc.rel, line, target));
        return;
    }
    if let Err(cause) = assert_target(&resolved, file_part.ends_with('/'), &inputs.tree()) {
        out.push(reported(&cause, &doc.rel, line, target));
    }
}

#[cfg(test)]
mod tests;
