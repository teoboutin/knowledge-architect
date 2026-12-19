//! Name the lease from the committed scope so even a runner lost in
//! allocation leaves a discoverable take.
use super::*;
use knowledge_architect_agents::WorkerEnvironment;
use knowledge_architect_worktree_pool::{
    lease, parse_agent, release_take, worker_leases, WorkerLease,
};

impl Run {
    fn worker(&self) -> &str {
        self.unit.trim_end_matches(".scope")
    }

    fn held(&self, db: &Store) -> Result<Option<WorkerLease>, String> {
        let mut found = worker_leases(&db.checkout, self.worker())?;
        if found.len() > 1 {
            return Err(format!("ambiguous checkout leases: {found:?}"));
        }
        Ok(found.pop())
    }

    pub(super) fn recover_take(&self, db: &mut Store) -> Result<(), String> {
        if let Some(held) = self.held(db)? {
            let saved = attempt(db, &self.operation, &self.id)?;
            if !saved
                .observations
                .iter()
                .any(|o| matches!(&o.fact,Fact::Acquired(take) if take==&held.take))
            {
                return Err(format!("allocation interrupted before checkout delivery. Verify Git has finished preparing slot {} before releasing take {} and reconciling again",held.slot,held.take));
            }
        }
        Ok(())
    }

    pub(super) fn release(&self, db: &mut Store) -> Result<(), String> {
        let saved = attempt(db, &self.operation, &self.id)?;
        let Some(take) = saved.observations.iter().find_map(|o| match &o.fact {
            Fact::Acquired(take) => Some(take.clone()),
            _ => None,
        }) else {
            return Ok(());
        };
        if !saved
            .observations
            .iter()
            .any(|o| matches!(o.fact, Fact::Stopped(_)))
        {
            return Err("cannot release while worker may still be active".into());
        }
        // Recovery can be requested by multiple coordinators. Serialize the
        // physical unlock, including a retry after the unlock but before its receipt.
        let guard = fs::File::open(&self.dir).map_err(message)?;
        guard.lock().map_err(message)?;
        if let Some(held) = self.held(db)? {
            if held.take != take {
                return Err("checkout lease changed, inspect the pool".into());
            }
            release_take(&db.checkout, &take, &[held.slot])?;
        }
        self.save(db, "released", Fact::Released(take))
    }
}

impl Runner {
    /// Acquire a permanent slot at the exact requested commit. Its build
    /// cache survives release. Scratch is separate for each take.
    ///
    /// # Errors
    /// A cancelled, duplicate or unpinned request, lease failure or storage error.
    pub fn checkout(
        &mut self,
        db: &mut Store,
        kind: Option<&str>,
    ) -> Result<(WorkerEnvironment, Vec<String>), String> {
        let run = &self.0;
        let old = attempt(db, &run.operation, &run.id)?;
        if old.claim.as_ref().map(|(_, scope)| scope) != Some(&run.unit)
            || db.cancelled(&run.operation)?
        {
            return Err("missing or cancelled claim".into());
        }
        if old
            .observations
            .iter()
            .any(|o| matches!(o.fact, Fact::Acquired(_)))
            || run.held(db)?.is_some()
        {
            return Err("attempt already leased a checkout".into());
        }
        let subject = old.request.subject.to_ascii_lowercase();
        if !matches!(subject.len(), 40 | 64) || !subject.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err("worker needs an exact commit".into());
        }
        let agent = match kind {
            Some(kind) => parse_agent(&format!("{}={kind}", run.worker()))?,
            None => parse_agent(run.worker())?,
        };
        let outcome = lease(&db.checkout, vec![agent], Some(subject.clone()));
        let taken = outcome
            .result
            .map_err(|e| format!("{e} {:?}", outcome.warnings))?;
        run.save(db, "lease", Fact::Acquired(taken.take))?;
        if taken.commit != subject {
            return Err("checkout does not match the requested commit".into());
        }
        let slot = taken
            .slots
            .into_iter()
            .next()
            .ok_or("missing worker checkout")?;
        let location = db.put(&encode(&(
            slot.slot,
            &slot.scratch,
            &slot.path,
            &slot.target,
        ))?)?;
        run.save(db, "checkout", Fact::Capture("checkout".into(), location))?;
        Ok((
            WorkerEnvironment {
                checkout: slot.path,
                scratch: slot.scratch,
                target: slot.target,
            },
            outcome.warnings,
        ))
    }
}

