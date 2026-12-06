//! `reword`: the messages of named commits of the range replaced, every tree kept, by `git`'s
//! `reword`, the same-tree replay.
//!
//! **It admits uncommitted changes in the working tree and the index**, per the milestone's decided
//! design of `reword` with a dirty tree, `milestone@plans@history-commands`: every new commit keeps
//! its old tree and only the branch ref moves, so the index and the working tree are as valid after
//! it as before. So it reads no `git status`, and writes neither the index nor a file of the working
//! tree: its one write outside the object store is the backup ref and the move of the branch.
//!
//! Without `--apply` it prints its plan and whether `--apply` would succeed, and writes nothing, no
//! object included: every check the replay makes is made here first, over the commits' raw objects.
//! With `--apply` it replays, verifies the result, keeps the old head in a backup ref, and moves the
//! branch by compare-and-swap.

use crate::backup::{self, Moved};
use crate::output::outln;
use crate::range::{self, Range};
use knowledge_architect_git::{self as git, CommitObject, ObjectId, RewordError};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// The arguments of `reword`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RewordArgs {
    /// Each commit named, as a revision, with the file its new message is read from, byte for
    /// byte, with no normalisation of its end; a relative path is read from the working directory
    /// of the process.
    pub messages: Vec<(String, PathBuf)>,
    /// The base, `--base`, a revision, over the manifest's `[history] base`; `None` where the
    /// caller gave none.
    pub base: Option<String>,
    /// Whether to write, `--apply`; the plan alone otherwise.
    pub apply: bool,
}

/// What the plan found: the commits it rewrites, the messages it gives them, and every refusal.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Plan {
    /// Every refusal, each naming its commit where it has one; `--apply` would refuse where any
    /// holds.
    refusals: Vec<String>,
    /// The new message of each named commit, keyed by the commit.
    messages: BTreeMap<ObjectId, Vec<u8>>,
    /// The index in the range of the first commit whose id changes; the range's length where none
    /// does.
    first: usize,
}

/// The names under which an `encoding` header says UTF-8, compared with ASCII case ignored.
const UTF8_NAMES: [&str; 2] = ["utf-8", "utf8"];

/// The plan over `commits`, the range's commits oldest first with their raw objects, `parent` the
/// range's merge base, `branch` the branch HEAD is on or `None` where HEAD is on no branch,
/// `head_ref` then the ref outside `refs/heads/` HEAD points to, or `None` for a detached HEAD, and
/// `named` each commit named with its new message, in the order given.
///
/// Each check the replay makes is made here, so a plan run writes nothing: HEAD on a branch, never
/// on a tag or a remote-tracking ref, which a rewrite would move as it moves a branch; each
/// commit's own object naming exactly one parent, the commit before it, a merge refused whatever a
/// replace ref or a grafts file shows; each named commit in the range, its new message holding no
/// NUL byte, not empty, which is no byte but ASCII whitespace, not its current message, and the
/// commit carrying no `encoding` header but UTF-8's, which the replay keeps and under which the
/// new bytes would be read.
fn plan(
    commits: &[(ObjectId, CommitObject)],
    parent: &ObjectId,
    branch: Option<&str>,
    head_ref: Option<&str>,
    named: &[(ObjectId, Vec<u8>)],
) -> Plan {
    let mut refusals = Vec::new();
    match (branch, head_ref) {
        (Some(_), _) => {}
        (None, Some(target)) => refusals.push(format!(
            "HEAD is on {target}, which is no branch: a rewrite moves the branch HEAD is on, a ref \
             under refs/heads/, and HEAD is on none"
        )),
        (None, None) => refusals.push(
            "HEAD is detached: a rewrite moves the branch HEAD is on, and HEAD is on none"
                .to_string(),
        ),
    }
    let mut previous = parent;
    for (id, object) in commits {
        let parents = object.parents();
        match &parents[..] {
            [one] if one == previous => {}
            [_] => refusals.push(format!(
                "commit {id}: its parent is not the commit before it in the range"
            )),
            _ => refusals.push(format!(
                "commit {id} names {} parents: a rewrite replays only a range with no merge commit",
                parents.len()
            )),
        }
        previous = id;
    }
    let mut messages = BTreeMap::new();
    let mut first = commits.len();
    for (commit, message) in named {
        let Some(at) = commits.iter().position(|(c, _)| c == commit) else {
            refusals.push(format!("commit {commit} is not in the range"));
            continue;
        };
        let object = &commits[at].1;
        if let Err(e) = git::check_message(message) {
            refusals.push(format!("commit {commit}: {e}"));
        } else if message.iter().all(u8::is_ascii_whitespace) {
            refusals.push(format!("commit {commit}: its new message is empty"));
        } else if message == object.message() {
            refusals.push(format!(
                "commit {commit}: its new message is its current message, so naming it changes nothing"
            ));
        } else if let Some(encoding) = object.header("encoding").filter(|e| {
            !UTF8_NAMES
                .iter()
                .any(|n| e.eq_ignore_ascii_case(n.as_bytes()))
        }) {
            refusals.push(format!(
                "commit {commit} carries the encoding header `{}`, which the replay keeps, so the \
                 new message would be read under it: a reword writes no such commit",
                String::from_utf8_lossy(&encoding)
            ));
        }
        messages.insert(commits[at].0.clone(), message.clone());
        first = first.min(at);
    }
    Plan {
        refusals,
        messages,
        first,
    }
}

