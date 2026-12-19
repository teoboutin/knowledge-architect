//! Linux supervision for one durable attempt. Only the owner of a fresh
//! reservation can launch. Recovery can observe or stop an existing scope.
use super::*;
use knowledge_architect_agents::{Decoder, Event, Prepared};
use std::fs;
use std::os::linux::net::SocketAddrExt;
use std::os::unix::net::{SocketAddr, UnixDatagram};
use std::path::PathBuf;
use std::time::{Duration, Instant};
mod capture;
mod checkout;
pub use checkout::Attachments;
mod scope;

const LIMIT: usize = 16 * 1024 * 1024;
const TICK: Duration = Duration::from_millis(100);

/// Outcome of trying to reserve one worker.
#[must_use]
pub enum Reservation {
    /// Capacity is occupied.
    Queued,
    /// Cancellation preceded this claim.
    Cancelled,
    /// Permission for one invocation.
    Ready(Runner),
}

/// Use one short-lived runner process per attempt. It must exit on error
/// so recovery can exclude launch by this runner.
/// Single-use permission. Dropping this leaves the claim for reconciliation.
pub struct Runner(Run);

struct Run {
    operation: OperationId,
    id: AttemptId,
    owner: scope::Identity,
    unit: String,
    dir: PathBuf,
}

fn attempt(db: &Store, operation: &OperationId, id: &AttemptId) -> Result<Attempt, String> {
    db.attempts(operation)?
        .into_iter()
        .find(|a| &a.id == id)
        .ok_or_else(|| "unknown attempt".into())
}

fn directory(db: &Store, unit: &str) -> Result<PathBuf, String> {
    let key = unit
        .strip_prefix("klarch-")
        .and_then(|s| s.strip_suffix(".scope"))
        .ok_or("unknown scope")?;
    if key.len() != 32 || !key.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("invalid unit".into());
    }
    let root = db.location.directory().join("captures");
    match fs::create_dir(&root) {
        Ok(()) => (),
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => (),
        Err(e) => return Err(message(e)),
    }
    if !root.symlink_metadata().map_err(message)?.is_dir() {
        return Err("redirected capture root".into());
    }
    Ok(root.join(unit))
}

/// Check the user manager and claim a worker before acquiring a lease.
///
/// # Errors
/// Missing manager, stale attempt or storage failure. Inspect before retrying.
pub fn reserve(db: &Store, operation: &OperationId, id: &AttemptId) -> Result<Reservation, String> {
    let owner = scope::Identity::current()?;
    attempt(db, operation, id)?;
    let unit = format!("klarch-{}.scope", db.conversation_id()?.0);
    let dir = directory(db, &unit)?;
    match db.claim(id, &serde_json::to_string(&owner).map_err(message)?, &unit)? {
        Claim::Queued => Ok(Reservation::Queued),
        Claim::Cancelled => Ok(Reservation::Cancelled),
        Claim::Acquired => {
            fs::create_dir(&dir).map_err(message)?;
            Ok(Reservation::Ready(Runner(Run {
                operation: operation.clone(),
                id: id.clone(),
                owner,
                unit,
                dir,
            })))
        }
    }
}

impl Run {
    fn save(&self, db: &mut Store, name: &str, fact: Fact) -> Result<(), String> {
        db.observe(
            &self.id,
            &self.unit,
            &Observation {
                identity: name.into(),
                fact,
            },
        )
    }

    fn collect(
        &self,
        db: &mut Store,
        stream: capture::Stream,
        decoder: &mut dyn Decoder,
        receipt: &Receipt,
    ) -> Result<(), String> {
        stream.drain(self, db, decoder)?;
        self.attachments(db)?;
        self.save(
            db,
            "stopped",
            Fact::Stopped("runner excluded and worker scope inactive".into()),
        )?;
        db.finish(&self.id, &self.unit, receipt)?;
        self.release(db)
    }

    fn wait_idle(&self) -> Result<bool, String> {
        for _ in 0..10 {
            if self.owner.inactive(&self.unit)? {
                return Ok(true);
            }
            std::thread::sleep(TICK);
        }
        Ok(false)
    }
}

impl Runner {
    /// Supervision identity recorded with the claim.
    pub fn unit(&self) -> &str {
        &self.0.unit
    }

    /// Run one freshly prepared invocation and drain it when safe.
    ///
    /// # Errors
    /// An uncertain outcome requires inspection. Retain the lease.
    pub fn execute(
        self,
        db: &mut Store,
        prepared: Prepared,
        timeout: Duration,
    ) -> Result<(), String> {
        self.execute_after(db, prepared, timeout, None)
    }

