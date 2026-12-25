//! What `[walk.citation-free]` asks of a file, at the level `all` or `entries`, per
//! `design@check@citation-free-paths`.
//!
//! The levels are decided in this module alone. `references::judge_part` calls [`span_finding`]
//! before it resolves a span, because a refused span is not resolved. It calls [`repairs_at`] after
//! each observation, because every other lint still reads the file and only the repair changes.
//! [`installed`] reads the installed copies, which `judge_part` never sees.
//!
//! No repair here may tell the writer to keep the text without its backticks, per
//! `design@knowledge@plain-text-is-no-repair`.

use std::path::Path;

use crate::model::declared::{CitationFree, Level};
use crate::model::document::Observation;
use crate::model::table::{self, Anchors, Candidate};
use crate::model::{Found, Model};
use crate::Finding;
use crate::ReferencesFinding;

/// The repair of every finding in a file at the level `all`, links apart. The writer can name an
/// existing path of the tree only in words there.
const ALL_REPAIR: &str = "rewrite the sentence in words, naming what it points at with \
     no reference and no path in backticks, or write a placeholder in angle brackets, as \
     `<kind>@<anchor>@<id>`, where the sentence illustrates a form: [walk.citation-free] all \
     declares this file free of citations. Never keep the span with its backticks removed";

/// The repair of a link at the level `all`.
const ALL_LINK_REPAIR: &str = "rewrite the link in words, naming what it points at \
     with no link and no reference: [walk.citation-free] all declares this file free of \
     citations";

/// The repair of a link at the level `entries`.
const ENTRIES_LINK_REPAIR: &str = "rewrite the link in words, naming what it points at with no \
     link, or cite only what every installing project holds, as a path under the anchor `*` \
     or `elsewhere`: [walk.citation-free] entries declares this file free of citations \
     of the project's entries and anchors";

/// Added for an id written as a plain word, which often is the ordinary word it spells.
const PLAIN_WORD_RENAME: &str = "; where the word is meant as an ordinary term, rename what it \
     names so that its slug is not an ordinary word, a goal through its project's goal-setting";

/// The repair at the level `entries` of a span it refuses, and of other findings whose own repair
/// would propose one.
const ENTRIES_REPAIR: &str = "rewrite the sentence in words, naming what it points at with no \
     reference, or cite only shared forms: a path under the anchor `*` or `elsewhere`, a \
     register's home under `*`, `register@goal` or `register@work`; where the sentence illustrates a form, \
     write a placeholder in angle brackets, as `<kind>@<anchor>@<id>`. Never keep the span with its backticks removed";

/// The finding on a reference that the file's level refuses. The caller does not resolve that
/// reference. `None` if the level admits it, if the file has no level, or if the span is no
/// complete reference. The caller reports a malformed one itself.
pub(crate) fn span_finding(
    level: Option<Level>,
    candidate: &Candidate,
    rel: &Path,
    line: u32,
    span: &str,
    anchors: &Anchors,
) -> Option<Finding> {
    if !matches!(
        candidate,
        Candidate::Reference { .. } | Candidate::Harness { .. }
    ) {
        return None;
    }
    let refusal = match level? {
        Level::All => LevelRefusal::All,
        Level::Entries => LevelRefusal::Entries(refused_at_entries(candidate, anchors)?),
    };
    let kind = ReferencesFinding::RefusedByLevel {
        span: span.to_string(),
        refusal,
    };
    Some(Found::at(kind, rel, line).into())
}

/// Why a file's level refuses a span, which [`ReferencesFinding::RefusedByLevel`] carries.
///
/// [`ReferencesFinding::RefusedByLevel`]: crate::ReferencesFinding::RefusedByLevel
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LevelRefusal {
    /// The level `all`, which refuses every reference.
    All,
    /// The level `entries`, and why it refuses this one.
    Entries(EntriesRefusal),
}

/// Why the level `entries` refuses a span.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EntriesRefusal {
    /// A section of the project's own root CLAUDE.md, as `instructions@<slug>`.
    InstructionsSection,
    /// A `planned` reference, which only a working document can use.
    Planned,
    /// A path or a register's home under an anchor of this project.
    ProjectAnchor,
    /// An entry of any register.
    ProjectEntry,
}

impl EntriesRefusal {
    /// The clause that follows the span in the finding's statement.
    fn clause(self) -> &'static str {
        match self {
            EntriesRefusal::InstructionsSection => {
                "names a section of this project's root CLAUDE.md"
            }
            EntriesRefusal::Planned => {
                "is a `planned` reference, a form legal only in a working document"
            }
            EntriesRefusal::ProjectAnchor => "names an anchor of this project",
            EntriesRefusal::ProjectEntry => "names an entry of this project",
        }
    }
}

impl LevelRefusal {
    /// What is wrong with `span`, and what to do about it.
    pub(crate) fn texts(self, span: &str) -> (String, String) {
        match self {
            LevelRefusal::All => (
                format!(
                    "`{span}` is a reference, in a file [walk.citation-free] all declares free of \
                     citations"
                ),
                ALL_REPAIR.to_string(),
            ),
            LevelRefusal::Entries(why) => (
                format!(
                    "`{span}` {}, in a file [walk.citation-free] entries declares free of \
                     citations of the project's entries and anchors",
                    why.clause()
                ),
                ENTRIES_REPAIR.to_string(),
            ),
        }
    }
}

