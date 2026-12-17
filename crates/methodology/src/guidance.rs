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
    /// Orient the main session and decide where to take questions.
    Session,
    /// Adopt or update a project pin.
    Setup,
    /// Change instruction delivery and local additions.
    Configuration,
    /// Create or reconsider Component boundaries.
    Components,
    /// Discuss and classify proposed work.
    Design,
    /// Set or revise owner intent.
    Goals,
    /// Carry out work preserving function and contract.
    Bounded,
    /// Record decisions and reversals.
    Recording,
    /// Maintain issues and tripwires.
    Issues,
    /// Prepare a spec or milestone.
    Planning,
    /// Carry out a decided plan.
    Execution,
    /// Implement and verify code.
    Development,
    /// Reconcile independent change assessments.
    Review,
    /// Assess the existing project.
    Audit,
    /// Collect evidence of workflow use.
    Retrospective,
    /// Assess received evidence.
    Intake,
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
    pub purpose: Option<Purpose>,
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
        let title = if self.activity == Activity::Ground {
            let purpose = self.purpose.ok_or("grounding requires a purpose")?;
            for (role, topic, when, text) in ground::builtin(purpose) {
                apply(Rule {
                    role,
                    topic: topic.into(),
                    source: format!("Grounding / {topic}"),
                    when,
                    text,
                    fragments: BTreeSet::new(),
                });
            }
            format!("Grounding for {:?} ({purpose:?})", self.role)
        } else {
            if self.role != Role::Main || self.purpose.is_some() {
                return Err("only grounding has a search purpose or a search worker".into());
            }
            let text = self
                .activity
                .instructions()
                .ok_or("missing activity guidance")?;
            for section in text.trim().split("\n## ") {
                let (heading, body) = section
                    .trim_start_matches("## ")
                    .split_once('\n')
                    .ok_or("missing activity section")?;
                apply(Rule {
                    role: Role::Main,
                    topic: heading.into(),
                    source: format!("{:?} / {heading}", self.activity),
                    when: &[],
                    text: body.trim(),
                    fragments: BTreeSet::new(),
                });
            }
            format!("{:?} for Main", self.activity)
        };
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
                "{title}. Read every unit. Call the CLI directly without pipes or redirection. Recover missing pages before acting."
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

impl Activity {
    /// Identifiers accepted by direct main-session guidance queries.
    pub const MAIN: &'static [Self] = &[
        Self::Session,
        Self::Setup,
        Self::Configuration,
        Self::Components,
        Self::Design,
        Self::Goals,
        Self::Bounded,
        Self::Recording,
        Self::Issues,
        Self::Planning,
        Self::Execution,
        Self::Development,
        Self::Review,
        Self::Audit,
        Self::Retrospective,
        Self::Intake,
    ];

    fn instructions(self) -> Option<&'static str> {
        Some(match self {
            Self::Ground => return None,
            Self::Session => include_str!("guidance/session.txt"),
            Self::Setup => include_str!("guidance/setup.txt"),
            Self::Configuration => include_str!("guidance/configuration.txt"),
            Self::Components => include_str!("guidance/components.txt"),
            Self::Design => include_str!("guidance/design.txt"),
            Self::Goals => include_str!("guidance/goals.txt"),
            Self::Bounded => include_str!("guidance/bounded.txt"),
            Self::Recording => include_str!("guidance/recording.txt"),
            Self::Issues => include_str!("guidance/issues.txt"),
            Self::Planning => include_str!("guidance/planning.txt"),
            Self::Execution => include_str!("guidance/execution.txt"),
            Self::Development => include_str!("guidance/development.txt"),
            Self::Review => include_str!("guidance/review.txt"),
            Self::Audit => include_str!("guidance/audit.txt"),
            Self::Retrospective => include_str!("guidance/retrospective.txt"),
            Self::Intake => include_str!("guidance/intake.txt"),
        })
    }
}

impl Project {
    /// Expanded project contributions in delivery order, including conditional
    /// rules whose trigger has not occurred in the auditing session.
    pub fn audit_additions(&self) -> String {
        self.additions
            .iter()
            .map(|rule| {
                format!(
                    "Project / {} ({:?}, {:?}, triggers {:?})\n{}",
                    rule.id, rule.activity, rule.role, rule.when, rule.text
                )
            })
            .collect::<Vec<_>>()
            .join("\n\n")
    }
}

/// Shipped instructions indexed by delivery occasion. Select the same
/// sources as assembly without treating an inactive rule as absent from
/// the workflow. Project contributions are a separate audit subject.
///
/// # Errors
///
/// An activity in the public list lacks its source.
pub fn audit_guidance() -> Result<Vec<(String, String)>, String> {
    let mut result = Vec::new();
    for &activity in Activity::MAIN {
        let text = activity.instructions().ok_or("missing activity guidance")?;
        result.push((format!("bundle:guidance:{activity:?}"), text.into()));
    }
    for purpose in [Purpose::Design, Purpose::Audit, Purpose::Intake] {
        let text = ground::builtin(purpose)
            .into_iter()
            .map(|(role, topic, when, body)| {
                format!("Grounding / {topic} ({role:?}, triggers {when:?})\n{body}")
            })
            .collect::<Vec<_>>()
            .join("\n\n");
        result.push((format!("bundle:ground:{purpose:?}"), text));
    }
    Ok(result)
}
