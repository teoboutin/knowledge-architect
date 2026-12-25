//! Which other files changed while a run went on, such as a `Cargo.lock` that the build rewrote. The
//! run names them and puts none back, since somebody else may have written them. See
//! `design@mutate@restore-by-comparison`.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io;
use std::path::{Path, PathBuf};

use knowledge_architect_git::{git, top_level};

/// The tracked files that Git saw as changed when the run began.
pub(crate) struct Before {
    top: PathBuf,
    /// Each with its content, since the command can change such a file again.
    changed: BTreeMap<PathBuf, u64>,
}

impl Before {
    pub(crate) fn look(root: &Path) -> io::Result<Self> {
        let top = top_level(root)?
            .ok_or_else(|| io::Error::other("no working tree"))?
            .canonicalize()?;
        let changed = changed_files(&top)?
            .into_iter()
            .map(|path| (path.clone(), content(&path)))
            .collect();
        Ok(Before { top, changed })
    }

    /// The files whose content is another one now, as absolute paths. A file that Git does not track is
    /// never among them.
    pub(crate) fn changed_since(&self) -> io::Result<BTreeSet<PathBuf>> {
        let mut files = changed_files(&self.top)?;
        files.retain(|path| !self.changed.contains_key(path));
        // Not only those that Git still lists, since a file can also have gone back to its committed
        // content.
        let again = self.changed.iter().filter(|(p, was)| content(p) != **was);
        files.extend(again.map(|(path, _)| path.clone()));
        Ok(files)
    }
}

fn changed_files(top: &Path) -> io::Result<BTreeSet<PathBuf>> {
    let out = git(top)
        .args([
            // A plain `git status` can write the index, per
            // `grounding@version-control@hidden-index-state`.
            "--no-optional-locks",
            "status",
            "--porcelain",
            "-z",
            "--untracked-files=no",
            "--ignore-submodules=untracked",
            // A rename would print a second path, which the reading below does not expect.
            "--no-renames",
        ])
        .output()?;
    // Each entry is two letters, a space and the path from the top.
    Ok(out
        .split(|byte| *byte == 0)
        .filter_map(|entry| entry.get(3..))
        .map(|path| top.join(&*String::from_utf8_lossy(path)))
        .collect())
}

/// Stands for the content of the file. A deleted file has a value of its own.
fn content(path: &Path) -> u64 {
    let mut hasher = DefaultHasher::new();
    fs::read(path).ok().hash(&mut hasher);
    hasher.finish()
}
