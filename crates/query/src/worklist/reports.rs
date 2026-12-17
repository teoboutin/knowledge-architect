//! Judge independent replies against the original assignment. Keep every
//! verdict before projecting into subject files or generated lines.
use super::format::{parse_agents, parse_searched, parse_work, snapshot_entries, REPORT_FILE};
use super::judge::{self, List, Verdict, CLOSING_SECTIONS_FILE};
use std::collections::{BTreeMap, BTreeSet};

/// Immutable assignments from the three worklist control files.
pub struct SearchSnapshot(List);

/// A report's checked fields even when no subject file contains the line.
/// The caller still judges its merits and whether it imposes a demand.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CheckedVerdict {
    /// Assigned partition.
    pub agent: String,
    /// Entry graded in that partition.
    pub reference: String,
    /// Register-specific judgement.
    pub verdict: String,
    /// Subject identifiers, absent for a dash.
    pub against: Option<Vec<String>>,
    /// Requested action.
    pub action: String,
    /// Unsettled alternatives, empty if none.
    pub owner_question: String,
    /// Verified whole-word quotation.
    pub quote: String,
    /// Searcher's reasoning, even on a light verdict.
    pub reason: String,
    /// Whether this would be printed whole in an applicable subject file.
    pub act: bool,
}

/// Successful mechanical coverage. The complete rows outlive any summary.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CheckedSearch {
    /// Assignment order, independent of delivery order.
    pub verdicts: Vec<CheckedVerdict>,
    /// Same named outputs as the file-based verifier, including closing sections.
    pub files: Vec<(String, String)>,
}

impl SearchSnapshot {
    /// Parse the original agents, work and shown texts. Callers must bind
    /// these to the same frozen revision before collecting any replies.
    ///
    /// # Errors
    ///
    /// Invalid inputs, repeated identities or a mismatch between the
    /// assigned entries and the recorded selection.
    pub fn parse(assignments: &str, work: &str, shown: &str) -> Result<Self, String> {
        let parsed = parse_agents(assignments)?;
        let order = parsed.order;
        if order.iter().collect::<BTreeSet<_>>().len() != order.len() {
            return Err("duplicate assignment".into());
        }
        let work = parse_work(work)?;
        if order.is_empty() || work.subjects.is_empty() {
            return Err("incomplete search, no assignments or subjects".into());
        }
        let searched = parse_searched(shown)?;
        let selected = searched.selected.iter().collect::<BTreeSet<_>>();
        let assigned = order.iter().map(|(_, r)| r).collect::<BTreeSet<_>>();
        if assigned != selected || selected.len() != searched.selected.len() {
            return Err("assignments disagree with selected entries".into());
        }
        let seeds = searched.seeds.iter().collect::<BTreeSet<_>>();
        if !seeds.is_subset(&assigned)
            || parsed.by_agent.values().any(|rows| {
                rows.iter()
                    .any(|(r, entry)| entry.seed != seeds.contains(r))
            })
        {
            return Err("seed marks disagree with the recorded selection".into());
        }
        let mut snapshot = BTreeMap::new();
        for (reference, entry) in snapshot_entries(shown)? {
            if snapshot.insert(reference, entry).is_some() {
                return Err("duplicate snapshot entry".into());
            }
        }
        if assigned.iter().any(|r| !snapshot.contains_key(*r)) {
            return Err("missing assigned entry in snapshot".into());
        }
        Ok(Self(List {
            agents: parsed.by_agent,
            order,
            work,
            snapshot,
            searched,
        }))
    }

    /// The expected report keys, in assignment order.
    pub fn assignments(&self) -> &[(String, String)] {
        &self.0.order
    }

    /// Judge one reply without assuming the other workers have finished.
    ///
    /// # Errors
    ///
    /// Unknown agent, malformed line or ordinary report findings.
    pub fn check(&self, agent: &str, report: &str) -> Result<(), Vec<String>> {
        self.grade(agent, report).map(|_| ())
    }

    fn grade(&self, agent: &str, report: &str) -> Result<BTreeMap<String, Verdict>, Vec<String>> {
        let list = &self.0;
        let entries = list
            .agents
            .get(agent)
            .ok_or_else(|| vec![format!("unassigned worker {agent}")])?;
        let (findings, rows) = judge::judge_report(
            &format!("{agent}/{REPORT_FILE}"),
            agent,
            report,
            entries,
            &list.work.subjects,
            &list.snapshot,
        )
        .map_err(|at| {
            vec![format!(
                "{at}: malformed verdict, preserve the assigned report fields and order"
            )]
        })?;
        if findings.is_empty() {
            Ok(rows)
        } else {
            Err(findings)
        }
    }

    /// Validate exactly one report per partition against the complete
    /// selection before producing any outputs.
    ///
    /// # Errors
    ///
    /// Missing, duplicate, foreign or invalid replies. No partial success.
    pub fn verify(&self, reports: &[(&str, &str)]) -> Result<CheckedSearch, Vec<String>> {
        let list = &self.0;
        let mut given = BTreeMap::new();
        let mut closing = BTreeMap::new();
        for &(agent, report) in reports {
            if closing.contains_key(agent) {
                return Err(vec![format!("duplicate report from {agent}")]);
            }
            for (reference, fields) in self.grade(agent, report)? {
                given.insert((agent.to_owned(), reference), fields);
            }
            closing.insert(agent.to_owned(), judge::closing_text(report).to_owned());
        }
        let missing: Vec<_> = list
            .agents
            .keys()
            .filter(|a| !closing.contains_key(*a))
            .map(|a| format!("missing report from {a}"))
            .collect();
        if !missing.is_empty() {
            return Err(missing);
        }
        let mut files = judge::outputs(
            &list.order,
            &list.agents,
            &given,
            &list.snapshot,
            &list.work,
            &list.searched,
        )
        .files;
        let (sections, _) = judge::closing_sections(&list.order, &closing);
        files.push((CLOSING_SECTIONS_FILE.into(), sections));
        let mut verdicts = Vec::with_capacity(list.order.len());
        for key in &list.order {
            let row = given
                .remove(key)
                .ok_or_else(|| vec![format!("missing verdict for {key:?}")])?;
            verdicts.push(CheckedVerdict {
                agent: key.0.clone(),
                reference: key.1.clone(),
                act: row.verdict != "unrelated" && judge::is_act(&row),
                verdict: row.verdict,
                against: row.against,
                action: row.action,
                owner_question: row.owner_question,
                quote: row.quote,
                reason: row.reason,
            });
        }
        Ok(CheckedSearch { verdicts, files })
    }
}

#[cfg(test)]
mod tests;
