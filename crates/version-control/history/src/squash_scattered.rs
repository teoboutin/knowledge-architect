//! `squash-scattered` gathers named commits into one or, with `--fixups`, folds each `fixup!`,
//! `amend!` and `squash!` commit into its target as git's autosquash does. See
//! `design@history@a-gather-sits-at-its-anchor`.
//!
//! [`fixups`] and [`gather`] choose the folds and run no git. [`crate::replay`] does the rest.

use crate::encoding::{self, Encoding};
use crate::mentions;
use crate::output::outln;
use crate::range::{self, Range};
use crate::replay::{self, Rewrite, TreeFixer};
use crate::rewrite;
use knowledge_architect_git::{CommitObject, Fold, ObjectId};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// Which of the named commits keeps its place, its author and its dates.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Anchor {
    /// The oldest of them.
    Oldest,
    /// The newest of them.
    Newest,
    /// The one this revision names. It has to be among them.
    Commit(String),
}

/// Where the message of the gathered commit comes from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GatherMessage {
    /// All their messages, oldest first, with a blank line between two.
    Joined,
    /// This file, byte for byte. A relative path starts at the working directory of the process.
    File(PathBuf),
    /// The commit chosen as [`Anchor`].
    KeepAnchor,
}

/// Which commits `squash-scattered` folds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Selection {
    /// These become one commit.
    Named {
        /// The commits, as revisions, at least two.
        commits: Vec<String>,
        /// Which of them keeps its place.
        anchor: Anchor,
        /// Where the new message comes from.
        message: GatherMessage,
    },
    /// Each `fixup!`, `amend!` and `squash!` commit goes into its target.
    Fixups,
}

/// The arguments of `squash-scattered`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SquashScatteredArgs {
    /// Which commits to fold.
    pub selection: Selection,
    /// The revision given as `--base`. It replaces the base that the project configures.
    pub base: Option<String>,
    /// Write the result. Without it the command only prints its plan.
    pub apply: bool,
}

/// The prefixes that git's autosquash knows. [`prefixed`] lists their texts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Fixup,
    Amend,
    Squash,
}

/// The first prefix of `subject`, and what is left without any prefix. `None` if there is none.
/// Several prefixes in a row count as the first.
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

/// The lines of the first paragraph of `message`, without white space at their ends, and the rest.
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

/// The subject by which a fixup names its target. Git joins the lines of the first paragraph with
/// spaces, as `%s` does, while the plan prints the first line alone, by [`rewrite::subject`].
fn subject(message: &[u8]) -> Vec<u8> {
    paragraph(message).0.join(&b' ')
}

/// What an `amend!` or `squash!` commit gives its target, the message after the first paragraph and
/// the blank lines below it.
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

/// `message`, with a line feed at its end if it had none.
fn ended(message: &[u8]) -> Vec<u8> {
    let mut out = message.to_vec();
    if !out.ends_with(b"\n") {
        out.push(b'\n');
    }
    out
}

/// A commit of the range, as far as the folds depend on it.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Source {
    id: ObjectId,
    message: Vec<u8>,
    /// Its header keeps this through a rewrite, so the new message must fit it.
    encoding: Encoding,
}

fn sources(old: &[(ObjectId, CommitObject)]) -> Vec<Source> {
    old.iter()
        .map(|(id, object)| Source {
            id: id.clone(),
            message: object.message().to_vec(),
            encoding: Encoding::of(object),
        })
        .collect()
}

/// Why `piece` of the message of `source` cannot go into the new message of `target`.
fn piece_refusal(target: &Source, source: &Source, piece: &[u8]) -> Option<String> {
    encoding::piece_refusal(
        (&target.id, &target.encoding),
        (&source.id, &source.encoding),
        piece,
    )
}

