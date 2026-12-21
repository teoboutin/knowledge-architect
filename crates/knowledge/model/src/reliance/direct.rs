//! Read explicit dependencies at their point of use. Target resolution
//! comes later, once all components have contributed their definitions.

use super::{permitted, reference, RelianceProblem, RelianceReason};
use crate::design::{DesignRegister, DesignSubject};
use crate::entity::{Anchors, Kind, Site};
use crate::records::EntryKey;
use crate::Model;
use std::collections::{BTreeMap, BTreeSet};

/// One declared dependency, before resolving the target.
#[derive(Debug, PartialEq, Eq)]
pub struct DirectReliance {
    /// Subject or embedded declaration making the claim.
    pub source: EntryKey,
    /// Premise the author names.
    pub target: EntryKey,
    /// First line of the bullet.
    pub site: Site,
    /// Continuation text without the two-space indent.
    pub explanation: Option<String>,
}

/// Observations in reading order. An invalid item does not hide later ones.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct DirectReliances {
    /// Well-formed claims, pending target resolution.
    pub items: Vec<DirectReliance>,
    /// Malformed, repeated or self-directed claims.
    pub problems: Vec<RelianceProblem>,
}

/// Collect the claims of a design register using the same model and anchors
/// from which it was read. Only real Markdown list items can make a claim.
pub fn direct_reliances(
    model: &Model,
    anchors: &Anchors,
    register: &DesignRegister,
) -> DirectReliances {
    let docs: BTreeMap<_, _> = model.documents().iter().map(|d| (&d.rel, d)).collect();
    let mut result = DirectReliances::default();
    for area in &register.areas {
        let Some(doc) = docs.get(&area.site.file) else {
            continue;
        };
        let lines: Vec<_> = doc.text.lines().collect();
        let subjects: Vec<_> = area.subjects().collect();
        result.observe(doc, anchors, &lines, |line| {
            let owner = subjects.partition_point(|s| s.site.line <= line);
            subjects[..owner]
                .last()
                .and_then(|s| source_at(s, line, &register.component, anchors))
        });
    }
    result
}

impl DirectReliances {
    /// Each source has one definition in a single document. Other sites
    /// defining the same identity are a separate structural problem.
    pub(crate) fn observe(
        &mut self,
        doc: &crate::Document,
        anchors: &Anchors,
        lines: &[&str],
        source_at: impl Fn(u32) -> Option<EntryKey>,
    ) {
        let mut seen = BTreeSet::new();
        for &line in &doc.parsed.list_items {
            let text = lines[line as usize - 1];
            let Some(target) = read_target(text, anchors) else {
                continue;
            };
            let site = Site {
                file: doc.rel.clone(),
                line,
            };
            let source = source_at(line);
            let claim = target.and_then(|target| {
                let source = source.ok_or(RelianceReason::Elsewhere)?;
                if source == target {
                    return Err(RelianceReason::NamesItself);
                }
                if !seen.insert((source.clone(), target.clone())) {
                    return Err(RelianceReason::NamedTwice(target));
                }
                Ok((source, target))
            });
            match claim {
                Ok((source, target)) => self.items.push(DirectReliance {
                    source,
                    target,
                    site,
                    explanation: explanation(&lines[line as usize..]),
                }),
                Err(reason) => self.problems.push(RelianceProblem { site, reason }),
            }
        }
    }
}

fn source_at(
    subject: &DesignSubject,
    line: u32,
    component: &str,
    anchors: &Anchors,
) -> Option<EntryKey> {
    if let Some(declaration) = subject.declaration_at(line) {
        return Some((
            Kind::new(declaration.kind.name()),
            anchors.root_name().into(),
            declaration.id.clone(),
        ));
    }
    if line > subject.last {
        return None;
    }
    Some((Kind::new("design"), component.into(), subject.id.clone()?))
}

fn read_target(text: &str, anchors: &Anchors) -> Option<Result<EntryKey, RelianceReason>> {
    let text = text.trim_end();
    let item = text
        .trim_start()
        .strip_prefix(['-', '+', '*'])?
        .trim_start();
    if !item.starts_with("`relies-on`") && item.split_whitespace().next() != Some("relies-on") {
        return None;
    }
    let Some(span) = text
        .strip_prefix("- `relies-on` `")
        .and_then(|s| s.strip_suffix('`'))
        .filter(|s| !s.contains('`') && !s.contains(char::is_whitespace))
    else {
        return Some(Err(RelianceReason::NearLabel(text.into())));
    };
    Some(match reference(span, anchors) {
        Some(key) if permitted(&key.0) || key.0.name() == "grounding" => Ok(key),
        Some(_) => Err(RelianceReason::WrongKind(span.into())),
        None => Err(RelianceReason::NotAReference(span.into())),
    })
}

fn explanation(lines: &[&str]) -> Option<String> {
    let lines: Vec<_> = lines
        .iter()
        .take_while(|line| !line.trim().is_empty())
        .map_while(|line| line.strip_prefix("  "))
        .collect();
    (!lines.is_empty()).then(|| lines.join("\n"))
}
