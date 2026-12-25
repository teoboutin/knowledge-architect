//! Gathers from the working tree what the checks read.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use crate::check::Inputs;
use crate::model::table::Anchors;
use crate::model::{foundation, Manifest, Model};

/// What the checks need besides the model, read from the working tree.
///
/// A check opens no file and starts no process, per `design@check@model-then-checks`. `Assembly` in
/// `commands::history::tree` gathers the same for a tree stored in Git, so a new input has to be
/// read in both places.
pub struct Gathered {
    committed: HashMap<PathBuf, String>,
    configs: HashMap<PathBuf, String>,
    configs_not_text: HashSet<PathBuf>,
    generated_unreadable: HashSet<PathBuf>,
    tree: foundation::Gathered,
}

impl Gathered {
    /// Reads the working tree under the manifest's root.
    ///
    /// # Errors
    ///
    /// Git or the file system refused a read that the run cannot do without. A generated file or a
    /// `register.toml` that is absent or unreadable is no error, since the checks judge it.
    pub fn over(manifest: &Manifest, model: &Model) -> Result<Gathered, String> {
        let tree = foundation::Gathered::over(manifest, model)?;
        Ok(Gathered::beside(tree, manifest, model))
    }

    /// Adds what phase 4 alone reads to what the model gathered. These reads cannot fail.
    pub(super) fn beside(
        tree: foundation::Gathered,
        manifest: &Manifest,
        model: &Model,
    ) -> Gathered {
        // The walk leaves generated files out, since they are no source of citations. Those of an
        // extension are missing here unless `extension::configure` has run over the manifest.
        let mut committed = HashMap::new();
        let mut generated_unreadable = HashSet::new();
        for rel in crate::model::generated::generated_paths(
            manifest,
            model.changelog_crates(),
            model.listing(),
        ) {
            // Git goes on listing a deleted file until the deletion is staged, so only the read can
            // tell an absent file from an unreadable one.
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
        // The walk skips `register.toml`, which is not Markdown.
        let anchors = Anchors::of(manifest, model.listing());
        let mut configs = HashMap::new();
        let mut configs_not_text = HashSet::new();
        for (_, _, home) in anchors.instances() {
            // Phase 2 reports a file that cannot be read at all. It accepts bytes that are not
            // UTF-8, so we record those here.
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
        Gathered {
            committed,
            configs,
            configs_not_text,
            generated_unreadable,
            tree,
        }
    }

    /// The inputs of one run, borrowed from what was gathered.
    pub fn inputs(&self) -> Inputs<'_> {
        let tree = self.tree.inputs();
        Inputs {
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
