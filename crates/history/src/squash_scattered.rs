//! `squash-scattered`: named commits of the range gathered into one at an anchor, or, with
//! `--fixups`, each `fixup!`, `amend!` and `squash!` commit of the range folded into its target, by
//! git's autosquash convention, both a fold of the merge replay of `crate::replay`.
//!
//! The folds, their messages and their refusals are chosen here, by pure functions over the
//! range's commits and messages, `fixups` and `gather`, once git has resolved each revision named, per `design@history@fold-and-rebase-are-modes` and
//! `design@history@a-gather-sits-at-its-anchor`; the
//! replay, its checks and the move are the replay module's.

use crate::range::{self, Range};
use crate::replay::{self, Rewrite, TreeFixer};
use crate::rewrite;
use knowledge_architect_git::{CommitObject, Fold, ObjectId};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// Which commit of those named the gathered commit takes the place of.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Anchor {
    /// The oldest commit named, the default.
    Oldest,
    /// The newest commit named.
    Newest,
    /// The commit this revision names, one of those named.
    Commit(String),
}

/// The message of the gathered commit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GatherMessage {
    /// The messages of the commits named, oldest first, each ending with a line feed, one added
    /// where it ends with none, and one blank line between two: the default.
    Joined,
    /// `--message-file <file>`: read byte for byte from the file, a relative path from the working
    /// directory of the process.
    File(PathBuf),
    /// `--keep-anchor-message`: the anchor's own.
    KeepAnchor,
}

/// What `squash-scattered` gathers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Selection {
    /// The commits named, as revisions, at least two, gathered at the anchor with the message
    /// given.
    Named {
        /// The commits named.
        commits: Vec<String>,
        /// Where the gathered commit sits.
        anchor: Anchor,
        /// Its message.
        message: GatherMessage,
    },
    /// `--fixups`: each `fixup!`, `amend!` and `squash!` commit of the range into its target.
    Fixups,
}

/// The arguments of `squash-scattered`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SquashScatteredArgs {
    /// What it gathers.
    pub selection: Selection,
    /// The base, `--base`, a revision, over the manifest's `[history] base`; `None` where the
    /// caller gave none.
    pub base: Option<String>,
    /// Whether to write, `--apply`; the plan alone otherwise.
    pub apply: bool,
}

/// The three prefixes of git's autosquash convention.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Fixup,
    Amend,
    Squash,
}

/// The outermost prefix of `subject` and the subject left once every prefix is removed, or
/// `None` for a subject that opens with none.
fn prefixed(subject: &[u8]) -> Option<(Kind, &[u8])> {
    let strip = |s: &[u8]| -> Option<(Kind, usize)> {
        [
            (Kind::Fixup, &b"fixup! "[..]),
            (Kind::Amend, &b"amend! "[..]),
            (Kind::Squash, &b"squash! "[..]),
        ]
        .into_iter()
        .find(|(_, p)| s.starts_with(p))
        .map(|(k, p)| (k, p.len()))
    };
    let (kind, mut at) = strip(subject)?;
    while let Some((_, len)) = strip(&subject[at..]) {
        at += len;
    }
    Some((kind, &subject[at..]))
}

/// Each line of `message` up to the first blank one, a blank line holding white space alone, with
/// the white space that ends it removed, and the first line where none ends: the lines of its
/// subject paragraph.
fn paragraph(message: &[u8]) -> (Vec<&[u8]>, &[u8]) {
    let mut lines = Vec::new();
    let mut rest = message;
    while !rest.is_empty() {
        let end = rest
            .iter()
            .position(|b| *b == b'\n')
            .map_or(rest.len(), |at| at + 1);
        let line = rest[..end].trim_ascii_end();
        if line.is_empty() {
            break;
        }
        lines.push(line);
        rest = &rest[end..];
    }
    (lines, rest)
}

/// The subject of `message` as git's autosquash reads it, the `%s` of `git log`: the lines of its
/// first paragraph joined by one space.
fn subject(message: &[u8]) -> Vec<u8> {
    paragraph(message).0.join(&b' ')
}