/// The subject of a message, its first line, for a reader.
fn subject(message: &[u8]) -> String {
    let line = message.split(|b| *b == b'\n').next().unwrap_or_default();
    String::from_utf8_lossy(line).into_owned()
}

/// The lines of the plan: what it rewrites, the base and the range, each commit, the named ones
/// with their new subjects, each signature the rewrite drops, and each note left on an old commit.
fn plan_lines(
    range: &Range,
    base_line: &str,
    head: &str,
    commits: &[(ObjectId, CommitObject)],
    plan: &Plan,
    notes: &BTreeMap<ObjectId, Vec<String>>,
) -> Vec<String> {
    let rewritten = &commits[plan.first..];
    let mut lines = vec![
        format!(
            "plan: reword {} commit(s), rewrite {}",
            plan.messages.len(),
            rewritten.len()
        ),
        base_line.to_string(),
        format!("range: {}..{} on {head}", range.merge_base, range.head,),
    ];
    for (id, object) in commits {
        match plan.messages.get(id) {
            Some(message) => {
                lines.push(format!("reword {id} {}", subject(object.message())));
                lines.push(format!("    new: {}", subject(message)));
            }
            None => lines.push(format!("  {id} {}", subject(object.message()))),
        }
    }
    for (id, object) in rewritten {
        if object.is_signed() {
            lines.push(format!(
                "signature dropped: {id}, whose signature a rewrite cannot keep"
            ));
        }
    }
    for (id, _) in rewritten {
        if let Some(refs) = notes.get(id) {
            lines.push(format!(
                "note: {id} carries a note in {}, which stays on the old commit",
                refs.join(", ")
            ));
        }
    }
    lines
}

/// What differs between `old`, the range's commits before the replay, and `new`, after it, beyond
/// what a reword changes: each commit's count, tree, `author`, `committer` and `encoding` headers,
/// and message, which is the one `messages` gives an old commit or its own. Empty where the replay
/// kept everything it must.
fn verify(
    old: &[(ObjectId, CommitObject)],
    new: &[(ObjectId, CommitObject)],
    messages: &BTreeMap<ObjectId, Vec<u8>>,
) -> Vec<String> {
    if old.len() != new.len() {
        return vec![format!(
            "the result holds {} commit(s) where the range holds {}",
            new.len(),
            old.len()
        )];
    }
    let mut problems = Vec::new();
    for ((old_id, was), (new_id, now)) in old.iter().zip(new) {
        if was.tree() != now.tree() {
            problems.push(format!("{old_id} -> {new_id}: the tree changed"));
        }
        for header in ["author", "committer", "encoding"] {
            if was.header(header) != now.header(header) {
                problems.push(format!(
                    "{old_id} -> {new_id}: its `{header}` header changed"
                ));
            }
        }
        let wanted = messages.get(old_id).map_or(was.message(), Vec::as_slice);
        if now.message() != wanted {
            problems.push(format!(
                "{old_id} -> {new_id}: its message is not the one planned"
            ));
        }
    }
    problems
}

