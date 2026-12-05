//! What a slot may hold that the project records nowhere else, which a take's reset and a prune's
//! removal would lose: a change to its tracked files, the record of a mutation run that was not
//! restored, and a HEAD no ref reaches. `take` and `prune` each skip a slot that holds one, per
//! `design@worktree-pool@take-resets-slot` and `design@worktree-pool@slot-pruning`, so the
//! judgement is one function both call.

use knowledge_architect_git::{
    commit_of, git_path, head_is_reached_by_a_ref, tracked_differs_from_head,
};
use std::path::Path;

/// Why the slot at `path` must not be reset or removed, or `None` where it holds nothing the
/// project records nowhere else. A question git cannot answer is a reason too, its error as the
/// text, so a caller that deletes on `None` deletes nothing it could not judge.
pub(crate) fn unrecorded_work(path: &Path) -> Option<String> {
    match tracked_differs_from_head(path) {
        Ok(false) => {}
        Ok(true) => {
            return Some(format!(
                "its tracked files differ from its HEAD, a change no commit holds; {} holds it",
                path.display()
            ))
        }
        Err(e) => return Some(e.to_string()),
    }
    match git_path(path, crate::MUTATE_RECORD) {
        Ok(record) if record.exists() => {
            return Some(format!(
                "its git directory holds the record of a mutation run that was not restored, {}; \
                 `cargo x mutate restore` run in {} restores it",
                record.display(),
                path.display()
            ))
        }
        Ok(_) => {}
        Err(e) => return Some(e.to_string()),
    }
    match head_is_reached_by_a_ref(path) {
        Ok(true) => None,
        Ok(false) => {
            let head = commit_of(path, "HEAD").unwrap_or_else(|_| "HEAD".to_string());
            Some(format!(
                "its HEAD, {head}, is a commit no ref reaches, such as one made in the slot; a \
                 branch made at it keeps it, `git -C {} branch <name>`, and the slot is then taken \
                 again",
                path.display()
            ))
        }
        Err(e) => Some(e.to_string()),
    }
}
