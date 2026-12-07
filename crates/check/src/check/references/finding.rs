//! The findings of the family `references`: one variant per kind, its bricks as fields, and the texts
//! each renders, per `spec@plans@structured-findings`.
//!
//! Internal, as the text a variant renders is: a consumer reads a finding through
//! [`Finding`](crate::Finding)'s methods, and an extension builds only its `Custom`.
//!
//! **Every variant raised over a span opens its statement with that span in backticks, and keeps
//! it as its brick `span` or `target`**: `commits` identifies a reference finding across two trees
//! by its line and that span. A variant whose statement opens with no span is its own site.
//!
//! **Every variant [`super::super::citation_free::repairs_at`] can reach carries a `level`**, the
//! repair a file's level of `[walk.citation-free]` gives it, which replaces its own repair where
//! it is set: the choice needs the anchors, which the render context does not hold.

use std::hash::{Hash, Hasher};
use std::path::PathBuf;

use crate::check::citation_free::{LevelRefusal, LevelRepair};
use crate::model::resolve::Cause;
use crate::model::slashed;
use crate::model::RenderContext;

/// A finding of the family `references`, one variant per kind.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReferencesFinding {
    /// A reference, or a link's target, that the resolver refuses, reported in the two texts of
    /// its cause.
    Unresolved {
        /// The span, or the link's target, as written.
        span: String,
        /// Why it resolves to nothing.
        cause: Cause,
        /// The document it is written in, which a repair legal at that site alone names.
        file: PathBuf,
        /// Whether it stands in a goals home whose repair replaces the cause's, per
        /// `design@check@goals-home-cites-only-goals-and-root-homes`.
        goals_home: bool,
        /// The repair the file's level gives it.
        level: LevelRepair,
    },
    /// A `rejected` entry no design entry and no principle cites, at its definition site.
    OrphanRejected {
        /// The entry's id.
        id: String,
        /// The anchor that defines it.
        anchor: String,
    },
    /// A span of a known kind with the wrong segments.
    Malformed {
        /// The span as written.
        span: String,
        /// What is wrong with its segments, as the candidate rule says it.
        why: &'static str,
        /// The form to write instead, as the candidate rule names it.
        repair: &'static str,
        /// Whether the span stands in a goals home and its own repair names a form the goals home
        /// refuses, so the goals home's repair replaces it.
        goals_home: bool,
        /// The repair the file's level gives it.
        level: LevelRepair,
    },
    /// A span that opens with an anchor where the kind goes.
    AnchorInKindPosition {
        /// The span as written.
        span: String,
        /// Its first segment.
        head: String,
        /// Every kind's name, comma-separated, as `Anchors::kinds_listed` lists them.
        kinds: String,
        /// Whether it stands in a goals home, whose repair replaces the kind's.
        goals_home: bool,
        /// The repair the file's level gives it.
        level: LevelRepair,
    },
    /// A span shaped like a path, whose first segment names a file or a directory of this tree,
    /// written with no anchor.
    UnanchoredPath {
        /// The span as written; a line suffix or a fragment in it adds the advice to drop it.
        span: String,
        /// Whether the planned form is offered: in a plan document, where nothing at the span's
        /// file exists.
        planned: bool,
        /// Whether it stands in a goals home, whose repair replaces the forms.
        goals_home: bool,
        /// The repair the file's level gives it.
        level: LevelRepair,
    },
    /// A backticked span across a line break.
    WrappedSpan {
        /// The span, joined.
        span: String,
        /// The repair the file's level gives it.
        level: LevelRepair,
    },
    /// A reference in a goals home that is not a goal or a register's home of the root.
    GoalsHomeCitation {
        /// The span as written.
        span: String,
        /// The anchor whose goals home it is.
        owner: String,
        /// The repair the file's level gives it.
        level: LevelRepair,
    },
    /// An id written outside its reference form, in a goals home, that names only entries the
    /// goals home cannot cite.
    UncitableId {
        /// The id as written.
        id: String,
        /// The repair the file's level gives it.
        level: LevelRepair,
    },
    /// A reference written without backticks.
    UnquotedReference {
        /// The token as written.
        token: String,
        /// Whether it stands in a goals home that refuses the form it names, whose repair then
        /// replaces the backticks.
        goals_home: bool,
        /// The repair the file's level gives it.
        level: LevelRepair,
    },
    /// An id the entity table defines, written outside its reference form.
    IdOutsideForm {
        /// The id as written.
        id: String,
        /// How it was written.
        how: IdForm,
        /// The reference form of each entity it names that the document may cite, sorted, one or
        /// more.
        forms: Vec<String>,
        /// The repair the file's level gives it.
        level: LevelRepair,
    },
    /// A relative markdown link in a file that is no navigation home.
    LinkOutsideNavigation {
        /// The link's target, as written.
        target: String,
        /// Whether it stands in a goals home, whose repair replaces the reference form.
        goals_home: bool,
        /// The repair the file's level gives it.
        level: LevelRepair,
    },
    /// A link whose target's spelling is refused before any resolution.
    LinkRefused {
        /// The link's target, as written, its fragment included.
        target: String,
        /// Why the spelling is refused, as `resolve::refused` says it.
        why: &'static str,
        /// Where the refused spelling lands, which decides the repair.
        repair: LinkRepair,
        /// The repair the file's level gives it.
        level: LevelRepair,
    },
    /// A reference that a file's level of `[walk.citation-free]` refuses, which is not resolved.
    RefusedByLevel {
        /// The span as written.
        span: String,
        /// The level, and why it refuses the span.
        refusal: LevelRefusal,
    },
}

