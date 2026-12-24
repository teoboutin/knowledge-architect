//! Creating a knowledge-architect project and adding a Component to one: the logic of `init`,
//! `new-component` and `setup`, with no argument parser in it.
//!
//! [`init`] writes a project's manifest, handbook, ignore rules and required document homes. Inside
//! a Git worktree it finishes with the fixing check. Outside one it reports the next steps without
//! running the walk. Call it before locating a project. [`new_component`] adds a Component to a
//! located project. Every refusal of either comes before its first write, and is `Err`, which the
//! caller prints before it exits 2; once it has written, a failure is exit 1. Each function prints
//! as it works, which diverges from `design@knowledge-architect@a-typed-command-returns-its-outcome`,
//! per `issue@knowledge-architect@a-typed-command-prints-and-exits-rather-than-returning-data`, so a
//! closed stdout ends the process with exit 2; its last step renders the outcome of `check --fix`.
//! [`new_component`] takes a manifest as its caller's extensions have configured it, which nothing
//! enforces, per
//! `issue@knowledge-architect@a-typed-command-trusts-its-caller-to-have-configured-the-manifest`.
//! [`check_name`] is the rule [`init`] applies to a project's name, which the declaration of the
//! argument calls while parsing.

mod command;
mod output;
mod setup;

pub(crate) use command::{check_name, init, new_component, InitOptions};
pub(crate) use setup::setup;
