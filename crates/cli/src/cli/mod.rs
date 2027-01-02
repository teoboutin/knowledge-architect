//! The commands of klarch as clap declarations, their dispatch, and the search for the project, per
//! `design@cli@the-commands-are-a-library-module`.
//!
//! A program flattens [`Command`] into its own command enum and hands the parsed command to
//! [`Embedding::dispatch`]. The work itself is in the crate of each command, such as
//! [`knowledge_architect_check::commands`].
//!
//! The declarations refuse contradicting options, per `design@cli@arguments-parse-through-clap`. The
//! code after the parse relies on that, and would ignore one of the two. The table of exit codes in
//! `path@cli@README.md` is kept by hand, so add those of a new command there, per
//! `design@cli@exit-code-ladder`.

use std::path::Path;
use std::process::ExitCode;

use clap::{Args, Subcommand};

use knowledge_architect_model::changelog::Version;
use knowledge_architect_model::table::DesignTag;
use knowledge_architect_query::{
    self as query, ChangelogRequest, ListFilter, ShowView, VersionRange,
};
use knowledge_architect_transcript::Project;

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

/// This library, the package `knowledge-architect`, as its own build saw it. It does not stand for
/// the other crates that this library links.
pub fn this_library() -> Library {
    Library {
        crate_dir: std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")),
        package: env!("CARGO_PKG_NAME"),
    }
}

/// The commands of klarch. A program flattens this enum into its own.
///
/// A program hands a parsed command to [`Embedding::dispatch`] without matching it, so a new command
/// breaks none.
// See `design@knowledge-architect@few-public-types-are-non-exhaustive`. clap also takes the comment above for the description of
// the program that flattens this enum. It appeared under `--help` where the program set a short
// description and no long one, so the attribute clears both.
#[derive(Subcommand)]
#[command(about = None, long_about = None)]
#[non_exhaustive]
pub enum Command {
    /// Judge the structure of the project's record, whether its citations resolve and whether its
    /// generated files are current.
    ///
    /// It does not judge whether a text is true, or whether the cited entry supports it.
    Check(CheckArgs),
    /// Convert what an older version left, where that takes no judgement.
    Migration {
        /// What to convert in the working tree.
        #[command(subcommand)]
        action: MigrationAction,
    },
    /// Read entries, register inventories, principles or assumptions. Use * for a summary across components.
    Show(ShowArgs),
    /// Say whether an id is free, or everything the project defines under it.
    Id(IdArgs),
    /// List the components and what each keeps, or find entries of a register by their titles.
    ///
    /// Without a register, prints each component and location with the number of its entries. With one, such
    /// as `list issue` or `list design exit code`, each row begins with the citation to give to `show`.
    /// A whole register can be long, so add words or `--in`. Exits 1 if a search finds nothing. An empty
    /// register exits 0, and a name that does not exist exits 2.
    List(ListArgs),
    /// Find what the project says about something, every place that has a phrase, or what a change may
    /// make false.
    ///
    /// Give the words that matter, with synonyms and the words that the author may have used
    /// instead. Ten to twenty find more than three do. A sentence or a draft works too, less well. The entries of
    /// the record that share the most telling words come first, then code comments, tests and other
    /// documents, each with the sentence that fits best. No entry needs all the words, and one that
    /// matters can be missing.
    ///
    /// With `--phrase`, prints every place that has exactly these words, whatever line breaks, punctuation
    /// or marks stand between them. It reads code and strings too, and says how many files it left out. Use it
    /// to find every copy of a sentence. The same statement in other words needs a search without the option.
    /// Leave backticks out, since a shell runs what is between them.
    ///
    /// With `--change`, compares the working tree with the base of the branch, uncommitted edits included. It
    /// prints each sentence that cites an entry or a file you changed, links to a section you changed or names
    /// a heading you removed, then the entries cited beside your change, then what only shares its words.
    /// Judge whether each entry is still true, and not only the sentence shown. This option is experimental,
    /// and a release can change or remove it.
    ///
    /// Exits 1 if nothing is found.
    Search(SearchArgs),
    /// Regenerate the handbook, assembled changelog and extension outputs.
    Generate(GenerateArgs),
    /// Print what the checker read in each file, such as headings and citations, to diagnose the
    /// checker itself.
    Model,
    /// Print what changed in a dependency between two versions.
    ///
    /// The text comes from the changelogs in the sources Cargo fetched, for the named package and
    /// every other dependency from the same repository, or for the packages you name. It writes
    /// nothing and reaches no network. After editing a version in Cargo.toml, run `cargo fetch`
    /// first.
    Changelog(ChangelogArgs),
    /// Judge the form and citations of the messages of a range of commits and of the files of the
    /// newest, or HEAD alone.
    ///
    /// It does not judge whether a message is true. A message that names a commit which no branch or
    /// tag holds is a finding if this clone still has that commit, so a pass does not show that there
    /// is none.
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
    ///
    /// No manifest is needed. Without one, the project is the Git repository you are in, or the
    /// current directory outside Git.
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
    // Not `rewrite`, since `list-large-paths` rewrites nothing. `git` is the name of our library.
    History(HistoryArgs),
}

