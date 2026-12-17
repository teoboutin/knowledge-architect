//! Preserve an attributed concern without claiming a verification or a ruling.
use super::{find, git, render, view, Page};
use knowledge_architect_work::{Artifact, Context, Record, Store, WorkId};
use std::path::{Path, PathBuf};

/// Record an obligation discovered by the main session.
#[derive(clap::Args, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecordArgs {
    /// Existing Work id printed by orient.
    #[arg(required_unless_present = "start", conflicts_with = "start")]
    pub id: Option<String>,
    /// Start a new Work for this purpose with its first concern.
    #[arg(long, value_name = "PURPOSE")]
    pub start: Option<String>,
    /// What needs attention and why.
    #[arg(long)]
    pub reason: String,
    /// Session reporting the concern.
    #[arg(long)]
    pub respondent: String,
    /// UTF-8 evidence file. Its contents will remain in the Work record.
    #[arg(long)]
    pub evidence: PathBuf,
    /// Print the versioned workflow result as JSON.
    #[arg(long)]
    #[serde(skip)]
    pub json: bool,
}

impl RecordArgs {
    pub(in crate::cli) fn validate(&self) -> Result<(), String> {
        match (&self.id, &self.start) {
            (Some(value), None) | (None, Some(value)) if !value.trim().is_empty() => {}
            _ => return Err("give either a Work id or a purpose to start".into()),
        }
        if self.reason.trim().is_empty()
            || self.respondent.trim().is_empty()
            || self.evidence.as_os_str().is_empty()
        {
            return Err("supply the reason, respondent and evidence file".into());
        }
        Ok(())
    }

    pub(in crate::cli) fn run(
        self,
        root: &Path,
        loaded: &mut Option<WorkId>,
    ) -> Result<Page, String> {
        self.validate()?;
        let bytes = super::attributed(&self.evidence, &self.respondent)?;
        let source = Artifact::of(&bytes);
        let (store, work) = if let Some(id) = self.id {
            let existing = Store::existing(root)?.ok_or("no Work recorded")?;
            let work = find(&existing, &id)?;
            *loaded = Some(work.id().clone());
            // A retry can recover a lost response. Once a judgement has been
            // made, only an explicit reopening may revive this concern.
            for item in work.assessment()?.obligations {
                if item.reason.trim() != self.reason.trim() {
                    continue;
                }
                if item.history.is_empty()
                    && item.reason == self.reason
                    && matches!(item.source, Record::Raise { source: old, .. } if old == &source)
                {
                    existing.read(&source)?;
                    return render(view(&existing, &work, None, None)?, None)
                        .map(|page| page.for_work(&work));
                }
                return Err(
                    "conflicting or superseded concern, inspect its history and use resolve".into(),
                );
            }
            drop(existing);
            let store = Store::open(root)?;
            store.put(&bytes)?;
            (store, work)
        } else {
            let context = Context {
                checkout: root.display().to_string(),
                commit: git::commit_of(root, "HEAD").map_err(|e| e.to_string())?,
                session: None,
                reference: None,
            };
            let store = Store::open(root)?;
            store.put(&bytes)?;
            let work = store.create(self.start.ok_or("missing purpose")?, context)?;
            *loaded = Some(work.id().clone());
            (store, work)
        };
        let updated = store.record(
            &work,
            Record::Raise {
                reason: self.reason,
                source,
            },
        )?;
        render(view(&store, &updated, None, None)?, None).map(|page| page.for_work(&updated))
    }
}