/// `message` after its subject paragraph and every blank line that follows it: the body an
/// `amend!` or a `squash!` commit gives its target.
fn body(message: &[u8]) -> &[u8] {
    let mut rest = paragraph(message).1;
    while !rest.is_empty() {
        let end = rest
            .iter()
            .position(|b| *b == b'\n')
            .map_or(rest.len(), |at| at + 1);
        if !rest[..end].trim_ascii().is_empty() {
            break;
        }
        rest = &rest[end..];
    }
    rest
}

/// `message` with a line feed added where it ends with none, so two joined messages keep their
/// last lines apart.
fn ended(message: &[u8]) -> Vec<u8> {
    let mut out = message.to_vec();
    if !out.ends_with(b"\n") {
        out.push(b'\n');
    }
    out
}

/// The folds of `--fixups` over `commits`, the range's commits oldest first with their messages,
/// by git's autosquash convention, each target's message computed by the mapping table; and each
/// refusal of the plan: a fixup whose only match comes after it, naming both, and one that matches
/// no commit of the range. A commit's target is searched among the commits before it, in git's
/// order: the subject, every prefix removed, is the subject whole of a commit that is no fixup, the
/// first in range order; else, where it holds no space, a commit id of four digits or more, or the
/// beginning of one; else the beginning of a commit's subject, the first in range order. A fixup
/// of a fixup is folded into the first one's target. An `amend!` replaces the message while no
/// `squash!` of its target came before it, and is appended as a `squash!` is after one. A range
/// with nothing to fold, and a fold whose message the `amend!` leaves empty, are refusals too.
fn fixups(commits: &[(ObjectId, Vec<u8>)]) -> (Vec<Fold>, Vec<String>) {
    let mut folds: Vec<Fold> = Vec::new();
    let mut refusals = Vec::new();
    let subjects: Vec<Vec<u8>> = commits.iter().map(|(_, m)| subject(m)).collect();
    // The target each commit is folded into, by index, so a later fixup of a fixup follows it.
    let mut into: Vec<Option<usize>> = vec![None; commits.len()];
    // Whether a `squash!` was folded into each target, by its index.
    let mut squashed: Vec<bool> = vec![false; commits.len()];
    let find = |wanted: &[u8], within: &mut dyn Iterator<Item = usize>, into: &[Option<usize>]| {
        let within: Vec<usize> = within.collect();
        let titled = within
            .iter()
            .copied()
            .find(|i| into[*i].is_none() && subjects[*i] == wanted);
        let named = || {
            within.iter().copied().find(|i| {
                !wanted.contains(&b' ')
                    && wanted.len() >= 4
                    && commits[*i].0.as_str().as_bytes().starts_with(wanted)
            })
        };
        let begun = || {
            within
                .iter()
                .copied()
                .find(|i| !wanted.is_empty() && subjects[*i].starts_with(wanted))
        };
        titled.or_else(named).or_else(begun)
    };
    for (at, (id, message)) in commits.iter().enumerate() {
        let Some((kind, wanted)) = prefixed(&subjects[at]) else {
            continue;
        };
        let Some(found) = find(wanted, &mut (0..at), &into) else {
            let later = find(
                wanted,
                &mut (at + 1..commits.len()),
                &vec![None; commits.len()],
            );
            match later {
                Some(later) => refusals.push(format!(
                    "commit {id}: its target is {}, which comes after it in the range, so git \
                     would leave both unfolded",
                    commits[later].0
                )),
                None => refusals.push(format!(
                    "commit {id}: its subject names no commit of the range, so it has no target"
                )),
            }
            continue;
        };
        let target = into[found].unwrap_or(found);
        into[at] = Some(target);
        let fold = match folds.iter_mut().find(|f| f.target == commits[target].0) {
            Some(fold) => fold,
            None => {
                folds.push(Fold {
                    target: commits[target].0.clone(),
                    fixups: Vec::new(),
                    message: commits[target].1.clone(),
                });
                folds.last_mut().expect("pushed")
            }
        };
        fold.fixups.push(id.clone());
        // An empty body adds no blank line, as git's autosquash adds none.
        let appended = |message: &[u8], added: &[u8]| {
            if added.is_empty() {
                return message.to_vec();
            }
            let mut joined = ended(message);
            joined.push(b'\n');
            joined.extend_from_slice(added);
            joined
        };
        match kind {
            Kind::Fixup => {}
            Kind::Amend if !squashed[target] => fold.message = body(message).to_vec(),
            Kind::Amend => fold.message = appended(&fold.message, body(message)),
            Kind::Squash => {
                fold.message = appended(&fold.message, body(message));
                squashed[target] = true;
            }
        }
    }
    if folds.is_empty() && refusals.is_empty() {
        refusals.push(
            "the range holds no `fixup!`, `amend!` or `squash!` commit: nothing to fold"
                .to_string(),
        );
    }
    for fold in &folds {
        if fold.message.iter().all(u8::is_ascii_whitespace) {
            refusals.push(format!(
                "commit {}: its new message, from an `amend!` commit, is empty",
                fold.target
            ));
        }
    }
    (folds, refusals)
}

