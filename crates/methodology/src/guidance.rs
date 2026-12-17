//! Select only the responsibilities relevant to the requested role.
use crate::{Cursor, Delivery, DeliveryBudget, Document, Project};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// Stable activity targets of version one.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Activity {
    /// Ground a piece of work against the project's record.
    Ground,
}

/// Whose decisions the answer must support.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Role {
    /// The interactive session.
    Main,
    /// Independently review candidate selection.
    SeedReviewer,
    /// Judge one partition.
    Searcher,
}

/// Why the search was requested.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Purpose {
    /// Design grounding.
    Design,
    /// A slice or spec audit.
    Audit,
    /// Intake of retrospective findings.
    Intake,
}

/// Relevant observations supplied by the caller.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Condition {
    /// A dependency changed since the search began.
    InputChanged,
    /// Mechanical checks rejected a report.
    ReportRejected,
    /// A decision remains open.
    DecisionPending,
}

/// Typed inputs for selection. The caller derives observations from Work.
#[derive(Clone, Debug, Serialize)]
pub struct GuidanceRequest {
    /// Activity to guide.
    pub activity: Activity,
    /// Intended reader.
    pub role: Role,
    /// Occasion for this search.
    pub purpose: Purpose,
    /// Version of the inputs examined.
    pub revision: String,
    /// Observed conditions, independent of any ordered phase.
    pub observed: BTreeSet<Condition>,
    /// Additional topics to retrieve, within the same role.
    pub topics: BTreeSet<String>,
    /// Transport limits do not change the underlying answer.
    #[serde(skip)]
    pub budget: DeliveryBudget,
}

/// Why a unit was included or omitted.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Reason {
    /// Always applies in this role.
    Required,
    /// Requested even if automatic selection would miss it.
    Explicit,
    /// Matched an observed condition.
    Observed(Condition),
    /// Targets another audience.
    OtherRole,
    /// No trigger applied.
    Inactive,
}

/// Inspectable provenance. Exclusions carry no instruction text.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Selection {
    /// Topic available for explicit retrieval.
    pub topic: String,
    /// Built-in source or project declaration.
    pub source: String,
    /// Expanded project fragments.
    pub fragments: BTreeSet<String>,
    /// Selection or exclusion rationale.
    pub reason: Reason,
    /// One-based unit in the answer, absent for exclusions.
    pub unit: Option<usize>,
}

/// Complete answer and explanation before rendering for a transport.
pub struct Guidance {
    /// Artifact for persistence and range retrieval.
    pub document: Document,
    /// Selection and exclusion reasons in evaluation order.
    pub selections: Vec<Selection>,
    budget: DeliveryBudget,
}

impl Guidance {
    /// Render a page within the original request's budget.
    ///
    /// # Errors
    ///
    /// A stale range or a budget too small for progress.
    pub fn page(&self, cursor: Option<&Cursor>) -> Result<Delivery, String> {
        self.document.page(cursor, self.budget)
    }
}

struct Rule<'a> {
    topic: String,
    source: String,
    role: Role,
    when: &'a [Condition],
    text: &'a str,
    fragments: BTreeSet<String>,
}

impl GuidanceRequest {
    /// Assemble common and project requirements exactly once in stable order.
    ///
    /// # Errors
    ///
    /// An input revision is absent or a topic is unknown for this role.
    pub fn assemble(&self, project: &Project) -> Result<Guidance, String> {
        if self.revision.trim().is_empty() {
            return Err("missing guidance revision".into());
        }
        let mut missing = self.topics.clone();
        let mut units = Vec::new();
        let mut selections = Vec::new();
        let mut apply = |rule: Rule<'_>| {
            let reason = if rule.role != self.role {
                Reason::OtherRole
            } else if missing.remove(&rule.topic) {
                Reason::Explicit
            } else if rule.when.is_empty() {
                Reason::Required
            } else if let Some(&fact) = rule.when.iter().find(|f| self.observed.contains(f)) {
                Reason::Observed(fact)
            } else {
                Reason::Inactive
            };
            let unit = if matches!(reason, Reason::OtherRole | Reason::Inactive) {
                None
            } else {
                units.push(format!("{}\n{}", rule.source, rule.text));
                Some(units.len())
            };
            selections.push(Selection {
                topic: rule.topic,
                source: rule.source,
                reason,
                unit,
                fragments: rule.fragments,
            });
        };
        for (role, topic, when, text) in ground::builtin(self.purpose) {
            apply(Rule {
                role,
                topic: topic.into(),
                source: format!("Grounding / {topic}"),
                when,
                text,
                fragments: BTreeSet::new(),
            });
        }
        for item in &project.additions {
            if item.activity == self.activity {
                apply(Rule {
                    role: item.role,
                    topic: format!("project/{}", item.id),
                    source: format!("Project / {}", item.id),
                    when: &item.when,
                    text: &item.text,
                    fragments: item.fragments.clone(),
                });
            }
        }
        if !missing.is_empty() {
            return Err(format!("unavailable topics for this role: {missing:?}"));
        }
        let inputs = serde_json::to_vec(&(self, &project.revision)).map_err(|e| e.to_string())?;
        let document = Document {
            revision: crate::delivery::digest(&inputs),
            summary: format!(
                "Grounding for {:?} ({:?}). Read every unit. Call the CLI directly without pipes or redirection. Recover gaps through inspect before acting.",
                self.role, self.purpose
            ),
            units,
        };
        Ok(Guidance {
            document,
            selections,
            budget: self.budget,
        })
    }
}

type Builtin = (Role, &'static str, &'static [Condition], &'static str);

mod ground;
