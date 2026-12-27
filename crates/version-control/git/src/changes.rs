//! Which lines of the working tree differ from a commit.

use std::io;
use std::path::Path;

use crate::invocation::git;
use crate::objects::ObjectId;

/// A file with lines that differ from a commit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChangedFile {
    /// Its path from the directory that was asked, as Git's bytes. For a deleted file the old path, and
    /// for a renamed one the new.
    pub path: Vec<u8>,
    /// The path in the commit, for a file that git takes for renamed.
    pub renamed_from: Option<Vec<u8>>,
    /// Its changes, from top to bottom.
    pub hunks: Vec<Hunk>,
}

/// Neighbouring lines that were replaced, removed or added.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hunk {
    /// The first added line, counted from one. Without an added line it is the line before the removed
    /// ones, and 0 at the top of the file.
    pub first: u32,
    /// How many lines were added.
    pub added: u32,
    /// The text of the removed lines, each with its line end.
    pub removed: Vec<u8>,
}

/// The tracked files below `root` whose text differs between `commit` and the working tree, with the
/// lines that do. What is staged and what is not both count.
///
/// Untracked files, binary files, submodules and changes of the mode alone are left out.
///
/// # Errors
///
/// Git fails, with its reason, or its answer has another form than documented (`InvalidData`).
pub fn changed_lines(root: &Path, commit: &ObjectId) -> io::Result<Vec<ChangedFile>> {
    // `diff-index` is plumbing, which leaves most `diff.*` settings aside. The options fix the form
    // of what is read below, whatever the user configured. Without `-M`, all lines of a moved file
    // would count as new.
    let out = git(root)
        .args(["-c", "core.quotePath=false", "diff-index", "-p"])
        .args(["--unified=0", "--inter-hunk-context=0", "-M", "--relative"])
        .args(["--no-color", "--no-ext-diff", "--no-textconv"])
        .args(["--src-prefix=a/", "--dst-prefix=b/"])
        .args(["--ignore-submodules=all", commit.as_str(), "--"])
        // This variable wins over `--unified`.
        .env("GIT_DIFF_OPTS", "-u0")
        .output()?;
    parse(&out).ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            "`git diff-index -p` printed a patch in another form than documented",
        )
    })
}

fn parse(patch: &[u8]) -> Option<Vec<ChangedFile>> {
    let mut files: Vec<ChangedFile> = Vec::new();
    let mut old = None;
    let mut lines = patch.split_inclusive(|&b| b == b'\n');
    while let Some(line) = lines.next() {
        if let Some(name) = line.strip_prefix(b"--- ") {
            old = path(name, b"a/");
        } else if let Some(name) = line.strip_prefix(b"+++ ") {
            let new = path(name, b"b/");
            let old = old.take();
            files.push(ChangedFile {
                renamed_from: old.clone().filter(|o| new.as_ref().is_some_and(|n| n != o)),
                path: new.or(old)?,
                hunks: Vec::new(),
            });
        } else if let Some(ranges) = line.strip_prefix(b"@@ -") {
            let ranges = std::str::from_utf8(ranges.split(|&b| b == b'@').next()?).ok()?;
            let (before, after) = ranges.trim().split_once(" +")?;
            let (_, gone) = range(before)?;
            let (first, added) = range(after)?;
            // A removed line can itself begin with `-- `, so take as many lines as announced.
            let mut removed = Vec::new();
            for _ in 0..gone {
                removed.extend_from_slice(lines.next()?.strip_prefix(b"-")?);
            }
            files.last_mut()?.hunks.push(Hunk {
                first,
                added,
                removed,
            });
            let mut left = added;
            while left > 0 {
                match lines.next()?.first()? {
                    b'+' => left -= 1,
                    // `\ No newline at end of file`, after the removed lines.
                    b'\\' => {}
                    _ => return None,
                }
            }
        }
    }
    Some(files)
}

/// `12` or `12,3`, a line and a count.
fn range(text: &str) -> Option<(u32, u32)> {
    match text.split_once(',') {
        Some((line, count)) => Some((line.parse().ok()?, count.parse().ok()?)),
        None => Some((text.parse().ok()?, 1)),
    }
}

/// The path on a `---` or `+++` line. `None` for `/dev/null`, where the file does not exist.
fn path(name: &[u8], prefix: &[u8]) -> Option<Vec<u8>> {
    let name = name.strip_suffix(b"\n").unwrap_or(name);
    // Git ends a name that has a space with a tab.
    let name = name.strip_suffix(b"\t").unwrap_or(name);
    let name = match name.strip_prefix(b"\"").and_then(|n| n.strip_suffix(b"\"")) {
        Some(quoted) => unquoted(quoted)?,
        None => name.to_vec(),
    };
    name.strip_prefix(prefix).map(<[u8]>::to_vec)
}

