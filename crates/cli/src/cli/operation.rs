//! Operations on independent investigations. Inspection is always offline.
use super::{ground::Workers, Manifest};
use clap::Subcommand;
use knowledge_architect_agents::{AttemptId, ConversationId, ExchangeId, OperationId, Target};
use knowledge_architect_execution::{Attempt, Fact, Store};
use knowledge_architect_orchestration::investigations::{self, Assignment, Batch, Brief, Purpose};
use serde::Deserialize;
use std::num::NonZeroU32;
use std::time::Duration;

mod processes;
mod show;

/// Commands that work with durable investigation identities.
#[derive(Subcommand, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
pub enum Operation {
    /// Preview independent assignments. With --launch, start paid workers
    /// that run shell commands and edit their leased checkout, which release discards.
    /// Each launch is a new operation. After a lost response use list and show.
    Start {
        /// Search or review.
        #[arg(long,value_parser=["search","review"])]
        purpose: String,
        /// Provider selected for each assignment.
        #[arg(long,value_parser=["claude","codex"])]
        worker: String,
        /// Optional model for this operation.
        #[arg(long)]
        model: Option<String>,
        /// Short description for discovery.
        #[arg(long)]
        summary: String,
        /// Responsibility shared by these workers.
        #[arg(long)]
        role: String,
        /// Full role instructions.
        #[arg(long)]
        instructions: String,
        /// One assignment per occurrence, in report order.
        #[arg(long, required = true)]
        task: Vec<String>,
        /// Commit or ref to inspect. Defaults to HEAD.
        #[arg(long)]
        subject: Option<String>,
        /// Optional comparison commit or ref.
        #[arg(long)]
        base: Option<String>,
        /// Maximum concurrent workers in this operation.
        #[arg(long)]
        parallel: Option<NonZeroU32>,
        /// Copy this file to inputs/ by basename for each worker. Repeat to add files.
        #[arg(long)]
        #[serde(default)]
        material: Vec<String>,
        /// Before task N run Bash in its checkout, e.g. --prepare '1=cargo test --no-run'.
        /// These commands run serially and share each worker's timeout.
        #[arg(long, value_name = "N=COMMAND")]
        #[serde(default)]
        prepare: Vec<String>,
        /// Authorize dispatch.
        #[arg(long)]
        #[serde(default)]
        launch: bool,
    },
    /// Inspect all exchanges and execution observations without launching.
    Show {
        /// Operation identifier.
        id: String,
    },
    /// Wait for completion or a need for intervention. Leaving does not cancel workers.
    Wait {
        /// Operation identifier.
        id: String,
        /// Maximum seconds to wait. Defaults to 60 on CLI.
        #[arg(long)]
        seconds: Option<u32>,
        /// Also return after a newer decision.
        #[arg(long)]
        after: Option<i64>,
    },
    /// List recent operations from this session.
    List {
        /// Include operations from other sessions of this project.
        #[arg(long)]
        #[serde(default)]
        all: bool,
    },
    /// Answer or continue one exchange. Launches paid workers that run shell
    /// commands and edit their leased checkout, which release discards.
    Continue {
        /// Operation identifier.
        id: String,
        /// Conversation identifier.
        conversation: String,
        /// Position being answered.
        position: u32,
        /// Message to the worker.
        #[arg(long)]
        message: String,
        /// Copy this relative supplement name from that exchange to inputs/. Repeat to select more.
        #[arg(long)]
        #[serde(default)]
        carry: Vec<String>,
        /// Replacement subject revision.
        #[arg(long)]
        subject: Option<String>,
        /// Replacement comparison.
        #[arg(long)]
        base: Option<String>,
    },
    /// Reconcile interrupted attempts and dispatch authorized queued paid workers
    /// that run shell commands and edit their leased checkout, which release discards.
    Recover {
        /// Operation identifier.
        id: String,
    },
    /// Prevent new claims and stop running workers.
    Cancel {
        /// Operation identifier.
        id: String,
    },
    /// Set the maximum number of concurrent workers across this clone.
    Capacity {
        /// Positive worker count.
        workers: NonZeroU32,
    },
}