    /// Optionally run a caller-selected Bash command in this attempt's checkout
    /// before the worker. Preparation shares the worker scope and time budget.
    ///
    /// # Errors
    /// As for execute. A failed prerequisite prevents the provider call.
    pub fn execute_after(
        self,
        db: &mut Store,
        mut prepared: Prepared,
        timeout: Duration,
        preparation: Option<(&Path, &str)>,
    ) -> Result<(), String> {
        let run = self.0;
        let old = attempt(db, &run.operation, &run.id)?;
        if let Some(expected) = &prepared.expected {
            if old.binding.confirmed.is_none() {
                run.save(db, "requested", Fact::Requested(expected.clone()))?;
            } else if old.binding.confirmed.as_ref() != Some(expected) {
                return Runner(run).refuse(db, "wrong continuation".into());
            }
        }
        let prompt = db.put(prepared.input.as_bytes())?;
        run.save(db, "prompt", Fact::Capture("prompt".into(), prompt))?;
        let mut stream = capture::Stream::default();
        let start = Instant::now();
        let mut receipt = Receipt {
            code: None,
            detail: None,
        };
        let launch = if db.cancelled(&run.operation)? {
            Err("cancelled before launch".into())
        } else {
            let lock = db
                .diagnostics(&run.operation)?
                .with_extension("preparation");
            scope::launch(&run.unit, &run.dir, &prepared, timeout, &lock, preparation)
        };
        match launch {
            Err(error) => receipt.detail = Some(error),
            Ok(mut child) => loop {
                if let Some(status) = child.try_wait().map_err(message)? {
                    receipt.code = status.code();
                    if let Some(signal) = std::os::unix::process::ExitStatusExt::signal(&status) {
                        let reason = receipt.detail.map(|s| format!("{s}, ")).unwrap_or_default();
                        receipt.detail = Some(format!("{reason}signal {signal}"));
                    }
                    break;
                }
                stream.poll(&run, db, prepared.decoder.as_mut())?;
                if receipt.detail.is_none() {
                    let reason = if db.cancelled(&run.operation)? {
                        Some("cancelled")
                    } else if start.elapsed() >= timeout {
                        Some("timed out")
                    } else {
                        None
                    };
                    if let Some(reason) = reason {
                        scope::revoke(&run.dir)?;
                        scope::stop(&run.unit)?;
                        receipt.detail = Some(reason.into());
                    }
                }
                std::thread::sleep(TICK);
            },
        }
        scope::revoke(&run.dir)?;
        let exit = db.put(&encode(&receipt)?)?;
        run.save(db, "exit", Fact::Capture("exit".into(), exit))?;
        if !run.wait_idle()? {
            stream.poll(&run, db, prepared.decoder.as_mut())?;
            return Err(format!(
                "{} still active, retain checkout and reconcile",
                run.unit
            ));
        }
        run.collect(db, stream, prepared.decoder.as_mut(), &receipt)
    }
}

/// Recover only after excluding the original runner. Replay the bounded files
/// through a fresh decoder for this invocation. Never execute a stored command.
///
/// Returns pending while the worker scope can still write. Keep the
/// lease and poll again even if there are no other runners left.
///
/// # Errors
/// A live runner, missing evidence or interrupted collection.
pub fn reconcile(
    db: &mut Store,
    operation: &OperationId,
    id: &AttemptId,
    decoder: &mut dyn Decoder,
) -> Result<std::task::Poll<()>, String> {
    use std::task::Poll;
    let old = attempt(db, operation, id)?;
    let (runner, unit) = old.claim.ok_or("unclaimed attempt")?;
    let owner: scope::Identity = serde_json::from_str(&runner).map_err(message)?;
    if !owner.runner_gone()? {
        return Err("runner can still launch".into());
    }
    let dir = directory(db, &unit)?;
    if let Ok(meta) = dir.symlink_metadata() {
        if !meta.is_dir() {
            return Err("redirected capture directory".into());
        }
    }
    scope::revoke(&dir)?;
    let run = Run {
        operation: operation.clone(),
        id: id.clone(),
        owner,
        unit,
        dir,
    };
    if !run.owner.inactive(&run.unit)? {
        if db.cancelled(operation)? {
            scope::stop(&run.unit)?;
        }
        return Ok(Poll::Pending);
    }
    if old.receipt.is_some() {
        return run.release(db).map(Poll::Ready);
    }
    run.recover_take(db)?;
    let mut receipt = Receipt {
        code: None,
        detail: Some("runner lost, exit unknown".into()),
    };
    for observation in old.observations {
        if let Fact::Capture(name, artifact) = observation.fact {
            if name == "exit" {
                receipt = decode(&db.read(&artifact)?)?;
            }
        }
    }
    run.collect(db, capture::Stream::default(), decoder, &receipt)
        .map(Poll::Ready)
}

