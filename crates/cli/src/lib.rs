//! The command line of knowledge-architect's checker, as a library: the binary `klarch` is built on
//! it, and so is a binary that adds a project's own checks to it. The checks are the package
//! `knowledge-architect-check`, which this one re-exports what a consumer needs of, and a command's
//! logic is the crate that holds it: that one, `knowledge-architect-query`,
//! `knowledge-architect-transcript`, `knowledge-architect-create`,
//! `knowledge-architect-worktree-pool` or `knowledge-architect-history`.
//!
//! Part of knowledge-architect's consumer interface, per
//! `design@knowledge-architect@this-repository-s-consumer-interface`: the library is every public
//! path that `path@cli@tests/public_paths.rs` names.
//!
//! The checker reads a project's documents once, through git's listing, into one model. Every
//! check is then a pure function over that model: it touches no file and spawns no process.
//! The project's `knowledge-architect.toml` declares what is checked, and nothing about a
//! project is compiled in. The decisions behind the design, with their arguments, are in the
//! repository, <https://github.com/teoboutin/knowledge-architect>, at
//! `register@check@design`.
//!
//! # Who uses this library
//!
//! A project that needs no check of its own runs the `klarch` binary. A Rust project that pins the
//! checker in its own workspace builds that binary itself, as the example below with no
//! extension. The library is otherwise for a project with a subject of its own, such as quotes that must
//! match a pinned corpus. Such a project writes an **extension**: a set of checks, the manifest
//! tables they read, and the files they generate. It compiles the extension into a binary of its
//! own, which runs every command of `klarch` unchanged and the extension's checks beside
//! `check`'s. There is no loading at run time.
//!
//! The public items are grouped by what a consumer is doing:
//!
//! | module | for |
//! | --- | --- |
//! | the crate root | the nouns every consumer meets: [`Manifest`], [`Model`], [`Document`], the findings, [`Finding`] and [`ModelFinding`], built by an extension as a [`Custom`], with their [`Source`], [`CommitId`], [`Region`], [`Position`] and [`Fix`], [`MANIFEST_NAME`], [`CHECKER_VERSION`], [`component_dir`] |
//! | [`cli`] | the `main` of a binary: the commands, running one, finding the project, refusing a build from another checkout, gathering a run's inputs |
//! | [`extension`] | writing an extension: the two traits, what `check` hands them, and what they return |
//! | [`document`] | reading a document's parse: prose regions, scopes, code spans, observations |
//!
//! # A binary that registers an extension
//!
//! The binary depends on clap 4 with its `derive` feature, the major version this crate uses,
//! because [`cli::Command`] derives clap's `Subcommand`. It flattens [`cli::Command`] into its
//! own command enum, and hands a parsed command to [`cli::run`] with its extensions:
//!
//! ```no_run
//! use std::io::Write as _;
//! use std::path::Path;
//! use std::process::ExitCode;
//!
//! use clap::{Parser, Subcommand};
//! use knowledge_architect::cli;
//! use knowledge_architect::extension::Extension;
//!
//! /// What the binary is for: `--help` opens with this.
//! #[derive(Parser)]
//! #[command(version)]
//! struct Cli {
//!     #[command(subcommand)]
//!     command: Commands,
//! }
//!
//! // No doc comment here: clap prints a subcommand enum's doc comment as the binary's own
//! // description, over the one `Cli` gives.
//! #[derive(Subcommand)]
//! enum Commands {
//!     #[command(flatten)]
//!     Check(cli::Command),
//!     // Each command of the extension is one more variant here.
//! }
//!
//! fn main() -> ExitCode {
//!     let parsed = Cli::parse();
//!     // The directory of the binary's own crate: its string literals are read as data.
//!     let own = Path::new(env!("CARGO_MANIFEST_DIR"));
//!     let mut extensions: Vec<Box<dyn Extension>> = Vec::new(); // Box::new(TheExtension), …
//!     // This library, the binary's own crate, and one entry per crate of the extension's library:
//!     // the crates a checkout of the project would hold a copy of.
//!     let libraries = [
//!         cli::this_library(),
//!         cli::Library { crate_dir: own.to_path_buf(), package: env!("CARGO_PKG_NAME") },
//!     ];
//!     // The packages of the project's own workspace that the binary links.
//!     let packages = [env!("CARGO_PKG_NAME")];
//!     let outcome = match parsed.command {
//!         Commands::Check(cli::Command::Mcp) => {
//!             cli::mcp(&libraries, &packages, &[own], &mut extensions)
//!         }
//!         // `init` creates the project the other commands locate, so it goes first.
//!         Commands::Check(cli::Command::Init(args)) => {
//!             cli::init(args, &libraries, &packages, &[own], &mut extensions)
//!         }
//!         command => match (command, cli::locate_typed()) {
//!             // `history` also runs where no manifest of the repository is found.
//!             (Commands::Check(cli::Command::History(args)), found)
//!                 if cli::history_without_manifest(&found) =>
//!             {
//!                 cli::history(args, &libraries, &packages)
//!             }
//!             (command, found) => found.map_err(|e| e.to_string()).and_then(|manifest| {
//!                 cli::refuse_a_foreign_build(manifest.root(), &libraries, &packages)?;
//!                 // Before any other command, the extension's own included.
//!                 cli::refuse_another_version(&manifest, &[own])?;
//!                 match command {
//!                     Commands::Check(command) => {
//!                         cli::run(command, &manifest, &[own], &mut extensions)
//!                     }
//!                     // Each command of the extension is one more arm here.
//!                 }
//!             }),
//!         },
//!     };
//!     outcome.unwrap_or_else(|e| {
//!         // Its error ignored: `eprintln!` panics, exit 101, on a stderr whose reader has closed.
//!         let _ = writeln!(std::io::stderr(), "error: {e}");
//!         ExitCode::from(2)
//!     })
//! }
//! ```
//!
//! [`cli::run`] returns `Err` when the command could not run, and the binary exits 2 with it.
//! Otherwise it returns the command's code: exit 0 when the command ran and found nothing, exit 1
//! when it ran and found something to report, and exit 2 where a command that writes printed the
//! reason itself, as `index` and `check --fix` do of a write that failed with nothing yet written.
//!
//! [`cli::refuse_a_foreign_build`] refuses a binary built from another checkout of the project,
//! because that binary would judge this tree with the other checkout's code. A binary tests the
//! refusal in its own suite, over its own crates.
//!
//! [`cli::refuse_another_version`] refuses to run over a project whose manifest pins another
//! version of the checker in `[project] checker-version`. Every binary that dispatches a command
//! of the checker calls it before dispatching any command but `init`, and but `history` where no
//! manifest of the repository is found. [`cli::mcp`] performs this check internally at
//! startup and for each workflow request. `init` goes
//! to [`cli::init`] before a project is located, as the example above does, since it writes the
//! manifest the pin is read from. `history` goes to [`cli::history`] where
//! [`cli::history_without_manifest`] answers `true` for what [`cli::locate_typed`] found: no
//! manifest, or one above the top level of the git work tree, another repository's; it also serves
//! a repository with none, and no pin of the repository exists there to read. Where a manifest of
//! the repository is found, it is refused like any command. A
//! crate that uses the library only for [`MANIFEST_NAME`] dispatches no command, and does not. A
//! mock project inside the extension's crate may say `checker-version = "fixture"`, which this
//! call accepts because the crate's directory is among the directories it is given. A copy of a
//! mock outside that directory, such as one a test makes in a temporary directory, writes
//! [`CHECKER_VERSION`] instead: the version of the library the test links.
//!
//! # Writing an extension
//!
//! An extension implements [`extension::Extension`]. Three of its methods describe it:
//! `tables` names the top-level manifest tables it reads, `checks` names its checks, and `dump`
//! returns its rows for the `model` command. `check` calls the others at fixed points of a
//! run:
//!
//! 1. [`extension::configure`] calls `resolve` once per manifest, before the walk. The
//!    extension reads the tables it claims with [`Manifest::table`], and returns its complaints,
//!    the paths it declares and the files it generates. A table it claims that the manifest
//!    does not hold, and a table no extension claims, are reported in phase 1.
//! 2. Once the first three phases have found nothing, `prepare` reads what its checks need for
//!    one tree, an [`extension::Tree`]: the working tree, or a snapshot read from git objects,
//!    which is one commit's tree under `commits` and the tree git's index would commit under
//!    `check --staged`, `index --staged` and the comparison of `check --fix`.
//!    It returns an [`extension::Prepared`].
//! 3. `Prepared::check` runs its checks in the last phase. It reads the model and the
//!    [`extension::Inputs`] `check` gathered, and returns an [`extension::ExtensionReport`].
//!    `check_message` judges a commit message, and `generated` returns the files the
//!    extension generates.
//!
//! A check is a pure function: what it needs from the filesystem or the network is read in
//! `prepare`.
//!
//! [`Manifest::table`] returns a `toml::Value`, so an extension that reads its table depends on
//! the toml crate at the major version the checker uses, 1.
//!
//! # Reading a document
//!
//! `check`'s model holds nothing for an extension. An extension reads each [`Document`] of
//! [`Model::documents`] and scans its parse again for its own subject:
//!
//! - [`Document::parsed`] is a [`document::Parsed`]: the prose regions as
//!   [`document::Prose`], the code spans inside each, the scopes (a markdown section or a Rust
//!   item), the fenced lines and the Rust names.
//! - [`Document::observations`] are what `check`'s scanner recorded, each a
//!   [`document::Located`] [`document::Observation`]: headings, slug definitions, reference
//!   candidates, unanchored paths, spans wrapped across a line break, bare names,
//!   references written without backticks, plain words that are defined ids, and links.
//! - [`document::md::parse`] and [`document::rs::parse`] parse a text in a unit test, without
//!   a project.
//!
//! # Testing an extension
//!
//! An extension's tests add the package `knowledge-architect-testing` to their dev-dependencies, whose
//! crate documentation says how a test runs `check` over a mock project as the binary does.
//!
//! # Compatibility
//!
//! Under the crate's versioning policy, a breaking change to this API is major. While the
//! version is 0.x, a major change bumps 0.MINOR, so a break never ships in a patch.
//!
//! - [`cli::Command`], [`extension::Inputs`], [`extension::ExtensionReport`] and
//!   [`extension::Resolution`] are `#[non_exhaustive]`. A new command, input or field in them
//!   is not a breaking change.
//! - Every other enum is exhaustive on purpose. A new variant is a compile error at an
//!   extension's exhaustive match, which then has to say what it does with the new case.
//! - A hook added to [`extension::Extension`] or [`extension::Prepared`] has a default body only
//!   when doing nothing is correct for an extension that does not know it. A hook whose absence
//!   would make a verdict wrong has none, and adding it is a breaking change.

