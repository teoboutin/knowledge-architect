//! The one writer of the installer's namespace and of the generated files: `apply` takes the
//! fixes a run's findings carry, or that a command built from its own comparison, and writes them
//! into the working tree or into git's index.
//!
//! It admits only the kinds of repair `design@check@fix-scope` lists, each on a file the caller
//! lists for that kind, whoever produced the fix, an extension's `Custom` included: a write of a shipped file, the removal of a file of the
//! installer's namespace this version does not ship, and a write of a generated file. A fix it
//! does not admit refuses the whole set, before the first write, so a refused set writes nothing.

use std::collections::BTreeMap;
use std::path::{Component, Path, PathBuf};

use super::FixedFile;
use crate::model::{slashed, Fix};

/// Where `apply` writes. A command chooses it, and a [`Fix`] never names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Destination {
    /// The files under the project's root.
    WorkingTree,
    /// The entries of git's index, in one locked write, per `design@check@index-staged-write`.
    Index,
}

/// The files a run may write or remove, by the kind of repair, each list in the order the run
/// writes it.
#[derive(Debug, Default)]
pub(crate) struct Listed {
    /// The shipped files of the installed set, each with the bytes this version ships, which a
    /// fix may write and no other.
    pub installed: Vec<(PathBuf, String)>,
    /// The files of the installer's namespace this version does not ship, which a fix may remove.
    pub unshipped: Vec<PathBuf>,
    /// The generated files, each with the bytes its generator computed over the tree, which a fix
    /// may write and no other.
    pub generated: Vec<(PathBuf, String)>,
}

/// What `apply` did: each file written or removed, in the order it did, and the failure that
/// stopped it part-way, which names the path and the system's or git's reason.
#[derive(Debug, Default)]
pub(crate) struct Applied {
    pub done: Vec<FixedFile>,
    pub failure: Option<String>,
}

/// The kind of repair a fix is, by the list that holds its path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Installed,
    Unshipped,
    Generated,
}

/// Apply `fixes` into `destination`: the installed files first, then the removals, then the
/// generated files, each in the order `listed` gives.
///
/// # Errors
///
/// Returns the refusal, with nothing written, of a fix whose path is absolute, holds a `..` or a
/// `.` component, or is no listed file of the fix's kind, of two different fixes for one file, of a
/// path one component of which is a symbolic link in the working tree, which a write would follow
/// out of the project, and of a fix of the installed set into git's index. A write that fails after
/// the checks is no error: it is the [`Applied`]'s failure, beside what was done before it.
pub(crate) fn apply(
    root: &Path,
    fixes: &[&Fix],
    listed: &Listed,
    destination: Destination,
) -> Result<Applied, String> {
    let mut by_path: BTreeMap<&Path, (&Fix, Kind)> = BTreeMap::new();
    for fix in fixes {
        let kind = admitted(fix, listed)?;
        match by_path.get(fix.path()) {
            Some((other, _)) if *other != *fix => {
                return Err(format!(
                    "{}: two fixes write this file differently, so neither is applied. Nothing \
                     was written.",
                    slashed(fix.path())
                ))
            }
            Some(_) => {}
            None => {
                by_path.insert(fix.path(), (fix, kind));
            }
        }
    }
    match destination {
        Destination::WorkingTree => {
            for (path, (_, kind)) in &by_path {
                refuse_a_link(root, path, *kind)?;
            }
            // A fix of the installed set ends with the removal of the empty directories of
            // .claude/skills, which would follow a link there.
            if by_path.values().any(|(_, kind)| *kind != Kind::Generated) {
                refuse_a_link(root, Path::new(".claude/skills"), Kind::Installed)?;
            }
            Ok(into_working_tree(root, &by_path, listed))
        }
        Destination::Index => {
            if let Some((path, _)) = by_path.iter().find(|(_, (_, k))| *k != Kind::Generated) {
                return Err(format!(
                    "{}: a fix of the installed set is never staged; nothing was written",
                    slashed(path)
                ));
            }
            let staged: Vec<(PathBuf, String)> = listed
                .generated
                .iter()
                .filter_map(|(rel, _)| match by_path.get(rel.as_path()) {
                    Some((Fix::Write { text, .. }, _)) => Some((rel.clone(), text.clone())),
                    _ => None,
                })
                .collect();
            let mut applied = Applied::default();
            match crate::git::stage_generated(root, &staged) {
                Ok(()) => applied.done.extend(
                    staged
                        .into_iter()
                        .map(|(rel, _)| FixedFile::Regenerated(rel)),
                ),
                Err(e) => applied.failure = Some(e.to_string()),
            }
            Ok(applied)
        }
    }
}

