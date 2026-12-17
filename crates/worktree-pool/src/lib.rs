//! The worktrees a clone keeps under git's common directory, a pool of permanent detached
//! worktrees and the feature worktrees, as a library: the logic of the command `klarch worktree`,
//! behind one typed function per verb with no argument parser in it.
//!
//! Internal: knowledge-architect's own crates use this library, and it is not intended for use
//! outside knowledge-architect. Its API, except an item a crate in the consumer interface
//! re-exports, may change in any release, with no entry in its changelog, per
//! `design@knowledge-architect@this-repository-s-consumer-interface`.
//!
//! The pool sits under git's common directory, `<common>/klarch/`: each slot is a linked worktree,
//! `worktrees/<n>`, `<n>` a number from 1; each slot's own state is `slots/<n>`; each take's record
//! is `takes/<take id>`; each agent of a take gets the scratch directory
//! `scratch/<take id>/<agent>/`, which the take makes holding a `Cargo.toml` of a workspace of its
//! own, so a package made under it joins no workspace of the main checkout; and each feature worktree is `features/<name>`. git walks no file of its common directory, so the pool needs no
//! ignore rule, and `cargo clean` does not reach it.
//!
//! - [`take`] leases one slot per agent named, at one commit, and prints for each its slot, its
//!   target directory, its scratch directory and a build job count. A slot whose tracked files
//!   differ from its HEAD, whose git directory holds a mutation record of `cargo x mutate`, or
//!   that holds a commit no ref reaches past the commit its last take detached it at, is skipped
//!   and reported; every other slot is detached at the commit, and its untracked files that
//!   no ignore rule covers are deleted, while every ignored file stays, its `target/` among them,
//!   unless the commit taken tracks its path, which the detach then writes.
//! - [`release`] ends the leases of one take, or of named slots, and leaves the slots and the
//!   scratch directories as they are.
//! - [`list`] shows each slot and each take directory.
//! - [`prune`] removes the free slots and the take directories unused for a number of days.
//! - [`feature`] makes a feature worktree on a new branch, for a session's branch work, and prints
//!   its path; no other verb reads `features/`.
//!
//! [`feature_path`] is no verb: it returns the path a branch's feature worktree has, or would have,
//! and prints nothing.
//!
//! Each verb prints as it works and returns its exit code, which diverges from
//! `design@knowledge-architect@a-typed-command-returns-its-outcome`, per
//! `issue@knowledge-architect@a-typed-command-prints-and-exits-rather-than-returning-data`, so a
//! closed stdout ends the process with exit 2; a warning goes to stderr. Its caller gives it the project's root,
//! where it asks git; every question to git and every worktree operation goes through
//! `knowledge-architect-git`, under the per-user ignore file pinned away, and refuses to run while
//! `GIT_INDEX_FILE` is set.
//!
//! **What it asks of a project**: its ignore files, or the clone's `.git/info/exclude`, ignore
//! `target/`. [`take`] refuses otherwise, since its clean would delete a slot's build, and so does
//! [`feature`], since `git worktree remove` would refuse a feature worktree holding its build.
//!
//! **A project does not name this package**: it pins `knowledge-architect`, whose binary offers the
//! command, and `knowledge-architect`'s library depends on this one, as the example below calls it.
//!
//! ```no_run
//! use knowledge_architect_worktree_pool::{parse_agent, take, TakeArgs};
//!
//! let root = std::path::Path::new(".");
//! let args = TakeArgs {
//!     agents: vec![parse_agent("code-claims")?, parse_agent("adversarial-1=full")?],
//!     at: None,
//!     json: false,
//! };
//! let code = take(root, &args)?;
//! # let _ = code;
//! # Ok::<(), String>(())
//! ```

// A `pub` item no consumer can reach is refused, so an item is public only through the re-exports
// below, per `design@knowledge-architect@api-facade`.
#![warn(unreachable_pub)]

// Read so that cargo rebuilds this crate when the checkout building it changes, per
// `design@knowledge-architect@a-build-is-tied-to-its-checkout`. A build outside this repository's
// cargo configuration, such as one from crates.io, sees it unset, and nothing changes.
const _: Option<&str> = option_env!("KNOWLEDGE_ARCHITECT_CHECKOUT");

mod agent;
mod feature;
mod lease;
mod list;
mod output;
mod pool;
mod prune;
mod release;
mod take;
mod target_rule;
#[cfg(test)]
mod test_support;
mod time;
mod unrecorded;

pub use agent::{parse_agent, AgentEntry};
pub use feature::{feature, feature_path, FeatureArgs};
pub use list::{list, ListArgs};
pub use prune::{prune, PruneArgs};
pub use release::{release, ReleaseArgs};
pub use take::{take, TakeArgs};
pub use time::parse_take_id;

/// The name of the recovery record of `cargo x mutate` in a worktree's git directory, which
/// `git rev-parse --git-path` resolves there, per `design@mutate@record-lives-in-the-git-directory`:
/// a run killed between its mutation and its restore leaves the only copy of the pre-image there,
/// and `git worktree remove` deletes it with the worktree, so `take` and `prune` skip a slot that
/// holds one. It must stay equal to the literal `record_dir` of `path@mutate@src/harness.rs` asks
/// git for: a rename at one site alone would blind the skip. This crate does not depend on
/// `mutate`, which the maintenance tool alone links, so the name is spelled at both sites, and a
/// test reads the other site's source.
const MUTATE_RECORD: &str = "knowledge-architect-mutate";

/// The directory of the Component this library belongs to: its own crate directory, evaluated at
/// build time.
///
/// A binary that links this library hands it to the walk beside the directories of its other
/// libraries, so the string literals of this crate's source are read as data, per
/// `design@check@checker-directories-are-compiled-in`. Once the library is consumed as a published
/// crate, the directory is outside the tree being checked and exempts nothing.
pub fn component_dir() -> std::path::PathBuf {
    std::path::PathBuf::from(CRATE_DIR)
}

/// This crate's directory at build time, which a binary's refusal of a build from another checkout
/// compares with the tree it runs over, per `design@check@a-foreign-build-is-refused`.
pub const CRATE_DIR: &str = env!("CARGO_MANIFEST_DIR");

/// This crate's package name, as its `Cargo.toml` declares it.
pub const PACKAGE: &str = env!("CARGO_PKG_NAME");

#[cfg(test)]
mod tests {
    /// The claim: `MUTATE_RECORD` is the name `record_dir` of `path@mutate@src/harness.rs` asks git
    /// for, read in that file's source, `"--git-path", "<name>"`. The file is outside this crate's
    /// package, so a test of the published crate, which lacks it, judges nothing; in this
    /// repository it is always there. Mutation checked, in `MUTATE_RECORD`:
    /// `"knowledge-architect-mutate"` made `"knowledge-architect-mutant"`; caught.
    #[test]
    fn the_mutation_record_is_the_name_the_mutation_harness_asks_for() {
        let harness =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../mutate/src/harness.rs");
        let Ok(source) = std::fs::read_to_string(&harness) else {
            return;
        };
        let asked = format!("\"--git-path\", \"{}\"", super::MUTATE_RECORD);
        assert!(
            source.contains(&asked),
            "{} asks no `{asked}`",
            harness.display()
        );
    }
}