/// How an id was written outside its reference form.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum IdForm {
    /// In backticks, alone.
    Bare,
    /// As a plain word.
    Plain,
}

/// Where a refused link's spelling lands, which decides its repair.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum LinkRepair {
    /// Under its file's directory: the same target, written plain relative to the file.
    Beside {
        /// The target relative to the file's directory.
        plain: PathBuf,
        /// Whether the written target names a directory, which the plain spelling keeps.
        directory: bool,
    },
    /// Anywhere else, in a goals home: the goals home's repair.
    GoalsHome,
    /// Anywhere else, or past the root: no link can name it.
    Outside,
}

/// A `Cause` has no hash of its own, so the family hashes each variant by its kind and its span,
/// which equal findings share: two findings that differ only in a brick land in the same bucket,
/// and `Eq` tells them apart.
impl Hash for ReferencesFinding {
    fn hash<H: Hasher>(&self, state: &mut H) {
        std::mem::discriminant(self).hash(state);
        self.site_span().hash(state);
    }
}

/// The repair a finding names in a goals home, the citation check's and an id lint's alike, so
/// that no finding there sends a writer to a reference the citation check refuses.
pub(crate) const GOALS_HOME_REPAIR: &str = "cite a goal or a register's home of the root, or \
     rewrite the sentence so it names no entry, a goal's rewording going through its project's \
     goal-setting; a goal holds whatever it needs in its own words. Never keep the span with its \
     backticks removed";

impl ReferencesFinding {
    /// What is wrong, and what to do about it, as the run that judged `context`'s tree prints
    /// them. No context changes them.
    pub fn texts(&self, _: &RenderContext) -> (String, String) {
        let (what, action) = self.own_texts();
        match self.level().and_then(LevelRepair::text) {
            Some(repair) => (what, repair),
            None => (what, action),
        }
    }

    /// The span or the target the statement opens with, or the id, the token or the entry that
    /// names the finding where it opens with none.
    fn site_span(&self) -> &str {
        use ReferencesFinding::*;
        match self {
            Unresolved { span, .. }
            | Malformed { span, .. }
            | AnchorInKindPosition { span, .. }
            | UnanchoredPath { span, .. }
            | WrappedSpan { span, .. }
            | GoalsHomeCitation { span, .. }
            | RefusedByLevel { span, .. } => span,
            UncitableId { id, .. } | IdOutsideForm { id, .. } | OrphanRejected { id, .. } => id,
            UnquotedReference { token, .. } => token,
            LinkOutsideNavigation { target, .. } | LinkRefused { target, .. } => target,
        }
    }

