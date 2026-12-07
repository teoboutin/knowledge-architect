//! The finding a run of the checker reports: one of phases 1 to 3, which `model` produces, or one
//! of the last phase, which a check of this crate or an extension produces.

use std::fmt;
use std::path::Path;

use crate::model::{Custom, Fix, ModelFinding, RenderContext, Source};

/// A finding of a run.
///
/// One variant per family of the last phase, each wrapping that family's enum, `Model` for a
/// finding of phases 1 to 3, and `Custom`. Today every finding of the last phase is a [`Custom`]:
/// the families become variants as `spec@plans@structured-findings` converts them, and until then
/// a [`Custom`] names its family as its `check`. A consumer reads a finding through
/// [`Finding::source`], [`Finding::texts`] and [`Finding::custom`], and an extension builds the
/// variant `Custom` alone.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Finding {
    /// A finding of phases 1 to 3, or of a reader of `model`.
    Model(ModelFinding),
    /// A finding whose text its producer wrote: an extension's, or one of a family not yet
    /// converted.
    Custom(Custom),
}

impl Finding {
    /// Where the finding is, or `None` for a finding with no place.
    pub fn source(&self) -> Option<&Source> {
        match self {
            Finding::Model(finding) => finding.source(),
            Finding::Custom(custom) => custom.source.as_ref(),
        }
    }

    /// The source, where it is mutable: `commits` sets the commit of each finding of a commit.
    pub fn source_mut(&mut self) -> Option<&mut Source> {
        match self {
            Finding::Model(finding) => finding.source_mut(),
            Finding::Custom(custom) => custom.source.as_mut(),
        }
    }

    /// What is wrong, and what to do about it, as the run that judged `context`'s tree prints them.
    pub fn texts(&self, context: &RenderContext) -> (String, String) {
        match self {
            Finding::Model(finding) => finding.texts(context),
            Finding::Custom(custom) => custom.texts(context),
        }
    }

    /// The finding as its producer wrote it, where it is a [`Custom`], of `model` or of this run.
    pub fn custom(&self) -> Option<&Custom> {
        match self {
            Finding::Model(finding) => finding.custom(),
            Finding::Custom(custom) => Some(custom),
        }
    }

    /// The file it is in, where its source is a file.
    pub fn path(&self) -> Option<&Path> {
        self.source().and_then(Source::path)
    }

    /// The repair as data, where `check --fix` may apply it.
    pub fn fix(&self) -> Option<&Fix> {
        self.custom().and_then(|c| c.fix.as_ref())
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
            Finding::Model(_) => None,
            Finding::Custom(custom) => Some(custom),
        }
    }

    /// The family that produced it, as the `checked:` line names the families.
    pub fn check(&self) -> &'static str {
        match self {
            Finding::Model(finding) => finding.custom().map_or("model", |c| c.check),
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