/// Why the level `entries` refuses a span, or `None` if it admits it. It admits what means the same
/// in every project, per `design@check@citation-free-paths`.
///
/// A harness kind reaches this function only from a project without a handbook that serves
/// `claude`. A new kind of candidate falls into the last arm and is admitted.
fn refused_at_entries(candidate: &Candidate, anchors: &Anchors) -> Option<EntriesRefusal> {
    match candidate {
        Candidate::Harness { kind, .. } if kind.name() == table::INSTRUCTIONS_KIND => {
            Some(EntriesRefusal::InstructionsSection)
        }
        Candidate::Harness { .. } => None,
        Candidate::Reference { kind, .. } if kind.is_planned() => Some(EntriesRefusal::Planned),
        Candidate::Reference { kind, anchor, id } if kind.is_path() || kind.is_register() => {
            let root_home = kind.is_register() && anchors.registers().is_root_register(id);
            (!table::is_reserved_anchor(anchor) && !root_home)
                .then_some(EntriesRefusal::ProjectAnchor)
        }
        Candidate::Reference { .. } => Some(EntriesRefusal::ProjectEntry),
        _ => None,
    }
}

/// The repair that a file's level sets on a finding, which then replaces the finding's own. The
/// variants of [`ReferencesFinding`] that can get one hold it as `level`.
///
/// [`ReferencesFinding`]: crate::ReferencesFinding
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct LevelRepair {
    /// The repair, or none if the finding keeps its own.
    pub repair: CitationFreeRepair,
    /// Whether to add the advice to rename the entry whose id was written as a plain word.
    pub rename: bool,
}

/// The repair a file's level sets.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CitationFreeRepair {
    /// The finding keeps its own repair.
    #[default]
    None,
    /// The repair at the level `all`.
    All,
    /// The repair of a link at the level `all`.
    AllLink,
    /// The repair at the level `entries`.
    Entries,
    /// The repair of a link at the level `entries`.
    EntriesLink,
}

impl LevelRepair {
    /// The text of the repair, or `None` if the finding keeps its own.
    pub(crate) fn text(&self) -> Option<String> {
        let repair = match self.repair {
            CitationFreeRepair::None => return None,
            CitationFreeRepair::All => ALL_REPAIR,
            CitationFreeRepair::AllLink => ALL_LINK_REPAIR,
            CitationFreeRepair::Entries => ENTRIES_REPAIR,
            CitationFreeRepair::EntriesLink => ENTRIES_LINK_REPAIR,
        };
        let rename = if self.rename { PLAIN_WORD_RENAME } else { "" };
        Some(format!("{repair}{rename}"))
    }
}

/// Replace the repairs of `found`, the findings of one observation, where the file's level would
/// refuse what they propose. Someone who followed such a repair would meet the next finding.
///
/// At the level `all` this holds for every repair. At `entries` three keep their own, since they
/// name nothing the level refuses. One is the repair of a harness reference that names nothing. The
/// others are those of a wrapped span and of a reference without backticks, if the level admits the
/// reference. An observation added later gets the general repair, which can be wrong for it.
pub(crate) fn repairs_at(
    level: Option<Level>,
    what: &Observation,
    anchors: &Anchors,
    found: &mut [Finding],
) {
    let Some(level) = level else {
        return;
    };
    let admitted = |span: &str| {
        let candidate = table::candidate(span, anchors);
        matches!(
            candidate,
            Candidate::Reference { .. } | Candidate::Harness { .. }
        ) && refused_at_entries(&candidate, anchors).is_none()
    };
    let repair = match (level, what) {
        (Level::All, Observation::Link(_)) => CitationFreeRepair::AllLink,
        (Level::All, _) => CitationFreeRepair::All,
        (Level::Entries, Observation::Link(_)) => CitationFreeRepair::EntriesLink,
        (Level::Entries, Observation::Span(span))
            if matches!(table::candidate(span, anchors), Candidate::Harness { .. }) =>
        {
            return;
        }
        (Level::Entries, Observation::WrappedSpan(span)) if admitted(span) => return,
        (Level::Entries, Observation::UnquotedReference { token, .. }) if admitted(token) => {
            return;
        }
        (Level::Entries, _) => CitationFreeRepair::Entries,
    };
    let rename = matches!(what, Observation::PlainWord(_));
    for finding in found.iter_mut() {
        if let Finding::References(found) = finding {
            if let Some(level) = found.kind.level_mut() {
                *level = LevelRepair { repair, rename };
            }
        }
    }
}

/// The findings of the level `entries` in installed copies, per
/// `design@check@installed-files-outside-the-walk`.
///
/// Only spans in backticks are read, and an admitted one is not resolved. The project did not write
/// these files, so no lint applies to them. The level `all` never reaches a copy.
pub(crate) fn installed(model: &Model, free: &CitationFree, anchors: &Anchors) -> Vec<Finding> {
    let mut out = Vec::new();
    for doc in model.installed() {
        let matched = free
            .globs()
            .any(|(level, glob)| level == Level::Entries && glob.matches(&doc.rel));
        if !matched {
            continue;
        }
        for l in &doc.observations {
            let Observation::Span(span) = &l.what else {
                continue;
            };
            let candidate = table::candidate(span, anchors);
            out.extend(span_finding(
                Some(Level::Entries),
                &candidate,
                &doc.rel,
                l.line,
                span,
                anchors,
            ));
        }
    }
    out
}
