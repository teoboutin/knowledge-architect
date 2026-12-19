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
use knowledge_architect_query::{
    self as query, ChangelogRequest, IssuesFilter, TripwiresFilter, VersionRange, WorklistMode,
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
mod ground;
mod stdio;
mod workflow;
pub use ground::{
    GroundArgs, GuidanceArgs, InspectArgs, OrientArgs, RecordArgs, ResolveArgs, ResumeArgs,
    VerificationArgs, VerifyArgs,
};
pub use workflow::mcp;
use workflow::Request;
mod history;
pub use history::{
    HistoryArgs, HistoryBackupsArgs, HistoryListLargePathsArgs, HistoryMoveCommitsArgs,
    HistoryRewordArgs, HistorySquashScatteredArgs, HistoryVerb,
};
mod transcript;
pub use transcript::{
    TranscriptArgs, TranscriptListArgs, TranscriptSearchArgs, TranscriptShowArgs, TranscriptVerb,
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

/// The default of `worklist --bound`, which `--verify` takes no other value of.
const DEFAULT_WORKLIST_BOUND: usize = 40000;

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
    /// Record a concern with evidence, starting Work or adding to it.
    Record(RecordArgs),
    /// Check the committed checkout and retain the actual outcome.
    Verify(VerifyArgs),
    /// Review a committed change using the scope file. Without `--preview` it launches paid
    /// workers that run shell commands and edit their leased checkout, which release discards.
    Review(VerificationArgs),
    /// Audit an existing surface independently of a change. Without `--preview` it launches paid
    /// workers that run shell commands and edit their leased checkout, which release discards.
    Audit(VerificationArgs),
    /// Record a main-session disposition for one or more concerns.
    Resolve(ResolveArgs),
    /// Serve workflow tools to an MCP client over stdin and stdout.
    Mcp,
    /// Read guidance for one activity or search purpose.
    Guidance(GuidanceArgs),
    /// Discover saved Work without starting a worker.
    Orient(OrientArgs),
    /// Inspect evidence, obligations and pending questions.
    Inspect(InspectArgs),
    /// Start a search with paid independent workers that run shell commands and edit their leased
    /// checkout, which release discards.
    Ground(GroundArgs),
    /// Resume a search, review or audit, optionally answering a question. It can launch paid
    /// workers that run shell commands and edit their leased checkout, which release discards.
    Resume(ResumeArgs),
    /// Every check, over one walk, in four phases.
    Check(CheckArgs),
    /// List outstanding uses of legacy records during migration. Changes nothing.
    Migration {
        /// Inspect the index, including its own declaration of compatibility.
        #[arg(long)]
        staged: bool,
    },
    /// One recorded entry, whole, or an issue up to its `## Supplement`, and every reference to it.
    Show(ShowArgs),
    /// Whether each id is free: every entity the project defines under it, or `free`, or that it
    /// is no id.
    Id(IdArgs),
    /// Every issue entry, one row each.
    Issues(IssuesArgs),
    /// Every tripwire entry, one row each.
    Tripwires(TripwiresArgs),
    /// Regenerate every generated index in place.
    Index(IndexArgs),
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
    /// Create a manifest, shared root introduction, documents and register homes.
    Init(InitArgs),
    /// Add a Component to the project: its line in the manifest, its documents and its register
    /// homes. Existing project documents are preserved.
    NewComponent(NewComponentArgs),
    /// The work list of a record search: the selection computed from the seeds, the pull-ins and
    /// the Components the work touches, grouped into clusters inside its search unit, a Component
    /// or a declared location, packed into agents by search unit, with one report skeleton per
    /// agent; the title listing the seed review reads; the left-out list of a search; or the
    /// check of the filled reports.
    // Boxed, since its arguments are the largest of every command's, and a variant that large would
    // make every value of `Command` as large, which clippy's `large_enum_variant` refuses on the
    // `x86_64-pc-windows-gnu` target, in this crate and in a maintenance binary that holds a
    // `Command`, as the Rust scaffold does.
    Worklist(Box<WorklistArgs>),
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

/// The arguments of `worklist`.
#[derive(Args)]
pub struct WorklistArgs {
    /// Write the work list into DIR, a new or empty directory outside the project. The search
    /// reads a selection of the record: the seeds, every entry that cites a seed and every entry a
    /// seed cites, one hop, but a goal, principle or assumption, which a hop never selects, with the
    /// `rejected` entries their heads cite and the issues and tripwires that cite those heads; each
    /// pull-in alone; every entry of a declared register whose `search-whole-for` names a
    /// Component the work touches; every goal; and every
    /// principle or assumption whose `**Applies to:**` list names `*` or a Component the work touches, or that
    /// is a seed or a pull-in. Unclear applicability selects the entry with a warning.
    /// It writes `agents.txt`, `work.txt`, `shown.md`, the snapshot no
    /// agent is given, which also lists the planned files, the Components named, the seeds, the
    /// pull-ins and every entry selected, and per agent a directory holding its entries whole,
    /// an issue up to its `## Supplement` as `show --without-supplement` prints it,
    /// with its context entries, the title lines of the principles and assumptions its entries cite and of the
    /// other entries they cite that no agent grades, and the goal title lines, and the report it
    /// fills. It prints the selection's size against the whole record's.
    #[arg(
        long,
        value_name = "DIR",
        conflicts_with_all = ["verify", "titles", "left_out"],
        required_unless_present_any = ["verify", "check", "titles", "left_out"]
    )]
    pub out: Option<std::path::PathBuf>,
    /// Write the title listing the seed review reads into DIR, a new or empty directory outside the
    /// project: `titles.md`, every entry of the record but the goals that are no seed, each by its
    /// title, under the planned files and the Components they touch. It numbers the seeds; it lists
    /// the entries `--out` would select from the same `--seed`, `--seeds-from`, `--planned` and
    /// `--component`, each with the numbers of the seeds that select it; and it lists every other
    /// entry, an issue with its trigger, from a `### Trigger` subsection, and its re-entry point,
    /// from a `### Re-entry` or `### Re-entry point` subsection, or else from the first paragraph
    /// that opens with `Re-entry point:` or `The re-entry point:`, bold or not, in any case, the
    /// label dropped, or the paragraph after it where the label stands alone, or else from the
    /// first paragraph that names a re-entry point, in any case, and a tripwire with its firing
    /// clause, up to the entry's next bold label; both lists by search unit.
    #[arg(long, value_name = "DIR", conflicts_with_all = ["verify", "left_out"])]
    pub titles: Option<std::path::PathBuf>,
    /// Print the left-out list of the search whose work list `--out` wrote into DIR: every entry
    /// of the record its snapshot holds that no agent of the search graded, one reference per
    /// line, then the count. It reads the snapshot alone and writes nothing.
    #[arg(long = "left-out", value_name = "DIR", conflicts_with = "verify")]
    pub left_out: Option<std::path::PathBuf>,
    /// Check the reports the agents filled in DIR, a directory `--out` wrote. It first removes
    /// every `verdicts-*.md`, the `generated-lines.md`, the `gaps.md`, the `fit-lines.md` and the
    /// `closing-sections.md` of DIR. Every entry an agent was given
    /// has one verdict line in its report, in the verdicts its register admits and the actions its
    /// verdict admits; `against` names subjects `work.txt` lists, or is `-` on `unrelated` and on
    /// `constrains` with the action `none`; the quotation is a run of at least eight whole words of
    /// the entry's own text, below its first line, or all of a shorter one; a reason is given; and
    /// a seed or an entry citing one is never `unrelated`. Each report closes with `## Decided`
    /// and `## Met outside the task`. When every report passes, it writes `verdicts-<subject>.md`
    /// per subject, its act verdicts with their entries' text, then its light verdicts,
    /// `constrains` or `touches` with `respect` or `none` and no owner-question, as their lines;
    /// and `generated-lines.md`, the lines a commit message owes; at a design audit,
    /// a work list `--out` wrote with `--seeds-from`, `gaps.md`, every verdict but `constrains`
    /// and `unrelated`, and `fit-lines.md`, the lines under the plan document's citation, in place
    /// of `generated-lines.md`, a line marking a seed `(seed)` and a pull-in `(pull-in)`; and, at
    /// every occasion, `closing-sections.md`, each report's `## Decided` and
    /// `## Met outside the task`, in the order of the agents.
    #[arg(long, value_name = "DIR")]
    pub verify: Option<std::path::PathBuf>,
    /// Check the report of one agent, AGENT_DIR, a directory `agent-<n>` that `--out` wrote, by
    /// the rules `--verify` judges each report by, with the same findings, against the
    /// `agents.txt`, `work.txt` and `shown.md` of the directory that holds it. It writes and
    /// removes no file and judges no other report, so an agent runs it on its own report before
    /// it returns, while the other agents still fill theirs. Exit 0 when the report passes, 1 with
    /// its findings when it fails, 2 when AGENT_DIR names no agent of the work list, or the work list
    /// or the report cannot be read.
    #[arg(
        long,
        value_name = "AGENT_DIR",
        conflicts_with_all = [
            "out", "verify", "titles", "left_out", "bound", "seeds", "pull_ins", "planned",
            "components", "work", "subjects", "since", "seeds_from"
        ]
    )]
    pub check: Option<std::path::PathBuf>,
    /// The words one agent is given at most, the work's words included; a group above what the
    /// work leaves goes to an agent alone.
    #[arg(
        long,
        value_name = "WORDS",
        default_value_t = DEFAULT_WORKLIST_BOUND,
        conflicts_with_all = ["verify", "titles", "left_out"]
    )]
    pub bound: usize,
    /// A reference the work names, repeatable: it is selected with every entry that cites it and
    /// every entry it cites, but a goal, principle or assumption, which a hop never selects; a goal, principle
    /// or assumption seed is selected alone; each report line of an entry that cites
    /// it, or is it, names it, and such an entry is never given the verdict `unrelated`. A
    /// reference that names no entry of the record is refused, nothing written.
    #[arg(long = "seed", value_name = "REF", conflicts_with_all = ["verify", "left_out"])]
    pub seeds: Vec<String>,
    /// An entry read alone, repeatable, such as one the seed review names: it is selected alone,
    /// with no entry it cites or that cites it, and nothing attached through it. A reference that
    /// names no entry of the record is refused, nothing written.
    #[arg(
        long = "pull-in",
        value_name = "REF",
        conflicts_with_all = ["verify", "titles", "left_out"]
    )]
    pub pull_ins: Vec<String>,
    /// A file the work will change or create, repeatable, existing or not, a relative path read
    /// from the working directory: it touches the deepest Component holding it and every
    /// Component enclosing that one, the root included, which decide the principles and assumptions in scope and
    /// the declared registers a `search-whole-for` rule selects. A path outside the project, or
    /// holding a line break, is refused, nothing written.
    #[arg(
        long = "planned",
        value_name = "PATH",
        conflicts_with_all = ["verify", "left_out"]
    )]
    pub planned: Vec<std::path::PathBuf>,
    /// A Component the work touches, repeatable, by its name as a reference names it, given at an
    /// intake, which plans no file. A name that is no Component is refused, nothing written.
    #[arg(
        long = "component",
        value_name = "NAME",
        conflicts_with_all = ["verify", "left_out"]
    )]
    pub components: Vec<String>,
    /// A file of the work, repeatable: `work.txt` lists it for the agents to read, and its words
    /// come out of the bound. A relative path is read from the working directory; a file given
    /// twice, in any spelling, counts once. A file that cannot be read, or whose path holds a line
    /// break, is refused, nothing written.
    #[arg(
        long = "work",
        value_name = "PATH",
        conflicts_with_all = ["verify", "titles", "left_out"]
    )]
    pub work: Vec<std::path::PathBuf>,
    /// A subject of the work, repeatable, an id in the grammar `[a-z0-9]+(-[a-z0-9]+)+`; with
    /// none, the one subject is `whole-work`.
    #[arg(
        long = "subject",
        value_name = "ID",
        conflicts_with_all = ["verify", "titles", "left_out"],
        value_parser = subject_id
    )]
    pub subjects: Vec<String>,
    /// A revision naming one commit: every entry whose file differs between it and the work tree,
    /// an untracked file included, is marked `changed-since` in `agents.txt` and in the entries
    /// files, a mark, not a filter. A revision git cannot resolve to one commit, or a failure of
    /// git asked what changed since it or for its message, is refused with git's reason, nothing
    /// written. The work list names the commit by its subject.
    #[arg(
        long,
        value_name = "COMMIT",
        conflicts_with_all = ["verify", "titles", "left_out"]
    )]
    pub since: Option<String>,
    /// Select an authored Markdown document within a plan. A directory selects its README.md.
    /// References to design entries and declared-register entries anywhere in this document
    /// become audit seeds alongside --seed. Material is excluded. Use --verify for the results.
    #[arg(
        long = "seeds-from",
        value_name = "DOCUMENT",
        conflicts_with_all = ["verify", "left_out"]
    )]
    pub seeds_from: Option<std::path::PathBuf>,
}

