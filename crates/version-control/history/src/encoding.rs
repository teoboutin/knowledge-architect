//! Whether a message can be read under the `encoding` header of the commit it goes to, for the
//! commands that write a new message: `reword` and `squash-scattered`.
//!
//! A rewrite keeps the target's `encoding` header, so a new message is read under it whatever its
//! bytes. Two sources need two questions. A file states no encoding, so it is taken as UTF-8,
//! [`file_refusal`]. A piece of another commit's message is in the encoding that commit declares,
//! so the two declarations are compared, [`piece_refusal`].

use knowledge_architect_git::{CommitObject, ObjectId};

/// The names under which an `encoding` header says UTF-8, compared with ASCII case ignored.
const UTF8_NAMES: [&str; 2] = ["utf-8", "utf8"];

/// The encoding a commit declares for its message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Encoding {
    /// UTF-8, by its header or by having none.
    Utf8,
    /// Another, by the name its header gives.
    Other(Vec<u8>),
}

impl Encoding {
    /// The encoding `object` declares.
    pub(crate) fn of(object: &CommitObject) -> Self {
        match object.header("encoding") {
            Some(name)
                if !UTF8_NAMES
                    .iter()
                    .any(|n| name.eq_ignore_ascii_case(n.as_bytes())) =>
            {
                Encoding::Other(name)
            }
            _ => Encoding::Utf8,
        }
    }

    /// Whether both name one encoding, ASCII case ignored. Two names of one encoding, `latin1` and
    /// `ISO-8859-1`, are not known to be one.
    fn is(&self, other: &Self) -> bool {
        match (self, other) {
            (Encoding::Utf8, Encoding::Utf8) => true,
            (Encoding::Other(a), Encoding::Other(b)) => a.eq_ignore_ascii_case(b),
            _ => false,
        }
    }

    /// The name, for a reader.
    fn name(&self) -> String {
        match self {
            Encoding::Utf8 => "UTF-8".to_string(),
            Encoding::Other(name) => String::from_utf8_lossy(name).into_owned(),
        }
    }
}

/// The refusal of `message`, read from a file, as the new message of `commit`, which declares
/// `encoding`: a commit that declares another encoding than UTF-8, per
/// `design@history@reword-refuses-a-commit-whose-encoding-is-not-utf-8`, or bytes that are not
/// valid UTF-8; `None` where the commit can hold it.
pub(crate) fn file_refusal(
    commit: &ObjectId,
    encoding: &Encoding,
    message: &[u8],
) -> Option<String> {
    if let Encoding::Other(name) = encoding {
        return Some(format!(
            "commit {commit} carries the encoding header `{}`, which the replay keeps, so the \
             new message would be read under it: a rewrite writes no such commit",
            String::from_utf8_lossy(name)
        ));
    }
    // Refused, not warned about: git's own warning comes with a conversion of the bytes, which a
    // rewrite never makes, so a warning here would leave a message no reader decodes. See
    // `design@history@reword-refuses-a-message-that-is-not-utf-8`.
    std::str::from_utf8(message).err().map(|error| {
        format!(
            "commit {commit}: its new message is not valid UTF-8 at byte {}, and the commit \
             would be read as UTF-8: write the message file in UTF-8",
            error.valid_up_to()
        )
    })
}

/// The refusal of `piece`, bytes of the message of `source`, which declares `from`, as part of the
/// new message of `target`, which declares `to`; `None` where they read alike under both, per
/// `design@history@a-fold-writes-no-message-its-header-misreads`.
pub(crate) fn piece_refusal(
    (target, to): (&ObjectId, &Encoding),
    (source, from): (&ObjectId, &Encoding),
    piece: &[u8],
) -> Option<String> {
    // An escape is ASCII, and opens the other character sets of ISO-2022-JP and its like.
    let plain = piece.is_ascii() && !piece.contains(&0x1b);
    if plain || from.is(to) {
        return None;
    }
    Some(format!(
        "commit {target}: its new message would hold text of commit {source}, which is in {}, \
         and be read as {}",
        from.name(),
        to.name()
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The claim, `design@history@a-fold-writes-no-message-its-header-misreads`: text beyond ASCII
    /// passes between two commits that declare one encoding, whatever the case of its name, and is
    /// refused between two that declare different ones, in both directions, naming both commits
    /// and both encodings; plain ASCII passes between any two, and ASCII holding an escape, as
    /// ISO-2022-JP writes, does not. Mutations checked, each caught: `if plain || from.is(to) {`
    /// made `if from.is(to) {` and made `if plain {`; ` && !piece.contains(&0x1b)` removed.
    #[test]
    fn a_piece_passes_where_it_reads_alike_under_both_headers() {
        let id = |n: &str| ObjectId::from_hex(&n.repeat(40)).expect("an id");
        let (target, source) = (id("a"), id("b"));
        let other = |name: &str| Encoding::Other(name.as_bytes().to_vec());
        let refusal = |to: &Encoding, from: &Encoding, piece: &[u8]| {
            piece_refusal((&target, to), (&source, from), piece)
        };
        let latin = other("ISO-8859-1");
        for (to, from, piece) in [
            (&Encoding::Utf8, &Encoding::Utf8, "th\u{e9}".as_bytes()),
            (&latin, &other("iso-8859-1"), b"caf\xe9"),
            (&latin, &Encoding::Utf8, b"plain\n"),
            (&Encoding::Utf8, &latin, b"plain\n"),
        ] {
            assert_eq!(refusal(to, from, piece), None, "{to:?} {from:?}");
        }
        for (to, from, piece) in [
            (&latin, &Encoding::Utf8, "th\u{e9}".as_bytes()),
            (&Encoding::Utf8, &latin, b"caf\xe9"),
            (&latin, &other("latin1"), b"caf\xe9"),
            (&Encoding::Utf8, &other("ISO-2022-JP"), b"\x1b$B%F\x1b(B"),
        ] {
            let refused = refusal(to, from, piece).expect("refused");
            for part in [
                target.to_string(),
                source.to_string(),
                format!("is in {}", from.name()),
                format!("read as {}", to.name()),
            ] {
                assert!(refused.contains(&part), "{part}: {refused}");
            }
        }
    }
}
