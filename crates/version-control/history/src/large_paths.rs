//! `list-large-paths` lists the large blobs that a branch adds, with every path and commit that
//! did, and whether HEAD still has a file there. It writes nothing.

use crate::output::outln;
use crate::range::{self, Range};
use knowledge_architect_git::{self as git, AddedBlob, ObjectId, ObjectKind, TreeEntry};
use std::collections::BTreeMap;
use std::io;
use std::path::Path;
use std::process::ExitCode;

/// The size from which `list-large-paths` reports a blob if `--min-bytes` is not given, 512 KiB.
/// It is the value of the tool this command was ported from.
pub const DEFAULT_MIN_BYTES: u64 = 512 * 1024;

// A size from the manifest and the size of Git LFS objects are missing, per
// `issue@history@list-large-paths-lacks-lfs-pointers-and-a-manifest-default`.
/// The arguments of `list-large-paths`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListLargePathsArgs {
    /// The revision given as `--base`. It replaces the base that the project configures.
    pub base: Option<String>,
    /// The size in bytes from which a blob is reported.
    pub min_bytes: u64,
}

/// Read a size for `--min-bytes`, a number of bytes or a number with `K`, `M` or `G` in either
/// case. These are binary units, so `1K` is 1024 bytes.
///
/// # Errors
///
/// Any other text, or a size too large for `u64`. The message says how to write a size.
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

/// One path at which the range adds a large blob.
#[derive(Clone, Debug, PartialEq, Eq)]
struct ReportedPath {
    path: Vec<u8>,
    commits: Vec<ObjectId>,
    alive: bool,
}

/// One large blob, with each path it is added at.
#[derive(Clone, Debug, PartialEq, Eq)]
struct ReportedBlob {
    id: ObjectId,
    size: u64,
    paths: Vec<ReportedPath>,
}

/// Run `list-large-paths`. `configured` is the base from the manifest. The exit code is 1 where no
/// blob is large enough, since this command is a search.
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

/// The blobs of at least `min_bytes`, in the order they came.
fn large(added: Vec<AddedBlob>, min_bytes: u64) -> Vec<AddedBlob> {
    added.into_iter().filter(|b| b.size >= min_bytes).collect()
}

/// Whether the tree `root` holds a file at `path`, whatever is in it. So a path is alive even if
/// the large blob was since replaced there. A symbolic link is a file. A directory or a submodule
/// is not. `read` returns the entries of one tree, without those of its subtrees.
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

/// The lines that `list-large-paths` prints. In a path that is not UTF-8 the other bytes are
/// replaced, so such a path cannot be pasted into a command.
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

    /// `u64` would read `+1` as a number, so `+1` shows that the digits are checked. The last size
    /// is too large only once its unit is applied.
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

    /// A blob of exactly the size counts as large.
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

    /// A directory or a submodule that took the place of a file must not count as the file, and
    /// neither must a file where the path needs a directory.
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

    /// Each commit stands under the path it wrote, and each path says whether HEAD still has it.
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