/// A subject of the work, checked by its form while parsing.
fn subject_id(value: &str) -> Result<String, String> {
    if knowledge_architect_model::table::is_entry_id(value) {
        Ok(value.to_string())
    } else {
        Err(format!(
            "`{value}` is no id: a subject matches [a-z0-9]+(-[a-z0-9]+)+"
        ))
    }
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
}

/// The arguments of `init`.
#[derive(Args)]
pub struct InitArgs {
    /// The project's directory, created when it does not exist.
    #[arg(value_name = "PATH", default_value = ".")]
    pub path: std::path::PathBuf,
    /// The project's name. The default is the basename of PATH. A name a reference cannot spell, a word
    /// the tool reserves and the name of a kind are refused.
    #[arg(long, value_name = "NAME", value_parser = project_name)]
    pub name: Option<String>,
    /// A Component to add, as `new-component` adds one; repeatable. DIR is relative to PATH.
    #[arg(long = "component", value_name = "DIR")]
    pub components: Vec<std::path::PathBuf>,
    /// Also write the maintenance crate of a Rust project, `xtask`, with its virtual workspace,
    /// its cargo aliases and `/target` in `.gitignore`, as the setup guidance describes. Refused
    /// where a `Cargo.toml` lies at or above PATH, a file it writes already exists, or a Component
    /// lies at or under `target`.
    #[arg(long)]
    pub rust: bool,
    /// The project's command, written as `[project] command`; the default is `klarch`, or
    /// `cargo klarch` under `--rust`.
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
    /// the staged changes, read from git objects. To repair its generated files, run `index
    /// --staged`, then `check --staged` again; `--fix` repairs the working tree only.
    #[arg(long, conflicts_with = "fix")]
    pub staged: bool,
}

