//! `reword`: the messages of named commits of the range replaced, every tree kept, by `git`'s
//! `reword`, the same-tree replay.
//!
//! **It admits uncommitted changes in the working tree and the index**, per
//! `design@history@a-tree-changing-rewrite-needs-a-clean-tree-and-brings-it-to-the-new-tip`: every new commit keeps
//! its old tree and only the branch ref moves, so the index and the working tree are as valid after
//! it as before. So it reads no `git status`, and writes neither the index nor a file of the working
//! tree: its one write outside the object store is the backup ref and the move of the branch.
//!
//! Without `--apply` it prints its plan and whether `--apply` would succeed, and writes nothing, no
//! object included. It makes every check `--apply` makes over the commits' raw objects, by `git`'s
//! `reword_refusals`. One refusal is left to `--apply`: git writes no commit whose author line is
//! malformed, which only an imported history holds, and then no ref has moved.
//! With `--apply` it replays, keeps the old head in a backup ref, and moves the branch by
//! compare-and-swap.

use crate::backup;
use crate::encoding::{self, Encoding};
use crate::output::outln;
use crate::range::{self, Range};
use crate::rewrite;
use knowledge_architect_git::{self as git, CommitObject, ObjectId, RewordError};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// The arguments of `reword`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RewordArgs {
    /// Each commit named, as a revision, with the file its new message is read from, byte for
    /// byte, with no normalisation of its end; a relative path is read from the working directory
    /// of the process. At least one: an empty list is a refusal of the arguments, before any git
    /// runs, exit 2, per `design@cli@a-refusal-by-arguments-writes-nothing`.
    pub messages: Vec<(String, PathBuf)>,
    /// The base, `--base`, a revision, over the manifest's `[project] base`; `None` where the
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