/// The arguments of `changelog`. The parse refuses a `to` that is not above `from`.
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

// What clap declares for `ChangelogArgs`. clap has no rule between two values, so the conversion
// refuses the range, per `design@cli@arguments-parse-through-clap`. With `///` clap would put this
// into the program.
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
            // Without this the error would have no usage line. The name of the program that flattens
            // `Command` is not known here, so the line begins with `changelog`.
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

/// A version of `changelog`, checked while parsing by the model's rule for a heading of that file.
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

/// The name given with `init --name`, checked while parsing by the rule of `init`.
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
    /// The commits between that point and the newest commit judged are the branch. A message or a
    /// file that cites one of them by its SHA is a finding, since a rebase replaces the SHA. If BASE
    /// names no commit or shares no history with the branch, or a shallow clone may lack commits of
    /// the branch, the run ends with exit 2. With the base of the manifest it goes on and says that
    /// this was not checked, as it does without any.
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
    /// `klarch list` gives the component names.
    ///
    /// Several are answered in the order given, and the options apply to each. Exits 1 if one of
    /// them names nothing, after answering the others.
    #[arg(required = true, value_name = "REF")]
    pub references: Vec<String>,
    /// Print an issue entry up to its `## Supplement`, followed by one line giving the words
    /// omitted, every reference they hold, and the command that prints the entry whole, then every
    /// reference to the entry. An entry with no supplement, an entry of another register, and a
    /// `path`, `register` or `planned` reference print as without the option.
    #[arg(long)]
    pub without_supplement: bool,
    /// Leave out the text, and print where the entry or the file is and what cites it.
    #[arg(long, conflicts_with_all = ["without_supplement", "tag"])]
    pub references_only: bool,
    /// List the headings carrying this tag, with their subjects. Give a design register, such as
    /// `register@*@design` for every component, or a design area, which includes the areas nested
    /// in it. With `warning`, a register your project declares with the subject shape works too.
    /// Exits 1 when no heading matches.
    #[arg(long, value_name = "TAG", value_parser = design_tag(), conflicts_with = "without_supplement")]
    pub tag: Option<DesignTag>,
    /// Follow the outline with each matching subject whole, once, and the introductions it needs.
    // clap ignores `requires` beside an option that conflicts with `--tag`, so the conflict is
    // declared here too. See `grounding@knowledge-architect@clap-waives-requires`.
    #[arg(long, requires = "tag", conflicts_with_all = ["without_supplement", "references_only"])]
    pub bodies: bool,
}

/// Offer the tags the model knows, so `--help` and the refusal list them.
fn design_tag() -> impl clap::builder::TypedValueParser<Value = DesignTag> {
    use clap::builder::TypedValueParser;
    clap::builder::PossibleValuesParser::new(DesignTag::ALL.map(DesignTag::name))
        .try_map(|name| DesignTag::named(&name).ok_or("unknown design tag"))
}

/// What `show` delivers. The declaration has refused the options that this would ignore.
fn show_view(args: &ShowArgs) -> ShowView {
    match args.tag {
        Some(tag) => ShowView::Tagged {
            tag,
            bodies: args.bodies,
        },
        None if args.references_only => ShowView::References,
        None if args.without_supplement => ShowView::WithoutSupplement,
        None => ShowView::Whole,
    }
}

