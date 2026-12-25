//! The findings of the family `agents` and their texts, per
//! `design@knowledge-architect@a-finding-is-an-enum-of-kinds`.
//!
//! The variants can change in any release. Outside this project, read a finding through the methods
//! of [`Finding`](crate::Finding).

use crate::model::declared::LOCAL_AGENT_DOCUMENT;
use crate::model::RenderContext;

/// A finding of the family `agents`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum AgentsFinding {
    /// The project has not adopted the handbook.
    NoHandbook,
    /// The tree holds a file that belongs to one machine, or part of the worktree pool.
    PrivatePath,
    /// The ignore rules miss a private path, or hide the handbook with it.
    PrivateRules,
    /// A commit holds the instruction file of one machine.
    LocalFileCommitted,
    /// The `.gitignore` files do not cover the instruction file of one machine.
    LocalFileNotIgnored,
    /// The project's `.gitignore` lacks an effective rule for the worktree pool.
    WorktreesNotIgnored,
}

impl AgentsFinding {
    /// What is wrong and what to do about it, for a run over the tree that `context` describes.
    pub fn texts(&self, context: &RenderContext) -> (String, String) {
        match self {
            AgentsFinding::NoHandbook => (
                "the project does not declare a handbook, so contributors have no current \
                 instructions"
                    .into(),
                format!(
                    "preview its adoption with `{} setup --handbook`",
                    context.command
                ),
            ),
            AgentsFinding::PrivatePath => (
                "private project data in the tree".into(),
                "preserve private work outside tracked files and remove it from the index".into(),
            ),
            AgentsFinding::PrivateRules => (
                "ineffective or overly broad rules for machine information and worktrees".into(),
                format!(
                    "preview `{} setup` and keep project methodology visible",
                    context.command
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
