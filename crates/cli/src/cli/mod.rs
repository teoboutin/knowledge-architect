//! `check`'s commands as a command line: their clap declarations, their dispatch, and finding the
//! project, per `design@cli@the-commands-are-a-library-module`.
//!
//! A binary parses its arguments, flattening [`Command`] into its own command enum, and hands the
//! parsed command to [`Embedding::dispatch`] with the directories of its own source. A check does not find the project
//! itself: it would have to do it from its own location, and then could not be run against a model
//! built in memory. The logic of each command is
//! the typed function of the crate that holds it, such as [`knowledge_architect_check::commands`]; a value of an `*Args` struct holding a combination that
//! function's type refuses is refused here, before any work, so a value clap never saw is refused.
//!
//! Arguments are declared, never parsed by hand, per `design@cli@arguments-parse-through-clap`, and
//! the exit codes are `design@cli@exit-code-ladder`: 0 ran-and-clean, 1 ran-and-negative, 2
//! could-not-run.

use std::path::Path;
use std::process::ExitCode;

use clap::{Args, Subcommand};

use knowledge_architect_model::changelog::Version;
use knowledge_architect_model::table::DesignTag;
use knowledge_architect_query::{
    self as query, ChangelogRequest, IssuesFilter, ShowView, TripwiresFilter, VersionRange,
};

use crate::check::commands::{self, CheckMode, IndexMode};
use crate::extension::Extension;
use crate::{FindError, Manifest};

#[cfg(target_os = "linux")]
mod operation;
#[cfg(target_os = "linux")]
pub use operation::Operation;
mod capture;
mod journal;
pub use journal::JournalCommand;
mod dispatch;
pub use dispatch::Embedding;
mod generated_files;
mod stdio;
mod workflow;
pub use workflow::mcp;
mod history;
pub use history::{
    HistoryArgs, HistoryBackupsArgs, HistoryListLargePathsArgs, HistoryMoveCommitsArgs,
    HistoryRewordArgs, HistorySquashScatteredArgs, HistoryVerb,
};
mod transcript;
pub use transcript::{
    TranscriptArgs, TranscriptLimit, TranscriptListArgs, TranscriptSearchArgs, TranscriptShowArgs,
    TranscriptVerb,
};
mod worktree;
pub use worktree::{
    WorktreeArgs, WorktreeFeatureArgs, WorktreeListArgs, WorktreePruneArgs, WorktreeReleaseArgs,
    WorktreeTakeArgs, WorktreeVerb,
};

pub use crate::check::commands::{
    complete_working_tree, output, refuse_a_foreign_build, refuse_another_version, Gathered,
    Library,
};

/// This library, as its own build saw it: the package `knowledge-architect`. The checks' crate, which
/// it re-exports, is an entry of its own in a list that names it.
pub fn this_library() -> Library {
    Library {
        crate_dir: std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")),
        package: env!("CARGO_PKG_NAME"),
    }
}

/// `check`'s commands. A binary flattens this enum into its own.
///
/// Non-exhaustive: a binary hands a parsed command to [`Embedding::dispatch`] without matching it, so a new
/// command is not a breaking change for any binary.
// Non-exhaustive per `design@knowledge-architect@ne-minimal`. clap reads the doc comment above
// as the about and long-about text of the binary that flattens this enum; the binary's own
// attributes win over them, but a binary that sets an about and no long-about showed this text
// under `--help`. The attribute clears both, so `--help` shows only what the binary says of
// itself.
#[derive(Subcommand)]
#[command(about = None, long_about = None)]
#[non_exhaustive]
pub enum Command {
    /// Consult local evidence or leave a tentative note.
    #[command(subcommand)]
    Journal(JournalCommand),
    /// Preview, launch and inspect independent searches and reviews.
    #[cfg(target_os = "linux")]
    #[command(subcommand)]
    Operation(Operation),
    #[cfg(target_os = "linux")]
    #[command(hide = true)]
    /// Inspect one assignment from an attempt-owned executable.
    InternalCheck {
        /// Digest of the original worksheet.
        digest: String,
    },
    #[cfg(target_os = "linux")]
    #[command(hide = true)]
    /// Internal coordinator or single-runner mode.
    InternalWorker {
        /// Durable operation to coordinate.
        operation: String,
        /// Run only this committed attempt.
        #[arg(long)]
        runner: Option<String>,
    },
    /// Serve workflow tools to an MCP client over stdin and stdout.
    Mcp,
    /// Every check, over one walk, in four phases.
    Check(CheckArgs),
    /// List legacy records without changing files, or select a migration.
    #[command(args_conflicts_with_subcommands = true)]
    Migration {
        /// Work on a specific layout in the working tree.
        #[command(subcommand)]
        action: Option<MigrationAction>,
        /// Inspect the index, including its own declaration of compatibility.
        #[arg(long)]
        staged: bool,
    },
    /// Read an entry, register inventory, principles or assumptions. Use * for a summary across components.
    Show(ShowArgs),
    /// Whether each id is free: every entity the project defines under it, or `free`, or that it
    /// is no id.
    Id(IdArgs),
    /// Every issue entry, one row each.
    Issues(IssuesArgs),
    /// Every tripwire entry, one row each.
    Tripwires(TripwiresArgs),
    /// Regenerate the handbook, assembled changelog and extension outputs.
    Generate(GenerateArgs),
    /// Every observation the walk produced: file, line, kind, value.
    Model,
    /// Every anchor of the project, with its kind, its path, and each register's home.
    Anchors,
    /// The changelogs of the project's dependencies over a range of versions, read from the
    /// sources cargo fetched, in the layout of an assembled changelog: the packages of the named
    /// package's `repository`, or the named set. It runs `cargo metadata --locked --offline`, so
    /// it writes nothing and reaches no network; after a pin's edit, run `cargo fetch` first.
    Changelog(ChangelogArgs),
    /// Judge every commit of a range, its message and its tree, each message against its own
    /// commit's tree.
    Commits(CommitsArgs),
    /// Preview the managed root introduction and ignore rules.
    Setup {
        /// Make the proposed changes.
        #[arg(long)]
        apply: bool,
        /// Also retire verified legacy files and move principal machine information.
        #[arg(long)]
        migrate: bool,
        /// Adopt generated AGENTS.md and a committed handbook with editable project sources.
        #[arg(long)]
        handbook: bool,
    },
    /// Create a Rust workspace with verification tools, a handbook and project records.
    Init(InitArgs),
    /// Add a Component to the project: its line in the manifest, its documents and its register
    /// homes. Existing project documents are preserved.
    NewComponent(NewComponentArgs),
    /// Select a register and print balanced inventories without launching workers.
    Partition {
        /// Register name, including a custom register.
        register: String,
        /// Restrict to one component or location.
        #[arg(long)]
        anchor: Option<String>,
        /// Exact leaf area path for subject registers, otherwise the level-two heading above level-three entries.
        #[arg(long)]
        heading: Option<String>,
        /// Maximum number of nonempty partitions.
        #[arg(long,default_value_t = std::num::NonZeroU32::MIN)]
        partitions: std::num::NonZeroU32,
        /// Include entry bodies in each partition.
        #[arg(long)]
        bodies: bool,
    },
    /// List, show or search local Claude Code and Codex sessions for this project.
    Transcript(TranscriptArgs),
    /// The worktrees a clone shares across checkouts: a pool of permanent detached
    /// worktrees, one slot leased per agent of a batch, at one commit, with a scratch directory, a
    /// target directory and a build job count, the leases released, the slots listed, the unused
    /// ones pruned; and a feature worktree made on a new branch for a session's work.
    Worktree(WorktreeArgs),
    /// Run or restore a targeted mutation. Paths and commands start at the Git worktree root.
    /// No project manifest is needed.
    Mutate {
        #[command(subcommand)]
        /// Apply one mutation or recover from an interrupted run.
        command: knowledge_architect_mutate::MutateCommand,
    },
    /// The commands over a branch's git history, which also run in a repository with no
    /// manifest: the blobs the branch adds at or above a size, each path alive or dead at HEAD;
    /// the messages of commits replaced, every tree kept; commits moved, gathered or folded into
    /// their targets by a merge replay; and the backup refs a rewrite leaves.
    // Named `history`, as the crate is: the name covers rewrites of a branch's history and queries
    // over it, such as `list-large-paths`, which rewrites nothing. The rival, `rewrite`, names the
    // rewrites alone; `git` is the name of the library that wraps git.
    History(HistoryArgs),
}