/// The folds for `--fixups` over `commits`, the range from oldest to newest, and every refusal.
///
/// This follows git's autosquash except where the list says so. `path@history@tests/autosquash.rs`
/// runs the two side by side. Add a case there when you change a rule.
///
/// - A target is searched among the earlier commits only, first by its whole subject, then by its
///   id or four or more of the first digits, then by the beginning of its subject. The oldest match
///   wins.
/// - A fixup of a fixup goes into the target of the first one.
/// - An `amend!` replaces the message. After a `squash!` into the same target it is added instead.
/// - The body of a `squash!` keeps its lines that begin with `#`, which git would remove.
/// - A fixup without an earlier target is refused, where git would leave it as it is.
///
/// A range without any fixup gives neither a fold nor a refusal.
fn fixups(commits: &[Source]) -> (Vec<Fold>, Vec<String>) {
    let mut folds: Vec<Fold> = Vec::new();
    let mut refusals = Vec::new();
    let subjects: Vec<Vec<u8>> = commits.iter().map(|c| subject(&c.message)).collect();
    // For each commit, the target it goes into.
    let mut into: Vec<Option<usize>> = vec![None; commits.len()];
    // For each target, whether a `squash!` went into it.
    let mut squashed: Vec<bool> = vec![false; commits.len()];
    // For each target, the commits whose text its new message holds. Their encoding has to fit.
    let mut given: Vec<Vec<usize>> = vec![Vec::new(); commits.len()];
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
                    && commits[*i].id.as_str().as_bytes().starts_with(wanted)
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
    for (at, Source { id, message, .. }) in commits.iter().enumerate() {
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
                    commits[later].id
                )),
                None => refusals.push(format!(
                    "commit {id}: its subject names no commit of the range, so it has no target"
                )),
            }
            continue;
        };
        let target = into[found].unwrap_or(found);
        into[at] = Some(target);
        let fold = match folds.iter_mut().find(|f| f.target == commits[target].id) {
            Some(fold) => fold,
            None => {
                folds.push(Fold {
                    target: commits[target].id.clone(),
                    fixups: Vec::new(),
                    message: commits[target].message.clone(),
                });
                folds.last_mut().expect("pushed")
            }
        };
        fold.fixups.push(id.clone());
        // Git adds no blank line for an empty body either.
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
            Kind::Amend if !squashed[target] => {
                fold.message = body(message).to_vec();
                given[target] = vec![at];
            }
            Kind::Amend => {
                fold.message = appended(&fold.message, body(message));
                given[target].push(at);
            }
            Kind::Squash => {
                fold.message = appended(&fold.message, body(message));
                given[target].push(at);
                squashed[target] = true;
            }
        }
    }
    for fold in &folds {
        if fold.message.iter().all(u8::is_ascii_whitespace) {
            refusals.push(format!(
                "commit {}: its new message, from an `amend!` commit, is empty",
                fold.target
            ));
        }
    }
    for (target, given) in commits.iter().zip(&given) {
        refusals.extend(given.iter().filter_map(|at| {
            let source = &commits[*at];
            piece_refusal(target, source, body(&source.message))
        }));
    }
    (folds, refusals)
}

/// The text for [`GatherMessage::Joined`] of the messages `named`, oldest first.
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

/// Run `squash-scattered`. `configured` is the base from the manifest.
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
        // A new message source that names a file has to be read here too.
        _ => None,
    };
    let range = range::range(top, base)?;
    let base_line = range::base_line(top, &range)?;
    let old = rewrite::commits(top, &range.merge_base, &range.head)?;
    let mut rewrite = match &args.selection {
        Selection::Fixups => fixups_rewrite(&range, &old),
        Selection::Named {
            commits,
            anchor,
            message,
        } => named_rewrite(top, &range, &old, commits, anchor, message, file)?,
    };
    // Only `--fixups` can find nothing to fold. `--apply` would change nothing either, so a dirty
    // tree does not matter, per `design@cli@exit-code-ladder`.
    if rewrite.folds.is_empty() && rewrite.refusals.is_empty() {
        outln!("{base_line}");
        outln!("range: {}..{}", range.merge_base, range.head);
        outln!("nothing to fold: the range holds no `fixup!`, `amend!` or `squash!` commit");
        return Ok(ExitCode::SUCCESS);
    }
    let quoted = still_quoted(top, &range.head, &rewrite.folds, &old)?;
    rewrite.lines.extend(quoted);
    replay::run(top, &range, &base_line, &rewrite, args.apply, hook)
}

