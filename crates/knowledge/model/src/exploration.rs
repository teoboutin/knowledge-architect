//! Which citations of a record name nothing. See `design@knowledge@validity-for-exploration`.

use crate::entity::{candidate, Candidate, Site};
use crate::phases::{CheckedStructure, TreeInputs};
use crate::resolver::{self, Cause};
use crate::scan::Observation;

/// A citation in backticks that does not resolve.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BrokenCitation {
    /// Where it stands.
    pub site: Site,
    /// The citation as written.
    pub text: String,
}

/// Every citation of the record that does not resolve, by file and line.
///
/// A list of references leaves such a place out, since nobody can tell what it was meant for. A command
/// that answers from the record therefore has to say that there are some.
///
/// The checker must report each of these too, because the reader is sent there for the repair.
/// `judge_part` of `path@check@src/check/references.rs` asks the same two functions about the same
/// spans.
pub fn broken_citations(checked: &CheckedStructure<'_>, tree: &TreeInputs) -> Vec<BrokenCitation> {
    let (anchors, entities) = (checked.anchors(), checked.entities());
    let mut broken = Vec::new();
    for doc in checked.model().documents() {
        for located in &doc.observations {
            let (text, wrapped) = match &located.what {
                Observation::Span(text) => (text, false),
                Observation::WrappedSpan(text) => (text, true),
                _ => continue,
            };
            let resolves = match candidate(text, anchors) {
                Candidate::NotOne => true,
                // No list of references holds a citation broken over two lines.
                Candidate::Reference { .. } if wrapped => false,
                Candidate::Reference { kind, anchor, id } => matches!(
                    resolver::reference(&kind, anchor, id, &doc.rel, anchors, entities, tree),
                    // The author of a plan may just have created the file it announced. A lookup of
                    // the file still lists the plan, though one of the register whose home it is does not.
                    Ok(_) | Err(Cause::NowExists { .. })
                ),
                Candidate::Malformed { .. }
                | Candidate::AnchorInKindPosition { .. }
                | Candidate::UnknownKind { .. } => false,
            };
            if !resolves {
                broken.push(BrokenCitation {
                    site: Site {
                        file: doc.rel.clone(),
                        line: located.line,
                    },
                    text: text.clone(),
                });
            }
        }
    }
    broken
}
