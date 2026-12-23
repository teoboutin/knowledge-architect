//! The text of a lease and the age at which a take reports its holder.

use crate::time::utc_time;

/// The age past which [`crate::take`] reports a lease, with its holder: longer than any review or
/// audit pass the pool was designed on, so a lease this old was most likely left by a session that
/// ended without its `release`.
pub(crate) const STALE_LEASE_SECONDS: u64 = 24 * 60 * 60;

/// What a slot's lock file holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Lease {
    /// A lease a `take` wrote.
    Pool(Holder),
    /// A lock another tool wrote, such as `git worktree lock`, whose text this is.
    Other(String),
}

/// The holder of a lease a `take` wrote: its take id, the agent's name and the time of the take.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Holder {
    pub(crate) take: String,
    pub(crate) agent: String,
    /// Seconds since the Unix epoch.
    pub(crate) time: u64,
}

impl Holder {
    /// The text of the lock file: three lines a person reads as they are, beside git's own
    /// `git worktree list -v` and `--porcelain`, which print it as the lock's reason.
    pub(crate) fn text(&self) -> String {
        format!(
            "klarch worktree take {}\nagent {}\ntime {}\n",
            self.take, self.agent, self.time
        )
    }

    pub(crate) fn parse(text: &str) -> Option<Holder> {
        let mut lines = text.lines();
        let take = lines.next()?.strip_prefix("klarch worktree take ")?;
        let agent = lines.next()?.strip_prefix("agent ")?;
        let time = lines.next()?.strip_prefix("time ")?.parse().ok()?;
        Some(Holder {
            take: crate::parse_take_id(take).ok()?,
            agent: agent.to_string(),
            time,
        })
    }

    /// How the holder reads in a message: its take, its agent and its time.
    pub(crate) fn shown(&self) -> String {
        format!(
            "take {}, agent {}, since {}",
            self.take,
            self.agent,
            utc_time(self.time)
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The claim: a lease's text reads back as the holder that wrote it, and a lock another tool
    /// wrote reads as no holder of the pool. Mutation checked, in `Holder::parse`:
    /// `strip_prefix("agent ")` made `strip_prefix("agent")`. Accepting the raw take
    /// without `parse_take_id` also failed on a path outside the pool.
    #[test]
    fn a_holder_reads_back_from_its_text() {
        let holder = Holder {
            take: "20261205-101530-2".to_string(),
            agent: "code-claims".to_string(),
            time: 1_796_465_730,
        };
        assert_eq!(Holder::parse(&holder.text()), Some(holder));
        assert_eq!(Holder::parse("locked by hand\n"), None);
        assert_eq!(
            Holder::parse("klarch worktree take ../outside\nagent a\ntime 1\n"),
            None
        );
    }
}
