//! Operations on independent investigations. Inspection is always offline.
mod workers;
use super::Manifest;
use clap::Subcommand;
use knowledge_architect_agents::{AttemptId, ConversationId, ExchangeId, OperationId, Target};
use knowledge_architect_execution::{Attempt, Fact, Store};
use knowledge_architect_local_state::Artifact;
use knowledge_architect_orchestration::investigations::{
    self, Assignment, Batch, Brief, Purpose, Worksheet,
};
use serde::Deserialize;
use std::num::NonZeroU32;
use std::time::Duration;
use workers::Workers;

mod processes;
mod publish;
mod show;

/// Commands that work with durable investigation identities.
#[derive(Subcommand, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
pub enum Operation {
    /// Preview independent assignments. With --launch, start paid workers
    /// that run shell commands and edit their leased checkout, which release discards.
    /// Each launch is a new operation. After a lost response use list and show.
    Start(Box<Start>),
    /// Inspect all exchanges and execution observations without launching.
    Show {
        /// Operation identifier.
        id: String,
    },
    /// Read recent messages and tool activity for one confirmed native conversation.
    Inspect {
        /// Operation identifier.
        id: String,
        /// Conversation identifier from show.
        conversation: String,
        /// Continue from the exact position reported by an earlier inspection.
        #[arg(long)]
        after: Option<String>,
        /// Include every available event instead of the latest twelve.
        #[arg(long)]
        #[serde(default)]
        all: bool,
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
        /// Retain a named input from that exchange in the new scratch directory.
        #[arg(long)]
        #[serde(default)]
        carry_input: Vec<String>,
        /// Start a fresh conversation with selected material instead of native continuation.
        #[arg(long)]
        #[serde(default)]
        replace: bool,
        /// Override the role explicitly for this and subsequent exchanges.
        #[arg(long)]
        instructions: Option<String>,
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

/// One set of independent assignments and shared launch options.
#[derive(clap::Args, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Start {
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
    /// Partition this register from the invoking working tree for a single task.
    #[arg(long)]
    register: Option<String>,
    /// Limit the register to one component or location anchor.
    #[arg(long)]
    anchor: Option<String>,
    /// Exact leaf area path for subject registers, otherwise the level-two heading above level-three entries.
    #[arg(long)]
    heading: Option<String>,
    /// Upper bound on partition count. Defaults to one.
    #[arg(long)]
    partitions: Option<NonZeroU32>,
    /// Require a worksheet with a section for every assigned record.
    #[arg(long)]
    #[serde(default)]
    classify: bool,
    /// Explicit alternative to the subject commit’s handbook role.
    #[arg(long)]
    instructions: Option<String>,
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
    /// Give searches the journal helper throughout the operation. Defaults to the launching session.
    /// Reviews always receive it. The default evidence cutoff is taken at launch.
    #[arg(long)]
    #[serde(default)]
    journal: bool,
    /// Before task N run Bash in its checkout, e.g. --prepare '1=cargo test --no-run'.
    /// These commands run serially and share each worker's timeout.
    #[arg(long, value_name = "N=COMMAND")]
    #[serde(default)]
    prepare: Vec<String>,
    /// Refuse changed assignments, revisions or file contents since a preview.
    #[arg(long)]
    expect: Option<String>,
    /// Authorize dispatch.
    #[arg(long)]
    #[serde(default)]
    launch: bool,
}

// Keep the description with the assignment through follow-ups. The concrete
// scratch paths and selected inputs are supplied anew for each exchange.
// See `design@cli@launching-routes-say-so`.
fn report_and_resources(purpose: Purpose, harness: &str, with_journal: bool) -> String {
    let report = match purpose {
        Purpose::Search => "Report relevant evidence, source locations and gaps in coverage.",
        Purpose::Review => "Report findings with concrete consequences and locations. Identify unresolved questions and coverage limits.",
    };
    let web = match harness {
        "claude" => "Claude is offered WebSearch and WebFetch.",
        "codex" => "Codex uses its default web search settings.",
        _ => "Check which research tools the worker provides.",
    };
    let journal = if !with_journal {
        "No journal helper supplied."
    } else if session().is_empty() {
        "Journal helper enabled. No launching session identified. The default operation view is empty at initial dispatch. Specify an evidence source."
    } else {
        "Journal helper enabled. Defaults to the launching session through initial dispatch. Transcript availability is checked at launch."
    };
    format!("{report}\n\nResources\nShell commands and file reads and edits in a disposable checkout.\nScratch holds any selected inputs under inputs/ and optional reports under supplements/.\n{web} Access depends on the provider and host. Keep external queries within the assignment. Leave private project and conversation details out of queries and URLs.\n{journal}")
}

fn session() -> String {
    super::journal::context().family.unwrap_or_default()
}

fn committed_role(manifest: &Manifest, subject: &str, role: &str) -> Result<String, String> {
    use knowledge_architect_git::{self as git, EntryKind, Source};
    let id = role.strip_prefix("project/").unwrap_or(role);
    if id.is_empty()
        || !id
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
    {
        return Err(
            "give a role id such as project/expert or provide explicit --instructions".into(),
        );
    }
    let path = std::path::PathBuf::from(knowledge_architect_model::handbook::OUTPUT)
        .join(format!("roles/{role}.md"));
    let source = Source::Commit(subject);
    let root = manifest.root();
    let regular = git::snapshot_entries(root, source)
        .map_err(|e| e.to_string())?
        .iter()
        .any(|entry| {
            let item = entry.entry();
            item.rel == path && item.kind == EntryKind::File
        });
    let missing = || {
        format!("missing or unreadable role {} at {subject}. Choose an available role or supply explicit --instructions.",path.display())
    };
    if !regular {
        return Err(missing());
    }
    git::blobs(root, source, std::slice::from_ref(&path))
        .map_err(|e| e.to_string())?
        .remove(&path)
        .filter(|text| !text.trim().is_empty() && !text.contains('\0'))
        .ok_or_else(missing)
}

fn resolve(manifest: &Manifest, revision: &str) -> Result<String, String> {
    knowledge_architect_git::commit_of(manifest.root(), revision).map_err(|e| e.to_string())
}

impl Operation {
    pub(super) fn selects_register(&self) -> bool {
        matches!(self, Self::Start(args) if args.register.is_some())
    }

