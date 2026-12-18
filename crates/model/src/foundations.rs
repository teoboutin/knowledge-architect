//! Typed readings of root entries. Syntax and source ranges belong to the record parser.

use crate::entity::{Anchors, Entities, Kind, Site};
use crate::manifest::{ASSUMPTION_REGISTER, GOAL_REGISTER, PRINCIPLE_REGISTER};
use crate::records::{
    labelled_lists, near_labels, records, section, LabelledList, Record, APPLIES_TO_LABEL,
    RETIRED_CONSTRAINS_LABEL,
};
use crate::Model;
use std::collections::BTreeSet;

/// The root registers with a project-wide interpretation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FoundationKind {
    /// An owner commitment applying throughout the project.
    Goal,
    /// Guidance with a declared scope.
    Principle,
    /// An operating premise with a declared scope.
    Assumption,
}

impl FoundationKind {
    /// The same inventory drives registration and spelling before loading a manifest.
    pub(crate) const ACTIVE: [Self; 3] = [Self::Goal, Self::Principle, Self::Assumption];

    /// Recognize a compiled-in root register independently of a project's declarations.
    pub fn registered(name: &str) -> Option<Self> {
        Self::ACTIVE.into_iter().find(|kind| kind.name() == name)
    }

    /// The reference kind.
    pub fn name(self) -> &'static str {
        match self {
            Self::Goal => GOAL_REGISTER,
            Self::Principle => PRINCIPLE_REGISTER,
            Self::Assumption => ASSUMPTION_REGISTER,
        }
    }

    /// The directory or Markdown file stem under the root documentation directory.
    pub(crate) fn directory(self) -> &'static str {
        match self {
            Self::Goal => "goals",
            Self::Principle => "principles",
            Self::Assumption => "assumptions",
        }
    }

    /// Heading level of each entry.
    pub(crate) fn level(self) -> u8 {
        match self {
            Self::Goal => 2,
            Self::Principle | Self::Assumption => 3,
        }
    }

    /// Whether each entry must declare the components to which it applies.
    pub fn requires_list(self) -> bool {
        self != Self::Goal
    }

    /// Read the first definition per identity, as in [records].
    pub fn entries(
        self,
        model: &Model,
        anchors: &Anchors,
        entities: &Entities,
    ) -> Vec<FoundationEntry> {
        records(model, anchors, entities, &Kind::new(self.name()))
            .into_iter()
            .map(|record| {
                let scope = if self.requires_list() {
                    Applicability::read(model, anchors, &record.site)
                } else {
                    Ok(Applicability {
                        names: None,
                        declaration: None,
                    })
                };
                FoundationEntry {
                    kind: self,
                    record,
                    scope,
                }
            })
            .collect()
    }
}

/// A root entry with its original text, identity and independent scope reading.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FoundationEntry {
    kind: FoundationKind,
    record: Record,
    scope: Result<Applicability, Vec<ScopeProblem>>,
}

impl FoundationEntry {
    /// Register of the definition.
    pub fn kind(&self) -> FoundationKind {
        self.kind
    }
    /// The original definition, including the project anchor and source file.
    pub fn record(&self) -> &Record {
        &self.record
    }
    /// Read the scope, preserving uncertainty for the caller.
    ///
    /// # Errors
    /// Returns every detected declaration problem in source order.
    pub fn applicability(&self) -> Result<&Applicability, &[ScopeProblem]> {
        self.scope.as_ref().map_err(Vec::as_slice)
    }
}

/// A universal or nonempty component scope, with the original declaration if explicit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Applicability {
    names: Option<BTreeSet<String>>,
    declaration: Option<LabelledList>,
}

/// A problem on a one-based line of the entry's file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScopeProblem {
    /// Line of the heading, label or offending bullet.
    pub line: u32,
    /// The failed constraint.
    pub reason: ScopeReason,
}