/// The arguments of `list`.
#[derive(Args)]
pub struct ListArgs {
    /// `design`, `grounding`, `issue`, `goal`, `work` or a register that the project declares.
    pub register: Option<String>,
    /// Words that all have to occur in the title or the identifier, in any order. A heading inside a
    /// subject can supply those that its title lacks, and is then printed under it.
    #[arg(value_name = "WORD")]
    pub words: Vec<String>,
    /// Only the entries of this component or location.
    #[arg(long = "in", value_name = "COMPONENT", requires = "register")]
    pub component: Option<String>,
    /// Only the entries of this kind, such as `defect` for an issue.
    #[arg(long, value_name = "KIND", requires = "register")]
    pub kind: Option<String>,
    /// Only the entries in this group, a subdirectory of a register of files.
    #[arg(long, value_name = "GROUP", requires = "register")]
    pub group: Option<String>,
}

/// The arguments of `search`.
#[derive(Args)]
pub struct SearchArgs {
    /// The words, in one argument or several. Put `--` before a text that begins with a dash.
    #[arg(required_unless_present = "change", value_name = "WORD")]
    pub words: Vec<String>,
    /// Find every place that has the words in this order, in any case, and rank nothing.
    #[arg(long)]
    pub phrase: bool,
    /// Experimental. Find what the changes of this branch may make false elsewhere. Takes no words.
    #[arg(long, conflicts_with_all = ["words", "phrase"])]
    pub change: bool,
    /// The revision the branch was cut from, in place of `base` in the manifest.
    // The conflict too, per `grounding@knowledge-architect@clap-waives-requires`.
    #[arg(long, value_name = "REV", requires = "change", conflicts_with_all = ["words", "phrase"])]
    pub base: Option<String>,
    /// How many entries of the record to print, and how many other passages.
    #[arg(
        long,
        value_name = "N",
        default_value = "10",
        conflicts_with = "phrase"
    )]
    pub limit: std::num::NonZeroUsize,
}

/// Run a command over the project at `manifest`. This makes none of the checks of
/// [`Embedding::dispatch`], which finds the project and refuses a wrong build or version first.
///
/// `checker` is every directory that the program's own source was compiled from, per
/// `design@check@checker-directories-are-compiled-in`. `extensions` is every extension the program
/// registers.
///
/// The command prints its result. If nobody reads it, most commands end the process with exit 2.
/// `generate` and `check --fix` can also return exit 2 themselves, having printed why.
///
/// # Errors
///
/// The command could not run. The caller prints the message and exits 2. [`Command::Init`] is always
/// refused, since it creates the project. Call [`init`] for it.
pub fn run(
    command: Command,
    manifest: &Manifest,
    checker: &[&Path],
    extensions: &mut [Box<dyn Extension>],
) -> Result<ExitCode, String> {
    // The extensions come first. The files they generate have to be outside every walk, and phase 1
    // of `check` reports a table that they refuse.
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
        Command::Show(args) => query::show(manifest, &args.references, show_view(&args), checker)
            .map(|answers| query::render::show(&answers)),
        Command::Id(args) => {
            query::id(manifest, &args.ids, checker).map(|ids| query::render::id(&ids))
        }
        Command::List(args) => match args.register {
            None => query::components(manifest, checker).map(|map| query::render::components(&map)),
            Some(register) => {
                let filter = ListFilter {
                    component: args.component,
                    kind: args.kind,
                    group: args.group,
                    words: args.words,
                };
                query::list(manifest, &register, &filter, checker)
                    .map(|listing| query::render::list(&listing))
            }
        },
        Command::Search(args) => {
            let words = args.words.join(" ");
            if args.change {
                query::affected(manifest, args.base.as_deref(), args.limit.get(), checker)
                    .map(|affected| query::render::affected(&affected))
            } else if args.phrase {
                query::find_phrase(manifest, &words, checker)
                    .map(|places| query::render::places(&places))
            } else {
                query::search(manifest, &words, args.limit.get(), checker)
                    .map(|closest| query::render::search(&closest))
            }
        }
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
        Command::Changelog(args) => query::changelog(manifest, &changelog_request(&args)?)
            .map(|changes| query::render::changelog(&changes)),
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
        } => query::partitions(
            manifest,
            checker,
            &register,
            anchor.as_deref(),
            heading.as_deref(),
            partitions,
        )
        .map(|shares| query::render::partitions(&shares, bodies)),
        Command::Transcript(args) => {
            read_transcripts(&Project::Declared(manifest.root().to_path_buf()), args)
        }
        Command::Worktree(args) => worktree::run(manifest.root(), &args.verb.typed()),
        Command::Mutate { command } => Ok(knowledge_architect_mutate::run(
            &project::mutation_root(manifest.root())?,
            &command,
        )),
        Command::History(args) => {
            let top = project::work_tree_top(manifest.root(), "history")?;
            let mut command = args.verb.typed()?;
            if let knowledge_architect_history::Command::PruneDeadPaths(prune) = &mut command {
                prune.keep = Some(history::kept_paths(
                    manifest.root(),
                    manifest.history_keep(),
                ));
            }
            // It runs on the tree of each new commit, for a rewrite that changes trees.
            let hook = generated_files::GeneratedFiles::new(manifest.root(), checker, extensions)?;
            knowledge_architect_history::run(&top, &command, manifest.base(), Some(&hook))
        }
        // `Embedding::dispatch` never sends it here. A program that calls `run` itself can.
        Command::Init(_) => Err(format!(
            "`init` creates a project, and {} already holds one; a binary dispatches `init` to \
             `cli::init` before it locates a project",
            manifest.root().display()
        )),
    }
}

