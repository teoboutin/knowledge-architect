//! `check`'s commands as a command line: their clap declarations, their dispatch, and finding the
//! project, per `design@cli@the-commands-are-a-library-module`.
//!
//! A binary parses its arguments, flattening [`Command`] into its own command enum, and hands the
//! parsed command to [`Embedding::dispatch`] with the directories of its own source. A check does not find the project
//! itself: it would have to do it from its own location, and then could not be run against a model
//! built in memory. The logic of each command is
//! the typed function of the crate that holds it, such as [`knowledge_architect_check::commands`]. The declarations
//! refuse contradicting options, and nothing after the parse looks again.
//!
//! Arguments are declared, never parsed by hand, per `design@cli@arguments-parse-through-clap`, and
//! the exit codes are `design@cli@exit-code-ladder`.

use std::path::Path;
use std::process::ExitCode;

use clap::{Args, Subcommand};

use knowledge_architect_model::changelog::Version;
use knowledge_architect_model::table::DesignTag;
use knowledge_architect_query::{
    self as query, ChangelogRequest, IssuesFilter, ShowView, VersionRange,
};

use crate::check::commands::{self, CheckMode, IndexMode};
use crate::extension::Extension;
use crate::Manifest;

mod dispatch;
pub use dispatch::Embedding;
mod generated_files;
mod history;
pub use history::{
    HistoryArgs, HistoryBackupsArgs, HistoryListLargePathsArgs, HistoryMoveCommitsArgs,
    HistoryRewordArgs, HistorySquashScatteredArgs, HistoryVerb,
};
mod project;
pub use project::locate;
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
    /// Judge the project's record: its structure, its citations and its generated files.
    Check(CheckArgs),
    /// Convert what an older version left, where that takes no judgement.
    Migration {
        /// What to convert in the working tree.
        #[command(subcommand)]
        action: MigrationAction,
    },
    /// Read an entry, register inventory, principles or assumptions. Use * for a summary across components.
    Show(ShowArgs),
    /// Say whether an id is free, or everything the project defines under it.
    Id(IdArgs),
    /// List the open issues, one row each.
    ///
    /// Exits 1 when a text or a filter leaves no row. An empty list, whole or of one anchor, exits 0.
    /// A kind or a group that does not exist exits 2.
    Issues(IssuesArgs),
    /// Regenerate the handbook, assembled changelog and extension outputs.
    Generate(GenerateArgs),
    /// Print what the checker read in each file, such as headings and citations, to diagnose the
    /// checker itself.
    Model,
    /// List the names citations use for components and locations, with the paths of their registers.
    Anchors,
    /// Print what changed in a dependency between two versions.
    ///
    /// The text comes from the changelogs in the sources Cargo fetched, for the named package and
    /// every other dependency from the same repository, or for the packages you name. It writes
    /// nothing and reaches no network. After editing a version in Cargo.toml, run `cargo fetch`
    /// first.
    Changelog(ChangelogArgs),
    /// Judge each commit of a range, its message and its files, or HEAD alone.
    Commits(CommitsArgs),
    /// Preview the ignore rules and the adoption of the handbook.
    Setup {
        /// Make the proposed changes.
        #[arg(long)]
        apply: bool,
        /// Adopt generated AGENTS.md and a committed handbook with editable project sources.
        #[arg(long)]
        handbook: bool,
    },
    /// Create a Rust workspace with verification tools, a handbook and project records.
    Init(InitArgs),
    /// Add a Component to the project: its line in the manifest, its documents and its register
    /// homes. Existing project documents are preserved.
    NewComponent(NewComponentArgs),
    /// Select a register and print balanced inventories to investigate.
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
    /// Give each agent a checkout of its own, or make a worktree for a new branch.
    ///
    /// A clone keeps a pool of reusable checkouts, called slots. `take` lends one to each agent,
    /// with a scratch directory, and `release` gives it back. `feature` makes a worktree for
    /// lasting work on a branch.
    Worktree(WorktreeArgs),
    /// Break some code on purpose and see whether a test command notices.
    ///
    /// Paths and commands start at the project's root, or at the top of the Git worktree where
    /// there is no project. No manifest is needed.
    Mutate {
        #[command(subcommand)]
        /// Apply one mutation or recover from an interrupted run.
        command: knowledge_architect_mutate::MutateCommand,
    },
    /// Rewrite the commits of a branch, or find the large files it adds.
    ///
    /// These commands also run in a repository with no manifest. A rewrite prints its plan, and
    /// changes something only with `--apply`. It then keeps the old branch in a backup.
    // Named `history`, as the crate is: the name covers rewrites of a branch's history and queries
    // over it, such as `list-large-paths`, which rewrites nothing. The rival, `rewrite`, names the
    // rewrites alone; `git` is the name of the library that wraps git.
    History(HistoryArgs),
}

