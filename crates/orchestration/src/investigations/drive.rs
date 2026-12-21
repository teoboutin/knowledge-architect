//! One coordinator per operation. The process owning an individual attempt
//! remains independent of both the coordinator and the original caller.
use super::*;
use knowledge_architect_agents::{Backend, Conversation, Decoder, Prepared, WorkerRequest};
use knowledge_architect_execution::supervision::{self, Reservation, Runner};
use std::process::Child;
use std::time::Duration;

struct JournalBinary(std::path::PathBuf);

impl Drop for JournalBinary {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

struct Invocation {
    _journal: Option<JournalBinary>,
    prepared: Prepared,
    checkout: std::path::PathBuf,
    preparation: Option<String>,
}

// Invoke the supervising binary even when the checkout has no build or
// the installed klarch predates the journal. Keep the helper local to this
// attempt and preserve the embedding's argument boundaries.
fn journal_helper(
    env: &knowledge_architect_agents::WorkerEnvironment,
    prefix: &[&str],
) -> Result<JournalBinary, String> {
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    fn quote(s: &str) -> String {
        format!("'{}'", s.replace('\'', "'\"'\"'"))
    }
    let root = std::env::current_dir().map_err(|e| e.to_string())?;
    let exe = JournalBinary(env.scratch.join("journal-bin"));
    fs::copy("/proc/self/exe", &exe.0).map_err(|e| e.to_string())?;
    let command = format!(
        r#"#!/bin/sh
set -eu
case "$1" in list|show|search|transcript) ;; *) exit 2 ;; esac
cd {}
exec {} {} journal "$@"
"#,
        quote(root.to_str().ok_or("non-UTF8 launch directory")?),
        quote(exe.0.to_str().ok_or("non-UTF8 scratch")?),
        prefix
            .iter()
            .map(|arg| quote(arg))
            .collect::<Vec<_>>()
            .join(" ")
    );
    let path = env.scratch.join("journal");
    fs::write(&path, command).map_err(|e| e.to_string())?;
    fs::set_permissions(path, fs::Permissions::from_mode(0o700)).map_err(|e| e.to_string())?;
    Ok(exe)
}

