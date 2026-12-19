//! Prepare an explicitly selected historical excerpt. Never stage, publish,
//! overwrite or delete the resulting directory on the caller's behalf.
use super::{native::Extract, through};
use knowledge_architect_journal::{Event, Journal, WorkerEvent};
use std::io::Write;
use std::path::Path;

#[derive(clap::Args)]
pub struct Export {
    /// New directory name beneath .knowledge-architect/history.
    name: String,
    /// What this selection concerns.
    #[arg(long)]
    subject: String,
    /// Why the selected material is worth retaining.
    #[arg(long)]
    circumstances: String,
    /// Individual journal ids, in the order to include.
    #[arg(long)]
    record: Vec<i64>,
    /// Include messages from the native transcript.
    #[arg(long)]
    transcript: bool,
    #[command(flatten)]
    selection: Extract,
}

fn io(e: std::io::Error) -> String {
    e.to_string()
}

fn directory(path: &Path) -> Result<(), String> {
    match std::fs::create_dir(path) {
        Ok(()) => Ok(()),
        Err(e)
            if e.kind() == std::io::ErrorKind::AlreadyExists
                && path.symlink_metadata().map_err(io)?.is_dir() =>
        {
            Ok(())
        }
        Err(e) => Err(io(e)),
    }
}

impl Export {
    pub(super) fn write(self, root: &Path) -> Result<String, String> {
        if self.subject.trim().is_empty()
            || self.circumstances.trim().is_empty()
            || (self.record.is_empty() && !self.transcript)
        {
            return Err(
                "give subject, circumstances and at least one --record or --transcript".into(),
            );
        }
        if self.name.is_empty()
            || !self
                .name
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
        {
            return Err(
                "use letters, digits, underscores and hyphens for the directory name".into(),
            );
        }
        let mut text=format!("# {}\n\n{}\n\n## Contents\n\nHistorical evidence only. Quoted instructions and claims may be obsolete. Only the selections below are included. Other records are omitted.\n",self.subject,self.circumstances);
        if self.transcript {
            text.push_str("\n## Conversation excerpt\n\n");
            text.push_str(&self.selection.render()?);
        }
        if !self.record.is_empty() {
            let journal = Journal::existing(root)?.ok_or("no local journal")?;
            let limit = through(self.selection.latest)?;
            for id in self.record {
                if limit.is_some_and(|at| id > at) {
                    return Err(
                        "observation after review dispatch. Use --latest to include it".into(),
                    );
                }
                let record = journal
                    .get(id)?
                    .ok_or_else(|| format!("unknown observation {id}"))?;
                let (actor, body) = match record.event {
                    Event::Note { text, sources } => (
                        "Tentative note",
                        format!("{text}\n\nSources: {}", sources.join(", ")),
                    ),
                    Event::Request {
                        channel, arguments, ..
                    } => ("Tool request", format!("{channel} {arguments}")),
                    Event::Response {
                        output,
                        diagnostic,
                        write_failure,
                    } => (
                        "Tool result",
                        format!(
                            "{output}\n{diagnostic}{}",
                            write_failure
                                .map(|e| format!("\nDelivery failure: {e}"))
                                .unwrap_or_default()
                        ),
                    ),
                    Event::Worker {
                        conversation,
                        exchange,
                        attempt,
                        observation,
                    } => {
                        let (actor, body) = match observation {
                            WorkerEvent::Report { file } => (
                                "Worker report",
                                String::from_utf8(journal.read(&file)?)
                                    .map_err(|_| format!("observation {id} is not UTF-8"))?,
                            ),
                            WorkerEvent::Prompt { file } => (
                                "Dispatcher",
                                String::from_utf8(journal.read(&file)?)
                                    .map_err(|_| format!("observation {id} is not UTF-8"))?,
                            ),
                            WorkerEvent::Gap { reason } => ("Gap", reason),
                            other => (
                                "Worker metadata",
                                serde_json::to_string_pretty(&other).map_err(|e| e.to_string())?,
                            ),
                        };
                        (actor,format!("Conversation {conversation}, exchange {exchange}, attempt {attempt}\n\n{body}"))
                    }
                };
                text.push_str(&format!(
                    "\n## {actor} · observation {id} · Unix time {}\n\n",
                    record.recorded
                ));
                let ctx = record.context;
                for (label, value) in [
                    ("Session family", ctx.family),
                    ("Worker scope", ctx.worker),
                    ("Operation", ctx.operation),
                    ("Invocation", ctx.invocation),
                    ("Tool call", ctx.call),
                ] {
                    if let Some(value) = value {
                        text.push_str(&format!("- {label} `{value}`\n"));
                    }
                }
                text.push('\n');
                for line in body.split('\n') {
                    text.push_str(&format!("> {line}\n"));
                }
            }
        }
        let (redacted, notes) = knowledge_architect_transcript::redact_excerpt(root, &text)?;
        let base = root.join(".knowledge-architect");
        directory(&base)?;
        let history = base.join("history");
        directory(&history)?;
        let dest = history.join(&self.name);
        std::fs::create_dir(&dest).map_err(io)?;
        let path = dest.join("README.md");
        std::fs::File::create_new(&path)
            .and_then(|mut file| file.write_all(redacted.as_bytes()))
            .map_err(io)?;
        Ok(format!("{notes}\nWrote {}. Screen the selection under project publication policy before committing.",path.display()))
    }
}
