//! The findings of the family `references` and their texts, per
//! `design@knowledge-architect@a-finding-is-an-enum-of-kinds`.
//!
//! The variants can change in any release. Outside this project, read a finding through the methods
//! of [`Finding`](crate::Finding).
//!
//! Give a new variant a `level`, unless [`super::super::citation_free::repairs_at`] can never reach
//! it. A file's level of `[walk.citation-free]` replaces the repair there.

use std::path::PathBuf;

use crate::check::citation_free::{LevelRefusal, LevelRepair};
use crate::model::resolve::Cause;
use crate::model::slashed;
use crate::model::RenderContext;

/// A finding of the family `references`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum ReferencesFinding {
    /// A reference, or the target of a link, that the resolver refuses.
    Unresolved {
        /// The span, or the link's target, as written.
        span: String,
        /// Why it resolves to nothing.
        cause: Cause,
        /// The document it is written in. Some repairs are legal in that document only.
        file: PathBuf,
        /// Whether the repair of the goals home replaces the cause's, per
        /// `design@check@goals-home-cites-only-goals-and-root-homes`.
        goals_home: bool,
        /// The repair the file's level gives it.
        level: LevelRepair,
    },
    /// A span with a known kind and the wrong segments.
    Malformed {
        /// The span as written.
        span: String,
        /// What is wrong with its segments.
        why: &'static str,
        /// The form to write instead.
        repair: &'static str,
        /// Whether the repair of the goals home replaces `repair`, which would propose a form
        /// refused there.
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
        /// The names of every kind, comma-separated.
        kinds: String,
        /// Whether it stands in a goals home, which has its own repair.
        goals_home: bool,
        /// The repair the file's level gives it.
        level: LevelRepair,
    },
    /// A span that reads as a citation except for its first word, which is no kind.
    UnknownKind {
        /// The span as written.
        span: String,
        /// Its first segment.
        head: String,
        /// The names of every kind, comma-separated.
        kinds: String,
        /// Whether it stands in a goals home, which has its own repair.
        goals_home: bool,
        /// The repair the file's level gives it.
        level: LevelRepair,
    },
    /// A span shaped like a path and without an anchor, whose first segment exists in this tree.
    UnanchoredPath {
        /// The span as written. If it has a line number or a fragment, the repair says to drop it.
        span: String,
        /// Whether to offer the planned form. It is legal only in a working document, for a path
        /// that does not exist.
        planned: bool,
        /// Whether it stands in a goals home, which has its own repair.
        goals_home: bool,
        /// The repair the file's level gives it.
        level: LevelRepair,
    },
    /// A span in backticks that crosses a line break.
    WrappedSpan {
        /// The two halves, joined.
        span: String,
        /// The repair the file's level gives it.
        level: LevelRepair,
    },
    /// A reference in a goals home to something other than a goal or a register's home of the root.
    GoalsHomeCitation {
        /// The span as written.
        span: String,
        /// The anchor that keeps the goals home.
        owner: String,
        /// The repair the file's level gives it.
        level: LevelRepair,
    },
    /// An entry's id without its reference form, in a goals home that may not cite that entry.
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
        /// Whether it stands in a goals home that refuses this reference. Backticks would not help
        /// there.
        goals_home: bool,
        /// The repair the file's level gives it.
        level: LevelRepair,
    },
    /// An entry's id, written without its reference form.
    IdOutsideForm {
        /// The id as written.
        id: String,
        /// How it was written.
        how: IdForm,
        /// The reference to each entry it can mean here, sorted. There is at least one.
        forms: Vec<String>,
        /// The repair the file's level gives it.
        level: LevelRepair,
    },
    /// A relative Markdown link in a file that is no place for navigation.
    LinkOutsideNavigation {
        /// The link's target, as written.
        target: String,
        /// Whether it stands in a goals home, which has its own repair.
        goals_home: bool,
        /// The repair the file's level gives it.
        level: LevelRepair,
    },
    /// A link whose target is spelled in a way no link may use.
    LinkRefused {
        /// The target as written, with its fragment.
        target: String,
        /// Why the spelling is refused.
        why: &'static str,
        /// What to write instead.
        repair: LinkRepair,
        /// The repair the file's level gives it.
        level: LevelRepair,
    },
    /// A reference that the file's level of `[walk.citation-free]` refuses. It has not been
    /// resolved.
    RefusedByLevel {
        /// The span as written.
        span: String,
        /// The level, and why it refuses the span.
        refusal: LevelRefusal,
    },
}

/// How an id was written without its reference form.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum IdForm {
    /// In backticks, alone.
    Bare,
    /// As a plain word.
    Plain,
}

/// What to write in place of a refused link.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum LinkRepair {
    /// A link in this file may name the target, spelled like this.
    Relative {
        /// The target relative to the file's directory. It can climb.
        plain: PathBuf,
        /// Whether the target names a directory. The new spelling must keep that claim.
        directory: bool,
    },
    /// No link here may name the target, and the file is in a goals home, which has its own repair.
    GoalsHome,
    /// The target lies in another working document, to be cited by this reference.
    WorkingDocument(String),
    /// No link can be offered, because the target lies above the root, outside the working document
    /// or is the file's own directory. The repair is a `path` citation.
    PathCitation,
}

