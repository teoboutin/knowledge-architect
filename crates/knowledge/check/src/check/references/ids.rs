use super::*;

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
pub(super) fn id_lint(
    rel: &Path,
    line: u32,
    what: &Observation,
    tables: &[IdTable],
) -> Option<Finding> {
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
        // expresses, which `design@methodology@plain-text-exceptions` lets a writer put in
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
                // Short area and group names often occur as ordinary words.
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
