//! What an extension gives phase 1, as data, per `design@model@contribution-is-data`.

use std::path::PathBuf;

use crate::finding::ModelFinding;
use crate::manifest::{Manifest, ManifestFinding};

/// The phase-1 contribution of every extension of a binary.
#[derive(Debug, Default)]
pub struct Contribution {
    /// The top-level manifest tables they read.
    pub tables: Vec<&'static str>,
    /// Declarations they refused, each a finding of phase 1. A refused declaration is absent from
    /// their configuration, as `check`'s are.
    pub complaints: Vec<ModelFinding>,
    /// The paths they declare, by the label a finding names them with. Phase 2 asserts that each
    /// exists, with `check`'s own declared paths.
    pub paths: Vec<(String, Vec<PathBuf>)>,
    /// The files they generate. The walk leaves them out, and they are read as committed.
    pub generated: Vec<PathBuf>,
}

/// Record a contribution in the manifest. Call it once, before `Model::build`, which leaves the
/// generated files out of the walk: a second call adds again, and a tool that never calls it has no
/// extension table reported, and walks the files an extension generates.
///
/// **A table no extension claims, and a claimed table the manifest does not hold, are phase-1
/// findings**, per `design@model@an-extension-claims-its-manifest-tables`. The first is a
/// declaration nothing reads, which a session would take for a regime in force; the second would
/// let a manifest switch an extension off by leaving its table out. They come before the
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

    /// The claim: phase 1 is driven by a value: a claimed table present is silent, one absent is
    /// reported, an unclaimed one is reported, and the extensions' own complaints follow them.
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

    /// The claim: an unread top-level table, and an unread top-level key that is no table, are
    /// each named with the key as TOML writes it, quoted where it is no bare key: a claim of the
    /// text its kind renders from the key the parse gives. Mutations checked, each caught: in
    /// `ManifestFinding::texts`, the `toml_key(key)` of
    /// "[{}] is a table no extension of this binary reads" made `key`, and the same of
    /// "`{}` is a top-level key no extension of this binary reads" made `key`.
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
