//! Landmarks within a recursive design subject.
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
            .find(|h| h.declaration.is_some() && (h.site.line..=h.last).contains(&line))
            .and_then(|h| h.declaration.as_ref())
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
    /// Every embedded kind, in publication order.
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

    fn split(text: &str) -> Option<(&str, Self, &str)> {
        let (title, span) = marker(text, "")?;
        let (name, id) = span.split_once(':')?;
        let kind = Self::named(name)?;
        Some((title, kind, id))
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
    /// Explicit tags in source order, preserving repetitions for diagnostics.
    pub tags: Vec<DesignTag>,
    /// An independent identity when this heading declares guidance or a premise.
    pub declaration: Option<DesignDeclaration>,
}

/// An annotation attached to an internal heading.
#[derive(Debug, PartialEq, Eq)]
pub enum DesignTag {
    /// A risk worth bringing to a reader's attention.
    Warning,
    /// Another approach considered.
    Alternative,
    /// Unrecognised value following the tag prefix.
    Unknown(String),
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

pub(crate) fn marker<'a>(text: &'a str, prefix: &str) -> Option<(&'a str, &'a str)> {
    let (title, span) = text.trim_end().strip_suffix('`')?.rsplit_once('`')?;
    if !title.is_empty() && !title.ends_with(char::is_whitespace) {
        return None;
    }
    Some((title.trim_end(), span.strip_prefix(prefix)?))
}

impl DesignHeading {
    pub(crate) fn read(site: Site, h: &Section<'_>, lines: &[&str], declaration_level: u8) -> Self {
        let mut title = h.text;
        let mut declaration = None;
        if h.level == declaration_level {
            if let Some((before, kind, id)) = DeclarationKind::split(title) {
                title = before;
                declaration = Some(DesignDeclaration {
                    kind,
                    id: id.to_owned(),
                    body: lines[h.line as usize..h.last as usize].join("\n"),
                });
            }
        }
        let mut tags = vec![];
        while let Some((before, tag)) = marker(title, "tag:") {
            tags.push(match tag {
                "warning" => DesignTag::Warning,
                "alternative" => DesignTag::Alternative,
                other => DesignTag::Unknown(other.to_owned()),
            });
            title = before;
        }
        tags.reverse();
        Self {
            site,
            last: h.last,
            level: h.level,
            title: title.to_owned(),
            tags,
            declaration,
        }
    }
}

#[cfg(test)]
mod tests;