/// The arguments of `changelog`.
///
/// A parse refuses a `to` not above `from`, before the project is located, as it refuses every
/// value the declaration takes none of, and so does [`run`] for a value built by hand.
pub struct ChangelogArgs {
    /// The package named.
    pub package: String,
    /// The version moved from.
    pub from: Version,
    /// The version moved to, where given.
    pub to: Option<Version>,
    /// The packages `--package` names.
    pub packages: Vec<String>,
}

/// The declaration of `changelog`'s arguments, which [`ChangelogArgs`] parses through: clap
/// declares no rule across two values, so the range is refused in the conversion, where clap's
/// parse fails with a usage error, exit 2, per
/// `design@knowledge-architect@a-refused-argument-combination-is-a-domain-type`.
#[derive(Args)]
struct ChangelogDeclared {
    /// The package whose changelog to read first, as the project's resolved dependency graph
    /// names it. Without `--package`, every package of the graph with the same `repository` is
    /// read with it; where it sets none, it is read alone.
    #[arg(value_name = "PACKAGE")]
    package: String,
    /// The version moved from: the versions above it are printed.
    #[arg(long, value_name = "VERSION", value_parser = version)]
    from: Version,
    /// The version moved to, printed; without it, every version above `--from` the files hold.
    /// It must be above `--from`.
    #[arg(long, value_name = "VERSION", value_parser = version)]
    to: Option<Version>,
    /// A package to read beside PACKAGE, repeatable; with any, exactly PACKAGE and these are read.
    #[arg(long = "package", value_name = "NAME")]
    packages: Vec<String>,
}

impl clap::FromArgMatches for ChangelogArgs {
    fn from_arg_matches(matches: &clap::ArgMatches) -> Result<Self, clap::Error> {
        let declared = ChangelogDeclared::from_arg_matches(matches)?;
        let args = ChangelogArgs {
            package: declared.package,
            from: declared.from,
            to: declared.to,
            packages: declared.packages,
        };
        changelog_request(&args).map_err(|why| {
            // Formatted here against the subcommand, so its usage line names `changelog`, as
            // clap's own errors for it do. The path of commands above it, the binary's name among
            // them, is not known here: a binary that flattens `Command` names its own.
            let mut command = ChangelogDeclared::augment_args(clap::Command::new("changelog"));
            clap::Error::raw(clap::error::ErrorKind::ArgumentConflict, why).format(&mut command)
        })?;
        Ok(args)
    }

    fn update_from_arg_matches(&mut self, matches: &clap::ArgMatches) -> Result<(), clap::Error> {
        *self = Self::from_arg_matches(matches)?;
        Ok(())
    }
}

impl Args for ChangelogArgs {
    fn augment_args(command: clap::Command) -> clap::Command {
        ChangelogDeclared::augment_args(command)
    }

    fn augment_args_for_update(command: clap::Command) -> clap::Command {
        ChangelogDeclared::augment_args_for_update(command)
    }
}

/// A version of `changelog`, checked by the model's rule of a version heading while parsing.
fn version(value: &str) -> Result<Version, String> {
    Version::parse(value).ok_or_else(|| {
        format!(
            "`{value}` is no version: a version is three numbers joined by `.`, with no leading \
             zero, and no pre-release or build part"
        )
    })
}