/// The plan over `commits`, the range's commits oldest first with their raw objects, `parent` the
/// range's merge base, `branch` the branch HEAD is on or `None` where HEAD is on no branch,
/// `head_ref` then the ref outside `refs/heads/` HEAD points to, or `None` for a detached HEAD, and
/// `named` each commit named with its new message, in the order given.
///
/// Every check the replay makes before it writes is `git`'s `reword_refusals`, made here over the
/// same objects, so a plan run writes nothing and `--apply` makes no refusal of those checks that
/// the plan did not make.
/// The checks of `reword_refusals`: a range with no commit;
/// each commit's own object naming exactly one parent, the commit before it, the merge base for
/// the first, a merge refused whatever a replace ref or a grafts file shows; each named commit in
/// the range; its new message holding no NUL byte. The plan adds what a reword of the history
/// crate refuses beyond them: HEAD on no branch, such as on a tag or a remote-tracking ref, which a
/// rewrite would move as it moves a branch; and a new message that is empty, which is no byte but
/// ASCII whitespace, that is its commit's current message, that is for a commit carrying an
/// `encoding` header but UTF-8's, which the replay keeps and under which the new bytes would be
/// read, or that is not valid UTF-8 for any other commit, whose message is read as UTF-8.
fn plan(
    commits: &[(ObjectId, CommitObject)],
    parent: &ObjectId,
    branch: Option<&str>,
    head_ref: Option<&str>,
    named: &[(ObjectId, Vec<u8>)],
) -> Plan {
    let mut refusals: Vec<String> = rewrite::head_refusal(branch, head_ref)
        .into_iter()
        .collect();
    let all: BTreeMap<ObjectId, Vec<u8>> = named.iter().cloned().collect();
    refusals.extend(
        git::reword_refusals(parent, commits, &all)
            .iter()
            .map(worded),
    );
    let mut messages = BTreeMap::new();
    let mut first = commits.len();
    for (commit, message) in named {
        let Some(at) = commits.iter().position(|(c, _)| c == commit) else {
            continue;
        };
        let object = &commits[at].1;
        if git::check_message(message).is_err() {
            // Refused by `reword_refusals` above.
        } else if message.iter().all(u8::is_ascii_whitespace) {
            refusals.push(format!("commit {commit}: its new message is empty"));
        } else if message == object.message() {
            // Refused, not written as the file gives it: a run naming only such commits would make
            // a backup ref and replay commits that change nothing, the branch moved to the commit it
            // is on, or past a signed commit to a copy that lost its signature, and one naming
            // others beside them would hide that a message file was not the one meant, since the
            // caller names a commit to change its message.
            refusals.push(format!(
                "commit {commit}: its new message is its current message, so naming it changes nothing"
            ));
        } else {
            refusals.extend(encoding::file_refusal(
                commit,
                &Encoding::of(object),
                message,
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

/// A refusal of `git`'s `reword_refusals` in the words of the plan.
fn worded(refusal: &RewordError) -> String {
    match refusal {
        RewordError::EmptyRange => {
            "the range holds no commit: HEAD is the merge base of the base and HEAD".to_string()
        }
        RewordError::NotInRange(commit) => format!("commit {commit} is not in the range"),
        RewordError::Message { commit, error } => format!("commit {commit}: {error}"),
        RewordError::NotLinear { commit, parents } if parents.len() == 1 => {
            format!("commit {commit}: its parent is not the commit before it in the range")
        }
        RewordError::NotLinear { commit, parents } => format!(
            "commit {commit} names {} parents: a rewrite replays only a range with no merge commit",
            parents.len()
        ),
        RewordError::Git(e) => format!("git failed: {e}"),
    }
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
                lines.push(format!(
                    "reword {id} {}",
                    rewrite::subject(object.message())
                ));
                lines.push(format!("    new: {}", rewrite::subject(message)));
            }
            None => lines.push(format!("  {id} {}", rewrite::subject(object.message()))),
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

/// Run `reword` in the repository whose top level is `top`, `configured` the manifest's
/// `[project] base`, or `None`.
pub(crate) fn reword(
    top: &Path,
    args: &RewordArgs,
    configured: Option<&str>,
) -> Result<ExitCode, String> {
    if args.messages.is_empty() {
        return Err(
            "no commit named: `reword` takes at least one commit with the file of its new \
             message; nothing was written"
                .to_string(),
        );
    }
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
    let (branch, head_ref) = rewrite::head(top)?;
    let old = rewrite::commits(top, &range.merge_base, &range.head)?;
    let noted = rewrite::notes(top)?;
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

/// Replay, keep the old head, and move the branch, the plan having found no refusal.
fn apply(
    top: &Path,
    range: &Range,
    branch: &str,
    old: &[(ObjectId, CommitObject)],
    plan: &Plan,
) -> Result<ExitCode, String> {
    let ids: Vec<ObjectId> = old.iter().map(|(id, _)| id.clone()).collect();
    let rewritten = match git::reword(top, &range.merge_base, &ids, &plan.messages) {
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
    let moved = backup::keep_and_move(top, "reword", branch, &range.head, &rewritten.head)?;
    let applied = format!(
        "applied: {} commit(s) rewritten; tree at HEAD unchanged; trees, authors and committers kept; the other messages kept",
        old.len() - plan.first
    );
    Ok(rewrite::report_move(
        moved,
        branch,
        &range.head,
        &rewritten.head,
        &applied,
        &rewritten.signatures_dropped,
        false,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The claim (finding 4 of the code-claims axis of the review before the merge): a reword
    /// naming no commit is refused before any git runs, as an `Err`, exit 2, where a plan run
    /// would answer 0 and `--apply` create a backup ref and move the branch to its own commit.
    /// The directory is no repository, so a run that reached git would refuse with git's reason.
    /// Mutation checked, in `reword`, `if args.messages.is_empty() {` made `if false {`; caught.
    #[test]
    fn a_reword_naming_no_commit_is_refused_before_git_runs() {
        let dir =
            tempfile::TempDir::with_prefix("klarch-history-no-message-").expect("a directory");
        for apply in [false, true] {
            let args = RewordArgs {
                messages: Vec::new(),
                base: Some("main".to_string()),
                apply,
            };
            let refused = crate::run(dir.path(), &crate::Command::Reword(args), None, None)
                .expect_err("refused");
            assert!(refused.starts_with("no commit named"), "{refused}");
        }
    }

    /// A commit object over the empty tree, `n` in its dates, with `parents`, `extra` headers and
    /// `message`, built from its bytes with no git.
    fn built(parents: &[&ObjectId], n: u32, extra: &str, message: &str) -> CommitObject {
        let mut raw = "tree 4b825dc642cb6eb9a060e54bf8d69288fbee4904\n".to_string();
        for p in parents {
            raw.push_str(&format!("parent {p}\n"));
        }
        raw.push_str(&format!(
            "author A <a@x> {n} +0000\ncommitter C <c@x> {n} +0000\n{extra}\n{message}"
        ));
        CommitObject::parse(raw.into_bytes()).expect("a commit object")
    }

    fn id(n: u8) -> ObjectId {
        ObjectId::from_hex(&format!("{n:02x}").repeat(20)).expect("an id")
    }

    /// The claim (finding 1 of the code-shape axis of the review before the merge, the plan tested
    /// without git): over a chain on a branch the plan refuses nothing, keeps each named message
    /// and counts from the first named commit; it refuses a detached HEAD and a HEAD on a tag,
    /// naming the tag; a range with no commit, where the named commit is outside it too; a commit
    /// whose parent is not the one before it and a merge, in `git`'s checks; a new message that
    /// holds a NUL byte, that is empty, that is the current one, that is not valid UTF-8, naming
    /// the byte, with no `encoding` header or with UTF-8's, and one for a commit carrying an
    /// `encoding` header but UTF-8's, a header spelled `UTF-8` passing. Mutations checked, in
    /// `plan`: the arm `(None, None) => refusals.push(` made `(None, None) => {}` with its message
    /// removed; the `refusals.extend(` of `git::reword_refusals` removed; `} else if
    /// message.iter().all(u8::is_ascii_whitespace) {` made `} else if false {`; `} else if
    /// message == object.message() {` made `} else if false {`; `first = first.min(at);` made
    /// `first = 0;`; in `Encoding::of` of `path@history@src/encoding.rs`, `if !UTF8_NAMES` made
    /// `if UTF8_NAMES`; and in `worded`, the guard `if
    /// parents.len() == 1` removed, which words a wrong parent as a merge; each caught.
    #[test]
    fn the_plan_refuses_each_case_from_the_objects_alone() {
        let base = id(1);
        let (a, b) = (id(2), id(3));
        let chain = vec![
            (a.clone(), built(&[&base], 1, "", "a\n")),
            (b.clone(), built(&[&a], 2, "", "b\n")),
        ];
        let branch = Some("refs/heads/main");
        let new_b = vec![(b.clone(), b"new b\n".to_vec())];

        let fine = plan(&chain, &base, branch, None, &new_b);
        assert_eq!(fine.refusals, Vec::<String>::new());
        assert_eq!(fine.first, 1);
        assert_eq!(fine.messages.get(&b), Some(&b"new b\n".to_vec()));

        let refused = |p: Plan, wanted: &str| {
            assert!(
                p.refusals.iter().any(|r| r.contains(wanted)),
                "{wanted}: {:?}",
                p.refusals
            );
        };
        refused(plan(&chain, &base, None, None, &new_b), "HEAD is detached");
        refused(
            plan(&chain, &base, None, Some("refs/tags/t"), &new_b),
            "HEAD is on refs/tags/t, which is no branch",
        );
        let empty = plan(&[], &base, branch, None, &new_b);
        refused(empty.clone(), "the range holds no commit");
        refused(empty, &format!("commit {b} is not in the range"));
        let unchained = vec![
            (a.clone(), built(&[&base], 1, "", "a\n")),
            (b.clone(), built(&[&base], 2, "", "b\n")),
        ];
        let p = plan(&unchained, &base, branch, None, &new_b);
        refused(
            p.clone(),
            &format!("commit {b}: its parent is not the commit before it in the range"),
        );
        assert_eq!(p.refusals.len(), 1, "{:?}", p.refusals);
        refused(
            plan(
                &[(a.clone(), built(&[&base, &b], 1, "", "a\n"))],
                &base,
                branch,
                None,
                &[(a.clone(), b"new\n".to_vec())],
            ),
            &format!("commit {a} names 2 parents"),
        );
        for (message, wanted) in [
            (&b"x\0y\n"[..], "NUL byte"),
            (b" \n\t", "its new message is empty"),
            (b"b\n", "its new message is its current message"),
            (b"caf\xe9\n", "is not valid UTF-8 at byte 3"),
            (b"ok\n\ncaf\xe9\n", "is not valid UTF-8 at byte 7"),
        ] {
            refused(
                plan(
                    &chain,
                    &base,
                    branch,
                    None,
                    &[(b.clone(), message.to_vec())],
                ),
                wanted,
            );
        }
        let latin = vec![(
            a.clone(),
            built(&[&base], 1, "encoding ISO-8859-1\n", "a\n"),
        )];
        let to_a = vec![(a.clone(), b"new a\n".to_vec())];
        refused(
            plan(&latin, &base, branch, None, &to_a),
            "carries the encoding header `ISO-8859-1`",
        );
        let utf8 = vec![(a.clone(), built(&[&base], 1, "encoding UTF-8\n", "a\n"))];
        assert_eq!(
            plan(&utf8, &base, branch, None, &to_a).refusals,
            Vec::<String>::new()
        );
        refused(
            plan(
                &utf8,
                &base,
                branch,
                None,
                &[(a.clone(), b"caf\xe9\n".to_vec())],
            ),
            "is not valid UTF-8 at byte 3",
        );
    }
}
