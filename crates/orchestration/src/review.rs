//! Independent verification of a committed change or an existing project.
pub mod audit;
pub mod snapshot;

mod report;
use audit::{AuditAxis, Stage};
use knowledge_architect_methodology::review::{Access, Basis, Round};
use knowledge_architect_work::Artifact;
use serde::{Deserialize, Serialize};
use snapshot::Snapshot;
use std::collections::{BTreeMap, BTreeSet};

/// Requested evidence and responsibilities. Never accept a caller's list
/// of completed axes as the criterion for coverage.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Subject {
    /// Review every commit and the net change.
    Review {
        /// Applicability with its grounds.
        basis: Basis,
        /// Original proposal and search material, restricted to informed readers.
        grounding: Vec<(String, String)>,
        /// External specification sources for independent case derivation.
        #[serde(default)]
        specifications: Vec<(String, String)>,
        /// Session labels and digests of the scratch-only excerpts.
        sessions: Vec<(String, Artifact)>,
        /// Optional before and after copies sent only to the instruction reviewer.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        local_instructions: Vec<(String, Artifact)>,
    },
    /// Compare a committed repair with earlier audit evidence.
    Application {
        /// Record or watch method.
        axis: AuditAxis,
        /// Substantive changes.
        changed: Vec<String>,
        /// Removed subjects, including watches.
        deleted: Vec<String>,
        /// Reports and rulings for this application.
        history: Vec<(String, String)>,
    },
    /// One pass over an existing inventory.
    Audit {
        /// Applicable method.
        axis: AuditAxis,
        /// Ordered references and locations.
        inventory: Vec<(String, String)>,
        /// Justified exclusions.
        exclusions: BTreeMap<String, String>,
        /// Digests of scratch materials selected for a workflow audit,
        /// including the shipped corpus and any local instructions.
        #[serde(default)]
        local: Vec<(String, Artifact)>,
        /// Earlier pass evidence and kept rulings.
        history: Vec<(String, String)>,
    },
}

/// Evidence frozen before any worker dispatch.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReviewScope {
    /// Exact committed surface.
    pub snapshot: Snapshot,
    /// Neutral task statement.
    pub task: String,
    /// Standard files to read in the pinned checkout.
    pub standards: Vec<String>,
    /// Disjoint review and audit requests.
    pub subject: Subject,
}

/// A paid assignment or an explicit stop for independent judgement.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Step {
    id: String,
    brief: String,
    access: Option<Access>,
    subjects: Vec<String>,
    requires: Vec<String>,
}

impl From<audit::AuditJob> for Step {
    fn from(job: audit::AuditJob) -> Self {
        Self {
            id: job.id,
            brief: job.brief,
            access: (job.stage != Stage::Main).then_some(Access::Change),
            subjects: job.subjects,
            requires: job.requires,
        }
    }
}