/// The arguments of `id`.
#[derive(Args)]
pub struct IdArgs {
    /// The ids to look up, in the grammar `[a-z0-9]+(-[a-z0-9]+)+`.
    #[arg(required = true, value_name = "ID")]
    pub ids: Vec<String>,
}

/// The name `init` gives a project, checked by the create crate's rule while parsing.
fn project_name(value: &str) -> Result<String, String> {
    knowledge_architect_create::check_name(value).map(|()| value.to_string())
}

/// The arguments of `new-component`.
#[derive(Args)]
pub struct NewComponentArgs {
    /// The Component's directory, relative to the working directory and inside the project.
    #[arg(value_name = "DIR")]
    pub dir: std::path::PathBuf,
    /// What the Component is, in one line, which the manifest records beside its path.
    #[arg(long, value_name = "TEXT")]
    pub description: String,
}

/// The arguments of `init`.
#[derive(Args)]
pub struct InitArgs {
    /// The project's directory, created when it does not exist.
    /// Defaults to the current directory unless components are supplied.
    #[arg(value_name = "PATH")]
    pub path: Option<std::path::PathBuf>,
    /// The project's name. The default is the basename of PATH. A name a reference cannot spell, a word
    /// the tool reserves and the name of a kind are refused.
    #[arg(long, value_name = "NAME", value_parser = project_name)]
    pub name: Option<String>,
    /// A Component to add, as `new-component` adds one; repeatable. DIR is relative to PATH, and
    /// DESCRIPTION says in one line what the Component is.
    #[arg(long = "component", requires="path", num_args = 2, value_names = ["DIR", "DESCRIPTION"])]
    pub components: Vec<String>,
    /// Install the handbook and project records without creating a Rust workspace.
    /// Use this in an existing Cargo project and integrate the maintenance tools separately.
    /// By default init writes a workspace, xtask, Cargo aliases and a target ignore rule.
    #[arg(long = "docs-only", action = clap::ArgAction::SetFalse)]
    pub rust: bool,
    /// The project's command. Defaults to `cargo klarch`, or `klarch` with `--docs-only`.
    #[arg(long, value_name = "CMD")]
    pub command: Option<String>,
    /// Whether to run `git init`. The default runs it outside every git worktree, and refuses
    /// a directory there that already holds files.
    #[arg(long, value_enum, value_name = "VCS")]
    pub vcs: Option<Vcs>,
}

/// The value of `init --vcs`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
pub enum Vcs {
    /// Run `git init` at PATH, inside a worktree or outside, unless PATH already holds `.git`.
    Git,
    /// Never run `git init`.
    None,
}

/// The arguments of `check`.
#[derive(Args)]
pub struct CheckArgs {
    /// Rewrite stale generated files from the checked tree and list each.
    #[arg(long)]
    pub fix: bool,
    /// Judge the tree git's index would commit, instead of the working tree: HEAD's tree with
    /// the staged changes, read from git objects. To repair its generated files, run `generate
    /// --staged`, then `check --staged` again; `--fix` repairs the working tree only.
    #[arg(long, conflicts_with = "fix")]
    pub staged: bool,
}

/// Working tree conversions, read-only by default.
#[derive(Subcommand, Debug)]
pub enum MigrationAction {
    /// Preview removal of verified generated register indexes.
    Registers {
        /// Remove clean committed listings. Leave local changes for inspection.
        #[arg(long)]
        apply: bool,
    },
}

/// The arguments of `generate`.
#[derive(Args)]
pub struct GenerateArgs {
    /// Write the generated files the tree git's index would commit needs into the index, and
    /// touch no working-tree file: for a commit of part of the working tree.
    #[arg(long)]
    pub staged: bool,
}

/// The arguments of `commits`.
#[derive(Args)]
pub struct CommitsArgs {
    /// The range to walk, as `git rev-list` reads one, such as `origin/main..HEAD` for the whole
    /// branch; with none, HEAD alone, the commit just made. `HEAD`, one revision, is every
    /// ancestor of HEAD.
    #[arg(value_name = "RANGE")]
    pub range: Option<String>,
    /// The base of the branch whose SHAs `[commits] refuse-branch-shas` refuses,
    /// `merge-base(<BASE>, <tip>)..<tip>`, `<tip>` the newest commit judged, a revision such as
    /// `origin/main`. It overrides the manifest's `[project] base` where a judged commit's
    /// manifest turns the option on, and stands in for no absent key: the option with no
    /// `[project] base` stops that commit's tree in phase 1. A base that names no commit, or that
    /// has no merge base with the tip, refuses the run, exit 2.
    #[arg(long, value_name = "BASE")]
    pub base: Option<String>,
}

/// The arguments of `show`.
#[derive(Args)]
pub struct ShowArgs {
    /// A checked reference, or `principles` or `assumptions` for the live collection.
    #[arg(value_name = "REF")]
    pub reference: String,
    /// Print an issue entry up to its `## Supplement`, followed by one line giving the words
    /// omitted, every reference they hold, and the command that prints the entry whole, then every
    /// reference to the entry. An entry with no supplement, an entry of another register, and a
    /// `path`, `register`, `planned` or harness reference print as without the option.
    #[arg(long)]
    pub without_supplement: bool,
    /// List the headings carrying this tag, with their subjects. Give a design register, such as
    /// `register@*@design` for every component, or a design area, which includes the areas nested
    /// in it. Exits 1 when no heading matches.
    #[arg(long, value_name = "TAG", value_parser = design_tag(), conflicts_with = "without_supplement")]
    pub tag: Option<DesignTag>,
    /// Follow the outline with each matching subject whole, once, and the introductions it needs.
    #[arg(long, requires = "tag")]
    pub bodies: bool,
}

