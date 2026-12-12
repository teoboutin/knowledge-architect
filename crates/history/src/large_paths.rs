//! `list-large-paths`: the blobs a range adds at or above a size, each with every path a commit of
//! the range writes it at and the commits that do, each path alive or dead at HEAD. It writes
//! nothing: no object, no ref, no file.

use crate::output::outln;
use crate::range::{self, Range};
use knowledge_architect_git::{self as git, AddedBlob, ObjectId, ObjectKind, TreeEntry};
use std::collections::BTreeMap;
use std::io;
use std::path::Path;
use std::process::ExitCode;

/// The size `list-large-paths` reports at or above where no `--min-bytes` is given: 512 KiB,
/// tcfd's value.
pub const DEFAULT_MIN_BYTES: u64 = 512 * 1024;

// A size threshold alone: tcfd's line threshold, `--min-lines`, and its section of Git LFS
// pointers are not built, and wait in
// `issue@history@list-large-paths-lacks-lfs-pointers-and-a-manifest-default`. The session ranked
// the work each would add to the first commands above its use, which no goal ranks.
/// The arguments of `list-large-paths`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListLargePathsArgs {
    /// The base, `--base`, a revision, over the manifest's `[history] base`; `None` where the
    /// caller gave none.
    pub base: Option<String>,
    /// The size in bytes a blob is reported at or above, `--min-bytes`; [`DEFAULT_MIN_BYTES`] by
    /// default.
    pub min_bytes: u64,
}

/// A size as `--min-bytes` takes it: a count of bytes, or a count with a `K`, `M` or `G` suffix,
/// either case, for KiB, MiB or GiB, the binary units, so a threshold and a size printed in bytes
/// never disagree on a unit. A parser calls it while it parses the command line.
///
/// # Errors
///
/// A text that is not digits with at most one such suffix, and a size beyond `u64`, are refused,
/// with the text and the shape a size takes.
pub fn parse_size(text: &str) -> Result<u64, String> {
    let (digits, unit) = match text.char_indices().last() {
        Some((i, 'k' | 'K')) => (&text[..i], 1u64 << 10),
        Some((i, 'm' | 'M')) => (&text[..i], 1u64 << 20),
        Some((i, 'g' | 'G')) => (&text[..i], 1u64 << 30),
        _ => (text, 1),
    };
    let refused = || {
        format!("`{text}` is no size: write a number of bytes, or a number with a K, M or G suffix for KiB, MiB or GiB")
    };
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return Err(refused());
    }
    digits
        .parse::<u64>()
        .ok()
        .and_then(|n| n.checked_mul(unit))
        .ok_or_else(refused)
}

/// One path a large blob is added under, with the commits that write it there and whether HEAD's
/// tree holds a file at that path.
#[derive(Clone, Debug, PartialEq, Eq)]
struct ReportedPath {
    path: Vec<u8>,
    commits: Vec<ObjectId>,
    alive: bool,
}

/// One blob at or above the size, with each path it is added under.
#[derive(Clone, Debug, PartialEq, Eq)]
struct ReportedBlob {
    id: ObjectId,
    size: u64,
    paths: Vec<ReportedPath>,
}

/// Run `list-large-paths` in the repository whose top level is `top`, `configured` the manifest's
/// `[history] base`, or `None`: it prints the range, the size, and each blob at or above it, then
/// returns exit 0 where it found at least one, 1 where it found none.
pub(crate) fn list_large_paths(
    top: &Path,
    args: &ListLargePathsArgs,
    configured: Option<&str>,
) -> Result<ExitCode, String> {
    let base = range::base(args.base.as_deref(), configured)?;
    let range = range::range(top, base)?;
    let added = git::added_blobs(top, &range.merge_base, &range.head)
        .map_err(|e| format!("cannot read the blobs the range adds: {e}"))?;
    let head_tree = git::read_commit_object(top, &range.head)
        .map_err(|e| format!("cannot read HEAD's commit: {e}"))?
        .tree();
    let mut trees: BTreeMap<ObjectId, Vec<TreeEntry>> = BTreeMap::new();
    let mut read = |tree: &ObjectId| -> io::Result<Vec<TreeEntry>> {
        if let Some(entries) = trees.get(tree) {
            return Ok(entries.clone());
        }
        let entries = git::read_tree_entries(top, tree)?;
        trees.insert(tree.clone(), entries.clone());
        Ok(entries)
    };
    let mut reported = Vec::new();
    for blob in large(added, args.min_bytes) {
        let mut paths = Vec::new();
        for added in blob.paths {
            let alive = holds_file(&head_tree, &added.path, &mut read)
                .map_err(|e| format!("cannot read HEAD's tree: {e}"))?;
            paths.push(ReportedPath {
                path: added.path,
                commits: added.commits,
                alive,
            });
        }
        reported.push(ReportedBlob {
            id: blob.id,
            size: blob.size,
            paths,
        });
    }
    for line in report(&range, args.min_bytes, &reported) {
        outln!("{line}");
    }
    Ok(if reported.is_empty() {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    })
}