/// The lines of [`mentions::lines`] for `folds`. The subject of a folded commit is lost too, unless
/// the new message contains it.
fn still_quoted(
    top: &Path,
    head: &ObjectId,
    folds: &[Fold],
    old: &[(ObjectId, CommitObject)],
) -> Result<Vec<String>, String> {
    let mut replaced = Vec::new();
    let mut kept = Vec::new();
    for (id, object) in old {
        let fold = folds
            .iter()
            .find(|f| f.target == *id || f.fixups.contains(id));
        if let Some(fold) = fold {
            replaced.push((object.message(), fold.message.as_slice()));
        }
        match fold {
            Some(fold) if fold.target == *id => kept.push((id, fold.message.as_slice())),
            Some(_) => {}
            None => kept.push((id, object.message())),
        }
    }
    mentions::lines(top, head, &replaced, &kept)
}

/// The name and the email of the author of `object`, without the date.
fn author(object: &CommitObject) -> String {
    let line = object.header("author").unwrap_or_default();
    let end = line
        .iter()
        .rposition(|b| *b == b'>')
        .map_or(line.len(), |at| at + 1);
    String::from_utf8_lossy(&line[..end]).into_owned()
}

/// The lines of the plan for `folds`, with the first line of each new message and each author whom
/// the new commit no longer names.
fn fold_lines(folds: &[Fold], old: &[(ObjectId, CommitObject)]) -> Vec<String> {
    // Each commit of a fold is one of the range, by `fixups` and `gather`.
    let object = |id: &ObjectId| {
        let found = old.iter().find(|(c, _)| c == id);
        &found.expect("a commit of the range").1
    };
    let subject = |id: &ObjectId| rewrite::subject(object(id).message());
    let mut lines = Vec::new();
    for fold in folds {
        lines.push(format!("into {} {}", fold.target, subject(&fold.target)));
        for fixup in &fold.fixups {
            lines.push(format!("  fold {fixup} {}", subject(fixup)));
        }
        lines.push(format!("  new: {}", rewrite::subject(&fold.message)));
        let kept = author(object(&fold.target));
        let dropped: BTreeSet<String> = fold.fixups.iter().map(|id| author(object(id))).collect();
        for name in dropped.iter().filter(|name| **name != kept) {
            lines.push(format!(
                "  author dropped: {name}, as {kept} stays the author"
            ));
        }
    }
    lines
}

