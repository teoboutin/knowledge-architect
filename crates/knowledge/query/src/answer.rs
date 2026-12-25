//! What every command that answers from the record returns.

use crate::model::foundation::{broken_citations, BrokenCitation, CheckedStructure, TreeInputs};
use crate::Manifest;

/// An answer, with the citations that it may lack.
///
/// They come with every answer, whatever was asked. A subject renamed in one component can leave its
/// only caller in another.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Answer<T> {
    /// What was found.
    pub found: T,
    /// The citations of the whole record that do not resolve. A list of references leaves these out.
    pub broken: Vec<BrokenCitation>,
    /// How the project calls `klarch`.
    pub(crate) command: String,
}

impl<T> Answer<T> {
    pub(crate) fn new(
        found: T,
        manifest: &Manifest,
        checked: &CheckedStructure<'_>,
        tree: &TreeInputs,
    ) -> Self {
        Self {
            found,
            broken: broken_citations(checked, tree),
            command: manifest.command().to_string(),
        }
    }
}
