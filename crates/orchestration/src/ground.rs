//! One search, pinned to its assignments. Mechanical checks cover the
//! report and declared demands. Relevance still needs independent judgement.
use knowledge_architect_query::{CheckedSearch, PreparedSearch, SearchSnapshot};
use knowledge_architect_work::{
    Action, Artifact, Attempt, Effect, OperationId, Record, Status, Store, Verification, Work,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

/// A report as returned by the worker. Every report owes a final demand
/// section, even where nothing calls for a separate decision.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SearchReport {
    /// Existing worklist report grammar, including both closing sections.
    pub text: String,
    /// Entry reference and its demand. A single entry can impose several.
    pub demands: Vec<(String, String)>,
    assessed: BTreeSet<String>,
}

impl SearchReport {
    /// Parse the supplementary section independently of verdict weight.
    ///
    /// # Errors
    ///
    /// Missing boundary, malformed or duplicate demand, or no explicit
    /// indication that the worker considered demands.
    pub fn parse(raw: &str) -> Result<Self, String> {
        let content = raw
            .trim_end()
            .strip_suffix("\n## End demands")
            .ok_or("missing ## End demands marker")?;
        let mut lines = content.lines();
        let mut report = String::new();
        loop {
            match lines.next() {
                Some(line) if line.trim() == "## Demands" => break,
                Some(line) if line.trim() == "## End demands" => {
                    return Err("unexpected demand boundary".into())
                }
                Some(line) => {
                    report.push_str(line);
                    report.push('\n');
                }
                None => return Err("missing final ## Demands section".into()),
            }
        }
        let mut demands = Vec::new();
        let mut assessed = BTreeSet::new();
        let mut none = BTreeSet::new();
        for line in lines.map(str::trim).filter(|l| !l.is_empty()) {
            let (reference, reason) = line
                .strip_prefix("- ")
                .and_then(|s| s.split_once(" | "))
                .filter(|(k, r)| !k.trim().is_empty() && !r.trim().is_empty())
                .ok_or("expected - reference | demand or - reference | none")?;
            let first = assessed.insert(reference.to_owned());
            if reason.trim() == "none" {
                if !first {
                    return Err("conflicting demand assessment".into());
                }
                none.insert(reference);
                continue;
            }
            let pair = (reference.to_owned(), reason.trim().to_owned());
            if none.contains(reference) || demands.contains(&pair) {
                return Err("conflicting or duplicate demand".into());
            }
            demands.push(pair);
        }
        Ok(Self {
            text: report,
            demands,
            assessed,
        })
    }
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Frozen {
    version: u32,
    revision: String,
    assignments: String,
    work: String,
    shown: String,
    titles: String,
    evidence: Vec<(PathBuf, String)>,
    partitions: BTreeMap<String, (String, String)>,
    summary: Vec<String>,
}

/// A validated search frozen before dispatch. The same bytes back every
/// action. A worker receives only its own partition and relevant evidence.
pub struct SearchState {
    frozen: Frozen,
    snapshot: SearchSnapshot,
    agents: Vec<String>,
}

/// The complete mechanical result, without any implicit resolutions.
pub struct Grounded {
    /// All verdict rows, derived files and closing sections.
    pub checked: CheckedSearch,
    /// Obligations by assignment, including those absent from all subject files.
    pub findings: BTreeMap<String, Vec<String>>,
}

impl SearchState {
    /// Capture the exact control files, original work and partition inputs.
    ///
    /// # Errors
    ///
    /// An input is missing, duplicated or inconsistent with the selection.
    pub fn freeze(revision: String, prepared: PreparedSearch) -> Result<Self, String> {
        let mut files = BTreeMap::new();
        for (path, text) in prepared.files {
            if files.insert(path, text).is_some() {
                return Err("duplicate worklist file".into());
            }
        }
        let mut take = |key: &str| {
            files
                .remove(&PathBuf::from(key))
                .ok_or_else(|| format!("missing {key}"))
        };
        let assignments = take("agents.txt")?;
        let work = take("work.txt")?;
        let shown = take("shown.md")?;
        let mut partitions = BTreeMap::new();
        for n in 1..=prepared.agents {
            let agent = format!("agent-{n}");
            let entries = take(&format!("{agent}/entries.md"))?;
            let template = take(&format!("{agent}/report.md"))?;
            partitions.insert(agent, (entries, template));
        }
        if !files.is_empty() {
            return Err("unexpected worklist contents".into());
        }
        let mut evidence = Vec::<(PathBuf, String)>::new();
        for (path, text) in prepared.work {
            if let Some((_, prior)) = evidence.iter().find(|(seen, _)| seen == &path) {
                if *prior != text {
                    return Err(format!("work changed while reading {}", path.display()));
                }
            } else {
                evidence.push((path, text));
            }
        }
        Self::validate(Frozen {
            version: 1,
            revision,
            assignments,
            work,
            shown,
            titles: prepared.titles,
            evidence,
            partitions,
            summary: prepared.summary,
        })
    }

