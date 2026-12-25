//! Which project and which repository a command acts on, per
//! `design@cli@a-manifest-above-the-work-tree-is-another-repository-s`.

use std::path::{Path, PathBuf};

use crate::{FindError, Manifest};
use knowledge_architect_transcript::Project;

/// The project the working directory belongs to: the nearest directory at or above it that holds a
/// manifest.
///
/// A program with commands of its own calls this for them, then [`refuse_a_foreign_build`] and
/// [`refuse_another_version`]. For the commands of klarch, [`Embedding::dispatch`] does all three.
///
/// # Errors
///
/// No manifest at or above the working directory, one that cannot be read, or one that belongs to
/// another Git work tree than the working directory. The last is what someone meets in a trial
/// repository made inside a project.
///
/// [`refuse_a_foreign_build`]: super::refuse_a_foreign_build
/// [`refuse_another_version`]: super::refuse_another_version
/// [`Embedding::dispatch`]: super::Embedding::dispatch
pub fn locate() -> Result<Manifest, String> {
    let cwd = working_directory()?;
    let root = nearest(&cwd).map_err(|e| e.to_string())?;
    refuse_an_enclosing_project(&cwd, &root, Reach::WorkTree)?;
    Manifest::load(&root)
}

/// The root of the nearest project at or above `dir`, whichever repository it lies in. Its manifest
/// is not read yet, since that of another repository may be one this version cannot read, and is no
/// concern of the caller.
pub(super) fn nearest(dir: &Path) -> Result<PathBuf, FindError> {
    knowledge_architect_model::declared::nearest_root(dir)
}

/// Whether `history` runs without a manifest, given what [`nearest`] found: none, or one that belongs
/// to another work tree. The base in that one would name a branch of another repository.
///
/// Where a directory on the way up cannot be searched, a manifest of this repository may lie there,
/// so the answer is `false` and `history` is refused like every command. Outside every work tree it is
/// `true`, and `history` then says why it cannot run.
pub(super) fn history_without_manifest(dir: &Path, found: &Result<PathBuf, FindError>) -> bool {
    match found {
        Err(FindError::NotFound { .. }) => true,
        Err(FindError::Unreadable(_)) => false,
        Ok(root) => !work_tree_top(dir, "history").is_ok_and(|top| holds(&top, root)),
    }
}

/// What `transcript` takes for the project where no manifest speaks for `dir`, given what
/// [`nearest`] found. `None` where one does, or where the search for it failed. The command then
/// goes the way of every other. A manifest around another work tree does not speak for it.
pub(super) fn transcript_project_without_manifest(
    dir: &Path,
    found: &Result<PathBuf, FindError>,
) -> Result<Option<Project>, String> {
    if matches!(found, Err(FindError::Unreadable(_))) {
        return Ok(None);
    }
    Ok(match (found, top_level(dir)?) {
        (Ok(root), Some(top)) if holds(&top, root) => None,
        // A project outside Git, or a `.git` directory, which `refuse_an_enclosing_project` judges.
        (Ok(_), None) => None,
        (_, Some(top)) => Some(Project::WorkTree(top)),
        (Err(_), None) => Some(Project::Directory(dir.to_path_buf())),
    })
}

/// How near a project has to be to the directory of the caller for a command to act on it.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Reach {
    /// In the same work tree, so that the files a command reads are those in front of the caller.
    WorkTree,
    /// In any work tree of the same repository. The pool belongs to all of them, and a slot can
    /// hold a commit from before the project had a manifest.
    Repository,
}

/// Refuse where the project at `root` belongs to another work tree, or another repository, than
/// `dir`. The search for a manifest goes up past a repository without one, and a command would then
/// read or write the project around it.
///
/// A project outside Git passes. Each command says itself what it needs Git for.
pub(super) fn refuse_an_enclosing_project(
    dir: &Path,
    root: &Path,
    reach: Reach,
) -> Result<(), String> {
    let top = top_level(dir)?;
    if top.as_ref().is_some_and(|top| holds(top, root)) {
        return Ok(());
    }
    // Inside a `.git` directory there is no work tree to compare.
    if top.is_none() || reach == Reach::Repository {
        if top_level(root)?.is_none() {
            return Ok(());
        }
        if same_repository(dir, root)? {
            return Ok(());
        }
    }
    Err(format!(
        "the nearest project is {}, and this directory is in another Git work tree, {}. Nothing \
         was done.\n       To work on that project, run the command there. To work here, this \
         work tree needs a {} of its own",
        root.display(),
        top.as_deref().unwrap_or(dir).display(),
        crate::MANIFEST_NAME,
    ))
}

/// The top level of the Git work tree that `dir` lies in. `history` starts there, never from the
/// manifest's root: a commit can change a path outside the project's directory where the manifest
/// sits below the top level.
pub(super) fn work_tree_top(dir: &Path, command: &str) -> Result<PathBuf, String> {
    top_level(dir)?.ok_or_else(|| {
        format!(
            "{} lies in no git work tree: `{command}` works on the repository the working \
             directory is in",
            dir.display()
        )
    })
}

/// The directory where the paths of `mutate` start: the project `dir` is in, as in a maintenance
/// binary, and the top of the Git work tree where there is no project. A project outside this work
/// tree says nothing about it.
pub(super) fn mutation_root(dir: &Path) -> Result<PathBuf, String> {
    let top = work_tree_top(dir, "mutate")?;
    let end = canonical(&top);
    let project = canonical(dir)
        .ancestors()
        .take_while(|dir| dir.starts_with(&end))
        .find(|dir| dir.join(crate::MANIFEST_NAME).is_file())
        .map(Path::to_path_buf);
    Ok(project.unwrap_or(top))
}

pub(super) fn working_directory() -> Result<PathBuf, String> {
    std::env::current_dir().map_err(|e| format!("cannot read the working directory: {e}"))
}

/// `None` outside every Git work tree.
pub(super) fn top_level(dir: &Path) -> Result<Option<PathBuf>, String> {
    knowledge_architect_git::top_level(dir)
        .map_err(|e| format!("cannot read the top level of the git work tree: {e}"))
}

/// Every work tree of a repository has the same common directory.
fn same_repository(one: &Path, other: &Path) -> Result<bool, String> {
    let common = |dir: &Path| {
        knowledge_architect_git::common_dir(dir)
            .map(|path| canonical(&path))
            .map_err(|e| format!("cannot read git's common directory: {e}"))
    };
    Ok(common(one)? == common(other)?)
}

/// Whether `root` lies at or below `top`. Git resolves symbolic links in the top level, so both sides
/// are resolved here.
fn holds(top: &Path, root: &Path) -> bool {
    canonical(root).starts_with(canonical(top))
}

fn canonical(path: &Path) -> PathBuf {
    path.canonicalize().unwrap_or_else(|_| path.to_path_buf())
}
