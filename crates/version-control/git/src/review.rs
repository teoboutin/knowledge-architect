//! Commit evidence in git's own byte representation.
use crate::{git, invocation::nul_separated, objects::printed_id, ObjectId};
use std::{io, path::Path};

/// Every best common ancestor, including all alternatives in criss-cross history.
///
/// # Errors
///
/// Git failed or printed an invalid object name.
pub fn merge_bases(root: &Path, a: &ObjectId, b: &ObjectId) -> io::Result<Vec<ObjectId>> {
    let (code, out) = git(root)
        .args(["merge-base", "--all", a.as_str(), b.as_str()])
        .accept(1)
        .code_and_output()?;
    if code == 1 {
        return Ok(Vec::new());
    }
    out.split(|b| *b == b'\n')
        .filter(|l| !l.is_empty())
        .map(|l| printed_id(l, "git merge-base --all"))
        .collect()
}

/// Every leaf path in the tree, relative to the repository root. A gitlink
/// contributes its own name only. The linked repository is a separate tree.
///
/// # Errors
///
/// Git could not read the tree.
pub fn tracked_files(root: &Path, at: &ObjectId) -> io::Result<Vec<Vec<u8>>> {
    let bytes = git(root)
        .args([
            "ls-tree",
            "--full-tree",
            "--name-only",
            "-r",
            "-z",
            at.as_str(),
            "--",
        ])
        .output()?;
    Ok(nul_separated(&bytes)
        .into_iter()
        .map(<[u8]>::to_vec)
        .collect())
}

/// Complete patch between two commits including binary changes. A move
/// appears as removal and addition. External diff and text filters must
/// not substitute their own view of the bytes.
///
/// # Errors
///
/// Git could not read the difference.
pub fn binary_patch(root: &Path, from: &ObjectId, to: &ObjectId) -> io::Result<Vec<u8>> {
    git(root)
        .args([
            "diff",
            "--binary",
            "--full-index",
            "--no-color",
            "--no-relative",
            "--no-renames",
            "--no-ext-diff",
            "--no-textconv",
            "--ignore-submodules=none",
            "--submodule=short",
            "--src-prefix=a/",
            "--dst-prefix=b/",
            from.as_str(),
            to.as_str(),
            "--",
        ])
        .output()
}