/// The mode of `check`. The declaration has refused `--fix` beside `--staged`.
fn check_mode(args: &CheckArgs) -> CheckMode {
    if args.fix {
        CheckMode::Fix
    } else if args.staged {
        CheckMode::Staged
    } else {
        CheckMode::Working
    }
}

fn read_transcripts(project: &Project, args: TranscriptArgs) -> Result<ExitCode, String> {
    use knowledge_architect_transcript::{render, transcript, Environment};
    let form = args.verb.form();
    let verb = with_branch_worktrees(project.root(), args.verb.into())?;
    transcript(project, &verb, &Environment::of_the_process())
        .map(|answer| render::print(answer, form))
}

/// Supply the path of a branch's feature worktree. A failed lookup ends the command, because it could
/// hide sessions that only the path connects to the branch, per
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
        // Outside Git a branch has no feature worktree, and asking for its path would fail.
        if project::top_level(root)?.is_none() {
            return Ok(verb);
        }
        *worktrees = knowledge_architect_worktree_pool::feature_path(root, branch)
            .map_err(|e| format!("cannot locate the feature worktree of `{branch}`: {e}"))?
            .into_iter()
            .collect();
    }
    Ok(verb)
}

/// The request of `changelog`, or the refusal of a `--to` that is not above `--from`. `ChangelogArgs`
/// calls it while parsing.
fn changelog_request(args: &ChangelogArgs) -> Result<ChangelogRequest, String> {
    let range = VersionRange::new(args.from, args.to)
        .map_err(|why| format!("`--to` is not above `--from`: {why}"))?;
    Ok(ChangelogRequest {
        package: args.package.clone(),
        range,
        packages: args.packages.clone(),
    })
}

/// Create a project at `args.path`, as `klarch init` does.
///
/// [`Embedding::dispatch`] calls this. A program that calls it directly does so before [`locate`],
/// since there is no project yet. It passes the `libraries` and `packages` of [`refuse_a_foreign_build`]
/// and the `checker` and `extensions` of [`run`].
///
/// A failure after the first write is printed and returns exit 1, with the files left in place. A
/// closed stdout ends the process with exit 2 once everything is written.
///
/// # Errors
///
/// A refusal, before anything is written. The caller prints it and exits 2. Among the causes are a
/// working directory that cannot be read, a PATH that already holds a manifest, and a PATH whose last
/// part gives no name while `args.name` is missing. `design@cli@init-asks-no-confirmation` groups the
/// others.
pub fn init(
    args: InitArgs,
    libraries: &[Library],
    packages: &[&str],
    checker: &[&Path],
    extensions: &mut [Box<dyn Extension>],
) -> Result<ExitCode, String> {
    // clap gives each `--component` two values. This is for a caller that builds `InitArgs` itself.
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

    /// A program that calls [`run`] itself can hand it `init`. The refusal says which function to call.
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
