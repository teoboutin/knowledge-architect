//! Shared journal actions. Consultation never records another invocation.
mod export;
pub(super) mod native;
use clap::{Args, Subcommand};
use knowledge_architect_journal::{Context, Event, Journal, Record, Scope, Selection, WorkerEvent};
use serde::Deserialize;
use std::path::Path;

fn variable(key: &str) -> Option<String> {
    std::env::var(key).ok().filter(|v| !v.trim().is_empty())
}

/// Do not guess which identifier is current in a nested harness.
pub(super) fn context() -> Context {
    let worker = variable("KLARCH_WORKER_ATTEMPT");
    let family = if worker.is_some() {
        variable("KLARCH_PARENT_FAMILY")
    } else {
        match (
            variable("CODEX_THREAD_ID"),
            variable("CLAUDE_CODE_SESSION_ID"),
        ) {
            (Some(id), None) => Some(format!("CODEX_THREAD_ID={id}")),
            (None, Some(id)) => Some(format!("CLAUDE_CODE_SESSION_ID={id}")),
            _ => None,
        }
    };
    Context {
        family,
        call: variable("CODEX_TOOL_CALL_ID"),
        operation: worker.as_ref().and_then(|_| variable("KLARCH_OPERATION")),
        worker,
        invocation: None,
    }
}

/// Operations on local evidence and tentative notes.
#[derive(Subcommand, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
pub enum JournalCommand {
    /// Prepare a redacted Markdown selection for history. Does not commit it.
    #[serde(skip)]
    Export(export::Export),
    /// Read native messages, respecting this review's original scope.
    Transcript(native::Extract),
    /// List this family, or select an explicit population.
    List(Filter),
    /// Find a literal string or regular expression in the original evidence.
    Search {
        /// Text to find.
        text: String,
        /// Interpret the text as a regular expression.
        #[arg(long)]
        #[serde(default)]
        regex: bool,
        /// Population to search.
        #[command(flatten)]
        #[serde(flatten)]
        filter: Filter,
    },
    /// Read one explicitly selected observation and links to related evidence.
    Show {
        /// Local record number.
        id: i64,
        /// Include observations arriving after review dispatch.
        #[arg(long)]
        #[serde(default)]
        latest: bool,
    },
    /// Leave a tentative lead for investigation. This establishes no requirement.
    Note {
        /// Note text.
        text: String,
        /// Optional source descriptions.
        #[arg(long)]
        #[serde(default)]
        source: Vec<String>,
    },
}

/// Scope of a listing or search.
#[derive(Args, Deserialize)]
pub struct Filter {
    /// Exact provider-qualified session family.
    #[arg(long)]
    family: Option<String>,
    /// Explicitly include only sessionless observations.
    #[arg(long)]
    #[serde(default)]
    manual: bool,
    /// Select one operation.
    #[arg(long)]
    operation: Option<String>,
    /// Select one worker scope.
    #[arg(long)]
    worker: Option<String>,
    /// Use worker for the assignment and outcome inventory, or a kind such as note or report.
    #[arg(long)]
    kind: Option<String>,
    /// Limit to a main session call, or a worker call with --worker.
    #[arg(long)]
    call: Option<String>,
    /// Include observations arriving after review dispatch.
    #[arg(long)]
    #[serde(default)]
    latest: bool,
}

fn through(latest: bool) -> Result<Option<i64>, String> {
    if latest || variable("KLARCH_WORKER_ATTEMPT").is_none() {
        return Ok(None);
    }
    variable("KLARCH_JOURNAL_THROUGH")
        .map(|s| {
            s.parse()
                .map_err(|_| "invalid journal review boundary".to_string())
        })
        .transpose()
}