/// The blobs of `added` at or above `min_bytes`, in the order the range first writes them.
fn large(added: Vec<AddedBlob>, min_bytes: u64) -> Vec<AddedBlob> {
    added.into_iter().filter(|b| b.size >= min_bytes).collect()
}

/// Whether the tree `root` holds a file at `path`, `/` between its segments: an entry of a blob's
/// kind, a regular file, an executable or a symbolic link, whatever its content, reached through
/// one tree per segment before the last. A directory or a submodule at the path is no file, so the
/// path is dead. `read` gives a tree's own entries.
fn holds_file(
    root: &ObjectId,
    path: &[u8],
    read: &mut impl FnMut(&ObjectId) -> io::Result<Vec<TreeEntry>>,
) -> io::Result<bool> {
    let mut tree = root.clone();
    let mut segments = path.split(|b| *b == b'/').peekable();
    while let Some(segment) = segments.next() {
        let entries = read(&tree)?;
        let Some(entry) = entries.iter().find(|e| e.name == segment) else {
            return Ok(false);
        };
        match (segments.peek().is_some(), entry.kind) {
            (false, kind) => return Ok(kind == ObjectKind::Blob),
            (true, ObjectKind::Tree) => tree = entry.id.clone(),
            (true, _) => return Ok(false),
        }
    }
    Ok(false)
}

