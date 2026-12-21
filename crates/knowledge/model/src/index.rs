//! Generated outputs and the reserved paths of retired register listings.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use crate::entity::Anchors;
use crate::finding::slashed;
use crate::manifest::{Manifest, Shape};
use crate::model::Document;

/// How a document is named in an index: its project-relative path, whatever holds it, as
/// [`slashed`] spells it.
///
/// One naming for every document. The shortened form thaum's interpretation register had was a
/// second one, and it named a file the reader could not grep for.
pub fn label(doc: &Document) -> String {
    slashed(&doc.rel)
}

/// The relative path from `dir` to `target`, the way a renderer resolves a link in a file
/// inside `dir`.
///
/// The path is joined with the system's separator, so a caller that prints it, or writes it into a
/// generated file, spells it with [`slashed`].
///
/// The upward segments this produces are legal here and nowhere else: both generated
/// indexes sit outside the walk, and generated text cannot go stale, which is what the
/// upward ban in hand-written links exists against.
pub fn rel_from(dir: &std::path::Path, target: &std::path::Path) -> std::path::PathBuf {
    let dir_parts: Vec<_> = dir.components().collect();
    let target_parts: Vec<_> = target.components().collect();
    let common = dir_parts
        .iter()
        .zip(&target_parts)
        .take_while(|(a, b)| a == b)
        .count();
    let mut out = std::path::PathBuf::new();
    for _ in common..dir_parts.len() {
        out.push("..");
    }
    for part in &target_parts[common..] {
        out.push(part);
    }
    out
}

/// Current generation destinations. Retired listings remain reserved separately.
pub fn generated_paths<'a>(
    manifest: &Manifest,
    crates: &crate::changelogs::Crates,
    paths: impl IntoIterator<Item = &'a PathBuf>,
) -> HashSet<PathBuf> {
    let mut out: HashSet<_> = paths
        .into_iter()
        .filter(|rel| {
            crate::handbook::classify(manifest, rel) == Some(crate::handbook::Kind::Generated)
        })
        .cloned()
        .collect();
    out.extend(crate::design::DeclarationKind::ALL.map(|kind| kind.path().to_owned()));
    out.extend(manifest.extension_generated().iter().cloned());
    out.extend(crates.assembled(manifest).map(Path::to_path_buf));
    out
}

/// Reserved former listing paths, excluded from discovery even after generation ends.
pub fn register_index_paths<'a>(
    manifest: &Manifest,
    paths: impl IntoIterator<Item = &'a PathBuf>,
) -> HashSet<PathBuf> {
    Anchors::of(manifest, paths)
        .instances()
        .into_iter()
        .filter(|(_, register, _)| matches!(register.shape, Shape::File | Shape::Plan))
        .map(|(_, _, home)| home.index)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    /// A manifest declaring nothing but the project and its walk: the plans home is the tool's.
    fn bare_manifest() -> Manifest {
        let text =
            "[project]\nchecker-version = \"fixture\"\nname = \"a-project\"\ncomponents = []\n\n\
             [walk]\nskip-dirs = []\nskip-files = []\n\n";
        Manifest::parse(std::path::Path::new("/nowhere"), text).expect("declared")
    }

    #[test]
    fn only_the_plans_home_reserves_the_old_listing() {
        let manifest = bare_manifest();
        let tree: Vec<PathBuf> = [
            "docs/plans/README.md",
            "docs/plans/a-plan/README.md",
            "docs/plans/a-plan/nested/README.md",
            "docs/plans/m-one/README.md",
        ]
        .iter()
        .map(PathBuf::from)
        .collect();
        let paths: Vec<String> = register_index_paths(&manifest, &tree)
            .into_iter()
            .filter(|p| p.starts_with("docs/plans"))
            .map(|p| slashed(&p))
            .collect();
        assert_eq!(paths, vec!["docs/plans/index.md"]);
    }
}
