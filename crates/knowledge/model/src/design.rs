//! An editor needs to see every subject, including those a citation cannot yet name.

use crate::entity::{Anchor, Anchors, Site};
use crate::records::strip_slug;
use crate::scan::{Observation, SlugSite};
use crate::{model::Document, Model};
use std::collections::BTreeMap;
use std::path::PathBuf;

/// One component's design in reading order. Observations include unfinished definitions.
#[derive(Debug, PartialEq, Eq)]
pub struct DesignRegister {
    /// Component name used in citations.
    pub component: String,
    /// Map path and complete authored directions, when present.
    pub map: Option<(PathBuf, String)>,
    /// Opening text of the map, including its title, before navigation begins.
    pub introduction: String,
    /// Lines introducing each local area in the typed map, including duplicates.
    pub navigation: BTreeMap<String, Vec<u32>>,
    /// Reserved heading markers that did not attach to a group or subsection.
    pub misplaced: Vec<(Site, String)>,
    /// Mapped areas first, then any unlisted documents by path.
    pub areas: Vec<DesignArea>,
    /// Documents the scanner could not read, including the map if applicable.
    pub unreadable: Vec<PathBuf>,
}

/// A document of related subjects.
#[derive(Debug, PartialEq, Eq)]
pub struct DesignArea {
    /// Relative stem with slash separators. A legacy single file has no area name.
    pub id: Option<String>,
    /// Title location, falling back to the start of the document.
    pub site: Site,
    /// First level-one heading.
    pub title: Option<String>,
    /// Level-one headings that would interrupt an existing explanation.
    pub unexpected_titles: Vec<Site>,
    /// Prose preceding the first group or subject.
    pub introduction: String,
    /// Subjects before the first group.
    pub ungrouped: Vec<DesignSubject>,
    /// Explicit level-two groups in source order.
    pub groups: Vec<DesignGroup>,
}

/// One authored subdivision of an area.
#[derive(Debug, PartialEq, Eq)]
pub struct DesignGroup {
    /// Identifier as written, even if malformed.
    pub id: Option<String>,
    /// Location of the group heading.
    pub site: Site,
    /// Display title without the group marker.
    pub title: String,
    /// Prose before this group's first subject.
    pub introduction: String,
    /// All subjects up to the next group.
    pub subjects: Vec<DesignSubject>,
}

/// One explanation, always read whole even when a subsection matched a query.
#[derive(Debug, PartialEq, Eq)]
pub struct DesignSubject {
    /// Slug observed at the end of the heading.
    pub id: Option<String>,
    /// Location of the subject heading.
    pub site: Site,
    /// Heading without its slug.
    pub title: String,
    /// Last source line, inclusive. Group introductions belong to no subject.
    pub last: u32,
    /// Complete section including its heading, as in the generic record view.
    pub body: String,
    /// All internal landmarks in reading order.
    pub headings: Vec<DesignHeading>,
}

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

/// A project-wide identity introduced by a level-four heading.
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
        let kind = [Self::Principle, Self::Assumption]
            .into_iter()
            .find(|kind| kind.name() == name)?;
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

impl DesignRegister {
    /// Observe the design home of a carrier without requiring a valid register.
    pub fn read(model: &Model, anchors: &Anchors, anchor: &Anchor) -> Option<Self> {
        if !anchor.registers.iter().any(|name| name == "design") {
            return None;
        }
        let home = anchor.home_of(anchors.registers().by_name("design")?);
        let mut register = Self {
            component: anchor.name.clone(),
            map: None,
            navigation: BTreeMap::new(),
            misplaced: vec![],
            introduction: String::new(),
            areas: vec![],
            unreadable: vec![],
        };
        let mut order = BTreeMap::new();
        for doc in model.documents() {
            if !(doc.rel == home.file || doc.rel.starts_with(&home.dir))
                || !doc.is_markdown()
                || !anchors.owns_entry(anchor, &doc.rel)
            {
                continue;
            }
            if doc.parsed.trouble.is_some() {
                register.unreadable.push(doc.rel.clone());
                continue;
            }
            register.inspect_headings(doc, doc.rel == home.readme);
            if doc.rel == home.readme {
                register.map = Some((doc.rel.clone(), doc.text.clone()));
                order = register.read_map(doc, anchors.registers().legacy_records());
            } else {
                let id = doc
                    .rel
                    .strip_prefix(&home.dir)
                    .ok()
                    .map(|path| path.with_extension("").to_string_lossy().replace('\\', "/"));
                register.areas.push(DesignArea::read(doc, id));
            }
        }
        register.areas.sort_by(|a, b| a.site.file.cmp(&b.site.file));
        register.areas.sort_by_key(|area| {
            area.id
                .as_deref()
                .and_then(|id| order.get(id))
                .copied()
                .unwrap_or(u32::MAX)
        });
        Some(register)
    }

