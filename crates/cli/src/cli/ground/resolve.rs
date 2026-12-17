//! Apply a sourced judgement to explicit concerns in one Work.
//! Respondent attribution never confers authority to answer a pending question.
use super::{find, render, view, Page};
use knowledge_architect_work::{Artifact, Disposition, Record, Resolution, Store, WorkId};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// Resolve, retire or reopen selected concerns together.
#[derive(clap::Args, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResolveArgs {
    /// Work id printed by orient.
    pub id: String,
    /// Zero-based index from inspect. Repeat for a shared judgement.
    #[arg(long = "concern", required = true)]
    pub concerns: Vec<usize>,
    /// How the judgement changes the selected concerns.
    #[arg(long, value_parser = ["resolved", "retired", "reopened"])]
    pub disposition: String,
    /// Explain why this disposition applies to each selected concern.
    #[arg(long)]
    pub reason: String,
    /// UTF-8 evidence file. Its contents will remain in the Work record.
    #[arg(long)]
    pub evidence: PathBuf,
    /// Session responsible for the judgement.
    #[arg(long)]
    pub respondent: String,
    /// Print the versioned workflow result as JSON.
    #[arg(long)]
    #[serde(skip)]
    pub json: bool,
}

impl ResolveArgs {
    fn disposition(&self) -> Result<Disposition, String> {
        match self.disposition.as_str() {
            "resolved" => Ok(Disposition::Resolved),
            "retired" => Ok(Disposition::Retired),
            "reopened" => Ok(Disposition::Reopened),
            _ => Err("expected resolved, retired or reopened".into()),
        }
    }

    pub(in crate::cli) fn validate(&self) -> Result<(), String> {
        if self.concerns.is_empty()
            || self.concerns.iter().collect::<BTreeSet<_>>().len() != self.concerns.len()
        {
            return Err("give one or more distinct concern indices".into());
        }
        if self.id.trim().is_empty()
            || self.reason.trim().is_empty()
            || self.respondent.trim().is_empty()
            || self.evidence.as_os_str().is_empty()
        {
            return Err("supply the Work id, reason, respondent and evidence file".into());
        }
        self.disposition().map(drop)
    }

    pub(in crate::cli) fn run(
        mut self,
        root: &Path,
        loaded: &mut Option<WorkId>,
    ) -> Result<Page, String> {
        self.validate()?;
        let existing = Store::existing(root)?.ok_or("no Work recorded")?;
        let work = find(&existing, &self.id)?;
        *loaded = Some(work.id().clone());
        let assessment = work.assessment()?;
        self.concerns.sort_unstable();
        let selected = self
            .concerns
            .iter()
            .map(|&index| {
                assessment
                    .obligations
                    .get(index)
                    .ok_or_else(|| format!("unknown concern index {index}"))
            })
            .collect::<Result<Vec<_>, _>>()?;
        if !self.evidence.is_file() {
            return Err("expected an evidence file".into());
        }
        let evidence = std::fs::read_to_string(&self.evidence)
            .map_err(|error| format!("cannot read UTF-8 evidence: {error}"))?;
        if evidence.trim().is_empty() {
            return Err("empty evidence for judgement".into());
        }
        let bytes = serde_json::to_vec(&serde_json::json!({
            "respondent": self.respondent,
            "evidence": evidence,
        }))
        .map_err(|e| e.to_string())?;
        let decision = Resolution {
            concerns: selected.iter().map(|item| item.id.clone()).collect(),
            disposition: self.disposition()?,
            reason: self.reason,
            source: Artifact::of(&bytes),
        };
        // A lost response can be replayed until any selected concern changes.
        // Never reapply a superseded decision after a later reopening.
        if selected
            .iter()
            .all(|item| item.history.last().copied() == Some(&decision))
        {
            existing.read(&decision.source)?;
            return render(view(&existing, &work, None, None)?, None)
                .map(|page| page.for_work(&work));
        }
        for item in selected {
            if item
                .history
                .iter()
                .any(|r| r.reason.trim() == decision.reason.trim())
            {
                return Err(
                    "conflicting or superseded judgement, inspect the concern history".into(),
                );
            }
            if item.open() == (decision.disposition == Disposition::Reopened) {
                return Err("disposition conflicts with concern state".into());
            }
        }
        drop(existing);
        let store = Store::open(root)?;
        store.put(&bytes)?;
        let updated = store.record(&work, Record::Decide(decision))?;
        render(view(&store, &updated, None, None)?, None).map(|page| page.for_work(&updated))
    }
}
