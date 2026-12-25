//! The headings inside a design subject, and what each one declares.
use crate::entity::Site;
use crate::model::Document;
use crate::scan::Observation;

/// A design subject with typed internal headings.
pub type DesignSubject = crate::subjects::Subject<DesignHeading>;

impl DesignSubject {
    /// The independently addressable passage owning this document line,
    /// including any deeper subsections within the passage.
    pub fn declaration_at(&self, line: u32) -> Option<&DesignDeclaration> {
        self.headings
            .iter()
            .find(|h| h.declaration().is_some() && h.contains(line))
            .and_then(DesignHeading::declaration)
    }

    /// Headings carrying this tag, in source order.
    pub fn tagged(&self, tag: DesignTag) -> impl Iterator<Item = &DesignHeading> {
        self.headings
            .iter()
            .filter(move |h| h.meaning == HeadingMeaning::Tagged(tag))
    }
}

/// A project-wide identity introduced by a level-three heading.
/// Its site, title and extent belong to the heading.
#[derive(Debug, PartialEq, Eq)]
pub struct DesignDeclaration {
    /// Which question this passage answers.
    pub kind: DeclarationKind,
    /// As written, including invalid or duplicate identifiers for diagnosis.
    pub id: String,
    /// Original passage after the heading, including subordinate headings.
    pub body: String,
}

/// Guidance and premises that can be read independently of their host subject.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeclarationKind {
    /// Transferable guidance on a recurring choice.
    Principle,
    /// A condition on which the project relies.
    Assumption,
}

impl DeclarationKind {
    /// Every embedded kind, in publication order. A kind missing here is never recognised.
    pub const ALL: [Self; 2] = [Self::Principle, Self::Assumption];

    /// Identify a project-wide declaration kind by its citation spelling.
    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.name() == name)
    }

    /// The checked citation kind.
    pub fn name(self) -> &'static str {
        match self {
            Self::Principle => "principle",
            Self::Assumption => "assumption",
        }
    }
}

/// One internal heading and its extent, including nested sections.
#[derive(Debug, PartialEq, Eq)]
pub struct DesignHeading {
    /// First line, inclusive.
    pub site: Site,
    /// Last line, inclusive.
    pub last: u32,
    /// Markdown heading level.
    pub level: u8,
    /// Display title without trailing tags.
    pub title: String,
    /// What the author says this section is. An ordinary heading says nothing.
    pub meaning: HeadingMeaning,
}

/// The single meaning of a heading. A section can qualify the one around it
/// through a heading of its own. See `design@knowledge@heading-meanings`.
#[derive(Debug, PartialEq, Eq)]
pub enum HeadingMeaning {
    /// A landmark with no declared meaning.
    Ordinary,
    /// A principle or an assumption, with its own identity.
    Declaration(DesignDeclaration),
    /// A passage a reader can select without knowing its subject.
    Tagged(DesignTag),
}

/// A tag readers can select by.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DesignTag {
    /// An observation that could overturn a premise while the work looks sound.
    Warning,
    /// An agreed design the implementation does not yet meet.
    ImplementationGap,
}

impl DesignTag {
    /// Every tag, in the order they are taught. A tag missing here is never recognised.
    pub const ALL: [Self; 2] = [Self::Warning, Self::ImplementationGap];

    /// Identify a tag by the spelling after `tag:`.
    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|tag| tag.name() == name)
    }

    /// The spelling after `tag:`.
    pub fn name(self) -> &'static str {
        match self {
            Self::Warning => "warning",
            Self::ImplementationGap => "implementation-gap",
        }
    }
}

impl std::fmt::Display for HeadingMeaning {
    /// The marker as authored, or nothing for an ordinary heading.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Ordinary => Ok(()),
            Self::Declaration(d) => write!(f, "{}:{}", d.kind.name(), d.id),
            Self::Tagged(tag) => write!(f, "tag:{}", tag.name()),
        }
    }
}

pub(crate) struct Section<'a> {
    pub(crate) line: u32,
    pub(crate) last: u32,
    pub(crate) level: u8,
    pub(crate) text: &'a str,
}

pub(crate) fn sections(doc: &Document) -> Vec<Section<'_>> {
    doc.observations_of(|what| match what {
        Observation::Heading { level, text } => Some((*level, text.as_str())),
        _ => None,
    })
    .filter_map(|(line, (level, text))| {
        let scope = doc.parsed.section_starting_at(line)?;
        Some(Section {
            line,
            last: scope.last,
            level,
            text,
        })
    })
    .collect()
}

/// The title before the marker that ends `text`, and the marker without `prefix`. `None` where
/// `text` ends in no span with that prefix, or no white space separates the span from the title.
pub(crate) fn marker<'a>(text: &'a str, prefix: &str) -> Option<(&'a str, &'a str)> {
    let (title, span) = text.trim_end().strip_suffix('`')?.rsplit_once('`')?;
    if !title.is_empty() && !title.ends_with(char::is_whitespace) {
        return None;
    }
    Some((title.trim_end(), span.strip_prefix(prefix)?))
}

impl DesignHeading {
    /// The identity this heading introduces, if any.
    pub fn declaration(&self) -> Option<&DesignDeclaration> {
        match &self.meaning {
            HeadingMeaning::Declaration(d) => Some(d),
            HeadingMeaning::Ordinary | HeadingMeaning::Tagged(_) => None,
        }
    }

    /// Whether this line belongs to the section, subsections included.
    pub fn contains(&self, line: u32) -> bool {
        (self.site.line..=self.last).contains(&line)
    }
}

/// The markers ending a heading as the author wrote them. They become a
/// [`HeadingMeaning`] only when there is at most one and it is sound.
/// Diagnostics need the others, including competing ones.
pub(crate) struct TrailingMarkers<'a> {
    pub(crate) title: &'a str,
    /// In source order, including repetitions.
    pub(crate) markers: Vec<TrailingMarker<'a>>,
}

/// One recognised marker with whatever value follows its prefix.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum TrailingMarker<'a> {
    Declaration(DeclarationKind, &'a str),
    Tag(&'a str),
}

impl<'a> TrailingMarkers<'a> {
    /// Reads from the end and stops at the first span that is no marker. A marker written before
    /// that span stays in the title.
    pub(crate) fn read(text: &'a str) -> Self {
        let mut title = text;
        let mut markers = vec![];
        while let Some((before, span)) = marker(title, "") {
            let Some((prefix, value)) = span.split_once(':') else {
                break;
            };
            markers.push(match DeclarationKind::named(prefix) {
                Some(kind) => TrailingMarker::Declaration(kind, value),
                None if prefix == "tag" => TrailingMarker::Tag(value),
                None => break,
            });
            title = before;
        }
        markers.reverse();
        Self { title, markers }
    }
}

impl std::fmt::Display for TrailingMarker<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Declaration(kind, id) => write!(f, "{}:{id}", kind.name()),
            Self::Tag(value) => write!(f, "tag:{value}"),
        }
    }
}

#[cfg(test)]
mod tests;
