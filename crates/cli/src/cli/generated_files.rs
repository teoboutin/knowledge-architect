//! The hook a tree-changing history command runs on each new commit's tree, where a manifest of
//! the repository is found: the history crate's [`TreeFixer`] over `check`'s one list of the
//! generated files. The history crate speaks
//! repository paths, from the top level, and `check` project paths, from the manifest's
//! directory; this adapter holds the project's place in the repository and maps a path between
//! the two.

use std::cell::RefCell;
use std::path::Path;

use knowledge_architect_git::{self as git, ObjectId, TreeChange};
use knowledge_architect_history::{FixError, Regenerated, TreeFixer};

use crate::check::commands::{self, NotGenerated};
use crate::extension::Extension;

/// The generated files of the project whose manifest lies at `project`, `prefix` its place in the
/// repository, as [`git::worktree_prefix`] spells it: empty at the top level, otherwise its path
/// from the top with a `/` after the last segment.
pub(super) struct GeneratedFiles<'a> {
    project: &'a Path,
    prefix: Vec<u8>,
    checker: &'a [&'a Path],
    extensions: RefCell<&'a mut [Box<dyn Extension>]>,
}

impl<'a> GeneratedFiles<'a> {
    /// The hook of the project whose manifest lies at `project`.
    ///
    /// # Errors
    ///
    /// git cannot say where `project` sits in its work tree, with git's reason.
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

    /// The generated files of `commit`, each as its repository path and its bytes.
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
            // A regular file, as `generate` writes it to the working tree and `generate --staged` stages
            // a new entry.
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

/// The repository path of `rel`, a path from the project's directory, `prefix` that directory's
/// place in the repository: git's bytes, `/` between segments.
fn repository_path(prefix: &[u8], rel: &Path) -> Vec<u8> {
    let mut path = prefix.to_vec();
    path.extend_from_slice(knowledge_architect_model::slashed(rel).as_bytes());
    path
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The claim: a project path is named from the repository's top by the project's prefix, and
    /// a project at the top level keeps its paths. Mutation checked, in `repository_path`:
    /// `let mut path = prefix.to_vec();` made `let mut path = Vec::new();`; caught.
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
