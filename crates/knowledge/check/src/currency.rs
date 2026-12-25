//! Compare generated texts, per `design@check@generated-text-compared-without-line-endings`.

use std::path::Path;

/// The text with LF line endings.
pub(crate) fn lf(text: &str) -> String {
    text.replace("\r\n", "\n")
}

/// Whether a file that holds `on_disk` counts as up to date when `expected` would be written. Line
/// endings do not count, since Git may convert them on checkout.
///
/// Use this wherever something asks whether a file is up to date. If one place compared bytes,
/// `check --fix` would rewrite a file that `check` accepts. Only a command asked to write,
/// `generate`, compares bytes.
pub(crate) fn current(on_disk: &str, expected: &str) -> bool {
    lf(on_disk) == lf(expected)
}

/// The same for a file on disk. One that is missing or is no text is out of date.
pub(crate) fn is_current(path: &Path, text: &str) -> bool {
    std::fs::read_to_string(path).is_ok_and(|on_disk| current(&on_disk, text))
}

#[cfg(test)]
mod tests {
    /// A copy that cannot be read has to count as out of date, or `generate --staged` would not
    /// mention it.
    #[test]
    fn a_working_copy_that_is_absent_or_no_text_is_not_current() {
        let scratch = tempfile::TempDir::with_prefix("klarch-current-").expect("a directory");
        for (name, bytes, current) in [
            ("same.md", Some(&b"a\nb\n"[..]), true),
            ("crlf.md", Some(&b"a\r\nb\r\n"[..]), true),
            ("other.md", Some(&b"a\nc\n"[..]), false),
            ("binary.md", Some(&b"\xff\xfe"[..]), false),
            ("absent.md", None, false),
        ] {
            let path = scratch.path().join(name);
            if let Some(bytes) = bytes {
                std::fs::write(&path, bytes).expect("a file");
            }
            assert_eq!(super::is_current(&path, "a\nb\n"), current, "{name}");
        }
    }
}
