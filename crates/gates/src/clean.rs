//! The clean tree: whether the working tree a project lies in holds only what HEAD holds, asked of
//! git through the git library. A module of its own: its code is read against
//! `design@gates@the-clean-gate` and git's answer, a reference nothing else of the gates' main module
//! rests on.

use crate::process::Completed;
use std::path::Path;

/// Whether the working tree `root` lies in holds only what HEAD holds, asked of git through the
/// git library, so the environment it sets for every question, the repository variables dropped
/// and the per-user ignore file pinned, reaches this one, and so does its refusal of
/// `GIT_INDEX_FILE` for these questions, per `design@knowledge-architect@gates-asks-git-through-the-git-library`.
/// The paths are those of the whole worktree, spelled from its top, and so is the project's
/// directory, its prefix, from which the verdict tells the run's own output.
pub(crate) fn clean_tree(root: &Path) -> Completed {
    let answer = knowledge_architect_git::worktree_prefix(root).and_then(|prefix| {
        let listed = knowledge_architect_git::worktree_clean(root)?;
        let hidden = knowledge_architect_git::hidden_index_entries(root)?;
        Ok((prefix.into_bytes(), listed, hidden))
    });
    tree_verdict(answer)
}

/// Paths as git spells them, bytes since a path need not be UTF-8.
type Paths = Vec<Vec<u8>>;

/// The clean tree's verdict from git's answer: the project's directory as git spells it from the
/// worktree's top, empty at the top, the paths
/// `git status` lists and those an index mark hides. It passes when both lists are empty, and fails
/// on any path and on any failure of git, its output the lines `design@gates@the-clean-gate` states:
/// each path under its cause, the rule to add where a listed path lies under `target/`, and the
/// commands that clear a mark.
fn tree_verdict(answer: std::io::Result<(Vec<u8>, Paths, Paths)>) -> Completed {
    let (prefix, listed, hidden) = match answer {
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
        let target = [prefix.as_slice(), b"target/"].concat();
        if listed.iter().any(|path| path.starts_with(&target)) {
            // A rule of `.git/info/exclude` is anchored at the worktree's top, and one of the
            // project's `.gitignore` at the project's directory, so the two spell it apart.
            output.push_str(&format!(
                "add the rule `/target/` to the `.gitignore` at the project's root, or \
                 `/{}target/` to `.git/info/exclude`, so the run's own output is ignored\n",
                String::from_utf8_lossy(&prefix)
            ));
        }
    }
    if !hidden.is_empty() {
        output.push_str(
            "these index entries are marked assume-unchanged or skip-worktree, so git status shows \
             no edit of them:\n",
        );
        for path in &hidden {
            output.push_str(&format!("  {}\n", String::from_utf8_lossy(path)));
        }
        output.push_str(
            "clear each mark with `git update-index --no-assume-unchanged <path>` and \
             `git update-index --no-skip-worktree <path>`, or, under a sparse checkout, run \
             `git sparse-checkout disable`\n",
        );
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
    // lists, on a path an index mark hides, and on a failure of git, its output naming each path,
    // the rule to add for a path under the project's `target/` and no other, the commands that
    // clear a mark, or git's reason. Mutation checks: `success: output.is_empty()` made
    // `success: listed.is_empty()` is caught by the hidden case; the `Err` arm's `success: false`
    // made `true` by the last case; `path.starts_with(&target)` made
    // `path.starts_with(&target) || !path.is_empty()` by the listed case; `listed.iter().any(` made
    // `listed.iter().all(` by the case of the run's own log beside another path; the exclude rule's
    // `/{}target/` made `/target/{}` by the prefix's assertion.
    #[test]
    fn the_clean_tree_fails_on_a_listed_path_a_hidden_one_and_a_failed_git() {
        let target = || b"proj/".to_vec();
        let pass = tree_verdict(Ok((target(), Vec::new(), Vec::new())));
        assert!(pass.success);
        assert!(pass.output.is_empty());
        let listed = tree_verdict(Ok((
            target(),
            vec![b"proj/src/new.rs".to_vec()],
            Vec::new(),
        )));
        assert!(!listed.success);
        let text = String::from_utf8_lossy(&listed.output);
        assert!(text.contains("  proj/src/new.rs\n"), "{text}");
        assert!(!text.contains("/target/"), "{text}");
        let own = tree_verdict(Ok((
            target(),
            vec![
                b"proj/src/new.rs".to_vec(),
                b"proj/target/gates/fmt.log".to_vec(),
            ],
            Vec::new(),
        )));
        let text = String::from_utf8_lossy(&own.output);
        assert!(text.contains("add the rule `/target/`"), "{text}");
        assert!(
            text.contains("`/proj/target/` to `.git/info/exclude`"),
            "{text}"
        );
        let hidden = tree_verdict(Ok((target(), Vec::new(), vec![b"Cargo.lock".to_vec()])));
        assert!(!hidden.success);
        let text = String::from_utf8_lossy(&hidden.output);
        assert!(text.contains("assume-unchanged or skip-worktree"), "{text}");
        assert!(text.contains("  Cargo.lock\n"), "{text}");
        assert!(text.contains("git sparse-checkout disable"), "{text}");
        let failed = tree_verdict(Err(std::io::Error::other("no repository")));
        assert!(!failed.success);
        assert!(String::from_utf8_lossy(&failed.output).contains("no repository"));
    }
}