fn prepare(
    db: &mut Store,
    runner: &mut Runner,
    attempt: &Attempt,
    backend: &dyn Backend,
    timeout: Duration,
    prefix: &[&str],
) -> Result<Invocation, String> {
    let request = &attempt.request;
    let brief: Brief =
        serde_json::from_slice(&db.read(&request.brief)?).map_err(|e| e.to_string())?;
    if backend.target(&brief.role) != request.target {
        return Err("selected worker changed".into());
    }
    let conversation = if attempt.id.exchange.position == 1 && attempt.id.number == 1 {
        Conversation::Start
    } else {
        Conversation::Continue(attempt.binding.clone())
    };
    conversation.handle(&request.target.harness)?;
    backend.preflight(&brief.role)?;
    let (environment, warnings) = runner.checkout(db, None)?;
    if !warnings.is_empty() {
        let artifact = db.put(warnings.join("\n").as_bytes())?;
        db.observe(
            &attempt.id,
            runner.unit(),
            &knowledge_architect_execution::Observation {
                identity: "pool".into(),
                fact: Fact::Capture("pool warnings".into(), artifact),
            },
        )?;
    }
    let mut scope = brief.scope;
    let journal = brief
        .journal_through
        .map(|_| journal_helper(&environment, prefix))
        .transpose()?;
    if let Some(at) = brief.journal_through {
        scope.push_str(&format!("\nFrom scratch, use ./journal list --kind worker for earlier assignments, reports and gaps through observation {at}. An empty view cannot rule out other discussions. Use --manual for sessionless notes or --family ID for a known session. Another session's transcript also needs --latest. The default cutoff excludes this batch and late publications. Use ./journal show ID for an original. Add --latest to include later evidence."));
        scope.push_str(if brief.native_through.is_some(){
            "\nUse ./journal transcript --conversation --from 1 --to 100 for owner and agent messages through dispatch. Advance the inclusive native line range as needed. Omit --conversation for surrounding events. Check for truncation."
        }else{
            "\nNo verified native position at dispatch. If the source becomes available, use ./journal transcript --latest --from 1 --to 100."
        });
    }
    if !brief.inputs.is_empty() {
        let folder = environment.scratch.join("inputs");
        std::fs::create_dir(&folder).map_err(|e| e.to_string())?;
        scope.push_str("\nSelected evidence in this scratch directory (inspect before use):");
        for (name, id) in &brief.inputs {
            validate_input(name)?;
            let dest = folder.join(name);
            std::fs::create_dir_all(dest.parent().ok_or("missing input parent")?)
                .map_err(|e| e.to_string())?;
            std::fs::write(&dest, db.read(id)?).map_err(|e| e.to_string())?;
            scope.push_str(&format!("\ninputs/{name}"));
        }
    }
    let comparison = request
        .base
        .as_deref()
        .map(|base| format!("\nCompare against {base}."))
        .unwrap_or_default();
    let mut outputs = vec![];
    if let Some(sheet) = brief.worksheet {
        scope.push_str("\nFill the worksheet with one classification per heading. Keep the ## headings unchanged. Prefix quoted headings with > so they cannot start a section. The check verifies section coverage only.");
        outputs.push(sheet.prepare(db, runner, &environment.scratch, prefix)?);
    }
    let checkout = environment.checkout.clone();
    let mut prepared = backend.prepare(&WorkerRequest {
        conversation,
        target: request.target.clone(),
        attempt: runner.unit().into(),
        role: brief.role,
        instructions: brief.instructions,
        contract: brief.contract,
        revision: format!("{}{comparison}", request.subject),
        scope,
        environment,
        outputs,
        timeout,
    })?;
    prepared
        .command
        .env("KLARCH_WORKER_ATTEMPT", runner.unit())
        .env_remove("KLARCH_JOURNAL_THROUGH")
        .env_remove("KLARCH_NATIVE_THROUGH")
        .env_remove("KLARCH_PARENT_FAMILY")
        .env_remove("CODEX_TOOL_CALL_ID");
    if let Some(at) = brief.journal_through {
        prepared
            .command
            .env("KLARCH_JOURNAL_THROUGH", at.to_string());
    }
    if let Some(position) = brief.native_through {
        prepared.command.env("KLARCH_NATIVE_THROUGH", position);
    }
    Ok(Invocation {
        _journal: journal,
        prepared,
        checkout,
        preparation: brief.preparation,
    })
}

/// Execute once in a dedicated process. A saturated claim leaves the
/// assignment queued. No error authorizes a replacement launch.
///
/// # Errors
/// Incompatible operation, unavailable supervisor or interrupted execution.
pub fn run_one(
    db: &mut Store,
    op: &OperationId,
    id: &AttemptId,
    backend: &dyn Backend,
    timeout: Duration,
    prefix: &[&str],
) -> Result<(), String> {
    let batch = db.checkpoint::<Batch>(op)?;
    if !batch
        .state
        .members
        .iter()
        .any(|m| m.exchange == id.exchange && m.outcome.is_none())
    {
        return Err("attempt is not pending in this investigation".into());
    }
    let attempt = db
        .attempts(op)?
        .into_iter()
        .find(|a| &a.id == id)
        .ok_or("missing attempt")?;
    let family = db.session(op)?;
    let Reservation::Ready(mut runner) = supervision::reserve(db, op, id)? else {
        return Ok(());
    };

    match prepare(db, &mut runner, &attempt, backend, timeout, prefix).map(|mut invocation| {
        invocation.prepared.command.env("KLARCH_OPERATION", &op.0);
        if let Some(id) = family {
            invocation.prepared.command.env("KLARCH_PARENT_FAMILY", id);
        }
        invocation
    }) {
        Ok(invocation) => runner.execute_after(
            db,
            invocation.prepared,
            timeout,
            invocation
                .preparation
                .as_deref()
                .map(|command| (invocation.checkout.as_path(), command)),
        ),
        Err(reason) => runner.refuse(db, reason),
    }
}

