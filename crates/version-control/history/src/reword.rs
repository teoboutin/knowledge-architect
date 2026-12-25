//! `reword` replaces the messages of commits, or edits them, and keeps every tree. See
//! `design@history@reword-takes-each-message-from-a-file`.
//!
//! It must not ask for a clean tree, nor write the index or a file. The trees stay the same, so
//! uncommitted work stays valid, per
//! `design@history@a-tree-changing-rewrite-needs-a-clean-tree-and-brings-it-to-the-new-tip`.
//!
//! The plan writes nothing, not even an object, but it runs a `--filter`, and so does `--apply`
//! again. It checks the commits it has read with git's
//! `reword_refusals`, and so foresees every refusal but one, per
//! `design@history@report-before-apply`.

use crate::backup;
use crate::encoding::{self, Encoding};
use crate::mentions;
use crate::output::outln;
use crate::range::{self, Range};
use crate::rewrite;
use knowledge_architect_git::{self as git, CommitObject, ObjectId, RewordError};
use std::collections::BTreeMap;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{ExitCode, Stdio};

/// The arguments of `reword`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RewordArgs {
    /// Each commit, as a revision, with where its new message comes from. At least one commit is
    /// needed.
    pub messages: Vec<(String, NewMessage)>,
    /// The revision given as `--base`. It replaces the base that the project configures.
    pub base: Option<String>,
    /// Write the result. Without it the command only prints its plan.
    pub apply: bool,
}

/// Where the new message of a commit comes from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NewMessage {
    /// A file, taken byte for byte. A relative path starts at the working directory of the process.
    File(PathBuf),
    /// The current message, with the first text of each pair replaced by the second. The pairs
    /// apply in order, and each text to replace has to stand there exactly once.
    Replace(Vec<(String, String)>),
    /// What this command prints, byte for byte. `sh -c` runs it in the working directory of the
    /// process, with the current message on its input and the commit's id in `GIT_COMMIT`.
    Filter(String),
}

/// What a run would do.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Plan {
    /// Every reason to refuse.
    refusals: Vec<String>,
    /// The new message of each named commit that is in the range.
    messages: BTreeMap<ObjectId, Vec<u8>>,
    /// The position in the range of the first commit that gets a new id. Without one, the length of
    /// the range.
    first: usize,
}

