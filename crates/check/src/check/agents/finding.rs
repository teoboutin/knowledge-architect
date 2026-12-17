//! The findings of the family `agents`: one variant per kind, its bricks as fields, and the texts
//! each renders, per `design@knowledge-architect@a-finding-is-an-enum-of-kinds`.
//!
//! Internal, as the text a variant renders is: a consumer reads a finding through
//! [`Finding`](crate::Finding)'s methods, and an extension builds only its `Custom`.

use std::fmt;

use crate::agents::IMPORT_LINE;
use crate::model::declared::{LOCAL_AGENT_DOCUMENT, OWNED_PREFIX};
use crate::model::RenderContext;
use crate::CHECKER_VERSION;

/// A finding of the family `agents`, one variant per kind.
///
/// The file a finding is about is its source: a shipped file's install path, a file of the
/// installer's namespace, the root CLAUDE.md, or the machine-local instruction file.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum AgentsFinding {
    /// Missing, edited or ambiguous root introduction.
    Introduction,
    /// Private files must be kept out of the documentation tree.
    PrivatePath,
    /// Private paths need selective ignore rules.
    PrivateRules,
    /// Project guidance could not be assembled.
    Guidance(String),
    /// A shipped file git lists, and the working tree does not hold: deleted by hand, the deletion
    /// unstaged. Its fix is the install's write.
    ShippedDeletedUnstaged {
        /// What ships the file.
        shipper: Shipper,
    },
    /// A shipped file git does not list: missing, under an ignore rule, or with an untracked
    /// directory in its place.
    ShippedNotListed {
        /// What ships the file.
        shipper: Shipper,
    },
    /// A shipped file git lists, where the working tree holds a directory, which no fix replaces.
    ShippedDirectory {
        /// What ships the file.
        shipper: Shipper,
    },
    /// An installed copy whose text differs from what ships, line endings apart. Its fix is the
    /// install's write.
    ShippedDiffers {
        /// What ships the file.
        shipper: Shipper,
    },
    /// A file of the installer's namespace that does not ship, deleted with the deletion unstaged.
    UnshippedDeletedUnstaged,
    /// A file of the installer's namespace that does not ship.
    Unshipped {
        /// What ships the installed set.
        shipper: Shipper,
    },
    /// The root CLAUDE.md does not import the shipped primer on its first line.
    PrimerNotImported,
    /// A judged commit holds the machine-local instruction file.
    LocalFileCommitted,
    /// The `.gitignore` files do not cover the machine-local instruction file.
    LocalFileNotIgnored,
    /// The project lacks the effective anchored worktree rule.
    WorktreesNotIgnored,
}

/// What the text an installed file is compared with ships with.
///
/// Under the `"self"` pin the text compared is what this build ships, which can differ from the
/// release its package version names, so the finding names the build, not a version.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Shipper {
    /// The build that runs, under the `"self"` pin.
    ThisBuild,
    /// The version of the checker that runs, [`CHECKER_VERSION`], under any other pin.
    ThisVersion,
}

impl fmt::Display for Shipper {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Shipper::ThisBuild => f.write_str("this build"),
            Shipper::ThisVersion => write!(f, "version {CHECKER_VERSION}"),
        }
    }
}

