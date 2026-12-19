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