    // Only the leading item declares order. An incidental reference can occur
    // earlier in the opening, in a description or in a fenced example.
    fn read_map(&mut self, doc: &Document, legacy: bool) -> BTreeMap<String, u32> {
        let prefix = format!("design-area@{}@", self.component);
        let lines: Vec<_> = doc.text.lines().collect();
        let mut end = lines.len();
        let mut order = BTreeMap::new();
        for obs in &doc.observations {
            let index = obs.line as usize - 1;
            if matches!(obs.what, Observation::Heading { level: 2, .. }) {
                end = end.min(index);
            }
            if doc.parsed.fenced.binary_search(&obs.line).is_ok() {
                continue;
            }
            let line = lines[index].trim_start();
            let item = line
                .strip_prefix(['-', '*', '+'])
                .filter(|s| s.starts_with([' ', '\t']))
                .map(str::trim_start);
            let id = match &obs.what {
                Observation::Span(span)
                    if item.is_some_and(|s| s.starts_with(&format!("`{span}`"))) =>
                {
                    let Some(id) = span.strip_prefix(&prefix) else {
                        continue;
                    };
                    let entries = self.navigation.entry(id.to_owned()).or_default();
                    if entries.last() != Some(&obs.line) {
                        entries.push(obs.line);
                    }
                    id
                }
                // Read a simple leading legacy link while converting an old map.
                Observation::Link(link)
                    if legacy
                        && item.unwrap_or(line).starts_with('[')
                        && item
                            .unwrap_or(line)
                            .split_once("](")
                            .is_some_and(|(_, rest)| rest.starts_with(&format!("{link})"))) =>
                {
                    let Some(id) = link
                        .split('#')
                        .next()
                        .unwrap_or_default()
                        .strip_suffix(".md")
                    else {
                        continue;
                    };
                    id
                }
                _ => continue,
            };
            end = end.min(index);
            order.entry(id.to_owned()).or_insert(obs.line);
        }
        self.introduction = lines[..end].join("\n").trim().to_owned();
        order
    }

    fn inspect_headings(&mut self, doc: &Document, map: bool) {
        let mut inside_subject = false;
        for (line, (level, mut title)) in doc.observations_of(|what| match what {
            Observation::Heading { level, text } => Some((*level, text.as_str())),
            _ => None,
        }) {
            if level <= 3 {
                inside_subject = !map && level == 3;
            }
            if level == 2 && !map {
                if let Some((before, _)) = marker(title, "group:") {
                    title = before;
                }
            } else if level >= 4 && inside_subject {
                if level == 4 {
                    if let Some((before, _, _)) = DeclarationKind::split(title) {
                        title = before;
                    }
                }
                while let Some((before, _)) = marker(title, "tag:") {
                    title = before;
                }
            }
            while let Some((_, rest)) = title.split_once('`') {
                let Some((span, tail)) = rest.split_once('`') else {
                    break;
                };
                if span.starts_with("tag:")
                    || span.starts_with("group:")
                    || span.starts_with("principle:")
                    || span.starts_with("assumption:")
                {
                    self.misplaced.push((
                        Site {
                            file: doc.rel.clone(),
                            line,
                        },
                        span.to_owned(),
                    ));
                }
                title = tail;
            }
        }
    }

    /// Every observed subject, including duplicate or absent slugs.
    pub fn subjects(&self) -> impl Iterator<Item = &DesignSubject> {
        self.areas.iter().flat_map(DesignArea::subjects)
    }
}