impl AgentsFinding {
    /// What is wrong, and what to do about it, as the run that judged `context`'s tree prints
    /// them.
    pub fn texts(&self, context: &RenderContext) -> (String, String) {
        let install = format!("run `{} install-agent-skills`", context.command);
        match self {
            AgentsFinding::Introduction => (
                "missing, edited or ambiguous root introduction".into(),
                format!(
                    "preview `{} setup` and reconcile AGENTS.md",
                    context.command
                ),
            ),
            AgentsFinding::PrivatePath => (
                "private project data in the tree".into(),
                "preserve private work outside tracked files and remove it from the index".into(),
            ),
            AgentsFinding::PrivateRules => (
                "ineffective or overly broad rules for machine information and Work state".into(),
                format!(
                    "preview `{} setup` and keep project methodology visible",
                    context.command
                ),
            ),
            AgentsFinding::Guidance(reason) => ("invalid project guidance".into(), reason.clone()),
            AgentsFinding::ShippedDeletedUnstaged { shipper } => (
                format!(
                    "{shipper} ships this file, and git lists it while the working tree does not \
                     hold it"
                ),
                format!("{install}, which writes it again"),
            ),
            AgentsFinding::ShippedNotListed { shipper } => (
                format!(
                    "{shipper} ships this file, and git lists no installed copy: it is \
                     missing, an ignore rule covers it, or an untracked directory stands in its \
                     place"
                ),
                // Each cause takes its own first step, since the install alone clears only the
                // first: it writes no file over a directory, and a file it writes under an
                // ignore rule stays out of git's listing, so the finding stays.
                format!(
                    "if an untracked directory stands in its place, move out what it holds, then \
                     remove it; if an ignore rule covers it, remove the rule; then {install}, and \
                     commit the file"
                ),
            ),
            // The install and `check --fix` never replace a directory, so its repair is named:
            // the one a directory at a generated file's path takes, since removing the directory
            // alone would delete what it holds.
            AgentsFinding::ShippedDirectory { shipper } => (
                format!(
                    "{shipper} ships this file, and the working tree holds a directory where \
                     git lists it"
                ),
                super::super::generated::directory_action(&install),
            ),
            AgentsFinding::ShippedDiffers { shipper } => (
                format!("this installed file differs from what {shipper} ships for this project"),
                format!(
                    "{install}; a change a project needs belongs in a skill of its own, never \
                     in an installed one"
                ),
            ),
            AgentsFinding::UnshippedDeletedUnstaged => (
                "this file of the installer's namespace is deleted, and the deletion is not \
                 staged"
                    .to_string(),
                "stage the deletion".to_string(),
            ),
            AgentsFinding::Unshipped { shipper } => (
                format!(
                    "this file sits in the installer's namespace, and {shipper} does not ship it"
                ),
                // The install removes every file of the namespace this version does not ship, so
                // a project's own file is renamed before it, per
                // `design@check@owned-namespace-check`.
                format!(
                    "if the project wrote this file, rename it first to a name outside the \
                     namespace, which is .claude/knowledge-architect/ and the names beginning \
                     with `{OWNED_PREFIX}` under .claude/skills, .claude/agents and \
                     .claude/workflows; otherwise {install}, which removes it"
                ),
            ),
            AgentsFinding::PrimerNotImported => (
                "the root CLAUDE.md does not import the installed primer on its first line"
                    .to_string(),
                format!(
                    "make the file's first line exactly `{IMPORT_LINE}`, and remove that line \
                     wherever else it stands"
                ),
            ),
            AgentsFinding::LocalFileCommitted => (
                format!(
                    "this commit holds {LOCAL_AGENT_DOCUMENT} at the project's root, the \
                     machine-local instruction file the `claude` harness loads, which no commit \
                     may hold"
                ),
                format!(
                    "remove {LOCAL_AGENT_DOCUMENT} from the commit that added it and from every \
                     later commit of the branch, by an edit of the branch's history, and keep the \
                     line `{LOCAL_AGENT_DOCUMENT}` in the .gitignore at the project's root"
                ),
            ),
            AgentsFinding::WorktreesNotIgnored => (
                "the project lacks an effective anchored ignore rule for the worktree pool"
                    .to_string(),
                format!(
                    "add `{}` at the end of the project’s .gitignore",
                    crate::model::foundation::WORKTREES_RULE
                ),
            ),
            AgentsFinding::LocalFileNotIgnored => (
                format!(
                    "the .gitignore files do not cover {LOCAL_AGENT_DOCUMENT} at the project's \
                     root, the machine-local instruction file the `claude` harness loads, which \
                     no commit may hold"
                ),
                format!(
                    "add the line `{LOCAL_AGENT_DOCUMENT}` to the .gitignore at the project's \
                     root; if git tracks the file, also run `git rm --cached \
                     {LOCAL_AGENT_DOCUMENT}`"
                ),
            ),
        }
    }
}