/// The repair of every finding in a goals home whose own would propose a citation refused there.
pub(crate) const GOALS_HOME_REPAIR: &str = "cite a goal or a register's home of the root, or \
     rewrite the sentence so it names no entry, and ask the owner before you change what a goal \
     says; a goal holds whatever it needs in its own words. Never keep the span with its \
     backticks removed";

impl ReferencesFinding {
    /// What is wrong and what to do about it. The context changes nothing here.
    pub fn texts(&self, _: &RenderContext) -> (String, String) {
        let (what, action) = self.own_texts();
        match self.level().and_then(LevelRepair::text) {
            Some(repair) => (what, repair),
            None => (what, action),
        }
    }

    /// What the finding is about, as written in the document. `commits` recognises the same place
    /// in two trees by this text and the line, so it must not depend on the tree.
    pub(crate) fn site_span(&self) -> &str {
        use ReferencesFinding::*;
        match self {
            Unresolved { span, .. }
            | Malformed { span, .. }
            | AnchorInKindPosition { span, .. }
            | UnknownKind { span, .. }
            | UnanchoredPath { span, .. }
            | WrappedSpan { span, .. }
            | GoalsHomeCitation { span, .. }
            | RefusedByLevel { span, .. } => span,
            UncitableId { id, .. } | IdOutsideForm { id, .. } => id,
            UnquotedReference { token, .. } => token,
            LinkOutsideNavigation { target, .. } | LinkRefused { target, .. } => target,
        }
    }

    /// The repair a file's level gives the finding, if it can carry one.
    fn level(&self) -> Option<&LevelRepair> {
        use ReferencesFinding::*;
        match self {
            Unresolved { level, .. }
            | Malformed { level, .. }
            | AnchorInKindPosition { level, .. }
            | UnknownKind { level, .. }
            | UnanchoredPath { level, .. }
            | WrappedSpan { level, .. }
            | GoalsHomeCitation { level, .. }
            | UncitableId { level, .. }
            | UnquotedReference { level, .. }
            | IdOutsideForm { level, .. }
            | LinkOutsideNavigation { level, .. }
            | LinkRefused { level, .. } => Some(level),
            RefusedByLevel { .. } => None,
        }
    }

    /// The same, for `citation_free::repairs_at` to set.
    pub(crate) fn level_mut(&mut self) -> Option<&mut LevelRepair> {
        use ReferencesFinding::*;
        match self {
            Unresolved { level, .. }
            | Malformed { level, .. }
            | AnchorInKindPosition { level, .. }
            | UnknownKind { level, .. }
            | UnanchoredPath { level, .. }
            | WrappedSpan { level, .. }
            | GoalsHomeCitation { level, .. }
            | UncitableId { level, .. }
            | UnquotedReference { level, .. }
            | IdOutsideForm { level, .. }
            | LinkOutsideNavigation { level, .. }
            | LinkRefused { level, .. } => Some(level),
            RefusedByLevel { .. } => None,
        }
    }

    /// The two texts, before a file's level replaces the repair.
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
            UnknownKind {
                span,
                head,
                kinds,
                goals_home,
                ..
            } => (
                format!("`{span}` opens with `{head}`, which is no kind"),
                if *goals_home {
                    GOALS_HOME_REPAIR.to_string()
                } else {
                    format!(
                        "for a citation, write the kind, one of {kinds}; for anything else, put a \
                         placeholder in angle brackets for one of its parts"
                    )
                },
            ),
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
                    "a relative link may stand in a README.md, an index.md or a file of a \
                     working document; here, point with a backticked `path@<anchor>@<path>` \
                     reference"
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
                    LinkRepair::Relative { plain, directory } => format!(
                        "link as `{}{}{}`, the same target written relative to this file",
                        slashed(plain),
                        if *directory { "/" } else { "" },
                        target.find('#').map_or("", |at| &target[at..])
                    ),
                    LinkRepair::GoalsHome => GOALS_HOME_REPAIR.to_string(),
                    LinkRepair::WorkingDocument(form) => {
                        format!("cite it as `{form}`, and name a file inside it in prose")
                    }
                    LinkRepair::PathCitation => {
                        "cite it as `path@<anchor>@<path>` in backticks, or as \
                         `path@elsewhere@<project>/<path>` if it belongs to another project"
                            .to_string()
                    }
                },
            ),
            RefusedByLevel { span, refusal } => refusal.texts(span),
        }
    }
}

/// The repair of a path without an anchor, outside a goals home. A line number or a fragment is no
/// part of a path reference, so the text also says to drop it.
fn unanchored_path_repair(span: &str, planned: bool) -> String {
    let planned = if planned {
        ", or `planned@<anchor>@<path>` for a path the work will create"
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

/// The texts for an id without its reference form. `forms` has at least one.
fn id_texts(id: &str, how: IdForm, forms: &[String]) -> (String, String) {
    // Only the owner renames a goal, per `goal@owners-get-the-project-they-intend`. Without this, an
    // agent could edit the goal to get rid of the finding.
    let goal = if forms.iter().any(|f| f.starts_with("goal@")) {
        "; ask the owner before you rename a goal"
    } else {
        ""
    };
    let (written, word) = match how {
        // The sentence may be about another entry that had the id and is gone. Following the
        // citation would then make it false. The text says "another" because in a commit message
        // the entry offered can be the one the commit removes, and citing it is right.
        IdForm::Bare => (
            "in backticks without its kind",
            "; if the sentence is about another entry that had this id and was removed, say so in \
             words and cite what replaced it, if anything did"
                .to_string(),
        ),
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
