//! The library that the program `klarch` is built on. A project with checks of its own builds its
//! own program on it, which offers the same commands.
//!
//! A project can rely on every path that `path@cli@tests/public_paths.rs` names, per
//! `design@knowledge-architect@this-repository-s-consumer-interface`.
//!
//! The checker reads a project's documents once, as Git lists them, into one model. A check is a
//! pure function of that model and of inputs read before it. The project's
//! `knowledge-architect.toml` declares what is checked. The reasons for the design are in the
//! repository, <https://github.com/teoboutin/knowledge-architect>, at `register@check@design`.
//!
//! # Who uses this library
//!
//! A project that needs no check of its own runs `klarch`. If it is a Rust project, it can build
//! the same program in its own workspace, so that Cargo supplies the version it chose. The example
//! below does that when it registers no extension.
//!
//! The library is otherwise for a project with a subject of its own, such as quotations that must
//! match a pinned corpus. Such a project writes an **extension**: a set of checks, the manifest
//! tables they read and the files they generate. It compiles the extension into its own program,
//! which runs every command of `klarch` and adds the extension's checks to `check`. Nothing is
//! loaded at run time.
//!
//! The public items are grouped by what you are doing:
//!
//! | module | for |
//! | --- | --- |
//! | the crate root | the types everyone meets: [`Manifest`], [`Model`], [`Document`], the findings, [`Finding`] and [`ModelFinding`], built by an extension as a [`Custom`], with their [`Source`], [`CommitId`], [`Region`], [`Position`] and [`Fix`], [`MANIFEST_NAME`], [`CHECKER_VERSION`], [`component_dir`] |
//! | [`cli`] | the `main` of a program: the commands, running one, finding the project, refusing a build from another checkout, gathering a run's inputs |
//! | [`extension`] | writing an extension: the two traits, what `check` hands them, and what they return |
//! | [`document`] | reading a document's parse: prose regions, scopes, code spans, observations |
//!
//! # A program that registers an extension
//!
//! It depends on clap 4 with the `derive` feature, the major version this crate uses, because
//! [`cli::Command`] derives clap's `Subcommand`. It flattens [`cli::Command`] into its own command
//! enum and hands a parsed command to [`cli::Embedding::dispatch`] with its extensions.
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
//!     let checker = [own];
//!     let embedding = cli::Embedding::new(&libraries, &packages, &checker);
//!     let outcome = match parsed.command {
//!         Commands::Check(command) => embedding.dispatch(command, &mut extensions),
//!         // Handle extension-specific commands here.
//!     };
//!     outcome.unwrap_or_else(|e| {
//!         // Its error is ignored. `eprintln!` would panic, exit 101, when nobody reads stderr.
//!         let _ = writeln!(std::io::stderr(), "error: {e}");
//!         ExitCode::from(2)
//!     })
//! }
//! ```
//!
//! [`cli::Embedding::dispatch`] returns `Err` when the command could not run, and the program then
//! exits 2. Otherwise it returns the command's code. That is 0 when the command ran, 1 when the
//! answer is negative or the command stopped after it had begun to write, and 2 where the command
//! printed the reason itself, as `generate` and `check --fix` do when their first write fails.
//!
//! `dispatch` finds the project first and then makes two checks:
//!
//! - [`cli::refuse_a_foreign_build`] refuses a program built from another checkout of the project,
//!   which would judge this tree with the other checkout's code. It guards the commands that judge
//!   the project or write into it, such as `check`, `generate` and `history move-commits`. Others
//!   run, such as `show` and `transcript`. Test the refusal in your own suite, over your own crates.
//! - [`cli::refuse_another_version`] refuses a project whose manifest pins another version of the
//!   checker in `[project] checker-version`.
//!
//! `init` and `mutate` run without a project, and so does `history` in a repository without a
//! manifest. For a command of your own that judges the project or writes into it, do the same three
//! steps. One that only reads can leave out the second.
//!
//! ```no_run
//! # use std::path::Path;
//! # use knowledge_architect::cli;
//! # fn my_command(manifest: &knowledge_architect::Manifest) -> Result<(), String> { Ok(()) }
//! # fn run(libraries: &[cli::Library], packages: &[&str], own: &Path) -> Result<(), String> {
//! let manifest = cli::locate()?;
//! cli::refuse_a_foreign_build(manifest.root(), libraries, packages)?;
//! cli::refuse_another_version(&manifest, &[own])?;
//! my_command(&manifest)
//! # }
//! ```
//!
//! A mock project inside the extension's crate may say `checker-version = "fixture"`. The last
//! call accepts it there because the crate's directory is among those it is given. A copy of a mock
//! elsewhere, such as one a test makes in a temporary directory, writes [`CHECKER_VERSION`]
//! instead: the version of the library the test links.
//!
//! # Writing an extension
//!
//! An extension implements [`extension::Extension`]. `tables` names the top-level manifest tables
//! it reads, `checks` names its checks, and `dump` returns its rows for the `model` command. `check`
//! calls the others at fixed points of a run:
//!
//! 1. [`extension::configure`] calls `resolve` once per manifest, before the walk. The
//!    extension reads the tables it claims with [`Manifest::table`], and returns its complaints,
//!    the paths it declares and the files it generates. Phase 1 reports a claimed table that the
//!    manifest does not hold, and a table that no extension claims.
//! 2. Once the first three phases have found nothing, `prepare` reads what its checks need for
//!    one tree, an [`extension::Tree`]. That is the working tree or a snapshot read from Git
//!    objects: a commit's tree under `commits`, or the tree the index would commit under
//!    `check --staged`, `generate --staged` and the comparison of `check --fix`.
//!    It returns an [`extension::Prepared`].
//! 3. `Prepared::check` runs its checks in the last phase. It reads the model and the
//!    [`extension::Inputs`] `check` gathered, and returns an [`extension::ExtensionReport`].
//!    `check_message` judges a commit message, and `generated` returns the files the
//!    extension generates.
//!
//! Read whatever a check needs from the filesystem or the network in `prepare`, so that the check
//! itself stays a pure function.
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
//! Add the package `knowledge-architect-testing` to the dev-dependencies. Its documentation says how
//! a test runs `check` over a mock project as the program does.
//!
//! # Compatibility
//!
//! A breaking change to this API is major under the crate's versioning policy. While the version is
//! 0.x, it raises the second number, so a break never ships in a patch.
//!
//! - [`cli::Command`], [`extension::Inputs`], [`extension::ExtensionReport`] and
//!   [`extension::Resolution`] are `#[non_exhaustive]`. A new command, input or field in them
//!   breaks nothing.
//! - The types inside the variants of [`cli::Command`], such as [`cli::CheckArgs`], hold what clap
//!   parsed and can change in any release. Pass a parsed command on whole. The commands and options
//!   they stand for are part of the interface.
//! - Every other enum is exhaustive on purpose. A new variant stops an extension's exhaustive
//!   `match` from compiling, and its author then decides what to do with the new case.
//! - A method added to [`extension::Extension`] or [`extension::Prepared`] has a default body only
//!   when doing nothing is right for an extension that does not know it. Where silence could make a
//!   verdict wrong it has none, and adding it is a breaking change.