impl ReviewScope {
    fn plan(&self) -> Result<Vec<Step>, String> {
        if self.task.trim().is_empty()
            || self.standards.is_empty()
            || self
                .standards
                .iter()
                .any(|s| !self.snapshot.files.contains(s))
        {
            return Err("give the task and tracked standard paths at the reviewed commit".into());
        }
        let mut steps = Vec::new();
        match (&self.subject, &self.snapshot.range) {
            (
                Subject::Review {
                    basis,
                    grounding,
                    specifications,
                    sessions,
                    local_instructions,
                },
                Some(_),
            ) => {
                let axes = basis.axes(!sessions.is_empty())?;
                if axes.iter().any(|a| a.access == Access::Grounding)
                    && (grounding.is_empty() || grounding.iter().any(|(_, v)| v.trim().is_empty()))
                {
                    return Err("supply the specification, original work and applicable search evidence for informed reviewers".into());
                }
                if axes.iter().any(|a| a.access == Access::Specification)
                    && (specifications.is_empty()
                        || specifications.iter().any(|(_, v)| v.trim().is_empty()))
                {
                    return Err(
                        "supply the external standard in specifications, separate from discussion"
                            .into(),
                    );
                }
                if !local_instructions.is_empty()
                    && (local_instructions.len() != 2
                        || !axes.iter().any(|a| a.name == "agent-text"))
                {
                    return Err(
                        "local_instructions requires agent-text and both before and after copies"
                            .into(),
                    );
                }
                let names: Vec<_> = sessions.iter().map(|(s, _)| s.clone()).collect();
                if names.iter().any(|s| s.trim().is_empty())
                    || names.iter().collect::<BTreeSet<_>>().len() != names.len()
                {
                    return Err("identify each contributing session once".into());
                }
                let mut prior = Vec::new();
                for (round, label) in [
                    (Round::First, "assembly"),
                    (Round::Independent, "independent"),
                    (Round::Last, "closing"),
                ] {
                    let mut group = Vec::new();
                    for axis in axes.iter().filter(|a| a.round == round) {
                        let transcript = axis.access == Access::Transcript;
                        steps.push(Step {
                            id: axis.name.clone(),
                            brief: axis.brief.clone(),
                            access: Some(axis.access),
                            subjects: if transcript {
                                names.clone()
                            } else {
                                vec![axis.name.clone()]
                            },
                            requires: if transcript { prior.clone() } else { vec![] },
                        });
                        group.push(axis.name.clone());
                    }
                    if !group.is_empty() {
                        prior.extend(group.iter().cloned());
                        steps.push(Step{id:format!("judge-{label}"),brief:"Read every report and reproduce each claim. Account for outside notes, omissions and promised repairs. Resolve each concern with grounds. Escalate disputed authority or irreversible decisions to the owner. Confirm the scope is still current, or repeat the review after committing repairs.".into(),access:None,subjects:vec![],requires:group});
                    }
                }
            }
            (
                Subject::Audit {
                    axis,
                    inventory,
                    exclusions,
                    ..
                },
                None,
            ) => {
                let ids = inventory.iter().map(|(k, _)| k.clone()).collect::<Vec<_>>();
                if inventory.iter().any(|(_, s)| s.trim().is_empty()) {
                    return Err("missing audit location".into());
                }
                steps.extend(
                    audit::plan(*axis, &ids, exclusions)?
                        .into_iter()
                        .map(Step::from),
                );
            }
            (
                Subject::Application {
                    axis,
                    changed,
                    deleted,
                    history,
                },
                Some(_),
            ) => {
                if history.is_empty()
                    || history.iter().any(|(_, s)| s.trim().is_empty())
                    || (changed.is_empty() && deleted.is_empty())
                {
                    return Err("give the earlier audit, rulings and affected entries".into());
                }
                steps.extend(
                    audit::application(*axis, changed, deleted)?
                        .into_iter()
                        .map(Step::from),
                );
            }
            _ => return Err("change review requires a range and corpus audit excludes one".into()),
        }
        if let Subject::Audit { axis, .. } | Subject::Application { axis, .. } = &self.subject {
            let standard = axis.standard();
            for step in &mut steps {
                if step.access.is_some() {
                    step.brief.push_str("\n\n");
                    step.brief.push_str(&standard);
                }
            }
        }
        let mut seen = BTreeSet::new();
        for step in &steps {
            if step.requires.iter().any(|id| !seen.contains(id)) || !seen.insert(step.id.clone()) {
                return Err("incomplete or duplicate assignment graph".into());
            }
        }
        Ok(steps)
    }

    /// Return the number of planned worker calls and the units to preview.
    /// Only show role names for reviews. Never include the transcript
    /// identifiers, scratch contents, briefs or history in a preview.
    ///
    /// # Errors
    ///
    /// The same validation as dispatch rejects the proposed scope.
    pub fn preview(&self) -> Result<(usize, Vec<String>), String> {
        let steps = self.plan()?;
        let mut units = Vec::new();
        match &self.subject {
            Subject::Audit {
                inventory,
                exclusions,
                ..
            } => {
                units.push(format!(
                    "{} subjects, {} excluded",
                    inventory.len(),
                    exclusions.len()
                ));
                for (id, location) in inventory {
                    units.push(match exclusions.get(id) {
                        Some(reason) => {
                            format!("Excluded {id:?} at {location:?} because {reason:?}")
                        }
                        None => format!("Included {id:?} at {location:?}"),
                    });
                }
            }
            Subject::Application {
                changed, deleted, ..
            } => {
                units.push(format!("Changed {changed:?}"));
                units.push(format!("Deleted {deleted:?}"));
            }
            Subject::Review { .. } => {}
        }
        let mut calls = 0;
        for step in steps.into_iter().filter(|s| s.access.is_some()) {
            calls += 1;
            units.push(match &self.subject {
                Subject::Review { .. } => step.id,
                // Every workflow lens and verifier reads the same full corpus.
                Subject::Audit {
                    axis: AuditAxis::AgenticWorkflow,
                    ..
                } => {
                    format!("{} reads all included subjects", step.id)
                }
                _ => format!("{} subjects {:?}", step.id, step.subjects),
            });
        }
        Ok((calls, units))
    }

    /// The complete ordered set of paid worker roles, excluding main judgements.
    ///
    /// # Errors
    ///
    /// The surface does not support the requested method or lacks required evidence.
    pub fn assignments(&self) -> Result<Vec<String>, String> {
        Ok(self
            .plan()?
            .into_iter()
            .filter(|s| s.access.is_some())
            .map(|s| s.id)
            .collect())
    }
}

mod drive;
pub(crate) use drive::PASS;
pub use drive::{Pass, ReviewResult};

#[cfg(test)]
mod tests;
