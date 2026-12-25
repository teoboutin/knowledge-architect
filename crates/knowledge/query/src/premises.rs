//! The known limits of the premises that an explanation declares. See
//! `design@query@limits-of-direct-premises`. The selection returns values, so that tests can
//! compare them apart from the wording.

use crate::model::table::{
    spelled, DeclarationKind, DesignSubject, DesignTag, DirectReliance, Entities, EntryKey,
    Explanations, GroundingAnnotation,
};
use crate::subjects::Row;
use std::collections::BTreeMap;

/// One declared reliance, with what limits its target. `source` is the principle or assumption that
/// declares it, or else the subject.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PremiseUse {
    pub source: EntryKey,
    pub target: EntryKey,
    pub limits: Limits,
}

/// What a reader of the argument may need to know about the premise.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Limits {
    /// A finding, with the titles of the headings that mark conditions on its use.
    Finding {
        title: String,
        conditions: Vec<String>,
    },
    /// A design with headings that mark an implementation gap, at least one.
    Gaps {
        title: String,
        headings: Vec<String>,
    },
    /// Nothing defines the premise, so its limits are unknown. The first three phases of the check
    /// pass over this.
    Unavailable,
}

/// The premises a subject declares, those of the principles and assumptions inside it included.
pub(crate) fn of_subject(
    entities: &Entities,
    anchor: &str,
    register: &str,
    row: &Row<'_>,
) -> Vec<PremiseUse> {
    let Some(last) = row.last else { return vec![] };
    select(entities, anchor, register, |claim| {
        claim.site.file == row.site.file && (row.site.line..=last).contains(&claim.site.line)
    })
}

/// The premises a principle or an assumption declares itself, without those of its subject.
pub(crate) fn of_declaration(
    entities: &Entities,
    component: &str,
    kind: &str,
    id: &str,
) -> Vec<PremiseUse> {
    select(entities, component, "design", |claim| {
        claim.source.0.name() == kind && claim.source.2 == id
    })
}

fn select(
    entities: &Entities,
    anchor: &str,
    register: &str,
    selected: impl Fn(&DirectReliance) -> bool,
) -> Vec<PremiseUse> {
    let Some(inspection) = entities.subjects(anchor, register) else {
        return vec![];
    };
    inspection
        .dependencies
        .items
        .iter()
        .filter(|claim| selected(claim))
        .filter_map(|claim| {
            Some(PremiseUse {
                source: claim.source.clone(),
                target: claim.target.clone(),
                limits: limits(entities, &claim.target)?,
            })
        })
        .collect()
}

/// `None` if the premise marks no limit. An author can forget the mark, so this does not show that
/// everything is built. A register the project declares can mark only warnings, and a warning stays
/// with the premise.
fn limits(entities: &Entities, target: &EntryKey) -> Option<Limits> {
    let (kind, anchor, id) = target;
    // The outer `None` means that the premise could not be read, and the inner one that it was read
    // and marks no limit.
    let read: Option<Option<Limits>> = if DeclarationKind::named(kind.name()).is_some() {
        entities.declaration(target).map(|(host, heading)| {
            // Another section of the subject can concern a different part of the solution.
            gaps(&heading.title, host, |line| heading.contains(line))
        })
    } else {
        let register = entities
            .subjects(anchor, kind.name())
            .and_then(|i| i.register.as_ref().ok());
        match register {
            Some(Explanations::Design(r)) => r
                .subjects()
                .into_iter()
                .find(|(_, s)| s.id == *id)
                .map(|(_, s)| gaps(&s.title, s, |_| true)),
            Some(Explanations::Grounding(r)) => r
                .subjects()
                .into_iter()
                .find(|(_, s)| s.id == *id)
                .map(|(_, s)| {
                    Some(Limits::Finding {
                        title: s.title.clone(),
                        conditions: s
                            .headings
                            .iter()
                            .filter(|h| h.annotation == GroundingAnnotation::Applicability)
                            .map(|h| h.title.clone())
                            .collect(),
                    })
                }),
            Some(Explanations::Custom(r)) => r
                .subjects()
                .iter()
                .any(|(_, s)| s.id == *id)
                .then_some(None),
            None => None,
        }
    };
    read.unwrap_or(Some(Limits::Unavailable))
}

fn gaps(title: &str, host: &DesignSubject, within: impl Fn(u32) -> bool) -> Option<Limits> {
    let headings: Vec<_> = host
        .tagged(DesignTag::ImplementationGap)
        .filter(|h| within(h.site.line))
        .map(|h| h.title.clone())
        .collect();
    (!headings.is_empty()).then(|| Limits::Gaps {
        title: title.into(),
        headings,
    })
}

/// Append each premise once, with every entry in `uses` that relies on it.
pub(crate) fn append<'a>(text: &mut String, uses: impl Iterator<Item = &'a PremiseUse>) {
    let mut findings = BTreeMap::new();
    let mut designs = BTreeMap::new();
    let mut unavailable = BTreeMap::new();
    for usage in uses {
        // A missing target says nothing about what has been built, so it is not listed as a gap.
        let groups = match usage.limits {
            Limits::Finding { .. } => &mut findings,
            Limits::Gaps { .. } => &mut designs,
            Limits::Unavailable => &mut unavailable,
        };
        groups
            .entry(&usage.target)
            .or_insert_with(|| (&usage.limits, Vec::new()))
            .1
            .push(format!("`{}`", cited(&usage.source)));
    }
    section(text, "Direct grounding premises", findings);
    section(text, "Implementation gaps in direct premises", designs);
    section(text, "Direct premises that could not be read", unavailable);
}

fn section(text: &mut String, heading: &str, groups: BTreeMap<&EntryKey, (&Limits, Vec<String>)>) {
    if groups.is_empty() {
        return;
    }
    text.truncate(text.trim_end().len());
    text.push_str(&format!("\n\n{heading}\n"));
    for (target, (limits, sources)) in groups {
        let (title, label, headings) = match limits {
            Limits::Finding { title, conditions } => {
                (title.as_str(), "Applicability", &conditions[..])
            }
            Limits::Gaps { title, headings } => {
                (title.as_str(), "Implementation gap", &headings[..])
            }
            Limits::Unavailable => (
                "Unavailable. Check the citation and the target register.",
                "",
                &[][..],
            ),
        };
        text.push_str(&format!(
            "\n- {title} — `{}`\n  Used by {}\n",
            cited(target),
            sources.join(", ")
        ));
        for heading in headings {
            text.push_str(&format!("  - {label} — {heading}\n"));
        }
    }
}

fn cited((kind, anchor, id): &EntryKey) -> String {
    spelled(kind.name(), anchor, id)
}

#[cfg(test)]
mod tests;