fn summary(journal: &Journal, record: &Record) -> String {
    let detail = match &record.event {
        Event::Note { text, .. } => format!("note {text}"),
        Event::Request {
            channel, arguments, ..
        } => format!("{channel} {arguments}"),
        Event::Response { output, .. } => format!("response {output}"),
        Event::Worker {
            conversation,
            exchange,
            attempt,
            observation,
        } => {
            let label = match observation {
                WorkerEvent::Receipt { code, detail } => format!(
                    "exit {} {}",
                    code.map_or_else(|| "unknown".into(), |c| c.to_string()),
                    detail.as_deref().unwrap_or("")
                ),
                WorkerEvent::Report { .. } => "report".into(),
                WorkerEvent::Prompt { .. } => "prompt".into(),
                WorkerEvent::Gap { reason } => format!("gap {reason}"),
                WorkerEvent::Assignment { brief, .. } => {
                    let description = journal
                        .read(brief)
                        .ok()
                        .and_then(|bytes| serde_json::from_slice::<serde_json::Value>(&bytes).ok())
                        .and_then(|value| {
                            Some(format!(
                                "{} {}",
                                value["role"].as_str()?,
                                value["scope"].as_str()?
                            ))
                        })
                        .unwrap_or_else(|| "unavailable".into());
                    format!("assignment {description}")
                }
                WorkerEvent::Confirmed { .. } => "native session".into(),
            };
            format!("{conversation} exchange {exchange} attempt {attempt} {label}")
        }
    };
    let mut chars = detail.chars();
    let mut excerpt: String = chars.by_ref().take(144).collect();
    if chars.next().is_some() {
        excerpt.push('…');
    }
    format!(
        "{}  {}  {}{}\n",
        record.id,
        record.recorded,
        record
            .context
            .worker
            .as_ref()
            .map(|w| format!("[worker {w}] "))
            .unwrap_or_default(),
        excerpt.split_whitespace().collect::<Vec<_>>().join(" ")
    )
}

impl Filter {
    fn select(self, root: &Path, pattern: Option<regex::Regex>) -> Result<String, String> {
        let scope = match (self.family, self.manual, self.operation, self.worker) {
            (Some(f), false, None, None) => Scope::Family(f),
            (None, true, None, None) => Scope::Manual,
            (None, false, Some(op), None) => Scope::Operation(op),
            (None, false, None, Some(w)) => Scope::Worker(w),
            (None, false, None, None) => context().family.map(Scope::Family).or_else(||context().operation.map(Scope::Operation)).ok_or(
                "no reliable session family. Select --manual, --family, --operation or --worker",
            )?,
            _ => return Err("select one population".into()),
        };
        let Some(journal) = Journal::existing(root)? else {
            return Ok("No observations".into());
        };
        let through = through(self.latest)?;
        let found = journal.select(&Selection {
            scope,
            through,
            kind: self.kind,
            call: self.call,
            pattern,
        })?;
        let mut text = String::new();
        if let Some(at) = through {
            text.push_str(&format!(
                "Review scope through {at}. Use --latest for later observations.\n"
            ));
        }
        for (id, why) in found.gaps {
            text.push_str(&format!("Gap searching observation {id}: {why}\n"));
        }
        let records = found.records;
        if records.is_empty() {
            text.push_str("No matching observations")
        }
        for record in records {
            text.push_str(&summary(&journal, &record));
        }
        Ok(text)
    }
}

impl JournalCommand {
    pub(super) fn execute(self, root: &Path, mcp: bool) -> Result<String, String> {
        match self {
            Self::Export(selection) => selection.write(root),
            Self::Transcript(selection) => selection.render(),
            Self::List(filter) => filter.select(root, None),
            Self::Search {
                text,
                regex,
                filter,
            } => {
                let pattern = if regex { text } else { regex::escape(&text) };
                filter.select(
                    root,
                    Some(regex::Regex::new(&pattern).map_err(|e| e.to_string())?),
                )
            }
            Self::Note { text, source } => {
                if text.trim().is_empty() {
                    return Err("empty note".into());
                }
                let mut journal = Journal::open(root)?;
                let key = journal.identity()?;
                let mut ctx = context();
                if mcp {
                    ctx.call = None;
                }
                let id = journal.append(
                    &key,
                    &ctx,
                    &Event::Note {
                        text,
                        sources: source,
                    },
                )?;
                Ok(format!("Note {id}"))
            }
            Self::Show { id, latest } => {
                let through = through(latest)?;
                if through.is_some_and(|at| id > at) {
                    return Err(
                        "outside the review boundary. Use --latest to inspect later observations"
                            .into(),
                    );
                }
                let journal = Journal::existing(root)?.ok_or("no journal")?;
                let record = journal.get(id)?.ok_or("unknown observation")?;
                let mut text = journal.detail(&record)?;
                for related in journal.related(&record, through)? {
                    text.push_str(&format!("\nRelated {}", summary(&journal, &related)))
                }
                Ok(text)
            }
        }
    }
}
