//! The checks a change has to pass before it is merged, as one command. Each check is called a gate. They
//! run in order, the complete output of each is kept in a log, and the report shows the useful part of what
//! failed. The exit code comes from the gates themselves, never from their output.
//!
//! Part of knowledge-architect's consumer interface, per
//! `design@knowledge-architect@this-repository-s-consumer-interface`.
//!
//! The library is meant for a project's own maintenance binary, conventionally a crate named
//! `xtask` run through a cargo alias. The binary holds the project's gate list, usually built from
//! [`rust_project`], and hands it to [`run`] with the flags it parsed:
//!
//! ```no_run
//! use std::io::Write as _;
//! use std::process::ExitCode;
//!
//! use clap::{Parser, Subcommand};
//! use knowledge_architect_gates::{project_root, run, rust_project, Checker, GatesArgs};
//!
//! #[derive(Parser)]
//! struct Cli {
//!     #[command(subcommand)]
//!     command: Command,
//! }
//!
//! #[derive(Subcommand)]
//! enum Command {
//!     /// Run every gate a branch must pass before it merges.
//!     Gates(GatesArgs),
//! }
//!
//! fn main() -> ExitCode {
//!     let Command::Gates(args) = Cli::parse().command;
//!     let cwd = std::env::current_dir().expect("a working directory");
//!     let Some(root) = project_root(&cwd, "knowledge-architect.toml") else {
//!         // Its error ignored: `eprintln!` panics, exit 101, on a stderr whose reader has closed.
//!         let _ = writeln!(std::io::stderr(), "not inside the project");
//!         return ExitCode::from(2);
//!     };
//!     let checker = Checker { package: "xtask", prefix: &["klarch"] };
//!     run(&root, &rust_project(checker, "origin/main"), &args)
//! }
//! ```
//!
//! [`cross_clippy`] is a gate beside that list, clippy for another system than the machine's, which a
//! project adds to its own list.
//!
//! [`process`] is the spawn helper the gates use, for a project's other commands.

// Never run the real gates from a test of this workspace, since the test gate would run the suite again. The
// runs from end to end are in `path@xtask@tests/gates_bin.rs`, over a fake project. Print with `say` and
// `complain`, so that a closed pipe causes no panic.

// A `pub` item no user can reach is refused, per `design@knowledge-architect@api-facade`.
#![warn(unreachable_pub)]

// Read so that cargo rebuilds this crate when the checkout building it changes, per
// `design@knowledge-architect@a-build-is-tied-to-its-checkout`. A build outside this repository's
// cargo configuration, such as one from crates.io, sees it unset, and nothing changes.
const _: Option<&str> = option_env!("KNOWLEDGE_ARCHITECT_CHECKOUT");

mod clean;
mod cross;
mod distill;
mod gates;
pub mod process;

pub use cross::cross_clippy;
pub use distill::Distiller;
pub use gates::{run, rust_project, Check, Checker, Gate, GatesArgs, CI_VAR};
pub use process::project_root;
