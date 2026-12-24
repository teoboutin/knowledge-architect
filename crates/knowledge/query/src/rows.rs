//! `issues`: the standing entries, one row each.

use std::collections::BTreeSet;
use std::path::Path;
use std::process::ExitCode;

use crate::model::declared::ISSUE_REGISTER;
use crate::model::table::{Anchors, Entities, Kind};
use crate::output::outln;
use crate::Manifest;

#[derive(Clone, Debug, Default)]
/// What `issues` lists.
pub struct IssuesFilter {
    /// Only the entries of this kind.
    pub kind: Option<String>,
    /// Only the entries in this group subdirectory.
    pub group: Option<String>,
    /// An anchor to list, then text every row's id or title must contain.
    pub terms: Vec<String>,
}

/// Every issue entry, one row each. An empty list exits 0, of the project or of one anchor. With a
/// text, a kind or a group it is a search, and exits 1 when no row is left, per `design@cli@exit-code-ladder`.
///
/// # Errors
///
/// An `Err` where the project cannot be read: its root cannot be resolved, or git cannot list
/// it. So is a kind the project does not have, a group that no issue is in, an anchor that never holds
/// issues, and a list that would come out empty while an issue file has no usable identifier. The
/// message carries the reason, and `klarch` reports it with exit 2.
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
    // Kind then id, so entries of one kind read together whatever anchor they sit under.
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

/// The positional arguments of a listing: an anchor, then the text to filter on.
///
/// **The first term is the anchor only when something declares that name**, which is what lets
/// one positional list mean both. A search word that happens to be an anchor name is the one
/// ambiguity, and it is resolved towards the anchor because that is the documented first
/// position; a search for that word alone is written with the anchor before it.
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

/// A table with its header and a closing count. The last two columns hold the long texts and are not
/// padded, since one long title would widen every row.
///
/// The header prints over an empty table too: a listing with no row has to say what it looked
/// for, or a filter that matched nothing reads as a project with nothing in it.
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
