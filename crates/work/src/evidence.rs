//! Evidence and outstanding concerns are derived from attributed records.
//! Resolving a concern preserves the original claim and every disposition.
use crate::{Artifact, Attempt, Status, Work, WorkId};
use serde::{Deserialize, Serialize};

/// What a verifier established about an actual delivered report.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Verification {
    /// Dispatch that produced the report.
    pub attempt: Attempt,
    /// Exact delivered bytes.
    pub report: Artifact,
    /// Material supporting the verification.
    pub source: Artifact,
    /// What the verifier examined.
    pub coverage: String,
    /// Input versions in addition to the worker's request.
    pub dependencies: Vec<Artifact>,
    /// Concerns that still require disposition.
    pub findings: Vec<String>,
}

/// Identity is local to the Work. An ordinal is assigned only at commit.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ObligationId {
    work: WorkId,
    index: usize,
}

/// The change in responsibility, independent of how much work it required.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Disposition {
    /// The concern was addressed.
    Resolved,
    /// The concern no longer applies.
    Retired,
    /// A closed concern applies again.
    Reopened,
}

/// One sourced decision can address several distinct concerns.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Resolution {
    /// All affected identities. Applying only a subset is an error.
    pub concerns: Vec<ObligationId>,
    /// Intended change.
    pub disposition: Disposition,
    /// Reason for this change.
    pub reason: String,
    /// Evidence for this change.
    pub source: Artifact,
}

/// One durable addition to the record.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Record {
    /// A concern found outside the mechanical selection.
    Raise {
        /// Why the matter needs attention.
        reason: String,
        /// Material that established the concern.
        source: Artifact,
    },
    /// A verifier has examined the result and its coverage.
    Verify(Verification),
    /// The inputs a verification relied on have changed.
    Change {
        /// Superseded input, identified by its previous content.
        input: Artifact,
        /// What changed.
        reason: String,
        /// Source of the new information.
        source: Artifact,
    },
    /// Disposition of one or more existing concerns.
    Decide(Resolution),
}

impl Record {
    pub(crate) fn sources(&self) -> Vec<&Artifact> {
        match self {
            Self::Raise { source, .. } => vec![source],
            Self::Change { input, source, .. } => vec![input, source],
            Self::Verify(v) => std::iter::once(&v.report)
                .chain([&v.source])
                .chain(&v.dependencies)
                .collect(),
            Self::Decide(r) => vec![&r.source],
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub(crate) struct Entry {
    pub(crate) revision: i64,
    pub(crate) record: Record,
}

/// One verification and the first change that invalidated its coverage.
#[derive(Clone, Debug)]
pub struct Evidence<'a> {
    /// Original assessment, even after invalidation.
    pub verification: &'a Verification,
    /// The dispatch input is always a dependency.
    pub request: &'a Artifact,
    /// The change that requires a fresh check.
    pub invalidated_by: Option<&'a Record>,
}

/// An outstanding or closed concern, with the full decision history.
#[derive(Clone, Debug)]
pub struct Obligation<'a> {
    /// Stable identity for resolutions.
    pub id: ObligationId,
    /// Original concern or the affected coverage to recheck.
    pub reason: String,
    /// What led to this obligation.
    pub source: &'a Record,
    /// All dispositions in chronological order.
    pub history: Vec<&'a Resolution>,
}

impl Obligation<'_> {
    /// Whether a disposition is still needed.
    pub fn open(&self) -> bool {
        self.history
            .last()
            .is_none_or(|r| r.disposition == Disposition::Reopened)
    }
}

/// A view over the immutable records, rebuilt without filesystem access.
#[derive(Debug, Default)]
pub struct Assessment<'a> {
    /// Every verification, including superseded evidence.
    pub evidence: Vec<Evidence<'a>>,
    /// Every concern, including retired ones.
    pub obligations: Vec<Obligation<'a>>,
}

