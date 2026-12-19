//! Ownership follows the declaration even if all generated files are gone.
//! The model can classify and read earlier editions without an assembler.
use crate::Manifest;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Directory of local inputs.
pub const SOURCE: &str = ".knowledge-architect/handbook-src";
/// Directory owned by the generator in addition to the root entry point.
pub const OUTPUT: &str = ".knowledge-architect/handbook";

/// Treatment of a file under the declared layout.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Kind {
    /// Markdown checked where the project authors it.
    Authored,
    /// Catalog or other potential input, including a mistaken file.
    Input,
    /// Owned destination, even if obsolete or unrecognized.
    Generated,
}

/// Identify a project-relative path by its location alone.
pub fn classify(manifest: &Manifest, rel: &Path) -> Option<Kind> {
    if !manifest.handbook() {
        return None;
    }
    if rel == Path::new("AGENTS.md") || rel.starts_with(OUTPUT) {
        Some(Kind::Generated)
    } else if rel.starts_with(SOURCE) {
        Some(if rel.extension().is_some_and(|ext| ext == "md") {
            Kind::Authored
        } else {
            Kind::Input
        })
    } else {
        None
    }
}

/// Files in one selected tree. A read failure must survive collection so
/// that a partial inventory cannot be mistaken for complete sources.
#[derive(Default, Debug)]
pub struct Files {
    /// Paths relative to the editable directory.
    pub sources: BTreeMap<String, String>,
    /// Project-relative committed or working outputs.
    pub generated: BTreeMap<PathBuf, String>,
    /// Project-relative paths whose contents could not be read.
    pub unreadable: Vec<PathBuf>,
}

impl Files {
    /// Collect from a working, staged, historical or in-memory listing.
    /// Only invoked for files, with no attempt to follow symlinks.
    pub fn collect<'a>(
        manifest: &Manifest,
        files: impl IntoIterator<Item = (&'a Path, Option<&'a str>)>,
    ) -> Self {
        let mut result = Self::default();
        for (rel, text) in files {
            let Some(kind) = classify(manifest, rel) else {
                continue;
            };
            match (kind, text) {
                (Kind::Generated, Some(text)) => {
                    result.generated.insert(rel.into(), text.into());
                }
                (_, Some(text)) if rel != Path::new(SOURCE) => {
                    let source = rel.strip_prefix(SOURCE).unwrap_or(rel);
                    if let Some(key) = source.to_str() {
                        result
                            .sources
                            .insert(key.replace(std::path::MAIN_SEPARATOR, "/"), text.into());
                    } else {
                        result.unreadable.push(rel.into())
                    }
                }
                _ => result.unreadable.push(rel.into()),
            }
        }
        result.unreadable.sort();
        result
    }
}

/// Build a small model from explicit files under a chosen declaration.
/// No filesystem probing decides whether a root document is maintained.
pub fn from_documents(
    manifest: &Manifest,
    documents: Vec<(PathBuf, String)>,
) -> (crate::Model, Files) {
    let files = Files::collect(
        manifest,
        documents
            .iter()
            .map(|(p, s)| (p.as_path(), Some(s.as_str()))),
    );
    let model = crate::Model::from_documents(
        documents
            .into_iter()
            .filter(|(p, _)| !matches!(classify(manifest, p), Some(Kind::Input | Kind::Generated)))
            .collect(),
    );
    (model, files)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn declaration_outlives_the_first_line_and_missing_files() {
        let text="[project]\nname='sample'\nchecker-version='fixture'\ncomponents=[]\n[walk]\nskip-dirs=[]\nskip-files=[]\n";
        let previous = Manifest::parse_legacy(Path::new("."), text).unwrap();
        let declared = text.replace("[project]", "[project]\nhandbook='v1'");
        let current = Manifest::parse_legacy(Path::new("."), &declared).unwrap();
        assert!(current.shared_entry() && !current.installed_suite());
        assert_eq!(classify(&previous, Path::new("AGENTS.md")), None);
        assert_eq!(
            classify(&current, Path::new("AGENTS.md")),
            Some(Kind::Generated)
        );
        assert_eq!(
            classify(
                &current,
                Path::new(".knowledge-architect/handbook-other/file.md")
            ),
            None
        );
        let retired = PathBuf::from(format!("{OUTPUT}/unmarked.md"));
        let source = PathBuf::from(format!("{SOURCE}/fragment.md"));
        let catalog = PathBuf::from(format!("{SOURCE}/methodology.toml"));
        let docs = vec![
            (retired.clone(), "retired".into()),
            (source.clone(), "authored".into()),
            (catalog.clone(), "version=2".into()),
        ];
        let (model, files) = from_documents(&current, docs);
        assert_eq!(model.documents().len(), 1);
        assert_eq!(model.documents()[0].rel, source);
        assert_eq!(files.sources["fragment.md"], "authored");
        assert_eq!(files.sources["methodology.toml"], "version=2");
        assert_eq!(files.generated[&retired], "retired");
        let generated = crate::index::generated_paths(
            &current,
            model.changelog_crates(),
            [&retired, &source, &catalog],
        );
        assert!(generated.contains(&retired) && !generated.contains(&source));
        let broken = Files::collect(&current, [(catalog.as_path(), None)]);
        assert_eq!(broken.unreadable, [catalog]);
    }
}