/// The arguments of `changelog`.
///
/// A parse refuses a `to` not above `from`, before the project is located.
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
/// parse fails with a usage error, exit 2, per `design@cli@arguments-parse-through-clap`.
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

/// The name `init` gives a project, checked by the rule of `init` while parsing.
fn project_name(value: &str) -> Result<String, String> {
    crate::create::check_name(value).map(|()| value.to_string())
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
    /// By default init writes a workspace, xtask and Cargo aliases, and declares `cargo klarch` as
    /// the project's command.
    #[arg(long = "docs-only", action = clap::ArgAction::SetFalse)]
    pub rust: bool,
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
    /// The revision the branch started from, such as `origin/main`, in place of `[project] base`.
    /// It matters only where the manifest sets `[commits] refuse-branch-shas`, which refuses a
    /// citation of a commit between that point and the newest commit judged. A base that names no
    /// commit, or shares no history with the branch, then ends the run with exit 2. The manifest
    /// still needs a base of its own.
    #[arg(long, value_name = "BASE")]
    pub base: Option<String>,
}

/// The arguments of `show`.
#[derive(Args)]
pub struct ShowArgs {
    /// What to read. `design@<component>@<id>` names one entry, and so do the kinds `grounding` and
    /// `issue`. `goal@<id>`, `principle@<id>` and `assumption@<id>` need no component.
    /// `register@<component>@design` lists a register, and `register@*@design` counts its entries
    /// in every component. `principles` and `assumptions` print all of them. The command
    /// `klarch anchors` lists the component names.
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
    /// in it. With `warning`, a register your project declares with the subject shape works too.
    /// Exits 1 when no heading matches.
    #[arg(long, value_name = "TAG", value_parser = design_tag(), conflicts_with = "without_supplement")]
    pub tag: Option<DesignTag>,
    /// Follow the outline with each matching subject whole, once, and the introductions it needs.
    // clap waives `requires = "tag"` where an option that `--tag` conflicts with is given, so the pair is
    // refused by name.
    #[arg(long, requires = "tag", conflicts_with = "without_supplement")]
    pub bodies: bool,
}

/// Offer the tags the model knows, so `--help` and the refusal list them.
fn design_tag() -> impl clap::builder::TypedValueParser<Value = DesignTag> {
    use clap::builder::TypedValueParser;
    clap::builder::PossibleValuesParser::new(DesignTag::ALL.map(DesignTag::name))
        .try_map(|name| DesignTag::named(&name).ok_or("unknown design tag"))
}

