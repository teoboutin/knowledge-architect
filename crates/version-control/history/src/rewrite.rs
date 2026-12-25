//! What the commands that rewrite commits share: reading the revisions, the range and the notes,
//! refusing a HEAD on no branch, and reporting the move of the branch.

use crate::backup::{self, Moved};
use crate::output::outln;
use knowledge_architect_git::{self as git, CommitObject, ObjectId};
use std::collections::BTreeMap;
use std::path::Path;
use std::process::ExitCode;

/// The full name of the branch HEAD is on. If it is on none, the second value names the ref that
/// HEAD points to, such as a tag, and is `None` for a detached HEAD.
pub(crate) fn head(top: &Path) -> Result<(Option<String>, Option<String>), String> {
    let branch =
        git::current_branch(top).map_err(|e| format!("cannot read the branch HEAD is on: {e}"))?;
    let head_ref = match branch {
        Some(_) => None,
        None => git::full_ref_name(top, "HEAD")
            .map_err(|e| format!("cannot read the ref HEAD points to: {e}"))?,
    };
    Ok((branch, head_ref))
}

/// Why a rewrite cannot run where HEAD is, or `None` if HEAD is on a branch. Give it what [`head`]
/// returned.
pub(crate) fn head_refusal(branch: Option<&str>, head_ref: Option<&str>) -> Option<String> {
    // `--apply` moves the ref HEAD is on, so a tag taken for a branch would be moved.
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

/// The commit that `revision` names.
pub(crate) fn resolve(top: &Path, revision: &str) -> Result<ObjectId, String> {
    let hex =
        git::commit_of(top, revision).map_err(|e| format!("`{revision}` names no commit: {e}"))?;
    ObjectId::from_hex(&hex)
        .ok_or_else(|| format!("git named `{hex}` for `{revision}`, which is no object name"))
}

/// The first line of a message, for the output. `squash-scattered` compares subjects with a
/// function of its own, which joins the lines of the first paragraph as git does.
pub(crate) fn subject(message: &[u8]) -> String {
    let line = message.split(|b| *b == b'\n').next().unwrap_or_default();
    String::from_utf8_lossy(line).into_owned()
}

/// The commits of `base..head`, oldest first, each as git stores it.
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

/// The objects that have a note, each with the notes refs that hold one.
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

/// Print how the move of `branch` from `old` to `new` ended, and return the exit code. `applied` is
/// the line that says what was written. `trees` says that the files were brought to `new` as well,
/// so that the printed way back includes them.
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
