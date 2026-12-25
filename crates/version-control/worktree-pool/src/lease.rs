//! What a lease says, and the age from which `take` warns about one.

use crate::time::utc_time;

/// [`crate::take`] warns about a lease older than this. Why 24 hours is
/// `design@worktree-pool@no-timeout-frees-a-lease`. The warning itself and the documentation of
/// `take` name the number too.
pub(crate) const STALE_LEASE_SECONDS: u64 = 24 * 60 * 60;

/// What the lock file of a slot holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Lease {
    /// Written by a `take`.
    Pool(Holder),
    /// Any other text, such as the reason that someone gave to `git worktree lock`.
    Other(String),
}

/// The take and the agent that hold a slot, and when the take was made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Holder {
    pub(crate) take: String,
    pub(crate) agent: String,
    /// Seconds since the Unix epoch.
    pub(crate) time: u64,
}

impl Holder {
    /// The text of the lock file. Git prints it as the reason in `git worktree list -v`, so a
    /// person can read it.
    ///
    /// Change it only so that [`Holder::parse`] still reads what an earlier version wrote.
    /// Otherwise a lease from before the update counts as another tool's, and only `release
    /// --force` ends it.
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

    /// The holder as a message names it.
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

    /// A take id read from the file becomes part of a path, so a text with another shape of id must
    /// not count as a lease of the pool.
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
