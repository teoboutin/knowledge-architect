//! The mechanical reading of `design@model@a-relies-on-bullet-belongs-to-the-innermost-entry`. Applicability and the
//! strength of the argument play no part in whether a declaration can be read.

mod direct;
pub use direct::{DirectReliance, DirectReliances};

use crate::entity::{candidate, Anchors, Candidate, Kind, Site};
use crate::manifest::{Registers, Shape};
use crate::records::EntryKey;

/// One obstacle to reading a declaration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RelianceProblem {
    /// The offending label or item.
    pub site: Site,
    /// What failed there.
    pub reason: RelianceReason,
}

/// Why the entry has no valid reading of its declared reliance.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RelianceReason {
    /// A recognizable label with unsupported formatting, its line trimmed.
    NearLabel(String),
    /// No subject or declaration surrounds the bullet.
    Elsewhere,
    /// The item text does not consist of a single reference.
    NotAReference(String),
    /// The reference as written, without backticks, names a prohibited kind.
    WrongKind(String),
    /// The declared premise is the declaring entry itself.
    NamesItself,
    /// An earlier item already names this premise.
    NamedTwice(EntryKey),
}

impl Registers {
    /// Whether an author can name an entry of this kind as a direct premise.
    /// A project's own explanations can support an argument as well as ours,
    /// so every register of subjects qualifies.
    pub fn permits_reliance_on(&self, kind: &Kind) -> bool {
        crate::design::DeclarationKind::named(kind.name()).is_some()
            || self
                .by_name(kind.name())
                .is_some_and(|register| register.shape == Shape::Subject)
    }
}

fn reference(span: &str, anchors: &Anchors) -> Option<EntryKey> {
    match candidate(span, anchors) {
        Candidate::Reference { kind, anchor, id } => Some((kind, anchor.into(), id.into())),
        _ => None,
    }
}
