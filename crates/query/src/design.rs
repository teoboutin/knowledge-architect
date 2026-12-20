//! Shared presentation for readers entering a design below its register.
//! See `design@query@inventory-before-validation`.

use crate::model::table::{DesignRegister, Site};

pub(crate) fn opening(level: u8, title: &str, introduction: &str) -> String {
    let marks = "#".repeat(usize::from(level));
    format!("{marks} {title}\n\n{introduction}")
        .trim_end()
        .to_owned()
}

pub(crate) fn map_pointer(design: &DesignRegister) -> Option<String> {
    design
        .map
        .as_ref()
        .map(|(path, _)| format!("Reading map — {}", crate::model::slashed(path)))
}

/// Match the actual definition selected by the record reader. On a
/// partially edited tree another definition can have the same slug.
pub(crate) fn enclosing(design: &DesignRegister, site: &Site, kind: &str) -> Vec<String> {
    let mut parts: Vec<_> = map_pointer(design).into_iter().collect();
    if kind == "design-area" {
        return parts;
    }
    if let Some(area) = design.areas.iter().find(|area| area.site.file == site.file) {
        parts.push(opening(
            1,
            area.title.as_deref().unwrap_or("[missing area title]"),
            &area.introduction,
        ));
        if kind == "design" {
            if let Some(group) = area
                .groups
                .iter()
                .find(|g| g.subjects.iter().any(|subject| subject.site == *site))
            {
                parts.push(opening(2, &group.title, &group.introduction));
            }
        }
    }
    parts
}
