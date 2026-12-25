//! Make symbolic links in tests, on Windows too.
//!
//! Windows makes a link either to a file or to a directory, so the caller says which. When you edit
//! this module, edit its copies in the other packages too, per
//! `design@knowledge-architect@platform-skips`.

use std::path::{Path, PathBuf};

/// Make `link` a symbolic link to `target`, which is a file or does not exist. A relative target is
/// written with the separator of the system, since Windows does not follow one written with `/`.
///
/// # Panics
///
/// If the machine refuses the link.
#[track_caller]
pub(crate) fn link_file(target: impl AsRef<Path>, link: impl AsRef<Path>) {
    let target: PathBuf = target.as_ref().components().collect();
    #[cfg(unix)]
    let made = std::os::unix::fs::symlink(target, link);
    #[cfg(windows)]
    let made = std::os::windows::fs::symlink_file(target, link);
    made.expect("a symbolic link");
}

/// Make `link` a symbolic link to `target`, which is a directory or does not exist. A relative
/// target is written with the separator of the system, since Windows does not follow one written
/// with `/`.
///
/// # Panics
///
/// If the machine refuses the link.
#[track_caller]
pub(crate) fn link_dir(target: impl AsRef<Path>, link: impl AsRef<Path>) {
    let target: PathBuf = target.as_ref().components().collect();
    #[cfg(unix)]
    let made = std::os::unix::fs::symlink(target, link);
    #[cfg(windows)]
    let made = std::os::windows::fs::symlink_dir(target, link);
    made.expect("a symbolic link");
}
