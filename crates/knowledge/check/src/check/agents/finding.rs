//! The findings of the family `agents`: one variant per kind, its bricks as fields, and the texts
//! each renders, per `design@knowledge-architect@a-finding-is-an-enum-of-kinds`.
//!
//! Internal, as the text a variant renders is: a consumer reads a finding through
//! [`Finding`](crate::Finding)'s methods, and an extension builds only its `Custom`.

use crate::model::declared::LOCAL_AGENT_DOCUMENT;
use crate::model::RenderContext;

/// A finding of the family `agents`, one variant per kind.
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
    /// A judged commit holds the machine-local instruction file.
    LocalFileCommitted,
    /// The `.gitignore` files do not cover the machine-local instruction file.
    LocalFileNotIgnored,
    /// The project lacks the effective anchored worktree rule.
    WorktreesNotIgnored,
}

impl AgentsFinding {
    /// What is wrong, and what to do about it, as the run that judged `context`'s tree prints
    /// them.
    pub fn texts(&self, context: &RenderContext) -> (String, String) {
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
                "ineffective or overly broad rules for machine information, recovery files and worktrees".into(),
                format!(
                    "preview `{} setup` and keep project methodology visible",
                    context.command
                ),
            ),
            AgentsFinding::Guidance(reason) => ("invalid project guidance".into(), reason.clone()),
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
