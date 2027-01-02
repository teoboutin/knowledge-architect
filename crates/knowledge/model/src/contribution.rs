//! What an extension gives phase 1, as data, per `design@model@extensions-reach-the-model-as-data`.

use std::path::PathBuf;

use crate::finding::ModelFinding;
use crate::manifest::{Manifest, ManifestFinding};

/// The phase-1 contribution of every extension of a binary.
#[derive(Debug, Default)]
pub struct Contribution {
    /// The top-level manifest tables they read.
    pub tables: Vec<&'static str>,
    /// Declarations they refused, each a finding of phase 1. Leave a refused one out of the
    /// extension's configuration.
    pub complaints: Vec<ModelFinding>,
    /// The paths they declare, by the label a finding names them with. Phase 2 reports one that
    /// does not exist.
    pub paths: Vec<(String, Vec<PathBuf>)>,
    /// The files they generate. The walk leaves them out, and they are read as committed.
    pub generated: Vec<PathBuf>,
}

/// Record a contribution in the manifest. Call it once, before
/// [`Model::build`](crate::Model::build). A second call adds everything again. Nothing fails if you
/// forget it, but the walk then reads the files the extensions generate, and a table that nobody
/// reads goes unreported.
///
/// A table that no extension claims is a finding of phase 1, and so is a claimed table that the
/// manifest lacks. See `design@model@an-extension-claims-its-manifest-tables`. They come before the
/// extensions' own complaints.
pub fn contribute(manifest: &mut Manifest, contribution: Contribution) {
    let Contribution {
        tables,
        complaints: theirs,
        paths,
        generated,
    } = contribution;
    let mut complaints = Vec::new();
    for table in manifest.extension_tables() {
        if !tables.contains(&table) {
            complaints.push(
                ManifestFinding::UnreadExtensionKey {
                    key: table.to_string(),
                    table: manifest.table(table).is_some_and(toml::Value::is_table),
                }
                .on_manifest(),
            );
        }
    }
    let present: Vec<String> = manifest.extension_tables().map(str::to_string).collect();
    for table in &tables {
        if !present.iter().any(|p| p == table) {
            complaints.push(
                ManifestFinding::MissingExtensionTable {
                    key: table.to_string(),
                }
                .on_manifest(),
            );
        }
    }
    complaints.extend(theirs);
    manifest.record_extensions(complaints, paths, generated);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifest::MANIFEST_NAME;
    use std::path::Path;

    fn manifest(extra: &str) -> Manifest {
        let text = format!(
            "{extra}\n[project]\nhandbook = 'v1'\nchecker-version = \"fixture\"\nname = \"p\"\ncomponents = []\n\n\
             [walk]\nskip-dirs = []\nskip-files = []\nexclude = []\n"
        );
        Manifest::parse(Path::new("/nowhere"), &text).expect("a declaration")
    }

    /// A claimed table that is present raises nothing. The findings on the tables come before those
    /// of the extensions.
    #[test]
    fn a_contribution_is_judged_with_no_extension() {
        let mut m = manifest("[rules]\nx = 1\n\n[other]\ny = 2\n");
        let theirs: ModelFinding = crate::Custom::in_file(
            "an-extension",
            "a_contribution_is_judged_with_no_extension",
            MANIFEST_NAME,
            "theirs",
            "repair",
        )
        .into();
        contribute(
            &mut m,
            Contribution {
                tables: vec!["rules", "absent"],
                complaints: vec![theirs.clone()],
                paths: vec![("a label".to_string(), vec![PathBuf::from("a/path")])],
                generated: vec![PathBuf::from("gen.md")],
            },
        );
        assert_eq!(
            m.extension_paths(),
            [("a label".to_string(), vec![PathBuf::from("a/path")])]
        );
        assert_eq!(m.extension_generated(), [PathBuf::from("gen.md")]);
        assert_eq!(
            m.complaints(),
            [
                ManifestFinding::UnreadExtensionKey {
                    key: "other".to_string(),
                    table: true,
                }
                .on_manifest(),
                ManifestFinding::MissingExtensionTable {
                    key: "absent".to_string(),
                }
                .on_manifest(),
                theirs,
            ]
        );
    }

    /// The finding shows the key as TOML writes it, quoted where it has to be, so that a reader can
    /// find it in the manifest.
    #[test]
    fn an_unread_key_is_named_as_toml_writes_it() {
        let mut m = manifest("\"a.b\" = 1\n\n[\"a b\"]\nx = 1\n");
        contribute(&mut m, Contribution::default());
        let mut whats: Vec<String> = m
            .complaints()
            .iter()
            .map(|f| {
                assert!(
                    matches!(
                        f,
                        ModelFinding::Manifest(found)
                            if matches!(found.kind, ManifestFinding::UnreadExtensionKey { .. })
                    ),
                    "{f:?}"
                );
                f.texts(&crate::finding::RenderContext::default()).0
            })
            .collect();
        whats.sort_unstable();
        assert_eq!(
            whats,
            [
                "[\"a b\"] is a table no extension of this binary reads",
                "`\"a.b\"` is a top-level key no extension of this binary reads",
            ]
        );
    }
}