/// Offer the tags the model knows, so `--help` and the refusal list them.
fn design_tag() -> impl clap::builder::TypedValueParser<Value = DesignTag> {
    use clap::builder::TypedValueParser;
    clap::builder::PossibleValuesParser::new(DesignTag::ALL.map(DesignTag::name))
        .try_map(|name| DesignTag::named(&name).ok_or("unknown design tag"))
}

/// What `show` delivers, or a refusal of options that exclude each other.
fn show_view(args: &ShowArgs) -> Result<ShowView, String> {
    match (args.tag, args.bodies, args.without_supplement) {
        (Some(_), _, true) => Err("`--tag` and `--without-supplement` exclude each other".into()),
        (None, true, _) => Err("`--bodies` needs `--tag`".into()),
        (Some(tag), bodies, false) => Ok(ShowView::Tagged { tag, bodies }),
        (None, false, true) => Ok(ShowView::WithoutSupplement),
        (None, false, false) => Ok(ShowView::Whole),
    }
}

/// The arguments of `issues`.
#[derive(Args)]
pub struct IssuesArgs {
    /// Only the entries of this kind.
    #[arg(long, value_name = "KIND")]
    pub kind: Option<String>,
    /// Only the entries in this group subdirectory.
    #[arg(long, value_name = "GROUP")]
    pub group: Option<String>,
    /// An anchor to list, then text every row's id or title must contain.
    #[arg(value_name = "ANCHOR|TEXT")]
    pub terms: Vec<String>,
}

/// The arguments of `tripwires`.
#[derive(Args)]
pub struct TripwiresArgs {
    /// Only the entries guarding this entry: a decision, a goal or a declared register's
    /// entry, as the `guarding` column lists them.
    #[arg(long, value_name = "REF")]
    pub guarding: Option<String>,
    /// An anchor to list, then text every row's id or title must contain.
    #[arg(value_name = "ANCHOR|TEXT")]
    pub terms: Vec<String>,
}

/// Run one of `check`'s commands over `manifest`.
///
/// `checker` is every directory of the running binary's own source, compiled into it, per
/// `design@check@checker-directories-are-compiled-in`. The exit code is
/// `design@cli@exit-code-ladder`. `extensions` is every extension the binary registers, per
/// `design@check@extensions-compiled-into-the-binary`; `klarch` passes none. The command
/// prints, so a closed stdout ends the process with exit 2, and `generate` and `check --fix` can return
/// exit 2 themselves, having printed why.
///
/// # Errors
///
/// Returns a could-not-run message, which the caller prints before it exits 2. Refused before any
/// extension runs: a value holding a combination the command refuses, such as `check` with both
/// `fix` and `staged`, `changelog` with a `to` not above its `from`,
/// `show` with `tag` and `without_supplement` or with `bodies` alone,
/// `transcript show` with both `from` and `from_line`, or with both `to` and `to_line`,
/// `worktree take` with an agent outside the pool's words, or `worktree release` with both a take
/// id and `force` or with neither. Then `Command::Init`, which goes to [`init`], and every could-not-run of the
/// command's own function.
pub fn run(
    command: Command,
    manifest: &Manifest,
    checker: &[&Path],
    extensions: &mut [Box<dyn Extension>],
) -> Result<ExitCode, String> {
    // Refused before an extension's `resolve` runs, so a value that holds a refused combination
    // does no work, per
    // `design@knowledge-architect@a-refused-argument-combination-is-a-domain-type`.
    match &command {
        Command::Mcp => {
            return Err("the binary must hand mcp to cli::mcp with its build inventory".into())
        }
        Command::Check(args) => drop(check_mode(args)?),
        Command::Changelog(args) => drop(changelog_request(args)?),
        Command::Show(args) => drop(show_view(args)?),
        Command::Worktree(args) => drop(args.verb.typed()?),
        Command::History(args) => drop(args.verb.typed()?),
        Command::Transcript(TranscriptArgs {
            verb: TranscriptVerb::Show(args),
        }) if args.from.is_some() && args.from_line.is_some() => {
            return Err("`--from` and `--from-line` exclude each other".to_string())
        }
        Command::Transcript(TranscriptArgs {
            verb: TranscriptVerb::Show(args),
        }) if args.to.is_some() && args.to_line.is_some() => {
            return Err("`--to` and `--to-line` exclude each other".to_string())
        }
        _ => {}
    }
    // Every command reads the manifest as its extensions resolved it: the files they generate
    // are outside every walk, and a table they refuse is phase 1 of `check`.
    let mut configured = manifest.clone();
    crate::extension::configure(&mut configured, extensions);
    let manifest = &configured;
    match command {
        #[cfg(target_os = "linux")]
        Command::Operation(_) | Command::InternalCheck { .. } | Command::InternalWorker { .. } => {
            Err("use cli::Embedding::dispatch for operations".into())
        }
        Command::Journal(request) => {
            let text = request.execute(manifest.root(), false)?;
            output::write(format_args!("{text}\n"));
            Ok(ExitCode::SUCCESS)
        }
        Command::Mcp => unreachable!("checked above"),
        Command::Check(args) => commands::check(manifest, check_mode(&args)?, checker, extensions)
            .map(|o| commands::render(&o.into())),
        Command::Migration { staged, action } => match action {
            None => commands::migration(manifest, staged, checker, extensions)
                .map(|report| commands::render(&commands::Outcome::Migration(report))),
            Some(_) if staged => {
                Err("migration registers operates only on the working tree".into())
            }
            Some(MigrationAction::Registers { apply }) => {
                commands::migrate_registers(manifest, checker, apply)
                    .map(|report| commands::render(&commands::Outcome::Registers(report)))
            }
        },
        Command::Show(args) => {
            let view = show_view(&args)?;
            capture::query(manifest.root(), || {
                query::show(manifest, &args.reference, view, checker)
            })
        }
        Command::Id(args) => {
            capture::query(manifest.root(), || query::id(manifest, &args.ids, checker))
        }
        Command::Issues(args) => capture::query(manifest.root(), || {
            query::issues(
                manifest,
                &IssuesFilter {
                    kind: args.kind,
                    group: args.group,
                    terms: args.terms,
                },
                checker,
            )
        }),
        Command::Tripwires(args) => capture::query(manifest.root(), || {
            query::tripwires(
                manifest,
                &TripwiresFilter {
                    guarding: args.guarding,
                    terms: args.terms,
                },
                checker,
            )
        }),
        Command::Generate(args) => {
            let mode = if args.staged {
                IndexMode::Staged
            } else {
                IndexMode::Working
            };
            commands::index(manifest, mode, checker, extensions)
                .map(|o| commands::render(&o.into()))
        }
        Command::Model => {
            commands::model(manifest, checker, extensions).map(|o| commands::render(&o.into()))
        }
        Command::Anchors => capture::query(manifest.root(), || query::anchors(manifest, checker)),
        // A consumer can inspect a dependency upgrade before adopting the
        // new version. This command promises no writes, even to local state.
        Command::Changelog(args) => query::changelog(manifest, &changelog_request(&args)?),
        Command::Commits(args) => commands::commits(
            manifest,
            args.range.as_deref(),
            args.base.as_deref(),
            checker,
            extensions,
        )
        .map(|o| commands::render(&o.into())),
        Command::Setup {
            apply,
            migrate,
            handbook,
        } => knowledge_architect_create::setup(manifest, apply, migrate, handbook),
        Command::NewComponent(args) => knowledge_architect_create::new_component(
            manifest,
            &args.dir,
            &args.description,
            checker,
            extensions,
        ),
        Command::Partition {
            register,
            anchor,
            heading,
            partitions,
            bodies,
        } => capture::query(manifest.root(), || {
            for part in query::partitions(
                manifest,
                checker,
                &register,
                anchor.as_deref(),
                heading.as_deref(),
                partitions,
            )? {
                part.print(bodies);
            }
            Ok(ExitCode::SUCCESS)
        }),
        Command::Transcript(args) => {
            let verb = with_branch_worktrees(manifest.root(), args.verb.into())?;
            knowledge_architect_transcript::transcript(manifest.root(), &verb)
        }
        Command::Worktree(args) => worktree::run(manifest.root(), &args.verb.typed()?),
        Command::Mutate { command } => {
            Ok(knowledge_architect_mutate::run(&mutation_root()?, &command))
        }
        Command::History(args) => {
            // Before the top level is asked of git, as the history crate refuses before git runs.
            knowledge_architect_history::refuse_index_file()?;
            let top = work_tree_top()?;
            let command = args.verb.typed()?;
            // The hook, built where the manifest is found, runs on each new commit's tree of a
            // rewrite that changes trees.
            let hook = generated_files::GeneratedFiles::new(manifest.root(), checker, extensions)?;
            knowledge_architect_history::run(&top, &command, manifest.base(), Some(&hook))
        }
        // A binary hands `init` to [`init`] before it locates a project, since `init` is what
        // makes one, per `design@cli@init-is-handed-over-before-a-project-is-located`; reaching
        // here means the binary skipped that step, inside a project.
        Command::Init(_) => Err(format!(
            "`init` creates a project, and {} already holds one; a binary dispatches `init` to \
             `cli::init` before it locates a project",
            manifest.root().display()
        )),
    }
}

