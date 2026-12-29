//! The commands behind `klarch worktree`. They share one pool among all worktrees of a clone. An
//! agent leases a slot of it, which is a permanent checkout with a detached HEAD, and a session
//! makes a feature worktree in it.
//!
//! - [`take`] leases a slot to each agent it names, all at one commit, and gives each a scratch
//!   directory. It resets the slots, so what their last holders left there is gone, except for the
//!   build in `target/`.
//! - [`release`] ends the leases. It leaves the slots and the scratch directories as they are, and
//!   warns about programs that still work in a slot.
//! - [`list`] shows each slot and each take, and changes nothing in the pool.
//! - [`prune`] removes free slots and scratch directories that nobody used for a number of days.
//! - [`feature`] makes a worktree on a new branch. No command here lists or removes one.
//!
//! [`feature_path`] tells where the worktree of a branch is, or would be.
//!
//! Internal: only knowledge-architect's own crates use this library, and its API may change in any
//! release without an entry in its changelog. A project depends on `knowledge-architect` instead.
//! What a crate of the consumer interface re-exports is the exception, per
//! `design@knowledge-architect@this-repository-s-consumer-interface`.
//!
//! A command takes the project's root, prints nothing except that it waits, and returns what it did, per
//! `design@knowledge-architect@a-typed-command-returns-its-outcome`. [`render`] has a function for
//! each command that prints this and gives the exit code. Every command refuses to run while
//! `GIT_INDEX_FILE` is set.
//!
//! [`take`] and [`feature`] ask for two ignore rules before they write, one for the pool in the
//! `.gitignore` of the principal checkout, and one for `target/` in the project or the clone. The
//! refusal names the missing one.
//!
//! A command starts with `Turn::wait` before it reads the pool, so that no other changes it meanwhile.
//!
//! Read the clock in the public function and pass the time on. The tests age a lease by passing a
//! later time.
//!
//! Where everything lies is `design@worktree-pool@pool-location`.
//!
//! ```no_run
//! use knowledge_architect_worktree_pool::{parse_agent, render, take, TakeArgs};
//!
//! let root = std::path::Path::new(".");
//! let args = TakeArgs {
//!     agents: vec![parse_agent("code-claims")?, parse_agent("adversarial-1")?],
//!     at: None,
//! };
//! let code = render::take(root, take(root, &args), false)?;
//! # let _ = code;
//! # Ok::<(), String>(())
//! ```

// Keep the modules private and re-export below what a caller needs, per
// `design@knowledge-architect@api-facade`. This lint refuses a `pub` item that nobody can reach.
#![warn(unreachable_pub)]

// Cargo rebuilds a crate when a variable it reads changes, so this line ties the build to its
// checkout, per `design@knowledge-architect@a-build-is-tied-to-its-checkout`. Only this
// repository's Cargo configuration sets the variable.
const _: Option<&str> = option_env!("KNOWLEDGE_ARCHITECT_CHECKOUT");

mod agent;
mod feature;
mod lease;
mod list;
mod output;
mod pool;
mod processes;
mod prune;
mod release;
pub mod render;
mod take;
mod target_rule;
#[cfg(test)]
mod test_support;
mod time;
mod turn;
mod unrecorded;

pub use agent::parse_agent;
pub use feature::{feature, feature_path, FeatureArgs, Made};
pub use list::{list, LeaseShown, Listing, SlotRow, TakeRow};
pub use prune::{prune, Planned, PruneArgs, Pruned};
pub use release::{release, Ended, ReleaseArgs, Released};
pub use take::{take, Leased, TakeArgs, Taken};
pub use time::parse_take_id;

/// What [`take`] or [`release`] did. The warnings are there also when it failed, since one of them
/// can say why.
#[derive(Clone, Debug, PartialEq, Eq)]
#[must_use]
pub struct Warned<T> {
    /// What the caller should hear of, each without a final line break.
    pub warnings: Vec<String>,
    /// The result, or why there is none.
    pub result: Result<T, String>,
}

impl<T> Warned<T> {
    pub(crate) fn collect(run: impl FnOnce(&mut Vec<String>) -> Result<T, String>) -> Self {
        let mut warnings = Vec::new();
        let result = run(&mut warnings);
        Warned { warnings, result }
    }
}

/// The directory in a worktree's Git directory where `cargo x mutate` keeps its record. `take`
/// deletes it, since releasing a slot gives it up. Rename it together with `record_dir` in
/// `path@mutate@src/harness.rs`.
const MUTATE_RECORD: &str = "knowledge-architect-mutate";

/// The directory of this crate's source, as it was when the crate was built.
///
/// A program that links this library passes it to the checker, which then reads the strings in this
/// source as data, per `design@check@checker-directories-are-compiled-in`. In a program built from
/// the published crate the directory lies outside the checked project and changes nothing.
pub fn component_dir() -> std::path::PathBuf {
    std::path::PathBuf::from(CRATE_DIR)
}

/// The same directory as [`component_dir`]. A program compares it with the project it runs in, to
/// refuse a build that came from another checkout, per `design@check@a-foreign-build-is-refused`.
pub const CRATE_DIR: &str = env!("CARGO_MANIFEST_DIR");

/// The name of this package.
pub const PACKAGE: &str = env!("CARGO_PKG_NAME");

#[cfg(test)]
mod tests {
    /// If the two names differ, `take` leaves the record of a mutation in the slot it hands out.
    /// The published crate has no `mutate` beside it, and the test then checks nothing.
    #[test]
    fn the_mutation_record_is_the_name_the_mutation_harness_asks_for() {
        let ours = |dir: &&std::path::Path| {
            std::fs::read_to_string(dir.join("knowledge-architect.toml"))
                .is_ok_and(|text| text.contains("\nname = \"knowledge-architect\"\n"))
        };
        let package = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let Some(root) = package.ancestors().find(ours) else {
            return;
        };
        let harness = root.join("crates/mutate/src/harness.rs");
        let source = std::fs::read_to_string(&harness).expect("the mutation harness is there");
        let asked = format!("\"--git-path\", \"{}\"", super::MUTATE_RECORD);
        assert!(
            source.contains(&asked),
            "{} asks no `{asked}`",
            harness.display()
        );
    }
}
