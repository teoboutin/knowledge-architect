//! Generated outputs and the reserved paths of retired register listings.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use crate::entity::Anchors;
use crate::finding::slashed;
use crate::manifest::{Manifest, Shape};
use crate::model::Document;

/// How a document is named in a message: its project-relative path, as [`slashed`] spells it, so
/// that a reader can search for it.
pub fn label(doc: &Document) -> String {
    slashed(&doc.rel)
}

/// The relative path from `dir` to `target`, as a renderer resolves a link in a file inside `dir`.
///
/// It is joined with the system's separator, so spell it with [`slashed`] before you print it or
/// write it into a file. It can hold `..` segments. The caller decides which destinations it
/// permits.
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

/// Where files are generated today. The listings that registers once had are in
/// [`register_index_paths`]. A caller that keeps both out of the walk has to ask twice.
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

/// Where registers once had a generated listing. These paths stay out of the walk, since every
/// Markdown file in such a register is an entry, and a listing left there by an upgrade would be
/// read as one. See `design@model@file-registers-keep-no-committed-list`.
pub fn register_index_paths<'a>(
    manifest: &Manifest,
    paths: impl IntoIterator<Item = &'a PathBuf>,
) -> HashSet<PathBuf> {
    Anchors::of(manifest, paths)
        .instances()
        .into_iter()
        .filter(|(_, register, _)| matches!(register.shape, Shape::File | Shape::Document))
        .map(|(_, _, home)| home.index)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    /// A manifest that declares only the project and its walk.
    fn bare_manifest() -> Manifest {
        let text =
            "[project]\nhandbook = 'v1'\nchecker-version = \"fixture\"\nname = \"a-project\"\ncomponents = []\n\n\
             [walk]\nskip-dirs = []\nskip-files = []\n\n";
        Manifest::parse(std::path::Path::new("/nowhere"), text).expect("declared")
    }

    #[test]
    fn only_the_plans_home_reserves_the_old_listing() {
        let manifest = bare_manifest();
        let tree: Vec<PathBuf> = [
            "docs/work/README.md",
            "docs/work/a-plan/README.md",
            "docs/work/a-plan/nested/README.md",
            "docs/work/m-one/README.md",
        ]
        .iter()
        .map(PathBuf::from)
        .collect();
        let paths: Vec<String> = register_index_paths(&manifest, &tree)
            .into_iter()
            .filter(|p| p.starts_with("docs/work"))
            .map(|p| slashed(&p))
            .collect();
        assert_eq!(paths, vec!["docs/work/index.md"]);
    }
}
