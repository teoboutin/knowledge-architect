//! The finding a run of the checker reports: one of phases 1 to 3, which `model` produces, or one
//! of the last phase, which a check of this crate or an extension produces.

use std::fmt;
use std::path::Path;

use super::agents::finding::AgentsFinding;
use super::changelog::finding::ChangelogFinding;
use super::generated::finding::GeneratedFinding;
use super::lists::finding::ListsFinding;
use super::references::finding::ReferencesFinding;
use super::registers::finding::RegistersFinding;
use crate::commands::history::finding::CommitsFinding;
use crate::model::{Custom, Fix, Found, ModelFinding, RenderContext, Source};

/// A finding of a run.
///
/// One variant per family, each wrapping that family's enum in a [`Found`]: `Model` for a finding
/// of phases 1 to 3, one variant per family of the last phase, `Commits` for the findings
/// `commits` raises itself, and `Custom`, which is the extensions'. A consumer reads a finding
/// through [`Finding::source`], [`Finding::texts`], [`Finding::fix`] and [`Finding::custom`], and
/// an extension builds the variant `Custom` alone. Every other variant, and the family enums, are
/// internal, as the text a variant renders is.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Finding {
    /// A finding of phases 1 to 3, or of a reader of `model`.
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
    /// A finding `commits` raises itself.
    Commits(Found<CommitsFinding>),
    /// A finding whose text its producer wrote: an extension's, or one of a family not yet
    /// converted.
    Custom(Custom),
}

/// Apply `$body` to the [`Found`] of any variant of a family, or `$custom` to a [`Custom`], and
/// `$model` to a [`ModelFinding`].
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
            Finding::Commits($found) => $body,
            Finding::Custom($custom) => $on_custom,
        }
    };
}

impl Finding {
    /// Where the finding is, or `None` for a finding with no place.
    pub fn source(&self) -> Option<&Source> {
        by_variant!(self,
            found => found.source.as_ref(),
            finding => finding.source(),
            custom => custom.source.as_ref())
    }

    /// The source, where it is mutable: `commits` sets the commit of each finding of a commit.
    pub fn source_mut(&mut self) -> Option<&mut Source> {
        by_variant!(self,
            found => found.source.as_mut(),
            finding => finding.source_mut(),
            custom => custom.source.as_mut())
    }

    /// What is wrong, and what to do about it, as the run that judged `context`'s tree prints them.
    pub fn texts(&self, context: &RenderContext) -> (String, String) {
        by_variant!(self,
            found => found.kind.texts(context),
            finding => finding.texts(context),
            custom => custom.texts(context))
    }

    /// The finding as its producer wrote it, where it is a [`Custom`], of `model` or of this run.
    pub fn custom(&self) -> Option<&Custom> {
        by_variant!(self,
            _found => None,
            finding => finding.custom(),
            custom => Some(custom))
    }

    /// The file it is in, where its source is a file.
    pub fn path(&self) -> Option<&Path> {
        self.source().and_then(Source::path)
    }

    /// The repair as data, where `check --fix` may apply it.
    pub fn fix(&self) -> Option<&Fix> {
        by_variant!(self,
            found => found.fix.as_ref(),
            finding => finding.fix(),
            custom => custom.fix.as_ref())
    }

    /// Its location as a run prints it, empty for a finding with no place.
    pub fn location(&self) -> String {
        self.source().map(Source::location).unwrap_or_default()
    }

    /// The line it starts at, where it has one.
    pub fn line(&self) -> Option<u32> {
        self.source().and_then(Source::line)
    }

    /// The [`Custom`], where it is mutable: a check that sets a brick of its own finding after it
    /// built it reaches it here, until its family is converted.
    pub(crate) fn custom_mut(&mut self) -> Option<&mut Custom> {
        match self {
            Finding::Custom(custom) => Some(custom),
            _ => None,
        }
    }

    /// The family that produced it, as the `checked:` line names the families.
    pub fn check(&self) -> &'static str {
        match self {
            Finding::Model(finding) => finding.custom().map_or("model", |c| c.check),
            Finding::Agents(_) => "agents",
            Finding::Generated(_) => "generated",
            Finding::Registers(_) => "registers",
            Finding::Lists(_) => "lists",
            Finding::References(_) => "references",
            Finding::Changelog(_) => "changelog",
            Finding::Commits(_) => "commits",
            Finding::Custom(custom) => custom.check,
        }
    }
}

/// The constructors of a [`Custom`] of this crate's families, each family named as its `check`,
/// until `spec@plans@structured-findings` gives each family its variants.
impl Finding {
    /// [`Custom::at`], as a `Finding`.
    pub(crate) fn at(
        check: &'static str,
        name: &'static str,
        file: impl AsRef<Path>,
        line: u32,
        what: impl Into<String>,
        action: impl Into<String>,
    ) -> Self {
        Custom::at(check, name, file, line, what, action).into()
    }

    /// [`Custom::in_file`], as a `Finding`.
    pub(crate) fn in_file(
        check: &'static str,
        name: &'static str,
        file: impl AsRef<Path>,
        what: impl Into<String>,
        action: impl Into<String>,
    ) -> Self {
        Custom::in_file(check, name, file, what, action).into()
    }

    /// [`Custom::of_a_listed_name`], as a `Finding`.
    #[allow(dead_code)]
    pub(crate) fn of_a_listed_name(
        check: &'static str,
        name: &'static str,
        file: &Path,
        what: impl Into<String>,
        action: impl Into<String>,
    ) -> Self {
        Custom::of_a_listed_name(check, name, file, what, action).into()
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
    CommitsFinding => Commits
);

impl From<ModelFinding> for Finding {
    fn from(finding: ModelFinding) -> Self {
        Finding::Model(finding)
    }
}

impl Finding {
    /// The finding's two lines as the run that judged `context`'s tree prints them: its location
    /// and its statement, then its repair. Internal, as the texts are.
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

/// The finding's two lines, rendered for the working tree under the command `klarch`, as
/// [`Finding::rendered`] gives them. Internal, as the texts are.
impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.rendered(&RenderContext::default()))
    }
}