/// Snapshot of voluntary attachments published together after the scope stops.
#[derive(Default, Serialize, Deserialize)]
pub struct Attachments {
    /// Original relative names and immutable file contents.
    pub files: std::collections::BTreeMap<String, Artifact>,
    /// Missing or omitted files do not invalidate the worker's text.
    pub gaps: Vec<String>,
}

impl Attachments {
    /// Read the published inventory without consulting a former scratch directory.
    ///
    /// # Errors
    /// The saved inventory is damaged or unavailable.
    pub fn load(db: &Store, saved: &Attempt) -> Result<Option<Self>, String> {
        saved
            .observations
            .iter()
            .find_map(|o| match &o.fact {
                Fact::Capture(name, id) if name == "supplements" => Some(id),
                _ => None,
            })
            .map(|id| decode(&db.read(id)?))
            .transpose()
    }
}

impl Run {
    pub(super) fn attachments(&self, db: &mut Store) -> Result<(), String> {
        let saved = attempt(db, &self.operation, &self.id)?;
        if saved
            .observations
            .iter()
            .any(|o| o.identity == "supplements")
        {
            return Ok(());
        }
        let Some(location) = saved.observations.iter().find_map(|o| match &o.fact {
            Fact::Capture(name, id) if name == "checkout" => Some(id),
            _ => None,
        }) else {
            return Ok(());
        };
        let (_, scratch, _, _): (serde_json::Value, PathBuf, PathBuf, PathBuf) =
            decode(&db.read(location)?)?;
        for o in &saved.observations {
            if let Fact::Capture(label, id) = &o.fact {
                if let Some(name) = label.strip_prefix("expected/") {
                    let identity = format!("draft/{name}");
                    if saved.observations.iter().any(|o| o.identity == identity) {
                        continue;
                    }
                    let output: knowledge_architect_agents::OutputFile = decode(&db.read(id)?)?;
                    let fact = match output.collect(
                        &scratch,
                        knowledge_architect_agents::DRAFT_LIMIT,
                        |_| Ok(()),
                    ) {
                        Ok(draft) => Fact::Capture(identity.clone(), db.put(&draft.bytes)?),
                        Err(error) => Fact::Gap(format!("missing draft {name}: {error}")),
                    };
                    self.save(db, &identity, fact)?;
                }
            }
        }
        let found = knowledge_architect_agents::Supplements::collect(&scratch, LIMIT, 512);
        let mut inventory = Attachments {
            gaps: found.gaps,
            ..Attachments::default()
        };
        for (path, bytes) in found.files {
            if let Some(name) = path.to_str() {
                inventory.files.insert(name.into(), db.put(&bytes)?);
            } else {
                inventory
                    .gaps
                    .push(format!("Non-UTF8 supplement name {path:?}"));
            }
        }
        let id = db.put(&encode(&inventory)?)?;
        self.save(db, "supplements", Fact::Capture("supplements".into(), id))
    }
}

impl Runner {
    /// Preserve the required file location across runner loss. The driver
    /// evaluates the collected bytes independently of any worker claim.
    ///
    /// # Errors
    /// Unrepresentable file name or storage failure.
    pub fn expect_output(
        &self,
        db: &mut Store,
        output: &knowledge_architect_agents::OutputFile,
    ) -> Result<(), String> {
        let name = format!(
            "expected/{}",
            output.path.to_str().ok_or("non-UTF8 output name")?
        );
        let id = db.put(&encode(output)?)?;
        self.0.save(db, &name, Fact::Capture(name.clone(), id))
    }
}
