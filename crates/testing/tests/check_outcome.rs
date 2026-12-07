//! The tests of the checker's commands, `check` in its three modes, `commits`, `index` and
//! `install-agent-skills`, over the library: each runs a command as the binary's dispatch does,
//! with no extension registered, and asserts on the outcome it returns, the findings' variants and
//! sources, the files written and the fixes, per `spec@plans@structured-findings`. What the binary
//! prints of them, its verdict line and its exit codes, stays tested in `path@testing@tests/binary.rs`.
//!
//! A test file at the root of `tests/` is a crate root, so its modules under
//! `path@testing@tests/check_outcome/` are named by their paths.

mod links;
mod support;

#[path = "check_outcome/runner.rs"]
mod runner;

#[path = "check_outcome/check_phases.rs"]
mod check_phases;
#[path = "check_outcome/commits_messages.rs"]
mod commits_messages;
#[path = "check_outcome/commits_trees.rs"]
mod commits_trees;
#[path = "check_outcome/generated.rs"]
mod generated;
#[path = "check_outcome/installed.rs"]
mod installed;
