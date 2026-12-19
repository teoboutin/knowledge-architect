//! Classify paths in the plans directory independently of whether a plan is complete.
//! Even a broken plan can contain material whose contents must stay outside the walk.

use crate::manifest::PLANS_DIR;
use std::path::Path;

/// A path below one plan directory. Navigation files directly under docs/plans have no place.
pub(crate) struct Place<'a> {
    pub(crate) name: &'a str,
    pub(crate) material: bool,
}

pub(crate) fn place(rel: &Path) -> Option<Place<'_>> {
    let mut parts = rel.strip_prefix(PLANS_DIR).ok()?.iter();
    let name = parts.next()?.to_str()?;
    if matches!(name, "README.md" | "index.md") {
        return None;
    }
    let material = parts.next().is_some_and(|p| p == "material");
    Some(Place { name, material })
}
