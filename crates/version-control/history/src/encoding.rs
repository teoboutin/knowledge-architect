//! Can a new message be read under the `encoding` header of its commit? See
//! `design@history@messages-in-another-encoding`.
//!
//! A rewrite keeps that header, and git stores whatever bytes it is given. So every command that
//! writes a new message has to ask here first. A new one must too, since nothing else would notice.
//! [`file_refusal`] is for text from a file, which is taken as UTF-8. [`piece_refusal`] is for text
//! from another commit, which is in the encoding that commit declares.

use knowledge_architect_git::{CommitObject, ObjectId};

/// The spellings of UTF-8 in an `encoding` header, in any case.
const UTF8_NAMES: [&str; 2] = ["utf-8", "utf8"];

/// The encoding that a commit declares for its message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Encoding {
    /// The header says UTF-8, or there is none.
    Utf8,
    /// The name in the header, as it is spelled there.
    Other(Vec<u8>),
}

impl Encoding {
    /// What `object` declares.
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

    /// Whether both have the same name, in any case. `latin1` and `ISO-8859-1` count as different.
    fn is(&self, other: &Self) -> bool {
        match (self, other) {
            (Encoding::Utf8, Encoding::Utf8) => true,
            (Encoding::Other(a), Encoding::Other(b)) => a.eq_ignore_ascii_case(b),
            _ => false,
        }
    }

    /// The name as a refusal prints it.
    fn name(&self) -> String {
        match self {
            Encoding::Utf8 => "UTF-8".to_string(),
            Encoding::Other(name) => String::from_utf8_lossy(name).into_owned(),
        }
    }
}

/// Why `message`, read from a file, cannot become the message of `commit`, which declares
/// `encoding`. `None` if it can.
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
    // A refusal and not a warning. Nothing converts the bytes, so every reader would see a damaged
    // message.
    std::str::from_utf8(message).err().map(|error| {
        format!(
            "commit {commit}: its new message is not valid UTF-8 at byte {}, and the commit \
             would be read as UTF-8: write the message file in UTF-8",
            error.valid_up_to()
        )
    })
}

/// Why `piece`, taken from the message of `source`, cannot go into the new message of `target`.
/// `None` if it reads the same under both headers. Each commit comes with what it declares.
pub(crate) fn piece_refusal(
    (target, to): (&ObjectId, &Encoding),
    (source, from): (&ObjectId, &Encoding),
    piece: &[u8],
) -> Option<String> {
    // ISO-2022-JP and its like write other characters as ASCII bytes after an escape.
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

    /// Text beyond ASCII goes only between commits that declare the same encoding. A refusal names
    /// both commits and both encodings. The Japanese piece is all ASCII bytes, and still reads
    /// differently.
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
