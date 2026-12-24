//! The procedure every rewriting command shares, `reword`, `move-commits` and `squash-scattered`:
//! a revision resolved to the commit it names, the commits of the range read from their raw
//! objects, the notes, the subject line, the branch HEAD is on and the refusal of a HEAD on no
//! branch, and the report of the backup ref and of the undo command once the branch has moved.
//!
//! A module of its own, and not `reword`'s, since each rewriting command reads it and a change of
//! one command's own procedure then touches no other's.
//!
//! Each item is `pub(crate)`, the reach sibling modules need, `resolve` included, which the
//! tree-changing commands brought, and every other item wider than the private reach it had in
//! `reword`'s module: each reads git or prints, and guards no invariant a caller could
//! bypass.

use crate::backup::{self, Moved};
use crate::output::outln;
use knowledge_architect_git::{self as git, CommitObject, ObjectId};
use std::collections::BTreeMap;
use std::path::Path;
use std::process::ExitCode;

/// The branch HEAD is on, a full name under `refs/heads/`, or `None`; and where it is on none, the
/// ref outside `refs/heads/` HEAD points to, or `None` for a detached HEAD.
pub(crate) fn head(top: &Path) -> Result<(Option<String>, Option<String>), String> {
    let branch =
        git::current_branch(top).map_err(|e| format!("cannot read the branch HEAD is on: {e}"))?;
    // HEAD on no branch: a detached HEAD names no ref, and a symbolic HEAD names the tag or the
    // remote-tracking ref the refusal names.
    let head_ref = match branch {
        Some(_) => None,
        None => git::full_ref_name(top, "HEAD")
            .map_err(|e| format!("cannot read the ref HEAD points to: {e}"))?,
    };
    Ok((branch, head_ref))
}

/// The refusal of a HEAD on no branch, `branch` and `head_ref` as [`head`] gives them: a rewrite
/// moves the branch HEAD is on, so HEAD on a tag, on a remote-tracking ref or detached is refused;
/// `None` where HEAD is on a branch.
pub(crate) fn head_refusal(branch: Option<&str>, head_ref: Option<&str>) -> Option<String> {
    // A branch under `refs/heads/` alone, not any ref HEAD points at: a rewrite moves the branch by
    // compare-and-swap, per `design@git@ref-writes-never-overwrite-another-writer`, and keeps it in
    // the backup ref's name, so a tag taken for the branch would be moved by the `--apply` of any
    // of the three rewriting commands. A failed git is not read as HEAD on no branch: `head`
    // returns it as an error, exit 2, where this refusal is exit 1.
    match (branch, head_ref) {
        (Some(_), _) => None,
        (None, Some(target)) => Some(format!(
            "HEAD is on {target}, which is no branch: a rewrite moves the branch HEAD is on, a ref \
             under refs/heads/, and HEAD is on none"
        )),
        (None, None) => Some(
            "HEAD is detached: a rewrite moves the branch HEAD is on, and HEAD is on none"
                .to_string(),
        ),
    }
}

/// The commit `revision` names, a refusal of the run naming it where it names none.
pub(crate) fn resolve(top: &Path, revision: &str) -> Result<ObjectId, String> {
    let hex =
        git::commit_of(top, revision).map_err(|e| format!("`{revision}` names no commit: {e}"))?;
    ObjectId::from_hex(&hex)
        .ok_or_else(|| format!("git named `{hex}` for `{revision}`, which is no object name"))
}

/// The subject of a message, its first line, for a reader.
pub(crate) fn subject(message: &[u8]) -> String {
    let line = message.split(|b| *b == b'\n').next().unwrap_or_default();
    String::from_utf8_lossy(line).into_owned()
}

/// The commits of `base..head`, oldest first, each with its raw object.
pub(crate) fn commits(
    top: &Path,
    base: &ObjectId,
    head: &ObjectId,
) -> Result<Vec<(ObjectId, CommitObject)>, String> {
    git::commits_with_parents(top, base, head)
        .map_err(|e| format!("cannot read the commits of the range: {e}"))?
        .into_iter()
        .map(|(id, _)| {
            let object = git::read_commit_object(top, &id)
                .map_err(|e| format!("cannot read commit {id}: {e}"))?;
            Ok((id, object))
        })
        .collect()
}

/// Every object a note annotates, with the notes refs that annotate it.
pub(crate) fn notes(top: &Path) -> Result<BTreeMap<ObjectId, Vec<String>>, String> {
    let mut noted: BTreeMap<ObjectId, Vec<String>> = BTreeMap::new();
    let refs = git::list_refs(top, "refs/notes/")
        .map_err(|e| format!("cannot list the notes refs: {e}"))?;
    for git::ListedRef { name, .. } in refs {
        for object in git::noted_objects(top, &name)
            .map_err(|e| format!("cannot read the notes of {name}: {e}"))?
        {
            noted.entry(object).or_default().push(name.clone());
        }
    }
    Ok(noted)
}

/// Print how the move of `branch` from `old` to `new` ended, and give the exit code: once moved,
/// `applied`, each commit whose signature was dropped, the backup ref, the undo command and the one that
/// drops the backup, exit 0;
/// not moved, git's reason and the backup ref that holds the old head, exit 1. `trees` says the
/// rewrite brought the working tree to the new tip, so the undo brings it back too, a second
/// command.
pub(crate) fn report_move(
    moved: Moved,
    branch: &str,
    old: &ObjectId,
    new: &ObjectId,
    applied: &str,
    signatures_dropped: &[ObjectId],
    trees: bool,
) -> ExitCode {
    match moved {
        Moved::Done { backup } => {
            outln!("{applied}");
            for id in signatures_dropped {
                outln!("signature dropped: {id}");
            }
            outln!("backup: {backup}");
            let undo = if trees {
                backup::undo_with_files(branch, old, new)
            } else {
                backup::undo(branch, old, new)
            };
            outln!("undo:   {undo}");
            outln!(
                "clean up, once you have checked the result: {}",
                backup::drop_command(&backup, old)
            );
            ExitCode::SUCCESS
        }
        Moved::NotMoved { backup, reason } => {
            outln!("not moved: {branch}: {reason}");
            outln!("backup: {backup}, which holds the old head {old}");
            ExitCode::from(1)
        }
    }
}
