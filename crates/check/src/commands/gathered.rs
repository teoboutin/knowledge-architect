//! What a run fetches before any check runs, gathered once for every caller.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use crate::check::Inputs;
use crate::model::listing::Outside;
use crate::model::table::Anchors;
use crate::model::{foundation, Manifest, Model};

/// Everything a check needs that it may not fetch for itself, read from the working tree.
///
/// A check is a pure function over the model, so the files and the git answers it reads are
/// fetched here by the caller, per `design@check@model-then-checks`. `check` builds its
/// [`Inputs`] from this, a writer asks [`complete_working_tree`](super::complete_working_tree)
/// for one, and an extension's tests build theirs the same way, so no caller assembles
/// [`Inputs`] field by field.
pub struct Gathered {
    committed: HashMap<PathBuf, String>,
    configs: HashMap<PathBuf, String>,
    configs_not_text: HashSet<PathBuf>,
    generated_unreadable: HashSet<PathBuf>,
    shipped: Vec<(PathBuf, String)>,
    unlisted_shipped: Vec<(PathBuf, Outside)>,
    tree: foundation::Gathered,
}

impl Gathered {
    /// Read the working tree under the manifest's root: the committed generated files, every
    /// `register.toml`, the agent files this version ships, and what `model` gathers for phases 1
    /// to 3 and the resolver.
    ///
    /// # Errors
    ///
    /// Returns a could-not-run message: git or the filesystem refused a read the run cannot do without.
    /// A generated file or a `register.toml` that is absent is not an error: the checks that
    /// read them report the absence.
    pub fn over(manifest: &Manifest, model: &Model) -> Result<Gathered, String> {
        let tree = foundation::Gathered::over(manifest, model)?;
        Ok(Gathered::beside(tree, manifest, model))
    }

    /// What phase 4 alone reads, beside what `model` gathered. These reads cannot fail.
    pub(super) fn beside(
        tree: foundation::Gathered,
        manifest: &Manifest,
        model: &Model,
    ) -> Gathered {
        // The generated files are outside the walk — an extension's by a declared row, every
        // file-register index and the assembled changelog by construction — because a generated
        // file is not a source of citations. The set includes the extensions' files once `extension::configure` has
        // run over the manifest.
        let mut committed = HashMap::new();
        let mut generated_unreadable = HashSet::new();
        for rel in crate::model::generated::generated_paths(
            manifest,
            model.changelog_crates(),
            model.listing(),
        ) {
            // Git lists a file the working tree no longer holds until its deletion is staged, so
            // the listing cannot tell an absent file from one that would not read: the read
            // tells them apart, and an absent one is left out of both.
            match std::fs::read_to_string(manifest.root().join(&rel)) {
                Ok(text) => {
                    committed.insert(rel, text);
                }
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(_) => {
                    generated_unreadable.insert(rel);
                }
            }
        }
        // A register instance's options sit beside it and are not markdown, so the walk never
        // reads them.
        let anchors = Anchors::of(manifest, model.listing());
        let mut configs = HashMap::new();
        let mut configs_not_text = HashSet::new();
        for (_, _, home) in anchors.instances() {
            // A file that cannot be read at all is the tree's finding, in phase 2; one whose
            // bytes are not UTF-8 reads there as text, so it is kept here as such.
            if let Ok(bytes) = std::fs::read(manifest.root().join(&home.config)) {
                match String::from_utf8(bytes) {
                    Ok(text) => {
                        configs.insert(home.config.clone(), text);
                    }
                    Err(_) => {
                        configs_not_text.insert(home.config.clone());
                    }
                }
            }
        }
        let shipped = crate::agents::shipped(manifest);
        // A shipped file git does not list is read from the working tree, so the installed-file
        // check can tell which of them the install would write: not a directory in its place, nor
        // an ignored copy that already holds the shipped text.
        let unlisted_shipped = shipped
            .iter()
            .filter(|(rel, _)| !tree.installed().iter().any(|(p, _)| p == rel))
            .map(|(rel, _)| (rel.clone(), on_disk(&manifest.root().join(rel))))
            .collect();
        Gathered {
            committed,
            configs,
            configs_not_text,
            generated_unreadable,
            shipped,
            unlisted_shipped,
            tree,
        }
    }

    /// The inputs of one run, borrowed from what was gathered.
    pub fn inputs(&self) -> Inputs<'_> {
        let tree = self.tree.inputs();
        Inputs {
            installed: self.tree.installed(),
            shipped: &self.shipped,
            unlisted_shipped: &self.unlisted_shipped,
            worktrees_ignored: self.tree.worktrees_ignored(),
            local_document_ignored: self.tree.local_document_ignored(),
            local_document_committed: false,
            compare_entry: true,
            committed: &self.committed,
            configs: &self.configs,
            configs_not_text: &self.configs_not_text,
            generated_unreadable: &self.generated_unreadable,
            present: tree.present,
            directories: tree.directories,
            outside: tree.outside,
            ignored: tree.ignored,
            tracked_and_ignored: tree.tracked_and_ignored,
            refused: tree.refused,
            links: tree.links,
        }
    }
}

/// What the working tree holds at `path`, which git does not list: nothing, a directory, a
/// symbolic link, which is never read through, or a file's bytes.
fn on_disk(path: &std::path::Path) -> Outside {
    match std::fs::symlink_metadata(path) {
        Err(_) => Outside::Missing,
        Ok(m) if m.is_dir() => Outside::Directory,
        Ok(m) if m.file_type().is_symlink() => Outside::Unreadable("a symbolic link".to_string()),
        Ok(_) => match std::fs::read(path) {
            Ok(bytes) => Outside::from_bytes(&bytes),
            Err(e) => Outside::Unreadable(e.to_string()),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The claim: what the working tree holds at a shipped path git does not list is read without
    /// following a link, so a link to a directory is no directory, and its fix goes to `apply`,
    /// which refuses it. Mutations checked: `symlink_metadata` made `metadata` reads the link to a
    /// directory as a directory.
    #[test]
    fn a_link_at_a_shipped_path_is_no_directory() {
        let scratch =
            tempfile::TempDir::with_prefix("klarch-on-disk-").expect("a scratch directory");
        let root = scratch.path();
        std::fs::create_dir_all(root.join("target")).unwrap();
        std::fs::create_dir_all(root.join("directory")).unwrap();
        std::fs::write(root.join("text"), "text\n").unwrap();
        crate::links::link_dir(root.join("target"), root.join("link"));
        assert_eq!(on_disk(&root.join("absent")), Outside::Missing);
        assert_eq!(on_disk(&root.join("directory")), Outside::Directory);
        assert_eq!(on_disk(&root.join("text")), Outside::Text("text\n".into()));
        assert_eq!(
            on_disk(&root.join("link")),
            Outside::Unreadable("a symbolic link".into())
        );
    }
}