// The rules above restate `design@knowledge-architect@few-public-types-are-non-exhaustive` and `design@check@a-hook-behind-a-verdict-has-no-default`.
// What is said of `cli::refuse_another_version` restates `design@check@self-and-fixture-pins-are-confirmed-by-the-build`.
// Change both.

// An item is public only through the re-exports below and the modules `cli`, `document`,
// `extension` and `klarch`, per `design@knowledge-architect@api-facade`. The lint refuses a `pub` item that nobody
// can reach.
#![warn(unreachable_pub)]

// Read so that Cargo builds this crate again for another checkout, per
// `design@knowledge-architect@a-build-is-tied-to-its-checkout`. Outside this repository it is unset.
const _: Option<&str> = option_env!("KNOWLEDGE_ARCHITECT_CHECKOUT");

use knowledge_architect_check as check;

pub mod cli;
mod create;
pub mod klarch;

pub use check::{document, extension};
pub use check::{
    CommitId, Custom, Document, FindError, Finding, Fix, Manifest, Model, ModelFinding, Position,
    Region, Source, CHECKER_VERSION, MANIFEST_NAME,
};

/// The directory this library was compiled from.
///
/// A program hands it to the checker with the directories of its other libraries, so that the
/// strings in the tool's own source are read as data, per
/// `design@check@checker-directories-are-compiled-in`. In a project that uses the published crate the
/// directory lies outside the project and exempts nothing.
pub fn component_dir() -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}
