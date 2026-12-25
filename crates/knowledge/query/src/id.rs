//! `id`: whether an id is free.

use std::collections::HashMap;
use std::path::Path;
use std::process::ExitCode;

use crate::model::table::{spelled, Kind};
use crate::output::outln;
use crate::Manifest;

/// Print for each id that it is free, or the citation of every entry that has it.
///
/// Whether a match is a conflict depends on what the caller is naming. Components and locations
/// have no entry of their own, so a free id can still be the name of one. See
/// `design@query@id-lookup-command`.
///
/// Exits 0 if every argument is a free id. Exits 1 if one is taken or is no valid id, and still
/// answers the others.
///
/// # Errors
///
/// Nothing was answered. `klarch` prints the message and exits 2.
///
/// - `ids` is empty.
/// - The project cannot be read.
/// - One of the first three phases of the check found something. An unread file could define an id,
///   which would then look free.
pub fn id(manifest: &Manifest, ids: &[String], checker: &[&Path]) -> Result<ExitCode, String> {
    if ids.is_empty() {
        return Err("no id to look up".to_string());
    }
    let model = crate::Model::build(manifest, checker).map_err(|e| e.to_string())?;
    let (_, checked) = crate::model::foundation::complete_working_tree(manifest, &model)?;
    let by_id = checked.entities().by_id();
    let width = ids.iter().map(|i| i.len()).max().unwrap_or(0);
    let mut all_free = true;
    for candidate in ids {
        let pad = " ".repeat(width - candidate.len());
        if !crate::model::table::is_entry_id(candidate) {
            all_free = false;
            outln!("{candidate}{pad}  {}", not_an_id(candidate));
            continue;
        }
        let forms = citations(&by_id, candidate);
        if forms.is_empty() {
            outln!("{candidate}{pad}  free");
            continue;
        }
        all_free = false;
        let indent = " ".repeat(width + 2);
        for (n, form) in forms.iter().enumerate() {
            if n == 0 {
                outln!("{candidate}{pad}  {form}");
            } else {
                outln!("{indent}{form}");
            }
        }
    }
    Ok(if all_free {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

/// The citation of every entry that has this id, sorted. `by_id` comes from
/// [`Entities::by_id`](crate::model::table::Entities::by_id).
pub(crate) fn citations(by_id: &HashMap<&str, Vec<(&Kind, &str)>>, id: &str) -> Vec<String> {
    let mut forms: Vec<String> = by_id
        .get(id)
        .into_iter()
        .flatten()
        .map(|(kind, anchor)| spelled(kind.name(), anchor, id))
        .collect();
    forms.sort();
    forms.dedup();
    forms
}

/// Why `candidate` is refused. Somebody who pasted a whole citation is told what part to give.
fn not_an_id(candidate: &str) -> String {
    // Do not offer the last segment as the id to try, since it may be malformed too. Do not speak
    // of an anchor, since the citation of a goal has none.
    let repair = if candidate.contains('@') {
        "; give the id alone, the part after the last `@`"
    } else {
        ""
    };
    format!("not an id: an id matches [a-z0-9]+(-[a-z0-9]+)+{repair}")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The advice about `@` would puzzle somebody who typed a plain word.
    #[test]
    fn not_an_id_adds_the_repair_for_a_reference_alone() {
        let grammar = "not an id: an id matches [a-z0-9]+(-[a-z0-9]+)+";
        let repair = "; give the id alone, the part after the last `@`";
        assert_eq!(
            not_an_id("design@core-mock@first-head"),
            format!("{grammar}{repair}")
        );
        assert_eq!(not_an_id("goal@top-goal"), format!("{grammar}{repair}"));
        assert_eq!(not_an_id("two"), grammar);
    }

    /// The loop over no id would exit 0, which a script reads as every id being free.
    #[test]
    fn id_refuses_no_id() {
        let text =
            "[project]\nhandbook = 'v1'\nname = \"probe\"\nchecker-version = \"fixture\"\ncomponents = []\n\n\
                    [walk]\nskip-dirs = []\nskip-files = []\n\n[agents]\nharness = []\n";
        let manifest = Manifest::parse(Path::new("/nowhere"), text).expect("the manifest parses");
        assert!(super::id(&manifest, &[], &[]).is_err());
    }
}