/// What `show` delivers. The declaration refuses `--tag` beside `--without-supplement`, and
/// `--bodies` without `--tag`.
fn show_view(args: &ShowArgs) -> ShowView {
    match (args.tag, args.without_supplement) {
        (Some(tag), _) => ShowView::Tagged {
            tag,
            bodies: args.bodies,
        },
        (None, true) => ShowView::WithoutSupplement,
        (None, false) => ShowView::Whole,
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

/// Run a command over the project at `manifest`. [`Embedding::dispatch`] calls this after it has
/// found the project and refused a wrong build or version. This function does neither.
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
/// Returns a could-not-run message, which the caller prints before it exits 2: that of the
/// command's own function, or for `Command::Init`, which goes to [`init`].
pub fn run(
    command: Command,
    manifest: &Manifest,
    checker: &[&Path],
    extensions: &mut [Box<dyn Extension>],
) -> Result<ExitCode, String> {
    // Every command reads the manifest as its extensions resolved it: the files they generate
    // are outside every walk, and a table they refuse is phase 1 of `check`.
    let mut configured = manifest.clone();
    crate::extension::configure(&mut configured, extensions);
    let manifest = &configured;
    match command {
        Command::Check(args) => commands::check(manifest, check_mode(&args), checker, extensions)
            .map(|o| commands::render(&o.into())),
        Command::Migration {
            action: MigrationAction::Registers { apply },
        } => commands::migrate_registers(manifest, checker, apply)
            .map(|report| commands::render(&commands::Outcome::Registers(report))),
        Command::Show(args) => query::show(manifest, &args.reference, show_view(&args), checker),
        Command::Id(args) => query::id(manifest, &args.ids, checker),
        Command::Issues(args) => query::issues(
            manifest,
            &IssuesFilter {
                kind: args.kind,
                group: args.group,
                terms: args.terms,
            },
            checker,
        ),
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
        Command::Anchors => query::anchors(manifest, checker),
        // A consumer can inspect a dependency upgrade before adopting the
        // new version.
        Command::Changelog(args) => query::changelog(manifest, &changelog_request(&args)?),
        Command::Commits(args) => commands::commits(
            manifest,
            args.range.as_deref(),
            args.base.as_deref(),
            checker,
            extensions,
        )
        .map(|o| commands::render(&o.into())),
        Command::Setup { apply, handbook } => crate::create::setup(manifest, apply, handbook),
        Command::NewComponent(args) => crate::create::new_component(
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
        } => {
            let parts = query::partitions(
                manifest,
                checker,
                &register,
                anchor.as_deref(),
                heading.as_deref(),
                partitions,
            )?;
            if parts.is_empty() {
                query::print_no_partition(&register, anchor.as_deref());
            }
            for part in parts {
                part.print(bodies);
            }
            Ok(ExitCode::SUCCESS)
        }
        Command::Transcript(args) => {
            let verb = with_branch_worktrees(manifest.root(), args.verb.into())?;
            knowledge_architect_transcript::transcript(manifest.root(), &verb)
        }
        Command::Worktree(args) => worktree::run(manifest.root(), &args.verb.typed()),
        Command::Mutate { command } => Ok(knowledge_architect_mutate::run(
            &project::mutation_root()?,
            &command,
        )),
        Command::History(args) => {
            let top = project::work_tree_top("history")?;
            let command = args.verb.typed()?;
            // The hook, built where the manifest is found, runs on each new commit's tree of a
            // rewrite that changes trees.
            let hook = generated_files::GeneratedFiles::new(manifest.root(), checker, extensions)?;
            knowledge_architect_history::run(&top, &command, manifest.base(), Some(&hook))
        }
        // `init` makes the project, so `Embedding::dispatch` never sends it here. A program that
        // calls `run` itself can.
        Command::Init(_) => Err(format!(
            "`init` creates a project, and {} already holds one; a binary dispatches `init` to \
             `cli::init` before it locates a project",
            manifest.root().display()
        )),
    }
}

/// The mode of `check`. The declaration refuses `--fix` beside `--staged`.
fn check_mode(args: &CheckArgs) -> CheckMode {
    if args.fix {
        CheckMode::Fix
    } else if args.staged {
        CheckMode::Staged
    } else {
        CheckMode::Working
    }
}

/// Supply the path of a branch's feature worktree. A failed lookup can hide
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
        *worktrees = knowledge_architect_worktree_pool::feature_path(root, branch)
            .map_err(|e| format!("cannot locate the feature worktree of `{branch}`: {e}"))?
            .into_iter()
            .collect();
    }
    Ok(verb)
}

/// The request of `changelog`, or the refusal of a `--to` not above `--from`, which the type of
/// `query` cannot hold. `ChangelogArgs` calls it while parsing.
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
/// [`Embedding::dispatch`] calls this. A program that does so itself calls it before [`locate`], with the same `libraries` and `packages` it hands
/// [`refuse_a_foreign_build`] and the same `checker` and `extensions` it hands [`run`]. After the
/// first write, a failure is exit 1 with the files in place, and a closed stdout still ends the
/// process with exit 2.
///
/// # Errors
///
/// Returns a refusal of `crate::create::init`, made before anything is written,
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
    let options = crate::create::InitOptions {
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
        vcs: args.vcs,
    };
    crate::create::init(options, libraries, packages, checker, extensions)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn a_project() -> Manifest {
        let text =
            "[project]\nhandbook = 'v1'\nname = \"probe\"\nchecker-version = \"fixture\"\ncomponents = []\n\n\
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
            vcs: None,
            components: Vec::new(),
            rust: false,
        };
        let err = run(Command::Init(args), &a_project(), &[], &mut []).expect_err("refused");
        assert!(err.contains("cli::init"), "{err}");
    }
}
