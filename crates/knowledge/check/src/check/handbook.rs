//! Read exactly the selected tree. A stale page remains owned until a
//! complete replacement edition authorizes its removal.
use super::Inputs;
use crate::model::{
    handbook::{classify, Files, Kind},
    Manifest, Model,
};
use knowledge_architect_methodology::handbook::{assemble, bundled, Edition, Harness, Orientation};
use std::path::{Path, PathBuf};

pub(crate) fn edition(
    manifest: &Manifest,
    model: &Model,
    inputs: &Inputs,
    other: impl Iterator<Item = impl AsRef<Path>>,
) -> Result<Edition, String> {
    if !manifest.handbook() {
        return Ok(Edition::new());
    }
    for path in other
        .map(|p| p.as_ref().to_path_buf())
        .chain(manifest.extension_generated().iter().cloned())
    {
        if classify(manifest, &path).is_some() {
            return Err(format!(
                "another generator claims handbook path {}",
                path.display()
            ));
        }
    }
    // A replay of an old commit keeps its own edition. Returning current
    // bundle bytes here would silently change historical worker briefs.
    if !inputs.compare_entry {
        return Ok(Edition::new());
    }
    let documents = model.documents().iter().map(|doc| {
        (
            doc.rel.as_path(),
            doc.parsed.trouble.is_none().then_some(doc.text.as_str()),
        )
    });
    let outside = inputs
        .outside
        .iter()
        .filter(|(p, _)| classify(manifest, p) == Some(Kind::Input))
        .map(|(p, v)| (p.as_path(), v.text()));
    let files = Files::collect(manifest, documents.chain(outside));
    if let Some(path) = files.unreadable.first() {
        return Err(format!("expected readable UTF-8 at {}", path.display()));
    }
    for path in inputs.present {
        if inputs.directories.contains(path) {
            continue;
        }
        if matches!(classify(manifest, path), Some(Kind::Input | Kind::Authored)) {
            let rel = path
                .strip_prefix(crate::model::handbook::SOURCE)
                .map_err(|e| e.to_string())?;
            if !files.sources.contains_key(&crate::model::slashed(rel)) {
                return Err(format!(
                    "handbook source {} is excluded or unreadable",
                    path.display()
                ));
            }
        }
    }
    let edition = assemble(
        &bundled(),
        &files.sources,
        manifest.command(),
        manifest.base(),
        &Orientation {
            map: &manifest.project_map(),
            goals: &crate::model::goal_titles(manifest, model)?,
            discovery_rows: &manifest.discovery_rows(),
        },
        &Harness::selected(&manifest.harnesses()),
    )?;
    crate::model::handbook::navigation(&edition, |p| inputs.present.contains(p))?;
    for path in edition.keys() {
        if inputs.directories.contains(path)
            || path
                .ancestors()
                .skip(1)
                .any(|p| inputs.present.contains(p) && !inputs.directories.contains(p))
        {
            return Err(format!(
                "another file or directory blocks {}",
                path.display()
            ));
        }
    }
    Ok(edition)
}

pub(crate) fn retired<'a>(
    manifest: &Manifest,
    inputs: &Inputs,
    wanted: impl Iterator<Item = &'a PathBuf>,
) -> Vec<PathBuf> {
    if !manifest.handbook() {
        return vec![];
    }
    let wanted = wanted.collect::<std::collections::HashSet<_>>();
    let mut stale = inputs
        .committed
        .keys()
        .chain(inputs.generated_unreadable)
        .filter(|path| classify(manifest, path) == Some(Kind::Generated) && !wanted.contains(path))
        .cloned()
        .collect::<Vec<_>>();
    stale.sort();
    stale
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two crates spell these directories. A definition outside the owned
    /// ones would never be retired, and a harness without definitions would
    /// be skipped in silence.
    #[test]
    fn every_declared_harness_publishes_where_we_own_the_directory() {
        use crate::model::{declared::HARNESSES, handbook::DEFINITIONS};
        let selected = Harness::selected(&HARNESSES);
        assert_eq!(selected.len(), HARNESSES.len());
        for harness in selected {
            let path = harness.path("reader");
            assert!(
                DEFINITIONS
                    .iter()
                    .any(|dir| path.parent() == Some(Path::new(dir))),
                "{}",
                path.display()
            );
        }
    }
}
