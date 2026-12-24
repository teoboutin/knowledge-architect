//! Classify paths below docs/work/ independently of whether a working document is complete.
//! Even one without a README.md can hold material whose contents must stay outside the walk.

use crate::manifest::WORK_DIR;
use std::path::Path;

/// A path at or below one working document's directory. Files directly under docs/work/ that
/// introduce or list the documents have no place.
pub(crate) struct Place<'a> {
    pub(crate) name: &'a str,
    pub(crate) material: bool,
}

pub(crate) fn place(rel: &Path) -> Option<Place<'_>> {
    let mut parts = rel.strip_prefix(WORK_DIR).ok()?.iter();
    let name = parts.next()?.to_str()?;
    if matches!(name, "README.md" | "index.md") {
        return None;
    }
    let material = parts.next().is_some_and(|p| p == "material");
    Some(Place { name, material })
}