    pub(super) fn observe(&self) -> bool {
        matches!(self, Self::Start(args) if args.launch)
            || matches!(self, Self::Continue { .. } | Self::Recover { .. })
    }

    pub(super) fn execute(
        self,
        manifest: &Manifest,
        prefix: &[&str],
        mcp: bool,
        invocation: Option<&mut super::capture::Invocation>,
        checker: &[&std::path::Path],
    ) -> Result<String, String> {
        let root = manifest.root();
        match self {
            Self::Start(args) => {
                let Start {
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
                    journal,
                    register,
                    anchor,
                    heading,
                    partitions,
                    classify,
                    prepare,
                    launch,
                    expect,
                } = *args;
                let purpose = match purpose.as_str() {
                    "search" => Purpose::Search,
                    "review" => Purpose::Review,
                    _ => return Err("choose search or review".into()),
                };
                if task.is_empty()
                    || task.iter().any(|t| t.trim().is_empty())
                    || instructions.as_ref().is_some_and(|s| s.trim().is_empty())
                    || [&summary, &role].iter().any(|s| s.trim().is_empty())
                {
                    return Err("give a summary, role and at least one task. Explicit instructions must be nonempty".into());
                }
                Workers::single(manifest, &worker, &model, true)?;
                let target = Target {
                    harness: worker,
                    model,
                };
                let subject = resolve(manifest, subject.as_deref().unwrap_or("HEAD"))?;
                let handbook_role = instructions.is_none();
                let instructions = match instructions {
                    Some(text) => text,
                    None => committed_role(manifest, &subject, &role)?,
                };
                let base = base.map(|s| resolve(manifest, &s)).transpose()?;
                let with_journal = journal || purpose == Purpose::Review;
                let contract = report_and_resources(purpose, &target.harness, with_journal);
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
                let mut task = task;
                let parts = if let Some(register) = register {
                    if task.len() != 1 {
                        return Err("give a single task for register partitioning".into());
                    }
                    let parts = knowledge_architect_query::partitions(
                        manifest,
                        checker,
                        &register,
                        anchor.as_deref(),
                        heading.as_deref(),
                        partitions.unwrap_or(NonZeroU32::MIN),
                    )?;
                    task.resize(parts.len(), task[0].clone());
                    parts
                } else {
                    if anchor.is_some() || heading.is_some() || classify || partitions.is_some() {
                        return Err("select a register to partition or classify".into());
                    }
                    vec![]
                };
                let mut jobs = task
                    .into_iter()
                    .map(|scope| Assignment {
                        brief: Brief {
                            handbook_role,
                            journal_through: None,
                            native_through: None,
                            inputs: Default::default(),
                            worksheet: None,
                            preparation: None,
                            role: role.clone(),
                            instructions: instructions.clone(),
                            scope,
                            contract: contract.clone(),
                        },
                        target: target.clone(),
                        subject: subject.clone(),
                        base: base.clone(),
                    })
                    .collect::<Vec<_>>();
                for (job, part) in jobs.iter_mut().zip(&parts) {
                    job.brief.scope.push_str(&format!("\nFocus on the {} entries in inputs/register/inventory.md. Search their bodies in inputs/register/collection.md. These come from the invoking working tree and may differ from the checkout revision. Follow relevant leads elsewhere.",part.ids.len()));
                    job.brief.inputs.insert(
                        "register/inventory.md".into(),
                        Artifact::of(part.inventory.as_bytes()),
                    );
                    job.brief.inputs.insert(
                        "register/collection.md".into(),
                        Artifact::of(part.collection.as_bytes()),
                    );
                    if classify {
                        job.brief.worksheet = Some(Worksheet {
                            ids: part.ids.clone(),
                            draft: None,
                        });
                    }
                }
                if !parts.is_empty() && files.contains_key("register") {
                    return Err("input name register reserved for the selected corpus".into());
                }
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
                    if let Some(part) = parts.get(i) {
                        preview.push_str(&format!(
                            "Working tree selection (classification required: {classify})\n{}",
                            part.inventory
                        ));
                    }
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
                    let id = Artifact::of(bytes);
                    for job in &mut jobs {
                        job.brief.inputs.insert(name.clone(), id.clone());
                    }
                    preview.push_str(&format!(
                        "inputs/{name} ({} bytes, {})\n",
                        id.length(),
                        id.digest()
                    ));
                }
                let fingerprint = Artifact::of(
                    &serde_json::to_vec(&(purpose, parallel, with_journal, &jobs))
                        .map_err(|e| e.to_string())?,
                );
                if expect
                    .as_deref()
                    .is_some_and(|expected| expected != fingerprint.digest())
                {
                    return Err("assignment changed since preview. No operation started".into());
                }
                if !launch {
                    preview.push_str(&processes::legacy_notice(root));
                    preview.push_str(&format!("To require these exact assignments at launch, pass --expect {}. Otherwise launch reads the current selection again. Each launch starts another paid operation. If the response is lost, list operations before retrying.\n",fingerprint.digest()));
                    return Ok(preview);
                }
                let mut db = Store::open(root)?;
                for part in parts {
                    db.put(part.inventory.as_bytes())?;
                    db.put(part.collection.as_bytes())?;
                }
                for bytes in files.values() {
                    db.put(bytes)?;
                }
                if with_journal {
                    let through = knowledge_architect_journal::Journal::existing(root)
                        .and_then(|journal| journal.map_or(Ok(0), |j| j.position()));
                    let position = super::journal::native::boundary(&session());
                    for job in &mut jobs {
                        job.brief.native_through = position.clone();
                        job.brief.journal_through =
                            Some(through.as_ref().copied().unwrap_or_default());
                        if through.is_err() {
                            job.brief.contract.push_str("\nJournal unavailable at dispatch. The default view excludes all observations because the cutoff is unknown. Use --latest for evidence without a time cutoff.");
                        }
                    }
                }
                let batch = Batch::start(&mut db, &session(), &summary, purpose, &jobs, parallel)?;
                if let Some(record) = invocation {
                    record.bind(&batch.operation().0);
                }
                processes::wake(prefix, manifest, &db, batch.operation())
            }
            Self::Inspect {
                id,
                conversation,
                after,
                all,
            } => show::inspect(root, &OperationId(id), &conversation, after.as_deref(), all),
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
                if let Some(record) = invocation {
                    record.bind(&id);
                }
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
                carry_input,
                replace,
                instructions,
                subject,
                base,
            } => {
                let mut db = Store::open(root)?;
                let op = OperationId(id);
                if let Some(record) = invocation {
                    record.bind(&op.0);
                }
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
                let draft = Worksheet::submitted(&previous);
                let previous = previous.request;
                let mut brief: Brief = serde_json::from_slice(&db.read(&previous.brief)?)
                    .map_err(|e| e.to_string())?;
                brief.scope = message;
                if let Some(sheet) = &mut brief.worksheet {
                    if draft.is_some() {
                        sheet.draft = draft;
                    }
                    brief.scope.push_str("\nContinue classifying the original invoking tree selection under inputs/register/.");
                }
                for name in &carry_input {
                    if !brief.inputs.contains_key(name) {
                        return Err(format!("no input {name:?} on this exchange"));
                    }
                }
                brief
                    .inputs
                    .retain(|name, _| name.starts_with("register/") || carry_input.contains(name));
                if brief.inputs.contains_key("register/inventory.md") {
                    brief.scope.push_str("\nThe original working tree selection is in inputs/register/inventory.md and collection.md. It may differ from this checkout.");
                }
                brief.preparation = None;
                for name in &carry {
                    if name == "register" || name.starts_with("register/") {
                        return Err("supplement would overwrite the assigned corpus".into());
                    }
                }
                if !carry.is_empty() || !carry_input.is_empty() {
                    brief.scope.push_str(&format!(
                        "\nSelected files from your previous exchange at {}.",
                        previous.subject
                    ));
                }
                for name in carry {
                    let id = attachments
                        .files
                        .get(&name)
                        .ok_or_else(|| format!("no supplement {name:?} on this exchange"))?;
                    if brief.inputs.insert(name.clone(), id.clone()).is_some() {
                        return Err(format!("duplicate carried name {name}"));
                    }
                }
                let subject = subject
                    .map(|s| resolve(manifest, &s))
                    .transpose()?
                    .unwrap_or_else(|| previous.subject.clone());
                let prior_instructions = brief.instructions.clone();
                if let Some(text) = instructions {
                    brief.handbook_role = false;
                    brief.instructions = text;
                } else if brief.handbook_role && subject != previous.subject {
                    brief.instructions = committed_role(manifest, &subject, &brief.role)?;
                }
                if brief.instructions != prior_instructions {
                    brief.scope.push_str(&format!(
                        "\nRole instructions changed since the exchange at {}. Use the complete revised {} instructions above for this assignment at {subject}.",
                        previous.subject, brief.role
                    ));
                }
                let job = Assignment {
                    brief,
                    target: previous.target,
                    subject,
                    base: base
                        .map(|s| resolve(manifest, &s))
                        .transpose()?
                        .or(previous.base),
                };
                if replace {
                    investigations::replace(&mut db, &op, &exchange, &job)?;
                } else {
                    investigations::follow_up(&mut db, &op, &exchange, &job)?;
                }
                processes::wake(prefix, manifest, &db, &op)
            }
        }
    }
}
pub(super) use processes::internal;