/// The bytes of a name that git quoted, since it holds a quote, a backslash or a control character.
fn unquoted(name: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let mut bytes = name.iter().copied();
    while let Some(byte) = bytes.next() {
        if byte != b'\\' {
            out.push(byte);
            continue;
        }
        out.push(match bytes.next()? {
            b'a' => 7,
            b'b' => 8,
            b't' => b'\t',
            b'n' => b'\n',
            b'v' => 11,
            b'f' => 12,
            b'r' => b'\r',
            digit @ b'0'..=b'3' => {
                let rest = [bytes.next()?, bytes.next()?];
                rest.iter().try_fold(digit - b'0', |value, digit| {
                    let digit = digit.checked_sub(b'0').filter(|d| *d < 8)?;
                    Some(value * 8 + digit)
                })?
            }
            other => other,
        });
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::invocation::tests::{commit_all, isolated_repository, write};

    fn hunk(first: u32, added: u32, removed: &str) -> Hunk {
        Hunk {
            first,
            added,
            removed: removed.as_bytes().to_vec(),
        }
    }

    /// Whoever asks what a branch touches needs its commits, what is staged and what is not. The
    /// settings are some that would change the form of a patch.
    #[test]
    fn the_changed_lines_of_every_kind_of_change() {
        let scratch = isolated_repository("changed-lines");
        let repo = scratch.path();
        write(repo, "a.md", "one\n-- two\nthree\nfour\n");
        write(repo, "gone.md", "x\ny");
        write(repo, "sub/moved.md", "1\n2\n3\n4\n5\n6\n7\n8\n");
        write(repo, "same.md", "same\n");
        write(repo, "outside.bin", "\0a\n");
        let base = commit_all(repo, "base");
        write(repo, "a.md", "zero\none\n++ 2\nthree\n");
        commit_all(repo, "a commit");
        std::fs::remove_file(repo.join("gone.md")).expect("removed");
        std::fs::remove_file(repo.join("sub/moved.md")).expect("removed");
        write(repo, "sub/new \u{e9} name.md", "1\n2\n3\n4\n5\n6\n7\n");
        write(repo, "outside.bin", "\0b\n");
        git(repo).args(["add", "-A"]).output().expect("staged");
        write(repo, "same.md", "same\nunstaged");
        for (key, value) in [
            ("diff.noprefix", "true"),
            ("diff.context", "3"),
            ("diff.relative", "false"),
            ("color.ui", "always"),
            ("diff.renames", "false"),
        ] {
            git(repo)
                .args(["config", key, value])
                .output()
                .expect("configured");
        }
        let changed = changed_lines(repo, &base).expect("an answer");
        let renamed: Vec<_> = changed
            .iter()
            .filter_map(|f| f.renamed_from.as_deref())
            .collect();
        assert_eq!(renamed, [b"sub/moved.md"]);
        let mut changed: Vec<(String, Vec<Hunk>)> = changed
            .into_iter()
            .map(|f| (String::from_utf8(f.path).expect("UTF-8"), f.hunks))
            .collect();
        changed.sort_by(|a, b| a.0.cmp(&b.0));
        assert_eq!(
            changed,
            [
                (
                    "a.md".to_string(),
                    vec![hunk(1, 1, ""), hunk(3, 1, "-- two\n"), hunk(4, 0, "four\n")]
                ),
                ("gone.md".to_string(), vec![hunk(0, 0, "x\ny\n")]),
                ("same.md".to_string(), vec![hunk(2, 1, "")]),
                (
                    "sub/new \u{e9} name.md".to_string(),
                    vec![hunk(7, 0, "8\n")]
                ),
            ]
        );
        let below = changed_lines(&repo.join("sub"), &base).expect("an answer");
        assert_eq!(below.len(), 1);
        assert_eq!(below[0].path, "new \u{e9} name.md".as_bytes());
    }

    #[test]
    fn a_quoted_name_is_read_back() {
        assert_eq!(
            path(b"\"b/a\\\"b\\\\c\\t\\303\\251\"\n", b"b/").expect("a name"),
            "a\"b\\c\t\u{e9}".as_bytes()
        );
        assert_eq!(path(b"/dev/null\n", b"b/"), None);
    }
}