/// Check the messages `named` against `commits`, the range from oldest to newest above `parent`.
/// `branch` and `head_ref` are what [`rewrite::head`] returned.
///
/// It runs no git, so the tests can give it any history. What git would refuse while it replays
/// belongs into `reword_refusals`, so that the plan and `--apply` agree.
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
            // `reword_refusals` has refused it above.
        } else if message.iter().all(u8::is_ascii_whitespace) {
            refusals.push(format!("commit {commit}: its new message is empty"));
        } else if message == object.message() {
            // `--apply` would replay all the same. It would leave a backup, and drop the signature
            // of a signed commit, for a message that is no different.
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

/// What the plan prints for a refusal of `reword_refusals`.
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

/// The new message of `commit`, whose message is `old`. The inner error is a refusal for this
/// commit.
///
/// # Errors
///
/// The request could not be carried out for any commit.
fn new_message(
    commit: &ObjectId,
    old: &[u8],
    from: &NewMessage,
) -> Result<Result<Vec<u8>, String>, String> {
    match from {
        NewMessage::File(file) => std::fs::read(file)
            .map(Ok)
            .map_err(|e| format!("cannot read the message file {}: {e}", file.display())),
        NewMessage::Replace(pairs) => {
            let mut message = old.to_vec();
            for (text, by) in pairs {
                if text.is_empty() {
                    return Err("`--replace` takes a text to look for, and it is empty".to_string());
                }
                match replaced(&message, text, by) {
                    Ok(edited) => message = edited,
                    Err(why) => return Ok(Err(format!("commit {commit}: {why}"))),
                }
            }
            Ok(Ok(message))
        }
        NewMessage::Filter(command) => filtered(commit, old, command),
    }
}

/// `message` with `text`, which is not empty, replaced by `by`. An error unless `text` stands
/// there exactly once, since nobody can tell which of two was meant.
fn replaced(message: &[u8], text: &str, by: &str) -> Result<Vec<u8>, String> {
    let found: Vec<usize> = message
        .windows(text.len())
        .enumerate()
        .filter(|(_, w)| *w == text.as_bytes())
        .map(|(at, _)| at)
        .collect();
    match found[..] {
        [at] => Ok([&message[..at], by.as_bytes(), &message[at + text.len()..]].concat()),
        [] => Err(format!(
            "its message does not contain {text:?}, or a line break splits it"
        )),
        _ => Err(format!(
            "its message contains {text:?} {} times: give a longer text that it contains once, \
             or use `--filter`",
            found.len()
        )),
    }
}

/// What `command` prints for the message `old` of `commit`. The inner error says that it failed.
fn filtered(
    commit: &ObjectId,
    old: &[u8],
    command: &str,
) -> Result<Result<Vec<u8>, String>, String> {
    let failed = |e: std::io::Error| format!("cannot run `sh` for `--filter`: {e}");
    let mut child = std::process::Command::new("sh")
        .args(["-c", command])
        .env("GIT_COMMIT", commit.to_string())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(failed)?;
    let mut input = child.stdin.take().expect("a piped input");
    // Written beside the reading. A filter that prints before it has read everything would
    // otherwise wait for us while we wait for it.
    let out = std::thread::scope(|scope| {
        // A filter need not read its input, and the write then fails.
        scope.spawn(move || drop(input.write_all(old)));
        child.wait_with_output()
    })
    .map_err(failed)?;
    Ok(if out.status.success() {
        Ok(out.stdout)
    } else {
        Err(format!(
            "commit {commit}: the filter failed with {}",
            out.status
        ))
    })
}

/// The lines of the plan on what changes below the subject. There are none if nothing does, or only
/// the line feed of the last line. They count and do not quote, per
/// `design@history@report-before-apply`.
///
/// Blank lines at the end have a line of their own. Counted with the others, the one that
/// `git log --format=%B` adds would look like an edit.
fn body_lines(old: &[u8], new: &[u8]) -> Vec<String> {
    let (old, old_blank) = body(old);
    let (new, new_blank) = body(new);
    let mut lines = Vec::new();
    if old != new {
        let kept = common_lines(&old, &new);
        lines.push(format!(
            "    body: -{} +{} lines",
            old.len() - kept,
            new.len() - kept
        ));
    }
    if old_blank != new_blank {
        lines.push(format!(
            "    blank lines at the end: {old_blank} before, {new_blank} now"
        ));
    }
    lines
}

/// The lines of a message below its subject, and the number of blank lines after the last of them.
fn body(message: &[u8]) -> (Vec<&[u8]>, usize) {
    let mut lines: Vec<&[u8]> = message.split(|b| *b == b'\n').skip(1).collect();
    let text = lines
        .iter()
        .rposition(|l| !l.is_empty())
        .map_or(0, |i| i + 1);
    // The first of these empty pieces is what follows the line feed of the last line.
    let blank = (lines.len() - text).saturating_sub(1);
    lines.truncate(text);
    (lines, blank)
}

/// The length of the longest common subsequence of two lists of lines.
fn common_lines(old: &[&[u8]], new: &[&[u8]]) -> usize {
    // After each old line, `best[j]` is the answer for the old lines so far and the first `j` new
    // ones.
    let mut best = vec![0; new.len() + 1];
    for a in old {
        let mut diagonal = 0;
        for (j, b) in new.iter().enumerate() {
            let above = best[j + 1];
            best[j + 1] = if a == b {
                diagonal + 1
            } else {
                above.max(best[j])
            };
            diagonal = above;
        }
    }
    best[new.len()]
}

/// The lines of the plan. They name each signature that is lost and each note that stays behind on
/// an old commit, since the new commits show neither.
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
                lines.extend(body_lines(object.message(), message));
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

/// Run `reword`. `configured` is the base from the manifest.
pub(crate) fn reword(
    top: &Path,
    args: &RewordArgs,
    configured: Option<&str>,
) -> Result<ExitCode, String> {
    if args.messages.is_empty() {
        return Err(
            "no commit named: `reword` takes at least one commit; nothing was written".to_string(),
        );
    }
    let base = range::base(args.base.as_deref(), configured)?;
    let range = range::range(top, base)?;
    let mut sources: Vec<(ObjectId, &NewMessage)> = Vec::with_capacity(args.messages.len());
    for (revision, from) in &args.messages {
        let hex = git::commit_of(top, revision)
            .map_err(|e| format!("`{revision}` names no commit: {e}"))?;
        let id = ObjectId::from_hex(&hex).ok_or_else(|| {
            format!("git named `{hex}` for `{revision}`, which is no object name")
        })?;
        if sources.iter().any(|(n, _)| *n == id) {
            return Err(format!(
                "commit {id} is named twice, the second time as `{revision}`: name each commit once"
            ));
        }
        sources.push((id, from));
    }
    let base_line = range::base_line(top, &range)?;
    let (branch, head_ref) = rewrite::head(top)?;
    let old = rewrite::commits(top, &range.merge_base, &range.head)?;
    let noted = rewrite::notes(top)?;
    let mut named: Vec<(ObjectId, Vec<u8>)> = Vec::with_capacity(sources.len());
    let mut unedited = Vec::new();
    for (id, from) in sources {
        let Some((_, object)) = old.iter().find(|(c, _)| *c == id) else {
            unedited.push(worded(&RewordError::NotInRange(id)));
            continue;
        };
        match new_message(&id, object.message(), from)? {
            Ok(message) => named.push((id, message)),
            Err(refusal) => unedited.push(refusal),
        }
    }
    let mut plan = plan(
        &old,
        &range.merge_base,
        branch.as_deref(),
        head_ref.as_deref(),
        &named,
    );
    plan.refusals.extend(unedited);
    let mut replaced = Vec::new();
    let mut kept = Vec::new();
    for (id, object) in &old {
        let message = match plan.messages.get(id) {
            Some(new) => {
                replaced.push((object.message(), new.as_slice()));
                new
            }
            None => object.message(),
        };
        kept.push((id, message));
    }
    let head = branch
        .as_deref()
        .or(head_ref.as_deref())
        .unwrap_or("a detached HEAD");
    let mut lines = plan_lines(&range, &base_line, head, &old, &plan, &noted);
    lines.extend(mentions::lines(top, &range.head, &replaced, &kept)?);
    for line in lines {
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

/// Replay the range, keep the old head and move the branch. The plan must have no refusal.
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

    /// Without the refusal, `--apply` would create a backup ref and move the branch to where it is.
    /// The directory holds no repository, so a run that asked git first would give git's reason.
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

    /// Two overlapping matches are two places as well. A pair works on what the one before it left.
    #[test]
    fn a_text_is_replaced_only_where_it_stands_once() {
        assert_eq!(
            replaced(b"a old b\n", "old", "new"),
            Ok(b"a new b\n".to_vec())
        );
        assert_eq!(replaced(b"a old", " old", ""), Ok(b"a".to_vec()));
        assert!(replaced(b"x aaa", "aa", "b").is_err());
        assert!(replaced(b"x", "longer", "b").is_err());
        let edit = |pairs: &[(&str, &str)]| {
            let pairs = pairs.iter().map(|(a, b)| (a.to_string(), b.to_string()));
            new_message(&id(1), b"one\n", &NewMessage::Replace(pairs.collect()))
        };
        assert_eq!(
            edit(&[("one", "two"), ("two", "3")]),
            Ok(Ok(b"3\n".to_vec()))
        );
        assert!(edit(&[("", "x")]).is_err());
    }

    /// A commit over the empty tree, with `n` as its dates.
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

    /// Someone who meant to change one word sees here that a paragraph is gone. `git log --format=%B`
    /// gives the old message with one more line feed, and the plan must not call that an edit of
    /// the text.
    #[test]
    fn the_plan_counts_what_changes_below_the_subject() {
        let old = b"subject\n\nfirst\n\nsecond\nthird\n";
        for (new, wanted) in [
            (&b"other\n\nfirst\n\nsecond\nthird\n"[..], &[][..]),
            (b"subject\n\nsecond\nthird\n", &["    body: -2 +0 lines"]),
            (
                b"subject\n\nfirst\n\nnew\nsecond\n3rd\n",
                &["    body: -1 +2 lines"],
            ),
            (
                b"subject\n\nfirst\n\nsecond\nthird\n\n",
                &["    blank lines at the end: 0 before, 1 now"],
            ),
            (b"subject", &["    body: -5 +0 lines"]),
        ] {
            assert_eq!(
                body_lines(old, new),
                wanted,
                "{:?}",
                String::from_utf8_lossy(new)
            );
        }
    }

    /// Each case ends in the refusal that says what is wrong. A parent that is not the commit
    /// before must not be reported as a merge, and an `encoding` header that says UTF-8 is no
    /// reason to refuse.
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