/// The arguments of `index`.
#[derive(Args)]
pub struct IndexArgs {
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
    /// The reference to print, `<kind>@<anchor>@<id>`.
    #[arg(value_name = "REF")]
    pub reference: String,
    /// Print an issue entry up to its `## Supplement`, followed by one line giving the words
    /// omitted, every reference they hold, and the command that prints the entry whole, then every
    /// reference to the entry. An entry with no supplement, an entry of another register, and a
    /// `path`, `register`, `planned` or harness reference print as without the option.
    #[arg(long)]
    pub without_supplement: bool,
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
/// prints, so a closed stdout ends the process with exit 2, and `index` and `check --fix` can return
/// exit 2 themselves, having printed why.
///
/// # Errors
///
/// Returns a could-not-run message, which the caller prints before it exits 2. Refused before any
/// extension runs: a value holding a combination the command refuses, such as `check` with both
/// `fix` and `staged`, `worklist` with not exactly one of `out`, `verify`, `check`, `titles` and
/// `left_out` or with an argument its mode takes none of, `changelog` with a `to` not above its `from`, or
/// `transcript show` with both `from` and `from_line`, or with both `to` and `to_line`,
/// `worktree take` with an agent outside the pool's words, or `worktree release` with both a take
/// id and `force` or with neither; and a `worklist` subject that is no id in the grammar of an entry id, which clap refuses while
/// parsing. Then `Command::Init`, which goes to [`init`], and every could-not-run of the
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
        Command::Review(a) | Command::Audit(a) => a.validate()?,
        Command::Resolve(a) => a.validate()?,
        Command::Guidance(a) => a.validate()?,
        Command::Orient(a) => a.validate()?,
        Command::Inspect(a) => a.validate()?,
        Command::Ground(a) => {
            a.validate()?;
        }
        Command::Resume(a) => a.validate()?,
        Command::Check(args) => drop(check_mode(args)?),
        Command::Worklist(args) => drop(worklist_mode(args)?),
        Command::Changelog(args) => drop(changelog_request(args)?),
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
        Command::Record(a) => Request::Record(a).cli(manifest, checker, extensions),
        Command::Verify(a) => Request::Verify(a).cli(manifest, checker, extensions),
        Command::Review(a) => Request::Review(a).cli(manifest, checker, extensions),
        Command::Audit(a) => Request::Audit(a).cli(manifest, checker, extensions),
        Command::Resolve(a) => Request::Resolve(a).cli(manifest, checker, extensions),
        Command::Orient(a) => Request::Orient(a).cli(manifest, checker, extensions),
        Command::Guidance(a) => Request::Guidance(a).cli(manifest, checker, extensions),
        Command::Inspect(a) => Request::Inspect(a).cli(manifest, checker, extensions),
        Command::Ground(a) => Request::Ground(a).cli(manifest, checker, extensions),
        Command::Resume(a) => Request::Resume(a).cli(manifest, checker, extensions),
        Command::Check(args) => commands::check(manifest, check_mode(&args)?, checker, extensions)
            .map(|o| commands::render(&o.into())),
        Command::Migration { staged } => commands::migration(manifest, staged, checker, extensions)
            .map(|report| commands::render(&commands::Outcome::Migration(report))),
        Command::Show(args) => capture::query(manifest.root(), || {
            query::show(manifest, &args.reference, args.without_supplement, checker)
        }),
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
        Command::Index(args) => {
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
        Command::NewComponent(args) => {
            knowledge_architect_create::new_component(manifest, &args.dir, checker, extensions)
        }
        Command::Worklist(args) => capture::query(manifest.root(), || {
            query::worklist(manifest, &worklist_mode(&args)?, checker)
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

/// The mode of `worklist`, or the refusal of a value clap would have refused while parsing.
fn worklist_mode(args: &WorklistArgs) -> Result<WorklistMode, String> {
    for subject in &args.subjects {
        subject_id(subject)?;
    }
    // What each mode takes beside its directory: `--out` takes every argument, `--titles` those
    // that name the seeds and the Components the work touches, and the others none.
    let reached = !args.seeds.is_empty()
        || args.seeds_from.is_some()
        || !args.planned.is_empty()
        || !args.components.is_empty();
    let out_alone = args.bound != DEFAULT_WORKLIST_BOUND
        || !args.pull_ins.is_empty()
        || !args.work.is_empty()
        || !args.subjects.is_empty()
        || args.since.is_some();
    let modes = [
        &args.out,
        &args.verify,
        &args.check,
        &args.titles,
        &args.left_out,
    ];
    if modes.iter().filter(|m| m.is_some()).count() != 1 {
        return Err(
            "give exactly one of `--out`, `--verify`, `--check`, `--titles` and `--left-out`"
                .to_string(),
        );
    }
    let none_of = "`--bound`, `--seed`, `--pull-in`, `--planned`, `--component`, `--work`, \
         `--subject`, `--since` and `--seeds-from`";
    if let Some(dir) = &args.out {
        return Ok(WorklistMode::Write {
            dir: dir.clone(),
            bound: args.bound,
            seeds: args.seeds.clone(),
            pull_ins: args.pull_ins.clone(),
            planned: args.planned.clone(),
            components: args.components.clone(),
            work: args.work.clone(),
            subjects: args.subjects.clone(),
            since: args.since.clone(),
            seeds_from: args.seeds_from.clone(),
        });
    }
    if let Some(dir) = &args.titles {
        if out_alone {
            return Err(
                "`--titles` takes none of `--bound`, `--pull-in`, `--work`, `--subject` and \
                 `--since`"
                    .to_string(),
            );
        }
        return Ok(WorklistMode::Titles {
            dir: dir.clone(),
            seeds: args.seeds.clone(),
            planned: args.planned.clone(),
            components: args.components.clone(),
            seeds_from: args.seeds_from.clone(),
        });
    }
    if reached || out_alone {
        let mode = if args.verify.is_some() {
            "--verify"
        } else if args.check.is_some() {
            "--check"
        } else {
            "--left-out"
        };
        return Err(format!("`{mode}` takes none of {none_of}"));
    }
    match (&args.verify, &args.check, &args.left_out) {
        (Some(dir), _, _) => Ok(WorklistMode::Verify { dir: dir.clone() }),
        (_, Some(agent_dir), _) => Ok(WorklistMode::Check {
            agent_dir: agent_dir.clone(),
        }),
        (_, _, Some(dir)) => Ok(WorklistMode::LeftOut { dir: dir.clone() }),
        _ => unreachable!("exactly one mode is given, checked above"),
    }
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
    let options = knowledge_architect_create::InitOptions {
        path: args.path,
        name: args.name,
        components: args.components,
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

    fn worklist_args() -> WorklistArgs {
        WorklistArgs {
            out: None,
            verify: None,
            check: None,
            bound: DEFAULT_WORKLIST_BOUND,
            seeds: Vec::new(),
            work: Vec::new(),
            subjects: Vec::new(),
            since: None,
            seeds_from: None,
            titles: None,
            left_out: None,
            pull_ins: Vec::new(),
            planned: Vec::new(),
            components: Vec::new(),
        }
    }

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
            path: std::path::PathBuf::from("."),
            name: None,
            command: None,
            vcs: None,
            components: Vec::new(),
            rust: false,
        };
        let err = run(Command::Init(args), &a_project(), &[], &mut []).expect_err("refused");
        assert!(err.contains("cli::init"), "{err}");
    }

    /// A caller bypassing clap cannot run extensions before a malformed
    /// selection or ruling is refused. Mutation probe skips resume validation.
    #[test]
    fn grounding_refused_before_hooks() {
        refused_by_run(Command::Inspect(InspectArgs {
            json: false,
            id: "work".into(),
            subject: Some("some-work".into()),
            source: Some("digest".into()),
            cursor: None,
        }));
        refused_by_run(Command::Resume(ResumeArgs {
            id: "work".into(),
            decision: Some("keep".into()),
            ..Default::default()
        }));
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

    fn a_dir() -> Option<std::path::PathBuf> {
        Some(std::path::PathBuf::from("d"))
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

    /// The claim: `run` refuses a `WorklistArgs` naming both directories.
    #[test]
    fn run_refuses_a_worklist_value_with_both_directories() {
        refused_by_run_saying(
            Command::Worklist(Box::new(WorklistArgs {
                out: a_dir(),
                verify: a_dir(),
                ..worklist_args()
            })),
            "give exactly one of",
        );
    }

    /// The claim: `run` refuses a `WorklistArgs` naming neither directory.
    #[test]
    fn run_refuses_a_worklist_value_with_neither_directory() {
        refused_by_run_saying(
            Command::Worklist(Box::new(worklist_args())),
            "give exactly one of",
        );
    }

    /// The claim: `run` refuses a subject that is no id, which clap refuses while parsing.
    /// Mutation checked: the loop over the subjects removed from `worklist_mode`.
    #[test]
    fn run_refuses_a_worklist_value_with_a_subject_that_is_no_id() {
        refused_by_run(Command::Worklist(Box::new(WorklistArgs {
            out: a_dir(),
            subjects: vec!["Not An Id".to_string()],
            ..worklist_args()
        })));
    }

    /// The claim: the mode holds `--verify` alone as a check of the reports.
    #[test]
    fn verify_alone_is_the_check_of_the_reports() {
        let verify = WorklistArgs {
            verify: a_dir(),
            ..worklist_args()
        };
        assert!(matches!(
            worklist_mode(&verify),
            Ok(WorklistMode::Verify { .. })
        ));
    }

    /// The claim: the mode holds `--check` alone as the check of one agent's report. Mutation
    /// checked: `(_, Some(agent_dir), _) => Ok(WorklistMode::Check {` in `worklist_mode` made to
    /// build `Ok(WorklistMode::Verify { dir: agent_dir.clone() })`; caught.
    #[test]
    fn check_alone_is_the_check_of_one_report() {
        let check = WorklistArgs {
            check: a_dir(),
            ..worklist_args()
        };
        assert!(matches!(
            worklist_mode(&check),
            Ok(WorklistMode::Check { .. })
        ));
    }

    /// The claim: `run` refuses `--check` beside `--verify` or `--out`, which clap refuses while
    /// parsing. Mutation checked: in `worklist_mode`, `!= 1 {` made `== 0 {` in the count of the
    /// modes given, which takes `--check` beside either; caught.
    #[test]
    fn run_refuses_a_worklist_value_with_check_beside_another_mode() {
        for other in [
            WorklistArgs {
                check: a_dir(),
                verify: a_dir(),
                ..worklist_args()
            },
            WorklistArgs {
                check: a_dir(),
                out: a_dir(),
                ..worklist_args()
            },
        ] {
            refused_by_run_saying(Command::Worklist(Box::new(other)), "give exactly one of");
        }
    }

    /// Each argument a mode other than `--out` may refuse, alone in a value, beside the default
    /// of every other.
    fn each_argument_of_out() -> Vec<WorklistArgs> {
        vec![
            WorklistArgs {
                seeds: vec!["a".to_string()],
                ..worklist_args()
            },
            WorklistArgs {
                pull_ins: vec!["a".to_string()],
                ..worklist_args()
            },
            WorklistArgs {
                planned: vec![std::path::PathBuf::from("p.rs")],
                ..worklist_args()
            },
            WorklistArgs {
                components: vec!["a-part".to_string()],
                ..worklist_args()
            },
            WorklistArgs {
                bound: 1,
                ..worklist_args()
            },
            WorklistArgs {
                work: vec![std::path::PathBuf::from("w.md")],
                ..worklist_args()
            },
            WorklistArgs {
                subjects: vec!["a-subject".to_string()],
                ..worklist_args()
            },
            WorklistArgs {
                since: Some("HEAD".to_string()),
                ..worklist_args()
            },
            WorklistArgs {
                seeds_from: Some(std::path::PathBuf::from("s.md")),
                ..worklist_args()
            },
        ]
    }

    /// The claim: `run` refuses every argument of `--out` beside `--verify`, `--check` and
    /// `--left-out`, each naming its mode, as clap refuses it while parsing. Mutations checked,
    /// each caught: in `worklist_mode`, `|| !args.pull_ins.is_empty()` removed from `out_alone`;
    /// `|| !args.planned.is_empty()` removed from `reached`; `|| !args.components.is_empty()`
    /// removed from `reached`; `|| !args.work.is_empty()` removed from `out_alone`;
    /// `|| args.since.is_some()` removed from `out_alone`; and
    /// `if reached || out_alone {` made `if out_alone {`.
    #[test]
    fn run_refuses_every_argument_of_out_beside_another_reading_mode() {
        for (mode, named) in [
            (
                WorklistArgs {
                    verify: a_dir(),
                    ..worklist_args()
                },
                "`--verify` takes none of",
            ),
            (
                WorklistArgs {
                    check: a_dir(),
                    ..worklist_args()
                },
                "`--check` takes none of",
            ),
            (
                WorklistArgs {
                    left_out: a_dir(),
                    ..worklist_args()
                },
                "`--left-out` takes none of",
            ),
        ] {
            for case in each_argument_of_out() {
                refused_by_run_saying(
                    Command::Worklist(Box::new(WorklistArgs {
                        verify: mode.verify.clone(),
                        check: mode.check.clone(),
                        left_out: mode.left_out.clone(),
                        ..case
                    })),
                    named,
                );
            }
        }
    }

    /// The claim: `--titles` takes the seeds, `--seeds-from`, the planned files and the Components,
    /// and refuses the bound, the pull-ins, the files of the work, the subjects and `--since`.
    /// Mutations checked, each caught: in `worklist_mode`, `if out_alone {` made `if false {`;
    /// `let out_alone = args.bound != DEFAULT_WORKLIST_BOUND` made `let out_alone = false`; and, in
    /// the `Titles` value, `seeds: args.seeds.clone(),` made `seeds: Vec::new(),` and
    /// `seeds_from: args.seeds_from.clone(),` made `seeds_from: None,`.
    #[test]
    fn titles_takes_the_seeds_and_the_touched_components_alone() {
        let titles = WorklistArgs {
            titles: a_dir(),
            seeds: vec!["a".to_string()],
            planned: vec![std::path::PathBuf::from("p.rs")],
            components: vec!["a-part".to_string()],
            seeds_from: Some(std::path::PathBuf::from("s.md")),
            ..worklist_args()
        };
        assert!(matches!(
            worklist_mode(&titles),
            Ok(WorklistMode::Titles { ref seeds, ref planned, ref components, seeds_from: Some(_), .. })
                if seeds.len() == 1 && planned.len() == 1 && components.len() == 1
        ));
        for case in each_argument_of_out().into_iter().filter(|c| {
            c.seeds.is_empty()
                && c.seeds_from.is_none()
                && c.planned.is_empty()
                && c.components.is_empty()
        }) {
            refused_by_run_saying(
                Command::Worklist(Box::new(WorklistArgs {
                    titles: a_dir(),
                    ..case
                })),
                "`--titles` takes none of",
            );
        }
    }

    /// The claim: `--left-out` alone is the left-out list, and `--titles` or `--left-out` beside
    /// another mode is refused. Mutations checked, each caught: in `worklist_mode`,
    /// `(_, _, Some(dir)) => Ok(WorklistMode::LeftOut` made to build `WorklistMode::Verify`; and
    /// `&args.left_out` dropped from `modes`, which takes `--left-out` beside `--titles`.
    #[test]
    fn left_out_alone_is_the_left_out_list_and_a_new_mode_excludes_the_others() {
        let left_out = WorklistArgs {
            left_out: a_dir(),
            ..worklist_args()
        };
        assert!(matches!(
            worklist_mode(&left_out),
            Ok(WorklistMode::LeftOut { .. })
        ));
        for other in [
            WorklistArgs {
                titles: a_dir(),
                out: a_dir(),
                ..worklist_args()
            },
            WorklistArgs {
                titles: a_dir(),
                left_out: a_dir(),
                ..worklist_args()
            },
            WorklistArgs {
                left_out: a_dir(),
                verify: a_dir(),
                ..worklist_args()
            },
        ] {
            refused_by_run_saying(Command::Worklist(Box::new(other)), "give exactly one of");
        }
    }
}
