//! Freeze commit evidence independently of the mutable checkout that selected it.
use git::ObjectId;
use knowledge_architect_git as git;
use serde::{Deserialize, Serialize};
use std::{io, path::Path};

/// The pinned checkout and its tracked surface. Gitlinks are entries,
/// without coverage of files in the separate linked repository.
#[derive(Serialize, Deserialize, Clone, Debug, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Snapshot {
    /// Detached slot revision.
    pub head: String,
    /// Absent for an audit, which has no change baseline.
    pub range: Option<Range>,
    /// All tracked paths at head, in Git order.
    pub files: Vec<String>,
}

/// Review evidence relative to the single merge base.
#[derive(Serialize, Deserialize, Clone, Debug, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Range {
    /// Resolved baseline tip, which can move without changing the merge base.
    pub baseline: String,
    /// Full commit id of the merge base.
    pub base: String,
    /// Each commit id and message length in bytes followed by its exact text.
    pub messages: String,
    /// Net patch including binary deltas.
    pub diff: String,
    /// Old and new names for moves, deleted paths included.
    pub changed: Vec<String>,
}

/// Capture a review from a full commit id or unambiguous ref, or an audit
/// with no baseline. Recheck before publication with the original selector.
///
/// # Errors
///
/// The checkout is nested, dirty, hides changes or moved during capture,
/// history is insufficient or ambiguous, or evidence cannot be delivered
/// as UTF-8. Git failures always leave coverage unestablished.
pub fn capture(root: &Path, baseline: Option<&str>) -> Result<Snapshot, String> {
    capture_checked(root, baseline).map_err(|e| e.to_string())
}

fn capture_checked(root: &Path, baseline: Option<&str>) -> io::Result<Snapshot> {
    let (head, base) = endpoints(root, baseline)?;
    let files = paths(git::tracked_files(root, &head)?)?;
    let range = base.as_ref().map(|b| review(root, b, &head)).transpose()?;
    let (after, other) = endpoints(root, baseline)?;
    if head != after || base != other {
        return Err(io::Error::other(
            "verification endpoints changed during capture",
        ));
    }
    Ok(Snapshot {
        head: head.as_str().into(),
        range,
        files,
    })
}

fn endpoints(root: &Path, baseline: Option<&str>) -> io::Result<(ObjectId, Option<ObjectId>)> {
    if !git::worktree_prefix(root)?.is_empty() {
        return Err(io::Error::other(
            "verification requires the project at the Git worktree root",
        ));
    }
    let head = git::resolve_revision(root, "HEAD")?.commit;
    if !git::worktree_clean(root)?.is_empty() || !git::hidden_index_entries(root)?.is_empty() {
        return Err(io::Error::other(
            "verification requires a clean checkout without hidden index entries",
        ));
    }
    if !git::list_refs(root, "refs/replace/")?.is_empty() {
        return Err(io::Error::other(
            "replacement refs can mask committed evidence",
        ));
    }
    let Some(name) = baseline else {
        return Ok((head, None));
    };
    let resolved = git::resolve_revision(root, name)?;
    if resolved.ref_name.is_none() && name != resolved.commit.as_str() {
        return Err(io::Error::other(
            "supply a full commit id or an unambiguous baseline ref",
        ));
    }
    Ok((head, Some(resolved.commit)))
}

fn paths(names: Vec<Vec<u8>>) -> io::Result<Vec<String>> {
    names
        .into_iter()
        .map(|p| {
            let path = String::from_utf8(p)
                .map_err(|_| io::Error::other("non-UTF-8 Git path in scope"))?;
            if path.contains(['\\', '\r', '\n']) {
                return Err(io::Error::other("ambiguous path in verification scope"));
            }
            Ok(path)
        })
        .collect()
}

fn review(root: &Path, baseline: &ObjectId, head: &ObjectId) -> io::Result<Range> {
    if git::is_shallow(root)? {
        return Err(io::Error::other("review requires complete history"));
    }
    let bases = git::merge_bases(root, baseline, head)?;
    let [base] = &bases[..] else {
        return Err(io::Error::other("review requires exactly one merge base"));
    };
    let mut messages = String::new();
    for commit in git::rev_list(root, &format!("{}..{}", base.as_str(), head.as_str()))? {
        let id =
            ObjectId::from_hex(&commit).ok_or_else(|| io::Error::other("invalid commit id"))?;
        let raw = git::read_commit_object(root, &id)?;
        let text = std::str::from_utf8(raw.message())
            .map_err(|_| io::Error::other(format!("non-UTF-8 commit message at {commit}")))?;
        messages.push_str(&format!("commit {commit} bytes {}\n{text}\n", text.len()));
    }
    if messages.is_empty() {
        return Err(io::Error::other(
            "empty review range, use audit for existing state",
        ));
    }
    let diff = String::from_utf8(git::binary_patch(root, base, head)?)
        .map_err(|_| io::Error::other("non-UTF-8 text in review patch"))?;
    let changed = paths(git::changed_paths(root, base, head)?)?;
    Ok(Range {
        baseline: baseline.as_str().into(),
        base: base.as_str().into(),
        messages,
        diff,
        changed,
    })
}

#[cfg(test)]
mod tests;
