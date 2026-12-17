//! What a slot may hold that the project records nowhere else, which a take's reset and a prune's
//! removal would lose: a change to its tracked files, the record of a mutation run that was not
//! restored, and a commit no ref reaches past the commit its last take detached it at. `take` and
//! `prune` each skip a slot that holds one, per `design@worktree-pool@take-resets-slot` and
//! `design@worktree-pool@slot-pruning`, so the judgement is one function both call.

use crate::pool::Pool;
use knowledge_architect_git::{git_path, tracked_differs_from_head, unreached_commit_since};

/// Why slot `n` of `pool` must not be reset or removed, or `None` where it holds nothing the
/// project records nowhere else. A question git cannot answer is a reason too, its error as the
/// text, so a caller that deletes on `None` deletes nothing it could not judge.
pub(crate) fn unrecorded_work(pool: &Pool, n: u32) -> Option<String> {
    let path = pool.slot_path(n);
    let path = path.as_path();
    if let Err(why) = pool.verify_owner(path, n) {
        return Some(why);
    }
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
    // The commit the slot's last take detached it at, from the take's record, which the slot's
    // state names. That commit, and its ancestors, are no work of the slot's, whether a ref still
    // reaches them or not: a reword, a rebase or a rebase merge gives a branch's commits new
    // object names, after which no ref reaches the commit of an earlier take, and a rule that
    // skipped such a HEAD would skip every slot for good. A slot whose state or take record is
    // missing or unreadable gives no such commit, and every commit its HEAD reaches that no ref
    // reaches is then a reason: the pool cannot tell the commit a take detached the slot at from a
    // commit made in it, and a reset or a removal of a slot holding the only copy of a commit
    // cannot be undone, where a skip costs one slot, which a branch made at its HEAD frees.
    let since = pool
        .state(n)
        .and_then(|state| pool.take_record(&state.take))
        .map(|record| record.commit);
    match unreached_commit_since(path, since.as_deref()) {
        Ok(None) => None,
        Ok(Some(commit)) => {
            let past = match &since {
                Some(since) => format!("past {since}, the commit its last take detached it at"),
                None => "and the pool holds no record of the commit its last take detached it at"
                    .to_string(),
            };
            Some(format!(
                "it holds {commit}, a commit no ref reaches, such as one made in the slot, {past}; \
                 a branch made at its HEAD keeps it, `git -C {} branch <name>`, and the slot is \
                 then taken again",
                path.display()
            ))
        }
        Err(e) => Some(e.to_string()),
    }
}