fn session() -> String {
    for name in [
        "KLARCH_WORKER_ATTEMPT",
        "CODEX_THREAD_ID",
        "CLAUDE_CODE_SESSION_ID",
    ] {
        if let Ok(value) = std::env::var(name) {
            if !value.trim().is_empty() {
                return format!("{name}={value}");
            }
        }
    }
    String::new()
}

fn resolve(manifest: &Manifest, revision: &str) -> Result<String, String> {
    knowledge_architect_git::commit_of(manifest.root(), revision).map_err(|e| e.to_string())
}

impl Operation {
    pub(super) fn execute(
        self,
        manifest: &Manifest,
        prefix: &[&str],
        mcp: bool,
    ) -> Result<String, String> {
        let root = manifest.root();
        match self {
            Self::Start {
                purpose,
                worker,
                model,
                summary,
                role,
                instructions,
                task,
                subject,
                base,
                parallel,
                material,
                prepare,
                launch,
            } => {
                let purpose = match purpose.as_str() {
                    "search" => Purpose::Search,
                    "review" => Purpose::Review,
                    _ => return Err("choose search or review".into()),
                };
                if task.is_empty()
                    || task.iter().any(|t| t.trim().is_empty())
                    || [&summary, &role, &instructions]
                        .iter()
                        .any(|s| s.trim().is_empty())
                {
                    return Err("give a summary, role, instructions and at least one task".into());
                }
                Workers::single(manifest, &worker, &model, true)?;
                let target = Target {
                    harness: worker,
                    model,
                };
                let subject = resolve(manifest, subject.as_deref().unwrap_or("HEAD"))?;
                let base = base.map(|s| resolve(manifest, &s)).transpose()?;
                let contract=match purpose{
                    Purpose::Search=>"Report relevant evidence, source locations and gaps in coverage.",
                    Purpose::Review=>"Report findings with concrete consequences and locations. Identify unresolved questions and coverage limits."
                };
                let mut files = std::collections::BTreeMap::new();
                for source in material {
                    let path = root.join(&source);
                    let name = path
                        .file_name()
                        .and_then(|n| n.to_str())
                        .ok_or("expected a file name")?
                        .to_owned();
                    if !path.is_file() {
                        return Err(format!("expected a regular file {source}"));
                    }
                    let bytes = std::fs::read(path).map_err(|e| format!("{source}: {e}"))?;
                    if files.insert(name.clone(), bytes).is_some() {
                        return Err(format!("duplicate input name {name}"));
                    }
                }
                let mut jobs = task
                    .into_iter()
                    .map(|scope| Assignment {
                        brief: Brief {
                            inputs: Default::default(),
                            preparation: None,
                            role: role.clone(),
                            instructions: instructions.clone(),
                            scope,
                            contract: contract.into(),
                        },
                        target: target.clone(),
                        subject: subject.clone(),
                        base: base.clone(),
                    })
                    .collect::<Vec<_>>();
                for spec in prepare {
                    let (number, script) = spec.split_once('=').ok_or("expected N=COMMAND")?;
                    let job = number
                        .parse::<usize>()
                        .ok()
                        .and_then(|n| n.checked_sub(1))
                        .and_then(|i| jobs.get_mut(i))
                        .ok_or("expected the one-based task number")?;
                    if script.trim().is_empty()
                        || script.contains('\0')
                        || job.brief.preparation.replace(script.into()).is_some()
                    {
                        return Err(
                            "give one non-empty preparation command per selected task".into()
                        );
                    }
                }
                let model = target.model.as_deref().unwrap_or("provider default");
                let limit =
                    parallel.map_or_else(|| "clone limit".to_owned(), |count| count.to_string());
                let mut preview = format!(
                    "{summary}\nWorkers: {} via {}\nSubject: {subject}\nModel: {model}\nConcurrency: {limit} within clone capacity\n{role}\n{instructions}\n{contract}\n",
                    jobs.len(), target.harness
                );
                if let Some(base) = base {
                    preview.push_str(&format!("Comparison {base}\n"))
                }
                for (i, job) in jobs.iter().enumerate() {
                    if let Some(script) = &job.brief.preparation {
                        preview.push_str(&format!(
                            "Before task {} run in checkout (Bash): {script}\n",
                            i + 1
                        ));
                    }
                    preview.push_str(&format!(
                        "{}. {} ({} bytes)\n",
                        i + 1,
                        job.brief.scope,
                        job.brief.scope.len()
                    ))
                }
                for (name, bytes) in &files {
                    let id = knowledge_architect_local_state::Artifact::of(bytes);
                    preview.push_str(&format!(
                        "inputs/{name} ({} bytes, {})\n",
                        id.length(),
                        id.digest()
                    ));
                }
                if !launch {
                    preview.push_str("Use the displayed commit IDs for an unchanged selection at launch. Each launch starts another paid operation. If the response is lost, list operations before retrying.\n");
                    return Ok(preview);
                }
                let mut db = Store::open(root)?;
                for (name, bytes) in files {
                    let id = db.put(&bytes)?;
                    for job in &mut jobs {
                        job.brief.inputs.insert(name.clone(), id.clone());
                    }
                }
                let batch = Batch::start(&mut db, &session(), &summary, purpose, &jobs, parallel)?;
                processes::wake(prefix, manifest, &db, batch.operation())
            }
            Self::List { all } => show::list(root, all),
            Self::Show { id } => show::wait(root, &OperationId(id), Duration::ZERO, None),
            Self::Wait { id, seconds, after } => {
                let seconds = if mcp {
                    seconds.unwrap_or(5).min(10)
                } else {
                    seconds.unwrap_or(60)
                };
                show::wait(
                    root,
                    &OperationId(id),
                    Duration::from_secs(u64::from(seconds)),
                    after,
                )
            }
            Self::Capacity { workers } => {
                Store::open(root)?.set_capacity(workers)?;
                Ok(format!("Clone capacity set to {workers}"))
            }
            Self::Recover { id } => {
                let db = Store::open(root)?;
                processes::wake(prefix, manifest, &db, &OperationId(id))
            }
            Self::Cancel { id } => {
                let db = Store::open(root)?;
                let op = OperationId(id);
                db.checkpoint::<Batch>(&op)?;
                db.cancel(&op)?;
                match processes::wake(prefix, manifest, &db, &op) {
                    Ok(status) => Ok(format!(
                        "{status}Cancellation requested. Check show for remaining workers."
                    )),
                    Err(error) => Err(format!("Cancellation already saved for {}. {error}", op.0)),
                }
            }
            Self::Continue {
                id,
                conversation,
                position,
                message,
                carry,
                subject,
                base,
            } => {
                let mut db = Store::open(root)?;
                let op = OperationId(id);
                let exchange = ExchangeId {
                    conversation: ConversationId(conversation),
                    position,
                };
                let previous = db
                    .attempts(&op)?
                    .into_iter()
                    .rfind(|a| a.id.exchange == exchange)
                    .ok_or("unknown exchange")?;
                let attachments =
                    knowledge_architect_execution::supervision::Attachments::load(&db, &previous)?
                        .unwrap_or_default();
                let previous = previous.request;
                let mut brief: Brief = serde_json::from_slice(&db.read(&previous.brief)?)
                    .map_err(|e| e.to_string())?;
                brief.scope = message;
                brief.inputs.clear();
                brief.preparation = None;
                for name in carry {
                    let id = attachments
                        .files
                        .get(&name)
                        .ok_or_else(|| format!("no supplement {name:?} on this exchange"))?;
                    brief.inputs.insert(name, id.clone());
                }
                if !brief.inputs.is_empty() {
                    brief.scope.push_str(&format!(
                        "\nSelected files from your previous exchange at {}.",
                        previous.subject
                    ));
                }
                let job = Assignment {
                    brief,
                    target: previous.target,
                    subject: subject
                        .map(|s| resolve(manifest, &s))
                        .transpose()?
                        .unwrap_or(previous.subject),
                    base: base
                        .map(|s| resolve(manifest, &s))
                        .transpose()?
                        .or(previous.base),
                };
                investigations::follow_up(&mut db, &op, &exchange, &job)?;
                processes::wake(prefix, manifest, &db, &op)
            }
        }
    }
}
pub(super) use processes::internal;