/// The message the commits `named`, oldest first, give the gathered commit by
/// [`GatherMessage::Joined`].
fn joined(named: &[&[u8]]) -> Vec<u8> {
    let mut out = Vec::new();
    for (i, message) in named.iter().enumerate() {
        if i > 0 {
            out.push(b'\n');
        }
        out.extend(ended(message));
    }
    out
}

/// Run `squash-scattered` in the repository whose top level is `top`, `configured` the manifest's
/// `[history] base`, with the hook `hook` where one is given.
pub(crate) fn squash_scattered(
    top: &Path,
    args: &SquashScatteredArgs,
    configured: Option<&str>,
    hook: Option<&dyn TreeFixer>,
) -> Result<ExitCode, String> {
    if let Selection::Named { commits, .. } = &args.selection {
        if commits.len() < 2 {
            return Err(
                "`squash-scattered` gathers at least two commits named, or takes `--fixups`; \
                 nothing was written"
                    .to_string(),
            );
        }
    }
    let base = range::base(args.base.as_deref(), configured)?;
    let file = match &args.selection {
        Selection::Named {
            message: GatherMessage::File(file),
            ..
        } => Some(
            std::fs::read(file)
                .map_err(|e| format!("cannot read the message file {}: {e}", file.display()))?,
        ),
        _ => None,
    };
    let range = range::range(top, base)?;
    let base_line = range::base_line(top, &range)?;
    let old = rewrite::commits(top, &range.merge_base, &range.head)?;
    let rewrite = match &args.selection {
        Selection::Fixups => fixups_rewrite(&range, &old),
        Selection::Named {
            commits,
            anchor,
            message,
        } => named_rewrite(top, &range, &old, commits, anchor, message, file)?,
    };
    replay::run(top, &range, &base_line, &rewrite, args.apply, hook)
}

/// The lines listing each fold, its target with its new subject and each fixup.
fn fold_lines(folds: &[Fold], old: &[(ObjectId, CommitObject)]) -> Vec<String> {
    let subject = |id: &ObjectId| {
        old.iter()
            .find(|(c, _)| c == id)
            .map(|(_, o)| rewrite::subject(o.message()))
            .unwrap_or_default()
    };
    let mut lines = Vec::new();
    for fold in folds {
        lines.push(format!("into {} {}", fold.target, subject(&fold.target)));
        for fixup in &fold.fixups {
            lines.push(format!("  fold {fixup} {}", subject(fixup)));
        }
        lines.push(format!("  new: {}", rewrite::subject(&fold.message)));
    }
    lines
}

/// The rewrite of `--fixups`.
fn fixups_rewrite(range: &Range, old: &[(ObjectId, CommitObject)]) -> Rewrite {
    let messages: Vec<(ObjectId, Vec<u8>)> = old
        .iter()
        .map(|(id, o)| (id.clone(), o.message().to_vec()))
        .collect();
    let (folds, refusals) = fixups(&messages);
    let count: usize = folds.iter().map(|f| f.fixups.len()).sum();
    let mut lines = vec![format!(
        "plan: fold {count} commit(s) into {} target(s)",
        folds.len()
    )];
    lines.extend(fold_lines(&folds, old));
    Rewrite {
        command: "squash-scattered",
        onto: range.merge_base.clone(),
        order: old.iter().map(|(id, _)| id.clone()).collect(),
        folds,
        keeps_head_tree: true,
        lines,
        refusals,
    }
}

/// The anchor of a gather, its commit resolved.
#[derive(Debug)]
enum Resolved {
    Oldest,
    Newest,
    Commit(ObjectId),
}