impl<'a> Assessment<'a> {
    fn raise(&mut self, work: &WorkId, reason: String, source: &'a Record) -> Result<(), String> {
        if reason.trim().is_empty() {
            return Err("empty obligation".into());
        }
        let id = ObligationId {
            work: work.clone(),
            index: self.obligations.len(),
        };
        self.obligations.push(Obligation {
            id,
            reason,
            source,
            history: vec![],
        });
        Ok(())
    }

    fn decide(&mut self, r: &'a Resolution) -> Result<(), String> {
        if r.concerns.is_empty() || r.reason.trim().is_empty() {
            return Err("missing concerns or decision reason".into());
        }
        for id in &r.concerns {
            let item = self
                .obligations
                .get_mut(id.index)
                .filter(|o| o.id == *id)
                .ok_or("unknown obligation")?;
            if item.open() == (r.disposition == Disposition::Reopened) {
                return Err("disposition conflicts with obligation state".into());
            }
            item.history.push(r);
        }
        Ok(())
    }

    fn change(
        &mut self,
        work: &WorkId,
        input: &Artifact,
        reason: &str,
        record: &'a Record,
    ) -> Result<(), String> {
        if reason.trim().is_empty() {
            return Err("missing reason for changed input".into());
        }
        let mut affected = Vec::new();
        for evidence in &mut self.evidence {
            let v = evidence.verification;
            if evidence.invalidated_by.is_none()
                && (evidence.request == input || v.dependencies.contains(input))
            {
                evidence.invalidated_by = Some(record);
                affected.push(format!("Recheck {}. {reason}", v.coverage));
            }
        }
        for concern in affected {
            self.raise(work, concern, record)?;
        }
        Ok(())
    }
}

impl Work {
    /// The original declarations behind the derived assessment.
    pub fn records(&self) -> impl Iterator<Item = (i64, &Record)> {
        self.records.iter().map(|e| (e.revision, &e.record))
    }

    /// Derive the outstanding obligations and evidence from the source records.
    /// Pending actions and questions remain directly visible on each operation.
    ///
    /// # Errors
    ///
    /// A record claims a missing result, a superseded input or a conflicting disposition.
    pub fn assessment(&self) -> Result<Assessment<'_>, String> {
        let mut assessment = Assessment::default();
        let mut previous = 0;
        let mut changes = Vec::new();
        for (revision, record) in self.records() {
            if revision <= previous || revision > self.revision {
                return Err("invalid record revision".into());
            }
            previous = revision;
            match record {
                Record::Raise { reason, .. } => {
                    assessment.raise(&self.id, reason.clone(), record)?
                }
                Record::Decide(r) => assessment.decide(r)?,
                Record::Change { input, reason, .. } => {
                    changes.push((revision, input));
                    assessment.change(&self.id, input, reason, record)?;
                }
                Record::Verify(v) => {
                    if v.coverage.trim().is_empty()
                        || v.attempt.revision >= revision
                        || assessment
                            .evidence
                            .iter()
                            .any(|e| e.verification.attempt == v.attempt)
                    {
                        return Err("missing coverage, premature or duplicate verification".into());
                    }
                    let op = self
                        .operations()
                        .iter()
                        .find(|op| op.id() == &v.attempt.operation)
                        .ok_or("unknown operation")?;
                    let (action, _, _) = op
                        .actions()
                        .nth(v.attempt.action)
                        .filter(|(_, ticket, status)| {
                            *ticket == Some(&v.attempt)
                                && matches!(status, Status::Reported(a) if *a == v.report)
                        })
                        .ok_or("verification requires the matching delivered report")?;
                    if changes.iter().any(|(at, input)| {
                        *at > op.reserved_at()
                            && (*input == &action.input || v.dependencies.contains(input))
                    }) {
                        return Err("input changed after reservation, repeat the check".into());
                    }
                    assessment.evidence.push(Evidence {
                        verification: v,
                        request: &action.input,
                        invalidated_by: None,
                    });
                    for finding in &v.findings {
                        assessment.raise(&self.id, finding.clone(), record)?;
                    }
                }
            }
        }
        Ok(assessment)
    }
}
