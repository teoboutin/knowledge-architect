//! Which files would no commit hold any more after a fold? The files at HEAD stay the same, so nothing
//! else would show it. See `design@history@folding-away-a-file`.

use crate::same_files::{path_of, shown, RepoPath};
use knowledge_architect_git::{self as git, CommitObject, ObjectId, TreeChange};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// The lines of the plan for each file that a commit of `old` deletes, if `old` wrote its text and
/// neither `base` nor a commit of `new` holds that text under any name. Both follow `base`.
///
/// It looks at each deletion and not at HEAD, since a later file can have the same path.
///
/// # Errors
///
/// Git cannot read what the commits change.
pub(crate) fn lines(
    top: &Path,
    base: &ObjectId,
    old: &[(ObjectId, CommitObject)],
    new: &[(ObjectId, CommitObject)],
) -> Result<Vec<String>, String> {
    let failed = |e| format!("cannot read which files the commits hold: {e}");
    let start = git::read_commit_object(top, base).map_err(failed)?.tree();
    let mut written: BTreeMap<RepoPath, (ObjectId, &ObjectId)> = BTreeMap::new();
    let mut deleted: Vec<(RepoPath, ObjectId, &ObjectId)> = Vec::new();
    let mut before = start.clone();
    for (commit, object) in old {
        for change in git::tree_changes(top, &before, &object.tree(), &[]).map_err(failed)? {
            let path = path_of(&change).clone();
            if let TreeChange::Put { id, .. } = change {
                written.insert(path, (id, commit));
            } else if let Some((id, by)) = written.remove(&path) {
                deleted.push((path, id, by));
            }
        }
        before = object.tree();
    }
    if deleted.is_empty() {
        return Ok(Vec::new());
    }
    let mut held = BTreeSet::new();
    let mut before = git::write_tree(top, None, &[]).map_err(failed)?;
    for tree in std::iter::once(start).chain(new.iter().map(|(_, object)| object.tree())) {
        for change in git::tree_changes(top, &before, &tree, &[]).map_err(failed)? {
            if let TreeChange::Put { id, .. } = change {
                held.insert(id);
            }
        }
        before = tree;
    }
    Ok(deleted
        .iter()
        .filter(|(_, id, _)| !held.contains(id))
        .map(|(path, _, commit)| {
            format!(
                "in no commit afterwards: {}, as {commit} has it",
                shown(path)
            )
        })
        .collect())
}
