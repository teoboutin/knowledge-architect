//! `worklist --left-out`: the entries of the record a search's selection did not hold, computed
//! from the snapshot `--out` wrote, per #left-out-list-survives of
//! `spec@plans@scoped-record-search`, for the reviewers who label a finding on one of them. It
//! reads no model and no report, so the list is the search's whatever the tree has become since.

use super::format::{parse_searched, snapshot_entries, SHOWN_FILE};
use crate::output::outln;
use std::collections::BTreeSet;
use std::path::Path;
use std::process::ExitCode;

/// Print the left-out list of the work list in `dir`, then its count against the record's, per
/// `WorklistMode::LeftOut`.
pub(super) fn left_out(dir: &Path) -> Result<ExitCode, String> {
    let path = dir.join(SHOWN_FILE);
    let text = std::fs::read_to_string(&path).map_err(|e| {
        format!(
            "{}: {e}: the snapshot `--out` writes cannot be read: give the directory of a work \
             list `--out` wrote",
            path.display()
        )
    })?;
    let (left, record) = left_out_of(&text).map_err(|e| {
        format!(
            "{}{e}: run `--out` again into a new directory",
            path.display()
        )
    })?;
    for reference in &left {
        outln!("{reference}");
    }
    outln!(
        "{} of the record's {record} entries left out of the selection",
        left.len()
    );
    Ok(ExitCode::SUCCESS)
}

/// The left-out list of the snapshot of text `text`, and the count of the record's entries: every
/// entry of the snapshot its account of the search does not list as selected, in the snapshot's
/// order, each entry read as the snapshot's own parse reads it, so that a line `=== ` inside an
/// entry's text counts no entry. `Err` with `:<line>: ` or `: ` and what is wrong, for the caller
/// to put the snapshot's path before, where the account or the entries cannot be parsed.
pub(super) fn left_out_of(text: &str) -> Result<(Vec<String>, usize), String> {
    let searched = parse_searched(text)?;
    let entries = snapshot_entries(text).map_err(|e| format!(": {e}"))?;
    let selected: BTreeSet<&str> = searched.selected.iter().map(String::as_str).collect();
    let left = entries
        .iter()
        .map(|(reference, _)| reference)
        .filter(|r| !selected.contains(r.as_str()))
        .cloned()
        .collect();
    Ok((left, entries.len()))
}