    /// The repair a file's level gives the finding, where it can carry one.
    fn level(&self) -> Option<&LevelRepair> {
        use ReferencesFinding::*;
        match self {
            Unresolved { level, .. }
            | Malformed { level, .. }
            | AnchorInKindPosition { level, .. }
            | UnanchoredPath { level, .. }
            | WrappedSpan { level, .. }
            | GoalsHomeCitation { level, .. }
            | UncitableId { level, .. }
            | UnquotedReference { level, .. }
            | IdOutsideForm { level, .. }
            | LinkOutsideNavigation { level, .. }
            | LinkRefused { level, .. } => Some(level),
            OrphanRejected { .. } | RefusedByLevel { .. } => None,
        }
    }

    /// The same, where it is mutable: `citation_free::repairs_at` sets it.
    pub(crate) fn level_mut(&mut self) -> Option<&mut LevelRepair> {
        use ReferencesFinding::*;
        match self {
            Unresolved { level, .. }
            | Malformed { level, .. }
            | AnchorInKindPosition { level, .. }
            | UnanchoredPath { level, .. }
            | WrappedSpan { level, .. }
            | GoalsHomeCitation { level, .. }
            | UncitableId { level, .. }
            | UnquotedReference { level, .. }
            | IdOutsideForm { level, .. }
            | LinkOutsideNavigation { level, .. }
            | LinkRefused { level, .. } => Some(level),
            OrphanRejected { .. } | RefusedByLevel { .. } => None,
        }
    }

    /// The two texts before a file's level replaces the repair.
    fn own_texts(&self) -> (String, String) {
        use ReferencesFinding::*;
        match self {
            Unresolved {
                span,
                cause,
                file,
                goals_home,
                ..
            } => {
                if *goals_home {
                    (cause.texts(span).0, GOALS_HOME_REPAIR.to_string())
                } else {
                    cause.texts_at(span, Some(file))
                }
            }
            OrphanRejected { id, anchor } => (
                format!(
                    "the `rejected` entry `{id}` of `{anchor}` is cited by no design entry and no \
                     principle"
                ),
                "cite it from the design head or the principle whose argument covers it, or from \
                 a head of absence that records the decision not to build it; where what it lost \
                 to is an instruction no head states, delete it and name the design and its \
                 reason beside that instruction"
                    .to_string(),
            ),
            Malformed {
                span,
                why,
                repair,
                goals_home,
                ..
            } => (
                format!("`{span}` is malformed: {why}"),
                if *goals_home {
                    GOALS_HOME_REPAIR
                } else {
                    repair
                }
                .to_string(),
            ),
            AnchorInKindPosition {
                span,
                head,
                kinds,
                goals_home,
                ..
            } => {
                (
                    format!("`{span}` opens with `{head}`, an anchor, where the kind goes"),
                    if *goals_home {
                        GOALS_HOME_REPAIR.to_string()
                    } else {
                        format!("prefix the kind, one of {kinds}: a path is written `path@{head}@<path>`")
                    },
                )
            }
            UnanchoredPath {
                span,
                planned,
                goals_home,
                ..
            } => (
                format!("`{span}` is shaped like a path and names no anchor"),
                if *goals_home {
                    GOALS_HOME_REPAIR.to_string()
                } else {
                    unanchored_path_repair(span, *planned)
                },
            ),
            WrappedSpan { span, .. } => (
                format!("`{span}` crosses a line break, so no check reads it as the pointer it is"),
                "keep the span on one line: a line break inside backticks is read as two halves, \
                 and a renderer shows it as a space"
                    .to_string(),
            ),
            GoalsHomeCitation { span, owner, .. } => (
                format!(
                    "`{span}` is cited in the goals home of `{owner}`, which cites only a goal or \
                     a register's home of the project's root"
                ),
                GOALS_HOME_REPAIR.to_string(),
            ),
            UncitableId { id, .. } => (
                format!("`{id}` names an entry this goals home cannot cite"),
                GOALS_HOME_REPAIR.to_string(),
            ),
            UnquotedReference {
                token, goals_home, ..
            } => (
                format!("`{token}` is a reference written without backticks"),
                if *goals_home {
                    GOALS_HOME_REPAIR.to_string()
                } else {
                    format!(
                        "write it in backticks, as `{token}`, so the check reads it; where it \
                         names nothing of this project, rewrite the sentence"
                    )
                },
            ),
            IdOutsideForm { id, how, forms, .. } => id_texts(id, *how, forms),
            LinkOutsideNavigation {
                target, goals_home, ..
            } => (
                format!("`{target}` is linked from a file that is not a navigation home"),
                if *goals_home {
                    GOALS_HOME_REPAIR
                } else {
                    "a relative link is an index row and lives in a README.md or an index.md; in \
                     prose, point with a backticked `path@<anchor>@<path>` reference"
                }
                .to_string(),
            ),
            LinkRefused {
                target,
                why,
                repair,
                ..
            } => (
                format!("the link `{target}` is refused: {why}"),
                match repair {
                    LinkRepair::Beside { plain, directory } => format!(
                        "link as `{}{}{}`, the same target written relative to this file",
                        slashed(plain),
                        if *directory { "/" } else { "" },
                        target.find('#').map_or("", |at| &target[at..])
                    ),
                    LinkRepair::GoalsHome => GOALS_HOME_REPAIR.to_string(),
                    LinkRepair::Outside => "a link reaches only a target under this file's \
                                            directory: point to this one with a backticked \
                                            `path@<anchor>@<path>` reference"
                        .to_string(),
                },
            ),
            RefusedByLevel { span, refusal } => refusal.texts(span),
        }
    }
}