/// The lines `list-large-paths` prints: the range and its base, the size and the count of blobs at
/// or above it, then each blob, its id and its size, each path under it, `alive` or `dead` at HEAD,
/// and under each path the commits that write the blob there, oldest first.
///
/// A path is printed as git names it, from the repository's top level with `/` between segments,
/// decoded as UTF-8 where it holds no other bytes; its other bytes are replaced, so such a path is
/// named for a reader and not for a command.
fn report(range: &Range, min_bytes: u64, blobs: &[ReportedBlob]) -> Vec<String> {
    let mut lines = vec![
        format!(
            "range: {}..{}, base {}",
            range.merge_base, range.head, range.base
        ),
        format!("at or above {min_bytes} bytes: {} blob(s)", blobs.len()),
    ];
    for blob in blobs {
        lines.push(format!("blob {}, {} bytes", blob.id, blob.size));
        for path in &blob.paths {
            let state = if path.alive { "alive" } else { "dead" };
            lines.push(format!("  {state} {}", String::from_utf8_lossy(&path.path)));
            for commit in &path.commits {
                lines.push(format!("    {commit}"));
            }
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(n: u8) -> ObjectId {
        ObjectId::from_hex(&format!("{n:02x}").repeat(20)).expect("an id")
    }

    /// The claim: a size is bytes, or KiB, MiB or GiB with a suffix of either case, and anything
    /// else is refused, a sign and an overflow included. Mutations checked, in `parse_size`:
    /// `1u64 << 20` made `1u64 << 10` for `M`; `.and_then(|n| n.checked_mul(unit))` made
    /// `.map(|n| n.wrapping_mul(unit))`; `'m' | 'M'` made `'M'`; `'g' | 'G'` made `'G'`; and
    /// `if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {` made
    /// `if digits.is_empty() {`, which `u64`'s parse then lets a leading `+` through; each caught.
    #[test]
    fn a_size_is_bytes_or_a_binary_unit() {
        assert_eq!(parse_size("0"), Ok(0));
        assert_eq!(parse_size("512"), Ok(512));
        assert_eq!(parse_size("512K"), Ok(512 * 1024));
        assert_eq!(parse_size("512k"), Ok(512 * 1024));
        assert_eq!(parse_size("3M"), Ok(3 * 1024 * 1024));
        assert_eq!(parse_size("3m"), Ok(3 * 1024 * 1024));
        assert_eq!(parse_size("2G"), Ok(2 * 1024 * 1024 * 1024));
        assert_eq!(parse_size("2g"), Ok(2 * 1024 * 1024 * 1024));
        for refused in [
            "",
            "K",
            "1.5M",
            "-1",
            "+1",
            "+1K",
            "1KB",
            "1T",
            " 1",
            "18446744073709551615K",
        ] {
            assert!(parse_size(refused).is_err(), "{refused:?}");
        }
        assert_eq!(DEFAULT_MIN_BYTES, 524288);
    }

    /// The claim (C14, the size): a blob is kept at the size and above it, and left out below it.
    /// Mutation checked, in `large`: `b.size >= min_bytes` made `b.size > min_bytes`; caught.
    #[test]
    fn a_blob_at_the_size_is_reported_and_one_below_it_is_not() {
        let blob = |n, size| AddedBlob {
            id: id(n),
            size,
            paths: Vec::new(),
        };
        let kept = large(vec![blob(1, 99), blob(2, 100), blob(3, 101)], 100);
        assert_eq!(
            kept.iter().map(|b| b.size).collect::<Vec<_>>(),
            vec![100, 101]
        );
    }

    fn entry(name: &str, kind: ObjectKind, n: u8) -> TreeEntry {
        let mode = match kind {
            ObjectKind::Blob => "100644",
            ObjectKind::Tree => "40000",
            ObjectKind::Commit => "160000",
        };
        TreeEntry {
            mode: mode.to_string(),
            kind,
            id: id(n),
            name: name.as_bytes().to_vec(),
        }
    }

    /// The claim (C14, alive): a path is alive where the tree holds a file there, whatever its
    /// content, through every directory of the path, and dead where it holds nothing, a directory
    /// or a submodule there, or where a segment before the last is a file. Mutations checked, in
    /// `holds_file`: the arm `(false, kind) => return Ok(kind == ObjectKind::Blob)` made
    /// `(false, _) => return Ok(true)`; the arm `(true, _) => return Ok(false)` made
    /// `(true, _) => tree = entry.id.clone()`; each caught.
    #[test]
    fn a_path_is_alive_where_the_tree_holds_a_file_there() {
        let trees: BTreeMap<ObjectId, Vec<TreeEntry>> = [
            (
                id(1),
                vec![
                    entry("big", ObjectKind::Blob, 10),
                    entry("dir", ObjectKind::Tree, 2),
                    entry("sub", ObjectKind::Commit, 11),
                ],
            ),
            (
                id(2),
                vec![
                    entry("inner", ObjectKind::Blob, 12),
                    entry("deeper", ObjectKind::Tree, 3),
                ],
            ),
            (id(3), vec![entry("leaf", ObjectKind::Blob, 13)]),
        ]
        .into_iter()
        .collect();
        let mut read = |tree: &ObjectId| -> io::Result<Vec<TreeEntry>> {
            trees
                .get(tree)
                .cloned()
                .ok_or_else(|| io::Error::other("no such tree"))
        };
        let mut alive = |path: &str| holds_file(&id(1), path.as_bytes(), &mut read).expect("read");
        assert!(alive("big"));
        assert!(alive("dir/inner"));
        assert!(alive("dir/deeper/leaf"));
        assert!(!alive("gone"));
        assert!(!alive("dir"));
        assert!(!alive("dir/deeper"));
        assert!(!alive("sub"));
        assert!(!alive("big/below"));
        assert!(!alive("dir/gone"));
    }

    /// The claim: the report names the range and its base, the size and the count, then each blob
    /// with each path, alive or dead, and the commits under each path. Mutation checked, in
    /// `report`: `let state = if path.alive { "alive" } else { "dead" };` made
    /// `let state = "alive";`; caught.
    #[test]
    fn the_report_names_each_blob_s_paths_alive_or_dead_with_their_commits() {
        let range = Range {
            base: "origin/main".to_string(),
            base_ref: Some("refs/remotes/origin/main".to_string()),
            merge_base: id(1),
            head: id(2),
        };
        let blobs = vec![ReportedBlob {
            id: id(3),
            size: 600,
            paths: vec![
                ReportedPath {
                    path: b"big1".to_vec(),
                    commits: vec![id(4)],
                    alive: false,
                },
                ReportedPath {
                    path: b"dir/big2".to_vec(),
                    commits: vec![id(5), id(6)],
                    alive: true,
                },
            ],
        }];
        let lines = report(&range, 512, &blobs);
        assert_eq!(
            lines,
            vec![
                format!("range: {}..{}, base origin/main", id(1), id(2)),
                "at or above 512 bytes: 1 blob(s)".to_string(),
                format!("blob {}, 600 bytes", id(3)),
                "  dead big1".to_string(),
                format!("    {}", id(4)),
                "  alive dir/big2".to_string(),
                format!("    {}", id(5)),
                format!("    {}", id(6)),
            ]
        );
    }
}