/// The mode of `check`, or the refusal of a value that asks two, which clap refuses while parsing
/// and only a value built by hand can hold.
fn check_mode(args: &CheckArgs) -> Result<CheckMode, String> {
    match (args.fix, args.staged) {
        (true, true) => Err("`--fix` and `--staged` exclude each other".to_string()),
        (true, false) => Ok(CheckMode::Fix),
        (false, true) => Ok(CheckMode::Staged),
        (false, false) => Ok(CheckMode::Working),
    }
}

/// Supply the current and historical paths for a branch. A failed lookup can hide
/// sessions whose only evidence is a directory change, per
/// `design@transcript@branch-sessions-by-git-branch-or-worktree`.
fn with_branch_worktrees(
    root: &std::path::Path,
    mut verb: knowledge_architect_transcript::TranscriptVerb,
) -> Result<knowledge_architect_transcript::TranscriptVerb, String> {
    use knowledge_architect_transcript::TranscriptVerb as Typed;
    let (branch, worktrees) = match &mut verb {
        Typed::List(o) => (&o.branch, &mut o.branch_worktrees),
        Typed::Search(o) => (&o.branch, &mut o.branch_worktrees),
        Typed::Show(_) => return Ok(verb),
    };
    if let Some(branch) = branch {
        *worktrees = knowledge_architect_worktree_pool::feature_paths(root, branch)
            .map_err(|e| format!("cannot locate feature worktrees for `{branch}`: {e}"))?;
    }
    Ok(verb)
}

/// The request of `changelog`, or the refusal of a `--to` not above `--from`, which the type of
/// `query` cannot hold: the parse's refusal of a command line, through `ChangelogArgs`'s
/// conversion, and `run`'s of a value built by hand, before any work.
fn changelog_request(args: &ChangelogArgs) -> Result<ChangelogRequest, String> {
    let range = VersionRange::new(args.from, args.to)
        .map_err(|why| format!("`--to` is not above `--from`: {why}"))?;
    Ok(ChangelogRequest {
        package: args.package.clone(),
        range,
        packages: args.packages.clone(),
    })
}