/// Holds the single coordinator position for an operation. Rust opens the
/// file close-on-exec, so independent runner processes cannot keep it alive.
#[must_use]
pub struct Coordinator(fs::File, UnixDatagram);

fn address(op: &OperationId) -> Result<SocketAddr, String> {
    SocketAddr::from_abstract_name(format!("klarch-{}", op.0)).map_err(message)
}

impl Store {
    /// Elect a coordinator before starting any children. Inspecting its
    /// checkpoint first ensures compatibility and project ownership.
    ///
    /// # Errors
    /// Unknown operation, incompatible checkpoint or unavailable local lock.
    pub fn coordinate<D: Driver>(&self, op: &OperationId) -> Result<Option<Coordinator>, String> {
        self.checkpoint::<D>(op)?;
        if op.0.len() != 32 || !op.0.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err("invalid operation id".into());
        }
        let path = self
            .location
            .directory()
            .join(format!("coordinator-{}.lock", op.0));
        let file = fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(false)
            .open(path)
            .map_err(message)?;
        match file.try_lock() {
            Ok(()) => {
                let notify = UnixDatagram::bind_addr(&address(op)?).map_err(message)?;
                notify
                    .set_read_timeout(Some(Duration::from_millis(500)))
                    .map_err(message)?;
                Ok(Some(Coordinator(file, notify)))
            }
            Err(fs::TryLockError::WouldBlock) => Ok(None),
            Err(error) => Err(message(error)),
        }
    }
}

impl Coordinator {
    /// Wait for a runner or caller, with a periodic check for lost wakeups.
    pub fn wait(&self) {
        let _ = self.1.recv(&mut [0u8]);
    }

    /// Surrender ownership before checking once more for concurrent input.
    ///
    /// # Errors
    /// The operating system could not unlock the operation.
    pub fn release(self) -> Result<(), String> {
        drop(self.1);
        self.0.unlock().map_err(message)
    }
}

impl Runner {
    /// Report a failure preparing an unlaunched attempt.
    ///
    /// # Errors
    /// The pool still needs reconciliation or storage failed.
    pub fn refuse(self, db: &mut Store, reason: String) -> Result<(), String> {
        let run = self.0;
        run.recover_take(db)?;
        run.save(
            db,
            "stopped",
            Fact::Stopped("runner refused before starting a worker".into()),
        )?;
        db.finish(
            &run.id,
            &run.unit,
            &Receipt {
                code: None,
                detail: Some(reason),
            },
        )?;
        run.release(db)
    }
}

/// Check whether an interrupted coordinator's runner could still launch.
///
/// # Errors
/// Invalid or unreadable local process identity.
pub fn runner_gone(attempt: &Attempt) -> Result<bool, String> {
    let (runner, _) = attempt.claim.as_ref().ok_or("attempt is still queued")?;
    let owner: scope::Identity = serde_json::from_str(runner).map_err(message)?;
    owner.runner_gone()
}

impl Store {
    /// Return the local diagnostics path for a known operation.
    ///
    /// # Errors
    /// Invalid or foreign operation identity.
    pub fn diagnostics(&self, op: &OperationId) -> Result<PathBuf, String> {
        self.cancelled(op)?;
        if op.0.len() != 32 || !op.0.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err("invalid operation id".into());
        }
        Ok(self
            .location
            .directory()
            .join(format!("coordinator-{}.log", op.0)))
    }
}

impl Store {
    /// Observe the notification endpoint. Taking even a shared lock
    /// here could prevent a coordinator from acquiring its exclusive slot.
    ///
    /// # Errors
    /// Invalid operation or unavailable local socket support.
    pub fn coordinating(&self, op: &OperationId) -> Result<bool, String> {
        self.diagnostics(op)?;
        let socket = UnixDatagram::unbound().map_err(message)?;
        match socket.connect_addr(&address(op)?) {
            Ok(()) => Ok(true),
            Err(error)
                if matches!(
                    error.kind(),
                    std::io::ErrorKind::ConnectionRefused | std::io::ErrorKind::NotFound
                ) =>
            {
                Ok(false)
            }
            Err(error) => Err(message(error)),
        }
    }

    /// A best-effort wakeup carries no decisions. A missing notification
    /// only delays the coordinator's next read of the database.
    pub fn notify(&self, op: &OperationId) {
        if let (Ok(socket), Ok(endpoint)) = (UnixDatagram::unbound(), address(op)) {
            if socket.set_nonblocking(true).is_ok() {
                let _ = socket.send_to_addr(&[1], &endpoint);
            }
        }
    }
}