    fn validate(frozen: Frozen) -> Result<Self, String> {
        if frozen.version != 1
            || frozen.revision.trim().is_empty()
            || frozen.evidence.is_empty()
            || frozen.evidence.iter().any(|(_, t)| t.trim().is_empty())
        {
            return Err("unsupported search format or missing input evidence".into());
        }
        let snapshot = SearchSnapshot::parse(&frozen.assignments, &frozen.work, &frozen.shown)?;
        let mut seen = BTreeSet::new();
        let agents: Vec<_> = snapshot
            .assignments()
            .iter()
            .filter_map(|(name, _)| seen.insert(name).then_some(name.clone()))
            .collect();
        if agents.len() != frozen.partitions.len()
            || agents
                .iter()
                .any(|name| !frozen.partitions.contains_key(name))
        {
            return Err("partitions disagree with the assignments".into());
        }
        Ok(Self {
            frozen,
            snapshot,
            agents,
        })
    }

    /// Load a verified input after interruption.
    ///
    /// # Errors
    ///
    /// Invalid artifact or assignment set.
    pub fn load(store: &Store, input: &Artifact) -> Result<Self, String> {
        let frozen = serde_json::from_slice(&store.read(input)?).map_err(|e| e.to_string())?;
        Self::validate(frozen)
    }

    /// Keep the direct command's wording and the scope as it was at selection.
    pub(crate) fn scope_notices(&self) -> impl Iterator<Item = &String> {
        self.frozen
            .summary
            .iter()
            .filter(|line| line.starts_with(knowledge_architect_query::UNCERTAIN_PREFIX))
    }

    /// The order in which action indexes map to partitions.
    pub fn agents(&self) -> &[String] {
        &self.agents
    }

    /// Persist the full selection and reserve all worker intents together.
    ///
    /// # Errors
    ///
    /// Artifact publication or operation reservation failed.
    pub fn reserve(&self, store: &Store, work: &Work, id: OperationId) -> Result<Work, String> {
        let input = store.put(&self.bytes()?)?;
        let actions = vec![
            Action {
                effect: Effect::Read,
                input
            };
            self.agents.len()
        ];
        store.reserve(work, id, "ground/partitions/v1".into(), actions)
    }

    fn bytes(&self) -> Result<Vec<u8>, String> {
        serde_json::to_vec(&self.frozen).map_err(|e| e.to_string())
    }

    /// Check just one response for repair before gathering the final set.
    ///
    /// # Errors
    ///
    /// Invalid report, misattributed demand or incomplete assessment.
    pub fn check(&self, agent: &str, raw: &str) -> Result<SearchReport, Vec<String>> {
        let report = SearchReport::parse(raw).map_err(|e| vec![e])?;
        self.snapshot.check(agent, &report.text)?;
        let expected: BTreeSet<_> = self
            .snapshot
            .assignments()
            .iter()
            .filter(|(a, _)| a == agent)
            .map(|(_, r)| r.clone())
            .collect();
        if expected != report.assessed {
            return Err(vec![format!(
                "demand declarations for {agent}: missing {:?}, unexpected {:?}",
                expected.difference(&report.assessed).collect::<Vec<_>>(),
                report.assessed.difference(&expected).collect::<Vec<_>>()
            )]);
        }
        Ok(report)
    }