/// The rewrite of the commits named, gathered at the anchor: each revision resolved by git, then
/// the fold and its refusals chosen by [`gather`].
fn named_rewrite(
    top: &Path,
    range: &Range,
    old: &[(ObjectId, CommitObject)],
    revisions: &[String],
    anchor: &Anchor,
    message: &GatherMessage,
    file: Option<Vec<u8>>,
) -> Result<Rewrite, String> {
    let mut named: Vec<ObjectId> = Vec::with_capacity(revisions.len());
    for revision in revisions {
        let id = rewrite::resolve(top, revision)?;
        if named.contains(&id) {
            return Err(format!(
                "commit {id} is named twice, the second time as `{revision}`: name each commit once"
            ));
        }
        named.push(id);
    }
    let anchor = match anchor {
        Anchor::Oldest => Resolved::Oldest,
        Anchor::Newest => Resolved::Newest,
        Anchor::Commit(revision) => {
            let id = rewrite::resolve(top, revision)?;
            if !named.contains(&id) {
                return Err(format!(
                    "the anchor `{revision}`, commit {id}, is not one of the commits named; \
                     nothing was written"
                ));
            }
            Resolved::Commit(id)
        }
    };
    let messages: Vec<(ObjectId, Vec<u8>)> = old
        .iter()
        .map(|(id, o)| (id.clone(), o.message().to_vec()))
        .collect();
    let (folds, refusals) = gather(&messages, &named, &anchor, message, file);
    let mut lines = vec![format!("plan: gather {} commit(s) into one", named.len())];
    lines.extend(fold_lines(&folds, old));
    Ok(Rewrite {
        command: "squash-scattered",
        onto: range.merge_base.clone(),
        order: old.iter().map(|(id, _)| id.clone()).collect(),
        folds,
        keeps_head_tree: true,
        lines,
        refusals,
    })
}