fn reap(children: &mut Vec<(AttemptId, Child)>) -> Result<Vec<AttemptId>, String> {
    let mut failed = vec![];
    let mut i = 0;
    while i < children.len() {
        if let Some(status) = children[i].1.try_wait().map_err(|e| e.to_string())? {
            let (id, _) = children.swap_remove(i);
            if !status.success() {
                failed.push(id)
            }
        } else {
            i += 1
        }
    }
    Ok(failed)
}

/// Start pending branches and incorporate results independently. Dropping
/// this process leaves children running and the durable claims intact.
///
/// # Errors
/// Incompatible state, failed spawn or lost supervision. Preserve the
/// operation id and inspect the saved assignments before recovery.
pub fn coordinate(
    db: &mut Store,
    op: &OperationId,
    mut spawn: impl FnMut(&AttemptId) -> Result<Child, String>,
    decoder: impl Fn(&Attempt) -> Result<Box<dyn Decoder>, String>,
) -> Result<(), String> {
    let mut children = vec![];
    let mut blocked = std::collections::HashMap::new();
    while let Some(guard) = db.coordinate::<Batch>(op)? {
        let revision = loop {
            let previous = db.checkpoint::<Batch>(op)?;
            let current = match collect(db, op) {
                Ok(result) => result,
                Err(_) if db.checkpoint::<Batch>(op)?.revision() != previous.revision() => continue,
                Err(error) => return Err(error),
            };
            let failed = reap(&mut children)?;
            let attempts = db.attempts(op)?;
            let cancelled = db.cancelled(op)?;
            let pending: Vec<_> = attempts
                .iter()
                .filter(|a| a.incorporated.is_none())
                .collect();
            for id in failed {
                if pending.iter().any(|a| a.id == id && a.claim.is_none()) {
                    blocked.insert(id, "runner exited before claiming the attempt".to_string());
                }
            }
            blocked.retain(|id, _| pending.iter().any(|a| &a.id == id));
            let mut active = !children.is_empty();
            let starting = children
                .iter()
                .filter(|(id, _)| pending.iter().any(|a| a.id == *id && a.claim.is_none()))
                .count();
            let mut places = (db.available(op)? as usize).saturating_sub(starting);
            for a in pending {
                if children.iter().any(|(id, _)| id == &a.id) {
                    continue;
                }
                if a.claim.is_some() {
                    if !supervision::runner_gone(a)? {
                        active = true;
                        continue;
                    }
                    match decoder(a).and_then(|mut stream| {
                        supervision::reconcile(db, op, &a.id, stream.as_mut())
                    }) {
                        // Both a still-active scope and a newly released slot
                        // require another scheduling pass.
                        Ok(_) => {
                            blocked.remove(&a.id);
                            active = true;
                        }
                        Err(error) => {
                            blocked.insert(a.id.clone(), error);
                        }
                    }
                } else if !cancelled && !blocked.contains_key(&a.id) {
                    if places > 0 {
                        match spawn(&a.id) {
                            Ok(child) => {
                                children.push((a.id.clone(), child));
                                places -= 1;
                                active = true;
                            }
                            Err(error) => {
                                blocked.insert(a.id.clone(), error);
                            }
                        }
                    } else if blocked.is_empty() {
                        active = true
                    }
                }
            }
            if !active {
                break current.revision();
            }
            guard.wait();
        };
        // Input can arrive just as the old coordinator decides to leave.
        // Its successor either acquired the lock or published before this read.
        guard.release()?;
        if db.checkpoint::<Batch>(op)?.revision() == revision {
            break;
        }
    }
    if blocked.is_empty() {
        Ok(())
    } else {
        Err(format!("inspect interrupted workers: {blocked:?}"))
    }
}
