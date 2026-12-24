//! Select headings by tag. A heading is the lead. The subject around
//! it is what a reader opens and cites. See `design@query@selection-by-tag`.

use crate::model::table::{spelled, DesignTag, Entities};
use crate::subjects::{heading_line, rows, Heading, Row};

/// Where to look, within one kind of register.
pub(crate) struct Scope<'a> {
    pub register: &'a str,
    /// The components or locations to read, in the order to present them.
    pub anchors: Vec<&'a str>,
    /// Keep only this area and every area nested in it.
    pub area: Option<&'a str>,
}

/// Subjects with a matching heading, in reading order.
pub(crate) struct Selection<'a> {
    /// How many subjects the scope holds, matching or not.
    pub examined: usize,
    pub subjects: Vec<Selected<'a>>,
}

pub(crate) struct Selected<'a> {
    pub anchor: &'a str,
    pub row: Row<'a>,
    /// Matching headings and those enclosing them, in source order.
    pub outline: Vec<Heading<'a>>,
    /// How many of these match.
    pub matches: usize,
}

/// Nothing when the scope names an area that does not exist.
///
/// # Errors
/// Every selected register needing repair, together. A partial inventory
/// would look like a complete one.
pub(crate) fn select<'a>(
    entities: &'a Entities,
    scope: &Scope<'a>,
    tag: DesignTag,
) -> Result<Option<Selection<'a>>, String> {
    let mut selection = Selection {
        examined: 0,
        subjects: vec![],
    };
    let mut known = scope.area.is_none();
    let mut problems = vec![];
    for &anchor in &scope.anchors {
        let rows = match rows(entities, anchor, scope.register) {
            Ok(rows) => rows,
            Err(problem) => {
                problems.push(problem);
                continue;
            }
        };
        for row in rows {
            if scope.area.is_some_and(|path| !within(row.area, path)) {
                continue;
            }
            known = true;
            if row.body.is_none() {
                continue;
            }
            selection.examined += 1;
            let outline = in_context(&row.landmarks, tag);
            if !outline.is_empty() {
                selection.subjects.push(Selected {
                    anchor,
                    matches: outline.iter().filter(|h| h.tag == Some(tag)).count(),
                    outline,
                    row,
                });
            }
        }
    }
    if problems.is_empty() {
        Ok(known.then_some(selection))
    } else {
        Err(problems.join("\n"))
    }
}

/// Compare whole segments, so `time` leaves `timeline` out.
fn within(area: &str, scope: &str) -> bool {
    area.strip_prefix(scope)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

/// A gap inside a principle reads differently from one beside it, so keep
/// the headings around each match.
fn in_context<'a>(headings: &[Heading<'a>], tag: DesignTag) -> Vec<Heading<'a>> {
    headings
        .iter()
        .filter(|outer| {
            headings
                .iter()
                .any(|h| h.tag == Some(tag) && outer.contains(h.site.line))
        })
        .cloned()
        .collect()
}

/// A compact outline grouped by component or location.
pub(crate) fn render(
    selection: &Selection<'_>,
    register: &str,
    reference: &str,
    tag: DesignTag,
) -> String {
    let matches: usize = selection.subjects.iter().map(|s| s.matches).sum();
    let mut out = format!(
        "{reference}  headings marked `tag:{}`: {matches}, in {} of {} subjects\n",
        tag.name(),
        selection.subjects.len(),
        selection.examined
    );
    let mut previous = None;
    for selected in &selection.subjects {
        if previous != Some(selected.anchor) {
            out.push_str(&format!("\n{}\n", selected.anchor));
            previous = Some(selected.anchor);
        }
        out.push_str(&format!(
            "- {} — `{}` — {}\n",
            selected.row.title,
            spelled(register, selected.anchor, selected.row.id),
            selected.row.site
        ));
        for heading in &selected.outline {
            out.push_str(&heading_line(heading, 0));
            out.push('\n');
        }
    }
    if matches == 0 {
        out.push_str("\nAn author may have left a limitation or a risk unmarked.\n");
    }
    out
}

#[cfg(test)]
mod tests;