/// The commits of `range.merge_base..head`, oldest first, each with its raw object.
fn commits(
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
fn notes(top: &Path) -> Result<BTreeMap<ObjectId, Vec<String>>, String> {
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

/// Run `reword` in the repository whose top level is `top`, `configured` the manifest's
/// `[history] base`, or `None`.
pub(crate) fn reword(
    top: &Path,
    args: &RewordArgs,
    configured: Option<&str>,
) -> Result<ExitCode, String> {
    let base = range::base(args.base.as_deref(), configured)?;
    let mut texts = Vec::with_capacity(args.messages.len());
    for (revision, file) in &args.messages {
        let bytes = std::fs::read(file)
            .map_err(|e| format!("cannot read the message file {}: {e}", file.display()))?;
        texts.push((revision, bytes));
    }
    let range = range::range(top, base)?;
    let mut named: Vec<(ObjectId, Vec<u8>)> = Vec::with_capacity(texts.len());
    for (revision, bytes) in texts {
        let hex = git::commit_of(top, revision)
            .map_err(|e| format!("`{revision}` names no commit: {e}"))?;
        let id = ObjectId::from_hex(&hex).ok_or_else(|| {
            format!("git named `{hex}` for `{revision}`, which is no object name")
        })?;
        if named.iter().any(|(n, _)| *n == id) {
            return Err(format!(
                "commit {id} is named twice, the second time as `{revision}`: name each commit once"
            ));
        }
        named.push((id, bytes));
    }
    let base_line = range::base_line(top, &range)?;
    let branch =
        git::current_branch(top).map_err(|e| format!("cannot read the branch HEAD is on: {e}"))?;
    // HEAD on no branch: a detached HEAD names no ref, and a symbolic HEAD names the tag or the
    // remote-tracking ref the refusal names.
    let head_ref = match branch {
        Some(_) => None,
        None => git::full_ref_name(top, "HEAD")
            .map_err(|e| format!("cannot read the ref HEAD points to: {e}"))?,
    };
    let old = commits(top, &range.merge_base, &range.head)?;
    let noted = notes(top)?;
    let plan = plan(
        &old,
        &range.merge_base,
        branch.as_deref(),
        head_ref.as_deref(),
        &named,
    );
    let head = branch
        .as_deref()
        .or(head_ref.as_deref())
        .unwrap_or("a detached HEAD");
    for line in plan_lines(&range, &base_line, head, &old, &plan, &noted) {
        outln!("{line}");
    }
    if !plan.refusals.is_empty() {
        for refusal in &plan.refusals {
            outln!("refused: {refusal}");
        }
        outln!(
            "{}",
            if args.apply {
                "nothing written"
            } else {
                "--apply would refuse"
            }
        );
        return Ok(ExitCode::from(1));
    }
    if !args.apply {
        outln!("--apply would succeed");
        return Ok(ExitCode::SUCCESS);
    }
    let Some(branch) = branch else {
        unreachable!("a HEAD on no branch is a refusal of the plan");
    };
    apply(top, &range, &branch, &old, &plan)
}

/// Replay, verify, keep the old head, and move the branch, the plan having found no refusal.
fn apply(
    top: &Path,
    range: &Range,
    branch: &str,
    old: &[(ObjectId, CommitObject)],
    plan: &Plan,
) -> Result<ExitCode, String> {
    let ids: Vec<ObjectId> = old.iter().map(|(id, _)| id.clone()).collect();
    let rewritten = match git::reword(top, &ids, &plan.messages) {
        Ok(rewritten) => rewritten,
        Err(RewordError::Git(e)) => {
            return Err(format!(
                "git failed to write the new commits: {e}; no ref moved"
            ));
        }
        Err(refused) => {
            outln!("refused: {refused}");
            outln!("nothing written");
            return Ok(ExitCode::from(1));
        }
    };
    let new = commits(top, &range.merge_base, &rewritten.head)?;
    let problems = verify(old, &new, &plan.messages);
    if !problems.is_empty() {
        for problem in &problems {
            outln!("verification failed: {problem}");
        }
        outln!("no ref moved");
        return Ok(ExitCode::from(1));
    }
    match backup::keep_and_move(top, "reword", branch, &range.head, &rewritten.head)? {
        Moved::Done { backup } => {
            outln!(
                "applied: {} commit(s) rewritten; tree at HEAD unchanged; trees, authors and committers kept; the other messages kept",
                old.len() - plan.first
            );
            for id in &rewritten.signatures_dropped {
                outln!("signature dropped: {id}");
            }
            outln!("backup: {backup}");
            outln!(
                "undo:   {}",
                backup::undo(branch, &range.head, &rewritten.head)
            );
            Ok(ExitCode::SUCCESS)
        }
        Moved::NotMoved { backup, reason } => {
            outln!("not moved: {branch}: {reason}");
            outln!("backup: {backup}, which holds the old head {}", range.head);
            Ok(ExitCode::from(1))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A repository in a scratch directory, removed when dropped.
    fn scratch() -> tempfile::TempDir {
        let dir = tempfile::TempDir::with_prefix("klarch-history-verify-").expect("a directory");
        git::init_repository(dir.path()).expect("a repository");
        dir
    }

    /// The commit object whose bytes are `raw`, written by `git hash-object` and read back.
    fn object(top: &Path, raw: &str) -> (ObjectId, CommitObject) {
        let file = top.join(".git").join("klarch-raw-object");
        std::fs::write(&file, raw).expect("the object's bytes");
        let out = git::git(top)
            .args(["hash-object", "-t", "commit", "-w"])
            .args([&file])
            .output()
            .expect("written");
        let id = ObjectId::from_hex(String::from_utf8_lossy(&out).trim()).expect("an id");
        let object = git::read_commit_object(top, &id).expect("read");
        (id, object)
    }

    /// The claim: the verification reports a changed count, a changed tree, a changed `author`,
    /// `committer` or `encoding` header, a named commit whose message is not its new one and an
    /// unnamed commit whose message changed, and nothing where only the parent and a named
    /// message differ. Mutations checked, in `verify`: `if was.tree() != now.tree() {` made
    /// `if false {`; `["author", "committer", "encoding"]` made `["author", "encoding"]`; and
    /// `messages.get(old_id).map_or(was.message(), Vec::as_slice)` made
    /// `messages.get(old_id).map_or(now.message(), Vec::as_slice)`; each caught.
    #[test]
    fn the_verification_reports_each_change_a_reword_must_not_make() {
        let dir = scratch();
        let top = dir.path();
        let empty = git::make_tree(top, std::iter::empty()).expect("the empty tree");
        let file = top.join(".git").join("klarch-blob");
        std::fs::write(&file, "x\n").expect("a blob");
        let out = git::git(top)
            .args(["hash-object", "-w"])
            .args([&file])
            .output()
            .expect("a blob written");
        let blob = ObjectId::from_hex(String::from_utf8_lossy(&out).trim()).expect("an id");
        let other = git::make_tree(
            top,
            &[git::TreeEntry {
                mode: "100644".to_string(),
                kind: git::ObjectKind::Blob,
                id: blob,
                name: b"x".to_vec(),
            }],
        )
        .expect("a tree");
        let commit = |tree: &ObjectId, parent: &str, committer: &str, message: &str| {
            object(
                top,
                &format!(
                    "tree {tree}\n{parent}author a <a@x> 1 +0000\ncommitter {committer} 2 +0000\n\n{message}"
                ),
            )
        };
        let root = commit(&empty, "", "c <c@x>", "root\n");
        let parent = format!("parent {}\n", root.0);
        let named = commit(&empty, &parent, "c <c@x>", "named\n");
        let old = vec![named.clone()];
        let messages: BTreeMap<ObjectId, Vec<u8>> = [(named.0.clone(), b"reworded\n".to_vec())]
            .into_iter()
            .collect();

        let kept = commit(&empty, "", "c <c@x>", "reworded\n");
        assert_eq!(
            verify(&old, std::slice::from_ref(&kept), &messages),
            Vec::<String>::new()
        );
        assert_eq!(verify(&old, &[], &messages).len(), 1, "a count changed");
        for (case, now) in [
            ("tree", commit(&other, "", "c <c@x>", "reworded\n")),
            ("committer", commit(&empty, "", "d <d@x>", "reworded\n")),
            ("message", commit(&empty, "", "c <c@x>", "named\n")),
        ] {
            let problems = verify(&old, &[now], &messages);
            assert_eq!(problems.len(), 1, "{case}: {problems:?}");
        }
        let unnamed = verify(&old, &[kept], &BTreeMap::new());
        assert_eq!(unnamed.len(), 1, "an unnamed message changed: {unnamed:?}");
    }
}