/// The rewrite of `--fixups`.
fn fixups_rewrite(range: &Range, old: &[(ObjectId, CommitObject)]) -> Rewrite {
    let (folds, refusals) = fixups(&sources(old));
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

/// An [`Anchor`] whose revision git has resolved.
#[derive(Debug)]
enum Resolved {
    Oldest,
    Newest,
    Commit(ObjectId),
}

/// The rewrite for commits named on the command line. [`gather`] makes the fold.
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
    let (folds, refusals) = gather(&sources(old), &named, &anchor, message, file);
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

/// The fold that gathers the commits `named` at `anchor`, and every refusal. `commits` is the range
/// from oldest to newest. `file` holds the bytes of the message file, and must be there for
/// [`GatherMessage::File`]. With a commit outside the range there is no fold.
fn gather(
    commits: &[Source],
    named: &[ObjectId],
    anchor: &Resolved,
    message: &GatherMessage,
    file: Option<Vec<u8>>,
) -> (Vec<Fold>, Vec<String>) {
    let mut refusals: Vec<String> = named
        .iter()
        .filter(|c| !commits.iter().any(|s| s.id == **c))
        .map(|c| format!("commit {c} is not in the range"))
        .collect();
    if !refusals.is_empty() {
        return (Vec::new(), refusals);
    }
    // Everything below relies on the order of the range, not on the order of the arguments.
    let in_order: Vec<&Source> = commits.iter().filter(|c| named.contains(&c.id)).collect();
    let target = match anchor {
        Resolved::Newest => in_order.last().expect("two named"),
        Resolved::Commit(id) => in_order
            .iter()
            .find(|c| c.id == *id)
            .expect("among those named"),
        Resolved::Oldest => in_order[0],
    };
    let text = match message {
        GatherMessage::Joined => joined(
            &in_order
                .iter()
                .map(|c| c.message.as_slice())
                .collect::<Vec<_>>(),
        ),
        GatherMessage::File(_) => file.expect("read before the range"),
        GatherMessage::KeepAnchor => target.message.clone(),
    };
    if text.iter().all(u8::is_ascii_whitespace) {
        refusals.push("the gathered commit's message is empty".to_string());
    }
    match message {
        GatherMessage::Joined => refusals.extend(
            in_order
                .iter()
                .filter_map(|source| piece_refusal(target, source, &source.message)),
        ),
        GatherMessage::File(_) => {
            refusals.extend(encoding::file_refusal(&target.id, &target.encoding, &text))
        }
        GatherMessage::KeepAnchor => {}
    }
    let fold = Fold {
        fixups: in_order
            .iter()
            .map(|c| c.id.clone())
            .filter(|id| *id != target.id)
            .collect(),
        target: target.id.clone(),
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

    fn range(messages: &[&str]) -> Vec<Source> {
        messages
            .iter()
            .enumerate()
            .map(|(i, m)| Source {
                id: id(u8::try_from(i).expect("small") + 0xa0),
                message: m.as_bytes().to_vec(),
                encoding: Encoding::Utf8,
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

    /// One case for each rule of [`fixups`]. `path@history@tests/autosquash.rs` shows that git does
    /// the same.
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
        assert_eq!(fixups(&r), (vec![], vec![]));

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

    /// The commits are named newest first, and still join and fold in the order of the range.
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

    /// `range`, with the commit at `at` in ISO-8859-1.
    fn latin(messages: &[&str], at: usize) -> Vec<Source> {
        let mut r = range(messages);
        r[at].encoding = Encoding::Other(b"ISO-8859-1".to_vec());
        r
    }

    /// Only text that ends up in the new message can be misread. So a `fixup!`, the subject of a
    /// `squash!` and a body that a later `amend!` replaces may be in any encoding.
    #[test]
    fn a_fixup_gives_its_target_no_text_of_another_encoding() {
        // This goes into the target of the fixup it names, not into the fixup.
        let nested = format!("squash! {}\n\nth\u{e9}\n", &id(0xa1).as_str()[..7]);
        // Next to the messages stand the commit in ISO-8859-1 and the one whose text is refused.
        for (messages, at, refused) in [
            (&["T\n", "squash! T\n\nth\u{e9}\n"][..], 0, Some(1)),
            (&["T\n", "amend! T\n\nth\u{e9}\n"], 0, Some(1)),
            (
                &["T\n", "squash! T\n\ns\n", "amend! T\n\nth\u{e9}\n"],
                0,
                Some(2),
            ),
            (&["Z\n", "T\n", "squash! T\n\nth\u{e9}\n"], 1, Some(2)),
            (&["Z\n", "T\n", "squash! T\n\nth\u{e9}\n"], 0, None),
            (&["T\n", "fixup! T\n", &nested], 0, Some(2)),
            (&["T\n", "fixup! T\n", &nested], 1, None),
            (&["T\n", "fixup! T\n\nth\u{e9}\n"], 0, None),
            (&["T \u{e9}\n", "squash! T \u{e9}\n\nplain\n"], 0, None),
            (
                &["T\n", "amend! T\n\nth\u{e9}\n", "amend! T\n\nplain\n"],
                0,
                None,
            ),
        ] {
            let commits = latin(messages, at);
            let (_, refusals) = fixups(&commits);
            match refused {
                None => assert_eq!(refusals, Vec::<String>::new(), "{messages:?} {at}"),
                Some(source) => {
                    assert_eq!(refusals.len(), 1, "{messages:?} {at}: {refusals:?}");
                    let source = format!("text of commit {}", commits[source].id);
                    assert!(refusals[0].contains(&source), "{refusals:?}");
                }
            }
        }
    }

    /// The encoding that counts is that of the anchor, whichever commit that is. The
    /// anchor's own message always fits.
    #[test]
    fn a_gather_writes_no_message_its_anchor_s_header_misreads() {
        let r = latin(&["caf\u{e9}\n", "th\u{e9}\n"], 0);
        let all = [id(0xa0), id(0xa1)];
        let file = GatherMessage::File(PathBuf::from("m"));
        let run = |anchor: &Resolved, message: &GatherMessage, bytes: Option<&[u8]>| {
            gather(&r, &all, anchor, message, bytes.map(<[u8]>::to_vec)).1
        };
        let refused = |refusals: Vec<String>, wanted: &str| {
            assert_eq!(refusals.len(), 1, "{refusals:?}");
            assert!(refusals[0].contains(wanted), "{wanted}: {refusals:?}");
        };
        for (anchor, source) in [(Resolved::Oldest, 0xa1), (Resolved::Newest, 0xa0)] {
            refused(
                run(&anchor, &GatherMessage::Joined, None),
                &format!("text of commit {}", id(source)),
            );
            assert!(run(&anchor, &GatherMessage::KeepAnchor, None).is_empty());
        }
        refused(
            run(&Resolved::Oldest, &file, Some(b"plain\n")),
            "carries the encoding header `ISO-8859-1`",
        );
        refused(
            run(&Resolved::Newest, &file, Some(b"caf\xe9\n")),
            "not valid UTF-8 at byte 3",
        );
        assert!(run(&Resolved::Newest, &file, Some("caf\u{e9}\n".as_bytes())).is_empty());
    }

    /// The person who gathers has to learn which name the branch loses. The date is no part of a
    /// name, and an author who made several of the commits is named once.
    #[test]
    fn a_fold_names_each_author_it_drops() {
        let commit = |n: u8, author: &str| {
            let raw = format!(
                "tree {}\nauthor {author} {n} +0000\ncommitter C <c@x> 1 +0000\n\nS\n",
                id(0)
            );
            (
                id(n),
                CommitObject::parse(raw.into_bytes()).expect("a commit"),
            )
        };
        let old = [
            commit(0xa0, "A <a@x>"),
            commit(0xa1, "B <b@x>"),
            commit(0xa2, "B <b@x>"),
            commit(0xa3, "A <a@x>"),
        ];
        let dropped = |fixups: &[usize]| -> Vec<String> {
            let mut lines = fold_lines(&[fold(0, fixups, "S\n")], &old);
            lines.retain(|line| line.contains("author"));
            lines
        };
        assert_eq!(
            dropped(&[1, 2, 3]),
            ["  author dropped: B <b@x>, as A <a@x> stays the author"]
        );
        assert!(dropped(&[3]).is_empty());
    }

    /// A message without a line feed at its end must not run into the next one.
    #[test]
    fn the_gathered_message_joins_the_messages_oldest_first() {
        assert_eq!(
            joined(&[b"one\n\n# kept\n", b"two", b"three\n"]),
            b"one\n\n# kept\n\ntwo\n\nthree\n"
        );
    }
}