/// The fold that gathers the commits `named` at `anchor`, over `commits`, the range's commits
/// oldest first with their messages, its message the one `message` asks, `file` the message
/// file's bytes where it names one; and each refusal of the plan: a commit named that is not in
/// the range, which leaves no fold, and an empty message.
fn gather(
    commits: &[(ObjectId, Vec<u8>)],
    named: &[ObjectId],
    anchor: &Resolved,
    message: &GatherMessage,
    file: Option<Vec<u8>>,
) -> (Vec<Fold>, Vec<String>) {
    let mut refusals: Vec<String> = named
        .iter()
        .filter(|c| !commits.iter().any(|(id, _)| id == *c))
        .map(|c| format!("commit {c} is not in the range"))
        .collect();
    if !refusals.is_empty() {
        return (Vec::new(), refusals);
    }
    // The commits named in range order, the order every choice below reads them in.
    let in_order: Vec<&(ObjectId, Vec<u8>)> = commits
        .iter()
        .filter(|(id, _)| named.contains(id))
        .collect();
    let target = match anchor {
        Resolved::Newest => in_order.last().expect("two named").0.clone(),
        Resolved::Commit(id) => id.clone(),
        Resolved::Oldest => in_order[0].0.clone(),
    };
    let text = match message {
        GatherMessage::Joined => joined(
            &in_order
                .iter()
                .map(|(_, m)| m.as_slice())
                .collect::<Vec<_>>(),
        ),
        GatherMessage::File(_) => file.expect("read before the range"),
        GatherMessage::KeepAnchor => in_order
            .iter()
            .find(|(id, _)| *id == target)
            .expect("among those named")
            .1
            .clone(),
    };
    if text.iter().all(u8::is_ascii_whitespace) {
        refusals.push("the gathered commit's message is empty".to_string());
    }
    let fold = Fold {
        fixups: in_order
            .iter()
            .map(|(id, _)| id.clone())
            .filter(|id| *id != target)
            .collect(),
        target,
        message: text,
    };
    (vec![fold], refusals)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(n: u8) -> ObjectId {
        ObjectId::from_hex(&format!("{n:02x}{}", "0".repeat(38))).expect("an id")
    }

    fn range(messages: &[&str]) -> Vec<(ObjectId, Vec<u8>)> {
        messages
            .iter()
            .enumerate()
            .map(|(i, m)| {
                (
                    id(u8::try_from(i).expect("small") + 0xa0),
                    m.as_bytes().to_vec(),
                )
            })
            .collect()
    }

    fn fold(target: usize, fixups: &[usize], message: &str) -> Fold {
        let n = |i: usize| id(u8::try_from(i).expect("small") + 0xa0);
        Fold {
            target: n(target),
            fixups: fixups.iter().map(|i| n(*i)).collect(),
            message: message.as_bytes().to_vec(),
        }
    }

    /// The claim (C7, the mapping table of `--fixups`, one case per row): `fixup!` keeps the
    /// target's message; `amend!` gives the body after its subject paragraph and every blank line
    /// after it, `#` lines kept; `squash!` appends its body after a blank line, `#` lines kept, and
    /// so does an `amend!` after a `squash!` of its target; nested prefixes go to the target as the
    /// outermost; a commit id of four digits or more, or its prefix, names its commit, after a
    /// subject whole; the subject is the first paragraph; a subject that is the beginning of
    /// another's goes to the first such commit; several matches go to the first; a fixup of a fixup
    /// goes to the first one's target; a target after the fixup, no target, nothing to fold and an
    /// emptied message are refused. Mutations checked, in `fixups`, each caught:
    /// `Kind::Amend if !squashed[target] =>` made `Kind::Amend if true =>`;
    /// `let target = into[found].unwrap_or(found);` made `let target = found;`;
    /// `&& wanted.len() >= 4` made `&& wanted.len() >= 1`; the title search made `.find(|_| false)`;
    /// the test of nothing to fold, and that of an emptied message, each made `if false {`.
    #[test]
    fn the_fixups_follow_git_s_autosquash_convention_row_by_row() {
        let r = range(&["T\n\nbody\n", "fixup! T\n"]);
        assert_eq!(fixups(&r), (vec![fold(0, &[1], "T\n\nbody\n")], vec![]));

        let r = range(&["T\n", "amend! T\n\nNew\n\n# kept\n"]);
        assert_eq!(fixups(&r), (vec![fold(0, &[1], "New\n\n# kept\n")], vec![]));

        let r = range(&["T\n", "squash! T\n\nmore\n# kept\n"]);
        assert_eq!(
            fixups(&r),
            (vec![fold(0, &[1], "T\n\nmore\n# kept\n")], vec![])
        );

        let r = range(&["T\n", "fixup! amend! squash! T\n\nNew\n"]);
        assert_eq!(fixups(&r), (vec![fold(0, &[1], "T\n")], vec![]));

        let hex = id(0xa0).as_str()[..7].to_string();
        let r = range(&["T\n", &format!("fixup! {hex}\n")]);
        assert_eq!(fixups(&r), (vec![fold(0, &[1], "T\n")], vec![]));

        let r = range(&["Add the parser\n", "fixup! Add the\n"]);
        assert_eq!(
            fixups(&r),
            (vec![fold(0, &[1], "Add the parser\n")], vec![])
        );

        let r = range(&["T\n", "T\n", "fixup! T\n"]);
        assert_eq!(fixups(&r), (vec![fold(0, &[2], "T\n")], vec![]));

        let r = range(&["fixup! T\n", "T\n"]);
        let (folds, refused) = fixups(&r);
        assert!(folds.is_empty());
        assert!(refused[0].contains("comes after it"), "{refused:?}");

        let r = range(&["T\n", "fixup! U\n"]);
        let (folds, refused) = fixups(&r);
        assert!(folds.is_empty());
        assert!(refused[0].contains("names no commit"), "{refused:?}");

        let r = range(&["T\n", "Other\n"]);
        let (folds, refused) = fixups(&r);
        assert!(folds.is_empty());
        assert!(refused[0].contains("nothing to fold"), "{refused:?}");

        let r = range(&["T\n", "fixup! T\n", "squash! T\n\nb\n"]);
        assert_eq!(fixups(&r), (vec![fold(0, &[1, 2], "T\n\nb\n")], vec![]));

        let r = range(&["T\n\nbody\n", "squash! T\n\nS\n", "amend! T\n\nA\n"]);
        assert_eq!(
            fixups(&r),
            (vec![fold(0, &[1, 2], "T\n\nbody\n\nS\n\nA\n")], vec![])
        );

        let r = range(&["T\n", "amend! T\n\n\nA\n"]);
        assert_eq!(fixups(&r), (vec![fold(0, &[1], "A\n")], vec![]));

        let r = range(&["X\ncontinued\n\nb\n", "X\n\nc\n", "fixup! X\n"]);
        assert_eq!(fixups(&r), (vec![fold(1, &[2], "X\n\nc\n")], vec![]));

        let fixup = id(0xa2).as_str()[..7].to_string();
        let r = range(&["T\n", "Other\n", "fixup! T\n", &format!("fixup! {fixup}\n")]);
        assert_eq!(fixups(&r), (vec![fold(0, &[2, 3], "T\n")], vec![]));

        let title = id(0xa0).as_str()[..7].to_string();
        let r = range(&["T\n", &format!("{title}\n"), &format!("fixup! {title}\n")]);
        assert_eq!(
            fixups(&r),
            (vec![fold(1, &[2], &format!("{title}\n"))], vec![])
        );

        let short = id(0xa0).as_str()[..3].to_string();
        let r = range(&["T\n", &format!("fixup! {short}\n")]);
        let (folds, refused) = fixups(&r);
        assert!(folds.is_empty());
        assert!(refused[0].contains("names no commit"), "{refused:?}");

        let r = range(&["T\n", "amend! T\n"]);
        let (_, refused) = fixups(&r);
        assert!(refused[0].contains("is empty"), "{refused:?}");
    }

    /// The claim (D7, `design@history@a-gather-sits-at-its-anchor`): a gather sits at the oldest
    /// commit named by default, at the newest or at the commit named where asked, its other commits
    /// in range order as its fixups; its message is theirs joined oldest first, the anchor's, or
    /// the file's bytes; a commit named outside the range leaves no fold, and an empty message is
    /// refused. Mutations checked, in `gather`, each caught: the `Resolved::Newest` arm made the
    /// oldest; the `Resolved::Commit` arm made the oldest; the `GatherMessage::File` arm made other
    /// bytes; the test of a commit outside the range, and that of an empty message, each made
    /// `if false {`.
    #[test]
    fn a_gather_takes_its_anchor_and_its_message_as_asked() {
        let r = range(&["A\n", "B\n", "C\n"]);
        let all = [id(0xa2), id(0xa0)];
        let (folds, refused) = gather(&r, &all, &Resolved::Oldest, &GatherMessage::Joined, None);
        assert_eq!((folds, refused), (vec![fold(0, &[2], "A\n\nC\n")], vec![]));

        let (folds, _) = gather(
            &r,
            &all,
            &Resolved::Newest,
            &GatherMessage::KeepAnchor,
            None,
        );
        assert_eq!(folds, vec![fold(2, &[0], "C\n")]);

        let three = [id(0xa0), id(0xa1), id(0xa2)];
        let anchor = Resolved::Commit(id(0xa1));
        let file = GatherMessage::File(PathBuf::from("m"));
        let (folds, _) = gather(&r, &three, &anchor, &file, Some(b"M\n".to_vec()));
        assert_eq!(folds, vec![fold(1, &[0, 2], "M\n")]);

        let outside = [id(0xa0), id(0xff)];
        let (folds, refused) = gather(
            &r,
            &outside,
            &Resolved::Oldest,
            &GatherMessage::Joined,
            None,
        );
        assert!(folds.is_empty());
        assert!(refused[0].contains("not in the range"), "{refused:?}");

        let (_, refused) = gather(&r, &all, &Resolved::Oldest, &file, Some(b"\n".to_vec()));
        assert!(refused[0].contains("message is empty"), "{refused:?}");
    }

    /// The claim (D7): the messages named are joined oldest first, one blank line between two,
    /// byte for byte, a line feed added only to one that ends with none. Mutation checked, in
    /// `joined`: `out.push(b'\n');` removed, which joins with no blank line; caught.
    #[test]
    fn the_gathered_message_joins_the_messages_oldest_first() {
        assert_eq!(
            joined(&[b"one\n\n# kept\n", b"two", b"three\n"]),
            b"one\n\n# kept\n\ntwo\n\nthree\n"
        );
    }
}
