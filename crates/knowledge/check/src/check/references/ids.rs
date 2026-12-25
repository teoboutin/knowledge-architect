use super::*;

/// The entries and anchors of one tree, by id, for the lints on ids.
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

/// Run the lints on ids against several trees at once, for a commit message, per
/// `design@check@message-references-resolve-in-either-tree`. An id that the trees define
/// differently then gets one finding with every candidate.
pub(crate) fn judge_ids(docs: &[crate::model::Document], tables: &[IdTable]) -> Vec<Finding> {
    let mut out = Vec::new();
    for doc in docs {
        for l in &doc.observations {
            out.extend(id_lint(&doc.rel, l.line, &l.what, tables));
        }
    }
    out
}

/// The finding on one observation about an id, or `None`. It lists every entry the id can mean and
/// chooses none, because only the writer knows.
pub(super) fn id_lint(
    rel: &Path,
    line: u32,
    what: &Observation,
    tables: &[IdTable],
) -> Option<Finding> {
    // In a goals home, offer only the forms that may be cited there. If there is none, use the
    // goals home's repair. A commit message stands in no goals home, and nothing else is judged
    // against several tables, so the first one decides.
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
        // If the paragraph also cites an issue, this may be a pointer that no form can express, and
        // the issue records that. See `design@methodology@plain-text-exceptions`.
        Observation::UnquotedReference {
            token,
            beside_issue: false,
        } if tables.iter().any(|t| written_reference(token, t.anchors)) => {
            // In a goals home, backticks would only turn a refused reference into the next finding.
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

/// Write out the reference for each pair, sorted and without repeats.
fn render_forms(id: &str, pairs: Vec<(String, String)>) -> Vec<String> {
    let mut forms: Vec<String> = pairs
        .into_iter()
        .map(|(kind, anchor)| crate::model::table::spelled(&kind, &anchor, id))
        .collect();
    forms.sort();
    forms.dedup();
    forms
}

/// The kind and anchor of each entry with this id that `rel` may cite. A heading of a working
/// document can be cited only from a working document, per `design@model@plan-item-scope`.
fn defined_pairs(id: &str, tables: &[IdTable], rel: &Path) -> Vec<(String, String)> {
    tables
        .iter()
        .flat_map(|t| {
            t.ids
                .get(id)
                .into_iter()
                .flatten()
                // An area may be named with an ordinary word.
                .filter(move |(kind, _)| {
                    !kind.is_design_collection()
                        && t.anchors.registers().area_register(kind.name()).is_none()
                })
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

/// The finding on an id without its reference form, or `None` if `forms` is empty.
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

/// Whether a token outside backticks is a complete reference, each segment spelled as its kind
/// requires. An address such as `<kind>@example.test` is not.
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
