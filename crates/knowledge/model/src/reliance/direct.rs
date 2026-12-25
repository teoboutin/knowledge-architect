//! Read explicit dependencies at their point of use. Target resolution
//! comes later, once all components have contributed their definitions.

use super::{reference, RelianceProblem, RelianceReason};
use crate::entity::{Anchors, Site};
use crate::records::EntryKey;
use std::collections::BTreeSet;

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

impl DirectReliances {
    /// Read the declarations of one document, whose lines are all in `lines`. A premise named twice
    /// is noticed within that document alone. A source defined in a second one is reported as a
    /// duplicate definition instead.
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
        Some(key) if anchors.registers().permits_reliance_on(&key.0) => Ok(key),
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
