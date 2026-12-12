//! The clean tree: whether the working tree a project lies in holds only what HEAD holds, asked of
//! git through the git library. A module of its own: its code is read against
//! `design@gates@the-clean-gate` and git's answer, a reference nothing else of the gates' main module
//! rests on.

use crate::process::Completed;
use std::path::Path;

/// Whether the working tree `root` lies in holds only what HEAD holds, asked of git through the
/// git library, so the environment it sets for every question, its ignore rules and its refusal of
/// `GIT_INDEX_FILE` among them, reaches this one, per `design@gates@gate-checks-are-a-closed-set`.
pub(crate) fn clean_tree(root: &Path) -> Completed {
    tree_verdict(
        knowledge_architect_git::worktree_clean(root)
            .and_then(|listed| Ok((listed, knowledge_architect_git::hidden_index_entries(root)?))),
    )
}

/// Paths as git spells them, bytes since a path need not be UTF-8.
type Paths = Vec<Vec<u8>>;

/// The clean tree's verdict from git's answer: the paths `git status` lists and those an index
/// mark hides. It passes when both lists are empty, and fails on any path and on any failure of
/// git, its output naming each path or git's reason.
fn tree_verdict(answer: std::io::Result<(Paths, Paths)>) -> Completed {
    let (listed, hidden) = match answer {
        Ok(lists) => lists,
        Err(error) => {
            return Completed {
                output: format!("git could not say whether the tree is clean: {error}\n")
                    .into_bytes(),
                success: false,
            }
        }
    };
    let mut output = String::new();
    if !listed.is_empty() {
        output.push_str(
            "the working tree holds what HEAD does not: commit each path below, or remove it\n",
        );
        for path in &listed {
            output.push_str(&format!("  {}\n", String::from_utf8_lossy(path)));
        }
    }
    if !hidden.is_empty() {
        output.push_str(
            "these index entries are marked assume-unchanged or skip-worktree, which hides an edit \
             from git status: clear the mark with `git update-index --no-assume-unchanged` or \
             `--no-skip-worktree`\n",
        );
        for path in &hidden {
            output.push_str(&format!("  {}\n", String::from_utf8_lossy(path)));
        }
    }
    Completed {
        success: output.is_empty(),
        output: output.into_bytes(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // The claim: the clean tree passes when git lists nothing, and fails on a path `git status`
    // lists, on a path an index mark hides, and on a failure of git, its output naming each path or
    // git's reason. Mutation checks: `success: output.is_empty()` made `success: listed.is_empty()`
    // is caught by the hidden case; the `Err` arm's `success: false` made `true` by the last case.
    #[test]
    fn the_clean_tree_fails_on_a_listed_path_a_hidden_one_and_a_failed_git() {
        let pass = tree_verdict(Ok((Vec::new(), Vec::new())));
        assert!(pass.success);
        assert!(pass.output.is_empty());
        let listed = tree_verdict(Ok((vec![b"src/new.rs".to_vec()], Vec::new())));
        assert!(!listed.success);
        assert!(String::from_utf8_lossy(&listed.output).contains("  src/new.rs\n"));
        let hidden = tree_verdict(Ok((Vec::new(), vec![b"Cargo.lock".to_vec()])));
        assert!(!hidden.success);
        let text = String::from_utf8_lossy(&hidden.output);
        assert!(text.contains("assume-unchanged"), "{text}");
        assert!(text.contains("  Cargo.lock\n"), "{text}");
        let failed = tree_verdict(Err(std::io::Error::other("no repository")));
        assert!(!failed.success);
        assert!(String::from_utf8_lossy(&failed.output).contains("no repository"));
    }
}