/// Create a knowledge-architect project at `args.path`, as `klarch init` does.
///
/// A binary calls this before [`locate`], with the same `libraries` and `packages` it hands
/// [`refuse_a_foreign_build`] and the same `checker` and `extensions` it hands [`run`]. After the
/// first write, a failure is exit 1 with the files in place, and a closed stdout still ends the
/// process with exit 2.
///
/// # Errors
///
/// Returns a refusal of `knowledge_architect_create::init`, made before anything is written,
/// which the binary prints before it exits 2: among its causes, a working directory that cannot
/// be read, a PATH that already holds a manifest, and a PATH with no basename to name the project
/// by when no name is given.
pub fn init(
    args: InitArgs,
    libraries: &[Library],
    packages: &[&str],
    checker: &[&Path],
    extensions: &mut [Box<dyn Extension>],
) -> Result<ExitCode, String> {
    // Library callers can construct InitArgs without passing through clap.
    let (components, unpaired) = args.components.as_chunks::<2>();
    if !unpaired.is_empty() {
        return Err("each --component needs a directory and a description".into());
    }
    let options = knowledge_architect_create::InitOptions {
        path: match args.path {
            Some(path) => path,
            None if components.is_empty() => ".".into(),
            None => return Err("give an explicit project path with --component".into()),
        },
        name: args.name,
        // Each `--component` takes exactly two values, so the list pairs up in order.
        components: components
            .iter()
            .map(|[path, description]| (std::path::PathBuf::from(path), description.clone()))
            .collect(),
        rust: args.rust,
        command: args.command,
        vcs: args.vcs.map(|vcs| match vcs {
            Vcs::Git => knowledge_architect_create::Vcs::Git,
            Vcs::None => knowledge_architect_create::Vcs::None,
        }),
    };
    knowledge_architect_create::init(options, libraries, packages, checker, extensions)
}

/// Run `history` where no manifest of the repository lies at or above the working directory, as
/// `klarch history` does, per
/// `design@cli@history-is-handed-over-where-no-manifest-of-the-repository-is-found`.
///
/// A binary calls this where [`history_without_manifest`] answers `true` for what
/// [`locate_typed`] found, with the same `libraries` and `packages` it hands
/// [`refuse_a_foreign_build`]. Otherwise `history` goes to [`run`] after the refusals, like every
/// other command. It refuses a build from another checkout over the top level of the git work tree
/// the working directory lies in, then runs the history crate with the base its arguments give
/// alone, since no manifest of the repository declares one.
///
/// # Errors
///
/// Returns a could-not-run message, which the binary prints before it exits 2, nothing written:
/// `GIT_INDEX_FILE` set, refused before any git runs; a working directory that cannot be read, or
/// that lies in no git work tree; git failing to say
/// where the top level is; a binary built from another checkout of the tool; a commit of
/// `--message-for` that is not UTF-8, which no revision is; and every refusal of the history
/// crate's own entry.
///
/// It hands the history crate no hook, since no manifest says which files are generated: under it
/// `move-commits` and `squash-scattered` regenerate nothing, and any conflict stops them.
pub fn history(
    args: HistoryArgs,
    libraries: &[Library],
    packages: &[&str],
) -> Result<ExitCode, String> {
    // Before the top level is asked of git, as the history crate refuses before git runs.
    knowledge_architect_history::refuse_index_file()?;
    let top = work_tree_top()?;
    refuse_a_foreign_build(&top, libraries, packages)?;
    knowledge_architect_history::run(&top, &args.verb.typed()?, None, None)
}

/// Whether a binary hands `history` to [`history`], given what [`locate_typed`] found, rather than
/// through the refusals to [`run`], or refused as every command is.
///
/// `true` where no manifest is found, and where the manifest found lies above the top level of the
/// git work tree the working directory is in, or the working directory lies in no work tree: such
/// a manifest is another repository's, as a project's directory holding a repository of its own
/// that is no submodule, a mock project or a vendored one; its `[project] base` names a ref of its
/// own repository, and its pin guards that project's records, none of which this repository holds.
/// `true` also while `GIT_INDEX_FILE` is set, answered without asking git, since [`history`]
/// refuses the variable before any git runs. `false` where the manifest found lies at or below the
/// top level, and where it cannot be read, which every command refuses.
///
/// Where git cannot say where the top level is, the answer is `true`, and [`history`] refuses the
/// run with git's reason.
pub fn history_without_manifest(found: &Result<Manifest, FindError>) -> bool {
    // The decision reads the process's environment, its working directory and git's top level
    // in its arms, with no pure core tested apart: each arm's input is a fact of the process a
    // pure core would take as an argument, and the only logic left beside the match is the
    // comparison in `in_the_work_tree`, which needs both paths canonicalised on the file system.
    // A unit test would build a `Manifest` from a file and a work tree, the setup of the tests
    // through the binary in `path@testing@tests/history.rs`, which drive each arm as a consumer
    // sees it, which way `history` goes, and record a mutation of each.
    match found {
        Err(FindError::NotFound { .. }) => true,
        Err(FindError::Unreadable(_)) => false,
        Ok(_) if knowledge_architect_history::refuse_index_file().is_err() => true,
        Ok(manifest) => !in_the_work_tree(manifest.root()),
    }
}

fn mutation_root() -> Result<std::path::PathBuf, String> {
    let cwd = std::env::current_dir().map_err(|e| e.to_string())?;
    knowledge_architect_git::top_level(&cwd)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "mutate requires a Git worktree".into())
}

/// Whether `root` lies at or below the top level of the git work tree the working directory is
/// in; `false` where the working directory lies in no work tree, or where it or git cannot say.
/// Both sides are canonicalised, since git gives the top level with its symbolic links resolved.
fn in_the_work_tree(root: &std::path::Path) -> bool {
    let canonical = |p: &std::path::Path| p.canonicalize().unwrap_or_else(|_| p.to_path_buf());
    match work_tree_top() {
        Ok(top) => canonical(root).starts_with(canonical(&top)),
        Err(_) => false,
    }
}

/// The top level of the git work tree the working directory lies in, which `history` reads its
/// range, its refs and its paths from, never the manifest's root: a commit can change a path
/// outside the project's directory where the manifest sits below the top level.
fn work_tree_top() -> Result<std::path::PathBuf, String> {
    let cwd =
        std::env::current_dir().map_err(|e| format!("cannot read the working directory: {e}"))?;
    knowledge_architect_git::top_level(&cwd)
        .map_err(|e| format!("cannot read the top level of the git work tree: {e}"))?
        .ok_or_else(|| {
            format!(
                "{} lies in no git work tree: `history` reads the history of the repository the \
                 working directory is in",
                cwd.display()
            )
        })
}

