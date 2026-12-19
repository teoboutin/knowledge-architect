use super::*;
use std::num::NonZeroU32;

/// Only a committed acquisition permits this runner to proceed.
#[derive(Debug, PartialEq, Eq)]
#[must_use]
pub enum Claim {
    /// This runner owns the attempt.
    Acquired,
    /// Retry after another attempt releases capacity.
    Queued,
    /// This operation has been cancelled.
    Cancelled,
}

impl Store {
    /// Set the shared clone limit. A reduction leaves existing workers alone.
    ///
    /// # Errors
    /// SQLite cannot persist the limit.
    pub fn set_capacity(&self, workers: NonZeroU32) -> Result<(), String> {
        self.db
            .execute("UPDATE capacity SET workers=?", [workers.get()])
            .map_err(message)?;
        Ok(())
    }

    /// Apply an additional operation limit, bounded by the clone limit.
    ///
    /// # Errors
    /// Unknown operation or failed update.
    pub fn limit(
        &self,
        operation: &OperationId,
        workers: Option<NonZeroU32>,
    ) -> Result<(), String> {
        if self
            .db
            .execute(
                "UPDATE operations SET workers=? WHERE id=? AND project=?",
                params![workers.map(NonZeroU32::get), operation.0, self.project],
            )
            .map_err(message)?
            != 1
        {
            return Err("unknown operation".into());
        }
        Ok(())
    }

    /// Prevent new claims and notify running workers to stop. Claims stay occupied
    /// until supervision establishes termination and releases any lease.
    ///
    /// # Errors
    /// Unknown operation or failed update.
    pub fn cancel(&self, operation: &OperationId) -> Result<(), String> {
        if self
            .db
            .execute(
                "UPDATE operations SET cancelled=1 WHERE id=? AND project=?",
                params![operation.0, self.project],
            )
            .map_err(message)?
            != 1
        {
            return Err("unknown operation".into());
        }
        Ok(())
    }

    /// Check for cancellation before dispatch and during supervision.
    ///
    /// # Errors
    /// Unknown operation or unreadable state.
    pub fn cancelled(&self, operation: &OperationId) -> Result<bool, String> {
        self.db
            .query_row(
                "SELECT cancelled FROM operations WHERE id=? AND project=?",
                params![operation.0, self.project],
                |r| r.get(0),
            )
            .map_err(message)
    }

    /// Reserve capacity and a unique supervisor before launch.
    ///
    /// # Errors
    /// Attempt unavailable or commit uncertain. Reconcile before retry.
    pub fn claim(&self, id: &AttemptId, runner: &str, scope: &str) -> Result<Claim, String> {
        let tx = rusqlite::Transaction::new_unchecked(&self.db, TransactionBehavior::Immediate)
            .map_err(message)?;
        let result = self.claim_in(&tx, id, runner, scope)?;
        tx.commit().map_err(message)?;
        Ok(result)
    }

    pub(super) fn claim_in(
        &self,
        tx: &rusqlite::Transaction<'_>,
        id: &AttemptId,
        runner: &str,
        scope: &str,
    ) -> Result<Claim, String> {
        if runner.is_empty() || scope.is_empty() {
            return Err("missing runner or supervision identity".into());
        }
        let (cancelled, full):(bool,bool)=tx.query_row(
            "SELECT o.cancelled, (SELECT count(*) FROM occupied_workers)>=capacity.workers OR
              (o.workers IS NOT NULL AND (SELECT count(*) FROM occupied_workers WHERE operation=o.id)>=o.workers)
             FROM attempts a JOIN conversations c ON c.id=a.conversation JOIN operations o ON o.id=c.operation
             CROSS JOIN capacity WHERE a.conversation=? AND a.position=? AND a.number=? AND o.project=? AND a.runner IS NULL",
            params![id.exchange.conversation.0,id.exchange.position,id.number,self.project],|r|Ok((r.get(0)?,r.get(1)?)))
            .optional().map_err(message)?.ok_or("attempt absent or already claimed, reconcile before retry")?;
        if cancelled {
            return Ok(Claim::Cancelled);
        }
        if full {
            return Ok(Claim::Queued);
        }
        let sql = "UPDATE attempts SET runner=?,scope=?,claimed=unixepoch()
            WHERE conversation=? AND position=? AND number=? AND runner IS NULL AND conversation IN
            (SELECT c.id FROM conversations c JOIN operations o ON c.operation=o.id WHERE o.project=?)";
        let changed = tx
            .execute(
                sql,
                params![
                    runner,
                    scope,
                    id.exchange.conversation.0,
                    id.exchange.position,
                    id.number,
                    self.project
                ],
            )
            .map_err(message)?;
        if changed != 1 {
            return Err("attempt absent or already claimed, reconcile before retry".into());
        }
        Ok(Claim::Acquired)
    }
}

impl Store {
    /// Estimate how many runners to start. Every runner still claims atomically.
    ///
    /// # Errors
    /// The operation or its current capacity cannot be read.
    pub fn available(&self, operation: &OperationId) -> Result<u32, String> {
        self.db.query_row(
            "SELECT CASE WHEN o.cancelled THEN 0 ELSE max(0,min(
                capacity.workers - (SELECT count(*) FROM occupied_workers),
                coalesce(o.workers,capacity.workers) - (SELECT count(*) FROM occupied_workers WHERE operation=o.id)
            )) END FROM operations o CROSS JOIN capacity WHERE o.project=? AND o.id=?",
            params![self.project,operation.0],|row|row.get(0)
        ).map_err(message)
    }
}
