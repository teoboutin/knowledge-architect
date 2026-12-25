//! `id`: whether an id is free.

use std::collections::HashMap;
use std::path::Path;

use crate::model::table::{spelled, Kind};
use crate::{Answer, Manifest};

/// The answer of [`id()`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IdLookup {
    /// Each candidate with what was found, in the order given.
    pub ids: Vec<(String, IdState)>,
}

/// What [`id()`] found for one candidate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IdState {
    /// No entry has it.
    Free,
    /// The citations of the entries that have it, sorted, at least one.
    Taken(Vec<String>),
    /// It is no valid id, so no entry can have it.
    Invalid,
}

impl IdLookup {
    /// Whether every candidate is a free id.
    pub fn all_free(&self) -> bool {
        self.ids.iter().all(|(_, state)| *state == IdState::Free)
    }
}

/// Look up each id: whether it is free, or else every entry that has it.
///
/// Whether a match is a conflict depends on what the caller is naming. Components and locations
/// have no entry of their own, so a free id can still be the name of one. See
/// `design@query@id-lookup-command`.
///
/// `klarch` exits 1 unless [`IdLookup::all_free`]. An id that is taken or not valid does not stop the
/// others from being answered.
///
/// # Errors
///
/// Nothing was answered. `klarch` prints the message and exits 2.
///
/// - `ids` is empty.
/// - The project cannot be read.
/// - One of the first three phases of the check found something. An unread file could define an id,
///   which would then look free.
pub fn id(
    manifest: &Manifest,
    ids: &[String],
    checker: &[&Path],
) -> Result<Answer<IdLookup>, String> {
    if ids.is_empty() {
        return Err("no id to look up".to_string());
    }
    let model = crate::Model::build(manifest, checker).map_err(|e| e.to_string())?;
    let (gathered, checked) = crate::model::foundation::complete_working_tree(manifest, &model)?;
    let by_id = checked.entities().by_id();
    let state = |id: &str| {
        if !crate::model::table::is_entry_id(id) {
            return IdState::Invalid;
        }
        let citations = citations(&by_id, id);
        if citations.is_empty() {
            IdState::Free
        } else {
            IdState::Taken(citations)
        }
    };
    let found = IdLookup {
        ids: ids.iter().map(|id| (id.clone(), state(id))).collect(),
    };
    Ok(Answer::new(found, manifest, &checked, &gathered.inputs()))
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

#[cfg(test)]
mod tests {
    use super::*;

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
