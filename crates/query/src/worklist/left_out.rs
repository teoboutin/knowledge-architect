//! `worklist --left-out`: the entries of the record a search's selection did not hold, computed
//! from the snapshot `--out` wrote, per #left-out-list-survives of `spec@plans@scoped-record-search`, for
//! the reviewers who label a finding on one of them. It reads no model and no report, so the list
//! is the search's whatever the tree has become since.

use super::format::{parse_searched, parse_snapshot, Searched, SHOWN_FILE};
use crate::output::outln;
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
    let searched = parse_searched(&text).map_err(|e| format!("{}{e}", path.display()))?;
    let snapshot = parse_snapshot(&text).map_err(|e| format!("{}: {e}", path.display()))?;
    let record: Vec<&str> = text
        .lines()
        .filter_map(|l| l.strip_prefix("=== "))
        .filter(|r| snapshot.contains_key(*r))
        .collect();
    let left = left_out_of(&record, &searched);
    for reference in &left {
        outln!("{reference}");
    }
    outln!(
        "{} of the record's {} entries left out of the selection",
        left.len(),
        record.len()
    );
    Ok(ExitCode::SUCCESS)
}

/// The references of `record`, in its order, that `searched` does not list as selected.
pub(super) fn left_out_of<'a>(record: &[&'a str], searched: &Searched) -> Vec<&'a str> {
    let selected: std::collections::BTreeSet<&str> =
        searched.selected.iter().map(String::as_str).collect();
    record
        .iter()
        .copied()
        .filter(|r| !selected.contains(*r))
        .collect()
}