/// The kind of `fix`, where its path is one the caller lists for a fix of that shape, spelled as a
/// plain project-relative path.
fn admitted(fix: &Fix, listed: &Listed) -> Result<Kind, String> {
    let path = fix.path();
    let plain = path.components().all(|c| matches!(c, Component::Normal(_)));
    if !plain || path.as_os_str().is_empty() {
        return Err(format!(
            "{}: a fix names a file by a plain path under the project's root, with no `..`, no \
             `.` and no root; nothing was written",
            slashed(path)
        ));
    }
    // Compared component by component, so a listed path matches the same path spelled with the
    // system's other separator on Windows.
    let same = |l: &Path| l.components().eq(path.components());
    fn text_of<'a>(list: &'a [(PathBuf, String)], path: &Path) -> Option<&'a str> {
        list.iter()
            .find(|(l, _)| l.components().eq(path.components()))
            .map(|(_, text)| text.as_str())
    }
    let kind = match fix {
        Fix::Write { text, .. } => [
            (Kind::Installed, text_of(&listed.installed, path)),
            (Kind::Generated, text_of(&listed.generated, path)),
        ]
        .into_iter()
        .find_map(|(kind, listed)| listed.map(|listed| (kind, listed)))
        .map(|(kind, listed)| {
            // **A fix writes the bytes the tree and the pinned version determine**, per
            // `principle@safe-fix-definition`: a write whose bytes are not the ones this version
            // ships, or not the ones the generator computed, is refused whoever raised it.
            if listed == text {
                Ok(kind)
            } else {
                Err(format!(
                    "{}: a fix writes bytes other than those {}, so it is refused; nothing was \
                     written",
                    slashed(path),
                    match kind {
                        Kind::Generated => "its generator computes over the tree",
                        Kind::Installed | Kind::Unshipped => "this version ships",
                    }
                ))
            }
        }),
        Fix::Remove { .. } if listed.unshipped.iter().any(|l| same(l)) => Some(Ok(Kind::Unshipped)),
        Fix::Remove { .. } => None,
    };
    kind.unwrap_or_else(|| {
        Err(format!(
            "{}: `--fix` writes a shipped or a generated file and removes a file of the \
             installer's namespace this version does not ship, and this fix is none of them; \
             nothing was written",
            slashed(path)
        ))
    })
}

/// Refuse a path one component of which is a symbolic link, from the root down, before anything is
/// written: a write or a removal would follow it, possibly into another project.
fn refuse_a_link(root: &Path, rel: &Path, kind: Kind) -> Result<(), String> {
    let mut at = PathBuf::new();
    for component in rel.components() {
        at.push(component);
        let link =
            std::fs::symlink_metadata(root.join(&at)).is_ok_and(|m| m.file_type().is_symlink());
        if link {
            return Err(match kind {
                Kind::Installed | Kind::Unshipped => format!(
                    "{} is a symbolic link: the install writes and deletes only inside the \
                     project, so it refuses to follow one",
                    slashed(&at)
                ),
                Kind::Generated => format!(
                    "{} is a symbolic link: a fix writes only inside the project, so it refuses \
                     to follow one",
                    slashed(&at)
                ),
            });
        }
    }
    Ok(())
}

