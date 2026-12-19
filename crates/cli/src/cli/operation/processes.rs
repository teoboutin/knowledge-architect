use super::*;
use std::os::unix::process::CommandExt;
use std::process::{Child, Command, Stdio};

fn spawn(
    prefix: &[&str],
    db: &Store,
    op: &OperationId,
    id: Option<&AttemptId>,
) -> Result<Child, String> {
    let mut cmd = Command::new("/proc/self/exe");
    cmd.args(prefix).args(["internal-worker", &op.0]);
    if let Some(id) = id {
        cmd.arg("--runner")
            .arg(serde_json::to_string(id).map_err(|e| e.to_string())?);
    }
    let log = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(db.diagnostics(op)?)
        .map_err(|e| e.to_string())?;
    cmd.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(log)
        .process_group(0)
        .spawn()
        .map_err(|e| e.to_string())
}

// The pool itself enforces leases. A diagnostic about an unrelated,
// unreadable historical database must not strand new requests or cancellation.
pub(super) fn legacy_notice(root: &std::path::Path) -> String {
    match knowledge_architect_orchestration::outstanding_workers(root) {
        Ok(warnings) => warnings
            .into_iter()
            .map(|line| format!("{line}\n"))
            .collect(),
        Err(e) => format!("Unable to inspect previous workers: {e}\n"),
    }
}

pub(super) fn wake(
    prefix: &[&str],
    manifest: &Manifest,
    db: &Store,
    op: &OperationId,
) -> Result<String, String> {
    db.checkpoint::<Batch>(op)?;
    let mut result = format!(
        "Operation {}\nSaved. Inspect this ID or use recover if the coordinator stops.\n",
        op.0
    );
    result.push_str(&legacy_notice(manifest.root()));
    db.notify(op);
    let mut child = spawn(prefix, db, op, None)
        .map_err(|e| format!("{result}Coordinator failed to start: {e}"))?;
    // The short-lived CLI exits immediately. A long-lived MCP host must reap
    // its coordinators even if the client never requests another result.
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(result)
}

fn decoder(a: &Attempt) -> Result<Box<dyn knowledge_architect_agents::Decoder>, String> {
    let expected = a
        .binding
        .confirmed
        .clone()
        .or_else(|| a.binding.requested.clone());
    match a.binding.harness.as_str() {
        "claude" => Ok(knowledge_architect_claude::decoder(expected)),
        "codex" => Ok(knowledge_architect_codex::decoder(expected)),
        _ => Err("unknown capture format".into()),
    }
}

pub(in crate::cli) fn internal(
    manifest: &Manifest,
    prefix: &[&str],
    operation: String,
    runner: Option<String>,
) -> Result<(), String> {
    let op = OperationId(operation);
    let mut db = Store::open(manifest.root())?;
    if let Some(id) = runner {
        let id: AttemptId = serde_json::from_str(&id).map_err(|e| e.to_string())?;
        let target = db
            .attempts(&op)?
            .into_iter()
            .find(|a| a.id == id)
            .ok_or("unknown attempt")?
            .request
            .target;
        let worker = Workers::single(manifest, &target.harness, &target.model, false)?;
        let result =
            investigations::run_one(&mut db, &op, &id, &worker, Duration::from_secs(900), prefix);
        db.notify(&op);
        publish::offer(manifest.root(), &db, &op, Some(&id));
        result
    } else {
        let reader = Store::existing(manifest.root())?.ok_or("missing execution store")?;
        let result = investigations::coordinate(
            &mut db,
            &op,
            |id| spawn(prefix, &reader, &op, Some(id)),
            decoder,
        );
        publish::offer(manifest.root(), &db, &op, None);
        result
    }
}