/// A heading and the one-based inclusive bounds of its section.
struct Section<'a> {
    line: u32,
    last: u32,
    level: u8,
    text: &'a str,
}

fn sections(doc: &Document, end: u32) -> Vec<Section<'_>> {
    let mut headings: Vec<_> = doc
        .observations_of(|what| match what {
            Observation::Heading { level, text } => Some((*level, text.as_str())),
            _ => None,
        })
        .map(|(line, (level, text))| Section {
            line,
            last: end,
            level,
            text,
        })
        .collect();
    headings.sort_by_key(|h| h.line);
    // Each heading closes all preceding sections of its level or deeper.
    let mut last = [end; 7];
    for h in headings.iter_mut().rev() {
        h.last = last[h.level as usize];
        last[h.level as usize..].fill(h.line - 1);
    }
    headings
}

pub(crate) fn marker<'a>(text: &'a str, prefix: &str) -> Option<(&'a str, &'a str)> {
    let (title, span) = text.trim_end().strip_suffix('`')?.rsplit_once('`')?;
    if !title.is_empty() && !title.ends_with(char::is_whitespace) {
        return None;
    }
    Some((title.trim_end(), span.strip_prefix(prefix)?))
}

impl DesignArea {
    /// Subjects in document order across group boundaries.
    pub fn subjects(&self) -> impl Iterator<Item = &DesignSubject> {
        self.ungrouped
            .iter()
            .chain(self.groups.iter().flat_map(|group| &group.subjects))
    }

    fn read(doc: &Document, id: Option<String>) -> Self {
        let lines: Vec<_> = doc.text.lines().collect();
        let end = lines.len() as u32;
        let headings = sections(doc, end);
        let site = |line| Site {
            file: doc.rel.clone(),
            line,
        };
        let intro = |after: u32, last: u32| {
            lines[after as usize..last as usize]
                .join("\n")
                .trim()
                .to_owned()
        };
        let title = headings.first().filter(|h| h.level == 1);
        let first = headings.iter().find(|h| matches!(h.level, 2 | 3));
        let before = first.map_or(end, |h| h.line - 1);
        let mut area = Self {
            id,
            site: site(title.map_or(1, |h| h.line)),
            title: title.map(|h| h.text.to_owned()),
            unexpected_titles: headings
                .iter()
                .skip(1)
                .filter(|h| h.level == 1)
                .map(|h| site(h.line))
                .collect(),
            introduction: intro(title.map_or(0, |h| h.line.min(before)), before),
            ungrouped: vec![],
            groups: vec![],
        };
        let slugs: BTreeMap<_, _> = doc
            .observations_of(|what| match what {
                Observation::SlugDef {
                    id,
                    site: SlugSite::Heading(3),
                } => Some(id),
                _ => None,
            })
            .collect();
        let mut subjects = &mut area.ungrouped;
        for (i, h) in headings.iter().enumerate() {
            let rest = &headings[i + 1..];
            match h.level {
                2 => {
                    let (title, id) = marker(h.text, "group:")
                        .map_or((h.text, None), |(title, id)| (title, Some(id.to_owned())));
                    let last = rest
                        .iter()
                        .take_while(|s| s.line <= h.last)
                        .find(|s| s.level == 3)
                        .map_or(h.last, |s| s.line - 1);
                    area.groups.push(DesignGroup {
                        id,
                        site: site(h.line),
                        title: title.to_owned(),
                        introduction: intro(h.line, last),
                        subjects: vec![],
                    });
                    subjects = &mut area.groups.last_mut().unwrap().subjects;
                }
                3 => subjects.push(DesignSubject {
                    id: slugs.get(&h.line).copied().cloned(),
                    title: strip_slug(h.text),
                    site: site(h.line),
                    last: h.last,
                    body: lines[h.line as usize - 1..h.last as usize].join("\n"),
                    headings: rest
                        .iter()
                        .take_while(|s| s.line <= h.last)
                        .map(|s| DesignHeading::read(site(s.line), s, &lines))
                        .collect(),
                }),
                _ => {}
            }
        }
        area
    }
}

impl DesignHeading {
    fn read(site: Site, h: &Section<'_>, lines: &[&str]) -> Self {
        let mut title = h.text;
        let mut declaration = None;
        if h.level == 4 {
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