/// The repair of an unanchored path-shaped span outside a goals home: the anchored forms, the
/// planned form where `planned`, and, where the span holds a line suffix or a fragment, which is
/// part of the span but no part of a path reference, whose id is the file, the advice to drop it.
fn unanchored_path_repair(span: &str, planned: bool) -> String {
    let planned = if planned {
        ", or `planned@<anchor>@<path>` for a path the plan's work will create"
    } else {
        ""
    };
    let located = if span.contains([':', '#']) {
        ". A reference names a file: drop the line number or the fragment, and name the function \
         or the heading in prose"
    } else {
        ""
    };
    format!(
        "write `path@<anchor>@<path>`, a path of this project its ignore rules cover included, a \
         directory with its trailing slash, which resolves whether or not it exists, \
         `register@<anchor>@<register>` for a register's home, `path@elsewhere@<path>` for any \
         other path this tree does not hold, with the project's name as its first segment for a \
         file of another project, as `path@elsewhere@<project>/<path>`, or `path@*@<path>` for \
         every component's own copy{planned}{located}"
    )
}

/// The two texts of an id written outside its reference form, naming `forms`, one or more.
fn id_texts(id: &str, how: IdForm, forms: &[String]) -> (String, String) {
    // A slug that is an ordinary word collides with the prose that uses the word, so an entry
    // of any kind, a design head included, is renamed so that its slug is not one, per
    // `design@check@plain-word-lint`. A goal changes only through the owner, per
    // `goal@the-owner-decides`, so its renaming goes through goal-setting, as the goals home's
    // repair says.
    let goal = if forms.iter().any(|f| f.starts_with("goal@")) {
        "; a goal is renamed by the owner, through its project's goal-setting"
    } else {
        ""
    };
    let (written, word) = match how {
        IdForm::Bare => ("in backticks without its kind", String::new()),
        IdForm::Plain => (
            "as a plain word",
            format!(
                "; where the word is meant as an ordinary term, rename what it names so that its \
                 slug is not an ordinary word{goal}"
            ),
        ),
    };
    match forms {
        [form] => (
            format!("`{id}` is written {written}, and names `{form}`"),
            format!("write `{form}`{word}"),
        ),
        _ => (
            format!(
                "`{id}` is written {written}, and {} entries define it",
                forms.len()
            ),
            format!(
                "write the reference meant, one of {}{word}",
                forms
                    .iter()
                    .map(|f| format!("`{f}`"))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        ),
    }
}