/// Write and remove in the working tree, in the order of `listed`, stopping at the first failure.
fn into_working_tree(
    root: &Path,
    by_path: &BTreeMap<&Path, (&Fix, Kind)>,
    listed: &Listed,
) -> Applied {
    let mut applied = Applied::default();
    let fix_of = |rel: &PathBuf| by_path.get(rel.as_path()).map(|(fix, _)| *fix);
    let mut touched_installed = false;
    for (rel, _) in &listed.installed {
        let Some(Fix::Write { text, .. }) = fix_of(rel) else {
            continue;
        };
        touched_installed = true;
        let path = root.join(rel);
        let written = path
            .parent()
            .map_or(Ok(()), std::fs::create_dir_all)
            .and_then(|()| std::fs::write(&path, text));
        if let Err(e) = written {
            applied.failure = Some(format!("{}: {e}", slashed(rel)));
            return applied;
        }
        applied.done.push(FixedFile::Installed(rel.clone()));
    }
    for rel in &listed.unshipped {
        let Some(Fix::Remove { .. }) = fix_of(rel) else {
            continue;
        };
        touched_installed = true;
        if let Err(e) = std::fs::remove_file(root.join(rel)) {
            applied.failure = Some(format!("{}: {e}", slashed(rel)));
            return applied;
        }
        applied.done.push(FixedFile::RemovedInstalled(rel.clone()));
    }
    // A removed skill leaves no empty directory of the namespace behind.
    if touched_installed {
        if let Err(e) = crate::agents::remove_empty_owned_dirs(root) {
            applied.failure = Some(format!("{}: {e}", slashed(Path::new(".claude/skills"))));
            return applied;
        }
    }
    for (rel, _) in &listed.generated {
        let Some(Fix::Write { text, .. }) = fix_of(rel) else {
            continue;
        };
        if let Err(e) = std::fs::write(root.join(rel), text) {
            applied.failure = Some(format!("{}: {e}", slashed(rel)));
            return applied;
        }
        applied.done.push(FixedFile::Regenerated(rel.clone()));
    }
    applied
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(path: &str, text: &str) -> Fix {
        Fix::Write {
            path: PathBuf::from(path),
            text: text.to_string(),
        }
    }

    /// The claim: two admitted fixes that do different things to one file are refused, with
    /// nothing written, here a write of a generated file and a removal of the same path listed as
    /// unshipped. Both refusals return before the root is read, so the root need not exist.
    /// Mutation: the arm `Some((other, _)) if *other != *fix` made `Some((other, _)) if false`,
    /// caught.
    #[test]
    fn two_fixes_that_differ_on_one_file_are_refused() {
        let listed = Listed {
            installed: Vec::new(),
            unshipped: vec![PathBuf::from("a/b.md")],
            generated: vec![(PathBuf::from("a/b.md"), "text\n".to_string())],
        };
        let remove = Fix::Remove {
            path: PathBuf::from("a/b.md"),
        };
        let refusal = apply(
            Path::new("no-such-root"),
            &[&write("a/b.md", "text\n"), &remove],
            &listed,
            Destination::WorkingTree,
        )
        .expect_err("two fixes that differ are refused");
        assert!(
            refusal.starts_with("a/b.md: two fixes write this file differently"),
            "{refusal}"
        );
    }

    /// The claim: a fix of the installed set sent into git's index is refused, with nothing staged.
    /// Mutation: `*k != Kind::Generated` made `*k == Kind::Unshipped`, caught.
    #[test]
    fn a_fix_of_the_installed_set_is_never_staged() {
        let listed = Listed {
            installed: vec![(PathBuf::from(".claude/x.md"), "shipped\n".to_string())],
            unshipped: Vec::new(),
            generated: Vec::new(),
        };
        let refusal = apply(
            Path::new("no-such-root"),
            &[&write(".claude/x.md", "shipped\n")],
            &listed,
            Destination::Index,
        )
        .expect_err("an installed fix is never staged");
        assert!(
            refusal.ends_with("a fix of the installed set is never staged; nothing was written"),
            "{refusal}"
        );
    }
}