// The compatibility rules above restate `design@knowledge-architect@ne-minimal` and
// `design@check@trait-defaults`. The paragraph on `cli::refuse_another_version` restates
// `design@check@installed-binary-version-check` and `design@check@checked-sentinel-values`.

// A `pub` item no consumer can reach is refused, so an item is public only through the re-exports
// below and the role modules, per `design@knowledge-architect@api-facade`.
#![warn(unreachable_pub)]

// Read so that cargo rebuilds this crate when the checkout building it changes, per
// `design@knowledge-architect@a-build-is-tied-to-its-checkout`. A build outside this repository's
// cargo configuration, such as one from crates.io, sees it unset, and nothing changes.
const _: Option<&str> = option_env!("KNOWLEDGE_ARCHITECT_CHECKOUT");

// The checker, under the name its code here reads.
use knowledge_architect_check as check;

pub mod cli;

// What an extension is written against, under the paths it has always had.
pub use check::{document, extension};
pub use check::{
    CommitId, Custom, Document, FindError, Finding, Fix, Manifest, Model, ModelFinding, Position,
    Region, Source, CHECKER_VERSION, MANIFEST_NAME,
};

/// The directory of the Component this library belongs to: its own crate directory, evaluated at
/// build time.
///
/// A binary built from this library hands it to the walk with the directories of its other
/// libraries, so the tool's own source is read as data, per
/// `design@check@checker-directories-are-compiled-in`. Once the library is consumed as a published
/// crate, the directory is outside the tree being checked and exempts nothing.
pub fn component_dir() -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}
