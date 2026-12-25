//! The finding that a run of the checker reports, and how to read it.

use std::fmt;
use std::path::Path;

use super::agents::finding::AgentsFinding;
use super::changelog::finding::ChangelogFinding;
use super::generated::finding::GeneratedFinding;
use super::lists::finding::ListsFinding;
use super::references::finding::ReferencesFinding;
use super::registers::finding::RegistersFinding;
use super::versions::VersionsFinding;
use crate::commands::history::finding::CommitsFinding;
use crate::model::{Custom, Fix, Found, ModelFinding, RenderContext, Source};

/// A finding of a run.
///
/// Read it through its methods, such as [`Finding::source`], [`Finding::texts`] and
/// [`Finding::fix`]. An extension builds and matches only `Custom`. The other variants, what they
/// hold and every text can change in any release, per
/// `design@knowledge-architect@a-finding-is-an-enum-of-kinds` and
/// `design@knowledge-architect@printed-output-internal-unless-named`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Finding {
    /// A finding of phases 1 to 3, or of a reader in `model`.
    Model(ModelFinding),
    /// A finding of the family `agents`.
    Agents(Found<AgentsFinding>),
    /// A finding of the family `generated`.
    Generated(Found<GeneratedFinding>),
    /// A finding of the family `registers`.
    Registers(Found<RegistersFinding>),
    /// A finding of the family `lists`.
    Lists(Found<ListsFinding>),
    /// A finding of the family `references`.
    References(Found<ReferencesFinding>),
    /// A finding of the family `changelog`.
    Changelog(Found<ChangelogFinding>),
    /// A finding of the family `versions`.
    Versions(Found<VersionsFinding>),
    /// A finding that `commits` raises itself, beside those of the trees it judges.
    Commits(Found<CommitsFinding>),
    /// An extension's finding, with the texts it wrote.
    Custom(Custom),
}

/// Run the first expression on the [`Found`] of any family. The other two are for the variants that
/// hold no `Found`.
macro_rules! by_variant {
    ($finding:expr, $found:ident => $body:expr, $model:ident => $on_model:expr, $custom:ident => $on_custom:expr) => {
        match $finding {
            Finding::Model($model) => $on_model,
            Finding::Agents($found) => $body,
            Finding::Generated($found) => $body,
            Finding::Registers($found) => $body,
            Finding::Lists($found) => $body,
            Finding::References($found) => $body,
            Finding::Changelog($found) => $body,
            Finding::Versions($found) => $body,
            Finding::Commits($found) => $body,
            Finding::Custom($custom) => $on_custom,
        }
    };
}

impl Finding {
    /// Where the finding is, or `None` if it has no place.
    pub fn source(&self) -> Option<&Source> {
        by_variant!(self,
            found => found.source.as_ref(),
            finding => finding.source(),
            custom => custom.source.as_ref())
    }

    /// The same, to change it. `commits` sets the commit here.
    pub fn source_mut(&mut self) -> Option<&mut Source> {
        by_variant!(self,
            found => found.source.as_mut(),
            finding => finding.source_mut(),
            custom => custom.source.as_mut())
    }

    /// What is wrong and what to do about it, for a run over the tree that `context` describes.
    ///
    /// Outside this project, pass `&Default::default()`, which gives the texts of `klarch` over the
    /// working tree. The type of the context is internal.
    pub fn texts(&self, context: &RenderContext) -> (String, String) {
        by_variant!(self,
            found => found.kind.texts(context),
            finding => finding.texts(context),
            custom => custom.texts(context))
    }

    /// The finding as its producer wrote it, if it is a [`Custom`], also one that `model` holds.
    pub fn custom(&self) -> Option<&Custom> {
        by_variant!(self,
            _found => None,
            finding => finding.custom(),
            custom => Some(custom))
    }

    /// The file it is in, if it is in a file.
    pub fn path(&self) -> Option<&Path> {
        self.source().and_then(Source::path)
    }

    /// The repair that `check --fix` can apply, if there is one.
    pub fn fix(&self) -> Option<&Fix> {
        by_variant!(self,
            found => found.fix.as_ref(),
            finding => finding.fix(),
            custom => custom.fix.as_ref())
    }

    /// Its location as a run prints it. Empty if it has no place.
    pub fn location(&self) -> String {
        self.source().map(Source::location).unwrap_or_default()
    }

    /// The line it starts at, if it has one.
    pub fn line(&self) -> Option<u32> {
        self.source().and_then(Source::line)
    }

    /// The name of the check that raised it, as the `checked:` line prints it. It is `model` for
    /// phases 1 to 3, `commits` for a finding that command raises itself, and an extension's own
    /// name for its check.
    pub fn check(&self) -> &'static str {
        match self {
            Finding::Model(finding) => finding.custom().map_or("model", |c| c.check),
            Finding::Agents(_) => "agents",
            Finding::Generated(_) => "generated",
            Finding::Registers(_) => "registers",
            Finding::Lists(_) => "lists",
            Finding::References(_) => "references",
            Finding::Changelog(_) => "changelog",
            Finding::Versions(_) => "versions",
            Finding::Commits(_) => "commits",
            Finding::Custom(custom) => custom.check,
        }
    }
}

impl From<Custom> for Finding {
    fn from(custom: Custom) -> Self {
        Finding::Custom(custom)
    }
}

macro_rules! from_found {
    ($($kind:ty => $variant:ident),*) => {$(
        impl From<Found<$kind>> for Finding {
            fn from(found: Found<$kind>) -> Self {
                Finding::$variant(found)
            }
        }
    )*};
}

from_found!(
    AgentsFinding => Agents,
    GeneratedFinding => Generated,
    RegistersFinding => Registers,
    ListsFinding => Lists,
    ReferencesFinding => References,
    ChangelogFinding => Changelog,
    VersionsFinding => Versions,
    CommitsFinding => Commits
);

impl From<ModelFinding> for Finding {
    fn from(finding: ModelFinding) -> Self {
        Finding::Model(finding)
    }
}

impl Finding {
    /// The finding as a run over the tree that `context` describes prints it, with its location and
    /// what is wrong, then what to do. The text can change in any release. Outside this project,
    /// pass `&Default::default()`.
    pub fn rendered(&self, context: &RenderContext) -> String {
        match self {
            Finding::Model(finding) => finding.rendered(context),
            Finding::Custom(custom) => custom.to_string(),
            _ => {
                let (what, action) = self.texts(context);
                crate::model::finding_lines(self.source(), &what, &action)
            }
        }
    }
}

/// The finding as `klarch` prints it over the working tree. The text can change in any release.
impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.rendered(&RenderContext::default()))
    }
}
