//! `issues`: the open issues, one row each.

use std::collections::BTreeSet;
use std::path::Path;
use std::process::ExitCode;

use crate::model::declared::ISSUE_REGISTER;
use crate::model::table::{Anchors, Entities, Kind};
use crate::output::outln;
use crate::Manifest;

#[derive(Clone, Debug, Default)]
/// Which issues to list.
pub struct IssuesFilter {
    /// Only the issues of this kind.
    pub kind: Option<String>,
    /// Only the issues in this group, a subdirectory of the register.
    pub group: Option<String>,
    /// Words to find in an id or a title, as one phrase in any case. If the first is the name of an
    /// anchor, it selects that anchor and only the others are looked for.
    pub terms: Vec<String>,
}

/// Print the issues, one row each.
///
/// The list of a project or of one anchor can be empty and exits 0. With a kind, a group or words
/// this is a search, and exits 1 if it finds nothing. See `design@cli@exit-code-ladder`.
///
/// # Errors
///
/// `klarch` prints the message and exits 2.
///
/// - The project cannot be read.
/// - The project has no such kind of issue, or no issue is in the group.
/// - Without a search, the anchor does not carry issues, or the list is empty although an issue
///   file cannot be read or has no usable identifier.
pub fn issues(
    manifest: &Manifest,
    args: &IssuesFilter,
    checker: &[&Path],
) -> Result<ExitCode, String> {
    let model = crate::Model::build(manifest, checker).map_err(|e| e.to_string())?;
    let anchors = Anchors::of(manifest, model.listing());
    let kind = Kind::new(ISSUE_REGISTER);
    let (anchor, needle) = split_terms(&args.terms, &anchors);
    let mut rows =
        crate::model::table::records(&model, &anchors, &Entities::build(&model, &anchors), &kind);
    if let Some(kind) = &args.kind {
        let register = anchors.registers().by_name(ISSUE_REGISTER);
        let kinds = register.map_or(&[][..], |r| &r.kinds);
        if !kinds.contains(kind) {
            return Err(format!(
                "no kind of issue is named {kind}; the kinds are {}",
                kinds.join(", ")
            ));
        }
    }
    if let Some(group) = &args.group {
        let groups: BTreeSet<&str> = rows.iter().filter_map(|r| r.group.as_deref()).collect();
        if !groups.contains(group.as_str()) {
            let known = if groups.is_empty() {
                "no issue is in a group".to_string()
            } else {
                let groups: Vec<&str> = groups.into_iter().collect();
                format!("the groups are {}", groups.join(", "))
            };
            return Err(format!("no issue is in a group named {group}; {known}"));
        }
    }
    rows.retain(|r| {
        anchor.is_none_or(|a| r.anchor == a)
            && args
                .kind
                .as_ref()
                .is_none_or(|k| r.metadata.as_deref() == Some(k.as_str()))
            && args
                .group
                .as_ref()
                .is_none_or(|g| r.group.as_deref() == Some(g.as_str()))
            && needle.as_ref().is_none_or(|t| r.matches(t))
    });
    let searched = args.kind.is_some() || args.group.is_some() || needle.is_some();
    if rows.is_empty() && !searched {
        crate::unread::confirm_empty(&model, &anchors, ISSUE_REGISTER, anchor)?;
    }
    // By kind first, so that issues of one kind stand together whatever their component.
    rows.sort_by(|a, b| (&a.metadata, &a.id).cmp(&(&b.metadata, &b.id)));

    let table: Vec<[String; 4]> = rows
        .iter()
        .map(|r| {
            [
                r.metadata.clone().unwrap_or_else(|| "-".to_string()),
                r.anchor.clone(),
                r.id.clone(),
                r.title.clone(),
            ]
        })
        .collect();
    print_rows(&["kind", "anchor", "id", "title"], &table);
    Ok(if table.is_empty() && searched {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    })
}

/// The anchor and the words to look for. The first term is the anchor if one has that name. To look
/// for a word that is also such a name, write an anchor before it, which limits the search to that
/// anchor.
fn split_terms<'a>(terms: &'a [String], anchors: &Anchors) -> (Option<&'a str>, Option<String>) {
    let mut rest = terms;
    let mut anchor = None;
    if let Some(first) = terms.first() {
        if anchors.by_name(first).is_some() {
            anchor = Some(first.as_str());
            rest = &terms[1..];
        }
    }
    let needle = (!rest.is_empty()).then(|| rest.join(" "));
    (anchor, needle)
}

/// Print a table and a last line with the number of rows, which shows a reader that the list was
/// not cut short. The last two columns are not padded, since one long title would widen every row.
/// See `design@query@inventory-before-validation`.
fn print_rows<const N: usize>(header: &[&str; N], rows: &[[String; N]]) {
    let mut width = [0usize; N];
    for (i, name) in header.iter().enumerate() {
        width[i] = name.chars().count();
    }
    for row in rows {
        for (i, cell) in row.iter().enumerate() {
            width[i] = width[i].max(cell.chars().count());
        }
    }
    let line = |cells: &[String; N]| {
        cells
            .iter()
            .enumerate()
            .map(|(i, c)| {
                if i + 2 >= N {
                    c.clone()
                } else {
                    format!("{c:<w$}", w = width[i])
                }
            })
            .collect::<Vec<_>>()
            .join("  ")
    };
    let head: [String; N] = std::array::from_fn(|i| header[i].to_string());
    outln!("{}", line(&head));
    for row in rows {
        outln!("{}", line(row));
    }
    if rows.is_empty() {
        outln!("(no entry)");
    } else {
        outln!("{} in all", rows.len());
    }
}