/// What prevented a reliable reading of an applicability declaration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScopeReason {
    /// No declaration in the entry.
    Missing,
    /// A near label failed the parser's exact spelling rule.
    NearLabel,
    /// A declaration using the former scope label.
    RetiredLabel,
    /// An additional declaration, with the first label's line.
    Repeated(u32),
    /// No items followed this label.
    Empty,
    /// A wildcard occurs in a list of multiple items.
    WildcardWithOthers,
    /// Original text of an invalid component item.
    InvalidComponent(String),
}

impl Applicability {
    /// True for implicit universal scope and a single explicit wildcard.
    pub fn is_universal(&self) -> bool {
        self.names.is_none()
    }
    /// Whether this scope covers the supplied component name.
    pub fn includes(&self, name: &str) -> bool {
        self.names.as_ref().is_none_or(|names| names.contains(name))
    }
    /// The source list, preserving duplicates and their locations. Absent for goals.
    pub fn declaration(&self) -> Option<&LabelledList> {
        self.declaration.as_ref()
    }

    /// Interpret one explicitly declared list against the project's components.
    ///
    /// # Errors
    /// Returns the empty label or each invalid item with its line.
    fn from_list(anchors: &Anchors, list: &LabelledList) -> Result<Self, Vec<ScopeProblem>> {
        let mut problems = vec![];
        if list.items.is_empty() {
            problems.push(ScopeProblem {
                line: list.line,
                reason: ScopeReason::Empty,
            });
        }
        let mut names = BTreeSet::new();
        for item in &list.items {
            let reason = match item.backticked() {
                Some("*") if list.items.len() == 1 => continue,
                Some("*") => ScopeReason::WildcardWithOthers,
                Some(name)
                    if anchors
                        .all()
                        .iter()
                        .any(|a| a.is_component && a.name == name) =>
                {
                    names.insert(name.to_owned());
                    continue;
                }
                _ => ScopeReason::InvalidComponent(item.text.clone()),
            };
            problems.push(ScopeProblem {
                line: item.line,
                reason,
            });
        }
        if !problems.is_empty() {
            return Err(problems);
        }
        Ok(Self {
            names: (!names.is_empty()).then_some(names),
            declaration: Some(list.clone()),
        })
    }

    /// Read the whole section at a principle or assumption definition.
    ///
    /// # Errors
    /// Reports missing, malformed and extra declarations, even beside a valid one.
    pub fn read(model: &Model, anchors: &Anchors, site: &Site) -> Result<Self, Vec<ScopeProblem>> {
        let lists = labelled_lists(model, site, APPLIES_TO_LABEL);
        let mut problems = vec![];
        let mut scope = None;
        if let Some(first) = lists.first() {
            for list in &lists {
                if list.line != first.line {
                    problems.push(ScopeProblem {
                        line: list.line,
                        reason: ScopeReason::Repeated(first.line),
                    });
                }
                match Self::from_list(anchors, list) {
                    Ok(value) => scope = Some(value),
                    Err(errors) => problems.extend(errors),
                }
            }
        } else {
            problems.push(ScopeProblem {
                line: site.line,
                reason: ScopeReason::Missing,
            });
        }
        if let Some(doc) = model.documents().iter().find(|d| d.rel == site.file) {
            let (start, end) = section(doc, site.line);
            for line in labelled_lists(model, site, RETIRED_CONSTRAINS_LABEL)
                .into_iter()
                .map(|list| list.line)
                .chain(near_labels(model, &site.file, RETIRED_CONSTRAINS_LABEL))
                .filter(|line| (start..=end).contains(line))
            {
                problems.push(ScopeProblem {
                    line,
                    reason: ScopeReason::RetiredLabel,
                });
            }
            for line in near_labels(model, &site.file, APPLIES_TO_LABEL) {
                if (start..=end).contains(&line) {
                    problems.push(ScopeProblem {
                        line,
                        reason: ScopeReason::NearLabel,
                    });
                }
            }
        }
        if problems.is_empty() {
            scope.ok_or(problems)
        } else {
            problems.sort_by_key(|p| p.line);
            Err(problems)
        }
    }
}

#[cfg(test)]
mod tests;
