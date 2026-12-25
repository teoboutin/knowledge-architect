//! Classify paths below docs/work/, whether or not the working document there has a README.md.
//! Even without one its material must stay outside the walk.

use crate::manifest::WORK_DIR;
use std::path::Path;

/// A path at or below one entry of docs/work/. The README.md and the retired index.md there belong
/// to no document.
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
