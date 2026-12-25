//! How a rewrite of `history` writes the generated files of each new commit again, per
//! `design@check@check-publishes-the-generated-files-of-a-commit`.
//!
//! The history crate names paths from the top of the repository, and `check` names them from the
//! directory of the manifest. This adapter translates between the two.

use std::cell::RefCell;
use std::path::Path;

use knowledge_architect_git::{self as git, ObjectId, TreeChange};
use knowledge_architect_history::{FixError, Regenerated, TreeFixer};

use crate::check::commands::{self, NotGenerated};
use crate::extension::Extension;

/// The generated files of the project whose manifest lies at `project`. `prefix` is the path of
/// that directory from the top of the repository, empty there and otherwise ending in `/`.
pub(super) struct GeneratedFiles<'a> {
    project: &'a Path,
    prefix: Vec<u8>,
    checker: &'a [&'a Path],
    extensions: RefCell<&'a mut [Box<dyn Extension>]>,
}

impl<'a> GeneratedFiles<'a> {
    /// # Errors
    ///
    /// Git cannot say where `project` lies in its work tree.
    pub(super) fn new(
        project: &'a Path,
        checker: &'a [&'a Path],
        extensions: &'a mut [Box<dyn Extension>],
    ) -> Result<Self, String> {
        let prefix = git::worktree_prefix(project).map_err(|e| {
            format!(
                "cannot read where {} sits in its git work tree: {e}",
                project.display()
            )
        })?;
        Ok(GeneratedFiles {
            project,
            prefix: prefix.into_bytes(),
            checker,
            extensions: RefCell::new(extensions),
        })
    }

    /// The generated files of `commit`, each with its path in the repository.
    fn of_commit(&self, commit: &ObjectId) -> Result<Vec<(Vec<u8>, String)>, NotGenerated> {
        let mut extensions = self.extensions.borrow_mut();
        let listed = commands::generated_files_of_commit(
            self.project,
            commit.as_str(),
            self.checker,
            &mut extensions,
        )?;
        Ok(listed
            .into_iter()
            .map(|(rel, text)| (repository_path(&self.prefix, &rel), text))
            .collect())
    }
}

impl TreeFixer for GeneratedFiles<'_> {
    fn regenerate(&self, root: &Path, commit: &ObjectId) -> Result<Regenerated, FixError> {
        let generated = self.of_commit(commit).map_err(|e| match e {
            NotGenerated::Refused(why) => FixError::Refused(why),
            NotGenerated::Failed(why) => FixError::Failed(why),
        })?;
        let failed = |e: std::io::Error| FixError::Failed(e.to_string());
        let tree = git::read_commit_object(root, commit)
            .map_err(failed)?
            .tree();
        let mut changes = Vec::with_capacity(generated.len());
        let mut paths = Vec::with_capacity(generated.len());
        for (path, text) in generated {
            let id = git::write_blob(root, text.as_bytes()).map_err(failed)?;
            paths.push(path.clone());
            // A regular file, as `generate` writes it and `generate --staged` stages a new one.
            changes.push(TreeChange::Put {
                path,
                mode: "100644".to_string(),
                id,
            });
        }
        let tree = git::write_tree(root, Some(&tree), &changes).map_err(failed)?;
        Ok(Regenerated {
            tree,
            generated: paths,
        })
    }
}

/// The path in the repository of `rel`, a path from the project's directory.
fn repository_path(prefix: &[u8], rel: &Path) -> Vec<u8> {
    let mut path = prefix.to_vec();
    path.extend_from_slice(knowledge_architect_model::slashed(rel).as_bytes());
    path
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The manifest of a project can sit below the top of its repository.
    #[test]
    fn a_project_path_is_named_from_the_top_by_the_prefix() {
        let rel = Path::new("docs/issues/index.md");
        assert_eq!(repository_path(b"", rel), b"docs/issues/index.md".to_vec());
        assert_eq!(
            repository_path(b"sub/proj/", rel),
            b"sub/proj/docs/issues/index.md".to_vec()
        );
    }
}