/// The project is whatever declares itself one at or above the working directory.
///
/// Nothing about any particular repository is compiled in, so pointing the tool at a copy of a mock
/// project needs no flag and no special case.
///
/// # Errors
///
/// Returns the text of [`locate_typed`]'s error.
pub fn locate() -> Result<Manifest, String> {
    locate_typed().map_err(|e| e.to_string())
}

/// The project at or above the working directory, as [`locate`] finds it, its error typed, so a
/// binary hands `history` to [`history`] where no manifest is found, per
/// `design@cli@history-is-handed-over-where-no-manifest-of-the-repository-is-found`.
///
/// # Errors
///
/// [`FindError::NotFound`] where no manifest lies at or above the working directory;
/// [`FindError::Unreadable`] where the working directory cannot be read, or where
/// [`Manifest::find_typed`] finds a manifest that cannot be read or parsed, or a directory it
/// cannot search.
pub fn locate_typed() -> Result<Manifest, FindError> {
    let cwd = std::env::current_dir()
        .map_err(|e| FindError::Unreadable(format!("cannot read the working directory: {e}")))?;
    Manifest::find_typed(&cwd)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn a_project() -> Manifest {
        let text =
            "[project]\nname = \"probe\"\nchecker-version = \"fixture\"\ncomponents = []\n\n\
                    [walk]\nskip-dirs = []\nskip-files = []\n\n[agents]\nharness = []\n";
        Manifest::parse(Path::new("/nowhere"), text).expect("the manifest parses")
    }

    /// The claim: a binary that hands `init` to [`run`] inside a project gets a refusal naming
    /// `cli::init`, not a run of anything.
    #[test]
    fn run_refuses_init() {
        let args = InitArgs {
            path: Some(std::path::PathBuf::from(".")),
            name: None,
            command: None,
            vcs: None,
            components: Vec::new(),
            rust: false,
        };
        let err = run(Command::Init(args), &a_project(), &[], &mut []).expect_err("refused");
        assert!(err.contains("cli::init"), "{err}");
    }

    /// An extension that fails the test if any of its hooks runs, so a run that passes shows the
    /// refusal came before them.
    struct NoHookRuns;

    impl Extension for NoHookRuns {
        fn tables(&self) -> &'static [&'static str] {
            panic!("a refused value reached an extension")
        }
        fn resolve(&mut self, _: &Manifest) -> crate::extension::Resolution {
            panic!("a refused value reached an extension")
        }
        fn checks(&self) -> &'static [&'static str] {
            panic!("a refused value reached an extension")
        }
        fn dump(&self, _: &crate::Model) -> Vec<crate::extension::DumpRow> {
            panic!("a refused value reached an extension")
        }
        fn prepare(
            &mut self,
            _: &Manifest,
            _: &crate::Model,
            _: crate::extension::Tree<'_>,
            _: crate::extension::Purpose,
        ) -> Result<Box<dyn crate::extension::Prepared>, String> {
            panic!("a refused value reached an extension")
        }
    }

    /// `run` refuses `command`, and no hook of an extension ran.
    fn refused_by_run(command: Command) {
        let mut extensions: Vec<Box<dyn Extension>> = vec![Box::new(NoHookRuns)];
        assert!(run(command, &a_project(), &[], &mut extensions).is_err());
    }

    /// `run` refuses `command` with a message holding `expected`, so a refusal is told from a
    /// failure of the command it would have run, which is an `Err` too.
    fn refused_by_run_saying(command: Command, expected: &str) {
        let mut extensions: Vec<Box<dyn Extension>> = vec![Box::new(NoHookRuns)];
        let refusal = run(command, &a_project(), &[], &mut extensions).expect_err("a refusal");
        assert!(refusal.contains(expected), "{refusal}");
    }

    /// The claim: `run` refuses a `ChangelogArgs` whose `to` is not above its `from`, before an
    /// extension runs, and takes one whose `to` is above it or absent. Mutation checked: in
    /// `VersionRange::new` of `knowledge-architect-query`, `Some(to) if to <= from =>` made
    /// `Some(to) if to < from =>`; caught.
    #[test]
    fn run_refuses_a_changelog_range_holding_no_version() {
        let v = |t: &str| Version::parse(t).expect("a version");
        let args = |to: Option<&str>| ChangelogArgs {
            package: "p".to_string(),
            from: v("0.2.0"),
            to: to.map(v),
            packages: Vec::new(),
        };
        for to in ["0.2.0", "0.1.9"] {
            refused_by_run_saying(
                Command::Changelog(args(Some(to))),
                "`--to` is not above `--from`",
            );
        }
        for to in [Some("0.2.1"), None] {
            assert!(changelog_request(&args(to)).is_ok(), "{to:?}");
        }
    }

    /// The claim: `run` refuses a `CheckArgs` that asks both modes, before an extension runs.
    #[test]
    fn run_refuses_a_check_value_asking_both_modes() {
        refused_by_run(Command::Check(CheckArgs {
            fix: true,
            staged: true,
        }));
    }

    /// The claim: `run` refuses a `ShowArgs` whose options exclude each other, as parsing does.
    #[test]
    fn show_refuses_the_same_combinations_parsed_or_built() {
        use clap::Parser;
        #[derive(Parser)]
        struct Line {
            #[command(flatten)]
            args: ShowArgs,
        }
        for (options, tag, bodies, without_supplement, expected) in [
            (&["--bodies"][..], None, true, false, Err("needs `--tag`")),
            (
                &["--tag", "warning", "--without-supplement"],
                Some(DesignTag::Warning),
                false,
                true,
                Err("exclude each other"),
            ),
            (
                &["--tag", "implementation-gap", "--bodies"],
                Some(DesignTag::ImplementationGap),
                true,
                false,
                Ok(ShowView::Tagged {
                    tag: DesignTag::ImplementationGap,
                    bodies: true,
                }),
            ),
        ] {
            let args = || ShowArgs {
                reference: "register@*@design".into(),
                without_supplement,
                tag,
                bodies,
            };
            let line = ["show", "register@*@design"].iter().chain(options);
            let parsed = Line::try_parse_from(line);
            match expected {
                Ok(view) => {
                    assert_eq!(show_view(&args()), Ok(view));
                    assert_eq!(show_view(&parsed.unwrap().args), Ok(view));
                }
                Err(reason) => {
                    refused_by_run_saying(Command::Show(args()), reason);
                    assert!(parsed.is_err(), "{options:?}");
                }
            }
        }
        assert!(Line::try_parse_from(["show", "x", "--tag", "alternative"]).is_err());
    }

    /// The claim: `run` refuses a `TranscriptShowArgs` holding both starts, which clap refuses while
    /// parsing, rather than drop one in the conversion.
    #[test]
    fn run_refuses_a_transcript_show_value_with_both_starts() {
        refused_by_run_saying(
            Command::Transcript(TranscriptArgs {
                verb: TranscriptVerb::Show(TranscriptShowArgs {
                    session: "s".to_string(),
                    from: Some("words".to_string()),
                    from_line: Some(3),
                    to: None,
                    to_line: None,
                    subagents: false,
                    tools: false,
                    conversation: false,
                    full: false,
                    all_projects: false,
                    json: false,
                    redact: false,
                }),
            }),
            "`--from` and `--from-line` exclude each other",
        );
    }

    /// The claim: `run` refuses a `TranscriptShowArgs` holding both ends, which clap refuses while
    /// parsing, rather than drop one in the conversion. Mutation checked: the guard
    /// `args.to.is_some() &&` made `false &&`; caught.
    #[test]
    fn run_refuses_a_transcript_show_value_with_both_ends() {
        refused_by_run_saying(
            Command::Transcript(TranscriptArgs {
                verb: TranscriptVerb::Show(TranscriptShowArgs {
                    session: "s".to_string(),
                    from: None,
                    from_line: None,
                    to: Some("words".to_string()),
                    to_line: Some(3),
                    subagents: false,
                    tools: false,
                    conversation: false,
                    full: false,
                    all_projects: false,
                    json: false,
                    redact: false,
                }),
            }),
            "`--to` and `--to-line` exclude each other",
        );
    }

    /// The claim: `run` refuses a `worktree take` value holding an agent outside the pool's words,
    /// before an extension runs. Mutation checked, in `run`:
    /// `Command::Worktree(args) => drop(args.verb.typed()?),` removed; caught, the extension's
    /// hook panicking.
    #[test]
    fn run_refuses_a_worktree_value_outside_the_words() {
        refused_by_run_saying(
            Command::Worktree(WorktreeArgs {
                verb: WorktreeVerb::Take(WorktreeTakeArgs {
                    agents: vec!["../a".to_string()],
                    at: None,
                    json: false,
                }),
            }),
            "is refused",
        );
    }

    /// The claim: `run` refuses a hand-built history value holding a combination the declarations
    /// refuse, before an extension runs: `move-commits` with both `after` and `onto`,
    /// `squash-scattered` with `fixups` beside a commit named, and with both `message_file` and
    /// `keep_anchor_message`. Mutations checked: in `run`,
    /// `Command::History(args) => drop(args.verb.typed()?),` removed; in `typed` of
    /// `path@cli@src/cli/history.rs`, `(Some(_), Some(_)) => {` made
    /// `(Some(_), Some(_)) if a.apply => {` with `(None, Some(onto))` made `(_, Some(onto))`, and
    /// the guard `if a.fixups` of the refusal made `if false`; each caught.
    #[test]
    fn run_refuses_a_history_value_holding_a_refused_combination() {
        let moved = HistoryMoveCommitsArgs {
            commits: vec!["a".to_string()],
            after: Some("b".to_string()),
            onto: Some("c".to_string()),
            base: None,
            apply: false,
        };
        refused_by_run_saying(
            Command::History(HistoryArgs {
                verb: HistoryVerb::MoveCommits(moved),
            }),
            "exclude each other",
        );
        let gathered = |fixups: bool, message_file: Option<std::path::PathBuf>, keep: bool| {
            Command::History(HistoryArgs {
                verb: HistoryVerb::SquashScattered(HistorySquashScatteredArgs {
                    commits: vec!["a".to_string(), "b".to_string()],
                    fixups,
                    anchor: "oldest".to_string(),
                    message_file,
                    keep_anchor_message: keep,
                    base: None,
                    apply: false,
                }),
            })
        };
        refused_by_run_saying(gathered(true, None, false), "takes no commit named");
        refused_by_run_saying(
            gathered(false, Some(std::path::PathBuf::from("m")), true),
            "exclude each other",
        );
    }

    /// The claim: `run` refuses a `worktree release` value holding both a take id and `--force`,
    /// and one holding neither, before an extension runs. Mutation checked, in `run`: as for
    /// `run_refuses_a_worktree_value_outside_the_words`; caught.
    #[test]
    fn run_refuses_a_worktree_release_with_both_or_neither() {
        let release = |take: Option<&str>, force: Vec<u32>| {
            Command::Worktree(WorktreeArgs {
                verb: WorktreeVerb::Release(WorktreeReleaseArgs {
                    take: take.map(str::to_string),
                    slots: Vec::new(),
                    force,
                }),
            })
        };
        refused_by_run_saying(
            release(Some("20261205-101530"), vec![1]),
            "exclude each other",
        );
        refused_by_run_saying(release(None, Vec::new()), "give a take id");
    }
}