    /// Validate every response, retaining any demand independently of how
    /// much space a summary gives its originating verdict.
    ///
    /// # Errors
    ///
    /// A report is invalid, missing, foreign or duplicated.
    pub fn verify(&self, replies: &[(&str, &str)]) -> Result<Grounded, Vec<String>> {
        let mut findings = BTreeMap::new();
        let mut reports = Vec::new();
        for &(agent, raw) in replies {
            let report = self.check(agent, raw)?;
            let concerns: Vec<_> = report
                .demands
                .iter()
                .map(|(r, d)| format!("{r} — {d}"))
                .collect();
            findings.insert(agent.to_owned(), concerns);
            reports.push((agent, report.text));
        }
        let borrowed: Vec<_> = reports.iter().map(|(a, t)| (*a, t.as_str())).collect();
        let checked = self.snapshot.verify(&borrowed)?;
        for row in &checked.verdicts {
            let concerns = findings
                .get_mut(&row.agent)
                .ok_or_else(|| vec!["unassigned verdict".into()])?;
            if !row.owner_question.is_empty() {
                concerns.push(format!(
                    "{} — owner question — {}",
                    row.reference, row.owner_question
                ));
            }
            if row.act {
                concerns.push(format!(
                    "{} — {} — {}",
                    row.reference, row.action, row.reason
                ));
            }
        }
        Ok(Grounded { checked, findings })
    }

    /// Reconstruct and publish the checked results from the journal alone.
    /// On retry skip identical evidence already committed for each attempt.
    ///
    /// # Errors
    ///
    /// Incomplete or stale input, inconsistent evidence or a failed write.
    pub fn publish(
        &self,
        store: &Store,
        work: &Work,
        id: &OperationId,
    ) -> Result<(Work, Grounded), String> {
        if store.inspect(work.id())?.as_ref() != Some(work) {
            return Err("inspect current Work before publication".into());
        }
        let operation = work
            .operations()
            .iter()
            .find(|op| op.id() == id && !op.cancelled() && op.scope() == "ground/partitions/v1")
            .ok_or("expected an active partition operation")?;
        let (first, _, _) = operation.actions().next().ok_or("no partition actions")?;
        if store.read(&first.input)? != self.bytes()? {
            return Err("search input changed".into());
        }
        let mut delivered = Vec::new();
        for (action, ticket, status) in operation.actions() {
            if action.effect != Effect::Read || action.input != first.input {
                return Err("different search inputs".into());
            }
            let (Some(ticket), Status::Reported(report)) = (ticket, status) else {
                return Err("partition still incomplete".into());
            };
            let text = String::from_utf8(store.read(report)?).map_err(|e| e.to_string())?;
            delivered.push((ticket, report, text));
        }
        if delivered.len() != self.agents.len() {
            return Err("wrong number of partitions".into());
        }
        let replies: Vec<_> = delivered
            .iter()
            .zip(&self.agents)
            .map(|((_, _, text), agent)| (agent.as_str(), text.as_str()))
            .collect();
        let outcome = self.verify(&replies).map_err(|errors| errors.join("\n"))?;
        let files =
            store.put(&serde_json::to_vec(&outcome.checked.files).map_err(|e| e.to_string())?)?;
        let mut current = work.clone();
        for ((ticket, report, _), agent) in delivered.into_iter().zip(&self.agents) {
            let evidence = verification(ticket, report, &files, agent, &outcome);
            if let Some(prior) = current
                .assessment()?
                .evidence
                .into_iter()
                .find(|e| e.verification.attempt == *ticket)
            {
                if *prior.verification != evidence || prior.invalidated_by.is_some() {
                    return Err("conflicting or obsolete search evidence".into());
                }
                continue;
            }
            current = store.record(&current, Record::Verify(evidence))?;
        }
        Ok((current, outcome))
    }
}

fn verification(
    attempt: &Attempt,
    report: &Artifact,
    source: &Artifact,
    agent: &str,
    outcome: &Grounded,
) -> Verification {
    Verification {
        attempt: attempt.clone(),
        report: report.clone(),
        source: source.clone(),
        coverage: format!("worklist report checks for {agent}"),
        dependencies: Vec::new(),
        findings: outcome.findings[agent].clone(),
    }
}

mod drive;
#[cfg(test)]
pub(crate) mod tests;
pub use drive::{unavailable, Grounding, Progress, Selection};
