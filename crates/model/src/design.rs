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
    /// Complete section including its heading, as in the generic record view.
    pub body: String,
    /// All internal landmarks in reading order.
    pub headings: Vec<DesignHeading>,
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
            } else if doc.rel == home.readme {
                register.map = Some((doc.rel.clone(), doc.text.clone()));
                let prefix = format!("design-area@{}@", anchor.name);
                let lines: Vec<_> = doc.text.lines().collect();
                let mut end = lines.len();
                for (i, obs) in doc.observations.iter().enumerate() {
                    let index = obs.line as usize - 1;
                    if matches!(obs.what, Observation::Heading { level: 2.., .. }) {
                        end = end.min(index);
                    }
                    let id = match &obs.what {
                        Observation::Span(span) => span.strip_prefix(&prefix),
                        // Legacy maps could navigate to a particular heading.
                        Observation::Link(link) => link
                            .split('#')
                            .next()
                            .unwrap_or_default()
                            .strip_suffix(".md"),
                        _ => None,
                    };
                    if let Some(id) = id {
                        // Older maps put their list directly after the introduction.
                        // A link in ordinary introductory prose need not start a list.
                        let line = lines[index].trim_start();
                        if ["- ", "* ", "+ ", "[", "`"]
                            .iter()
                            .any(|prefix| line.starts_with(prefix))
                        {
                            end = end.min(index);
                        }
                        order.entry(id).or_insert(i);
                    }
                }
                register.introduction = lines[..end].join("\n").trim().to_owned();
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
                .unwrap_or(usize::MAX)
        });
        Some(register)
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
        let title = headings.iter().find(|h| h.level == 1);
        let first = headings.iter().find(|h| matches!(h.level, 2 | 3));
        let before = first.map_or(end, |h| h.line - 1);
        let mut area = Self {
            id,
            site: site(title.map_or(1, |h| h.line)),
            title: title.map(|h| h.text.to_owned()),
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
                    body: lines[h.line as usize - 1..h.last as usize].join("\n"),
                    headings: rest
                        .iter()
                        .take_while(|s| s.line <= h.last)
                        .map(|s| DesignHeading::read(site(s.line), s))
                        .collect(),
                }),
                _ => {}
            }
        }
        area
    }
}

impl DesignHeading {
    fn read(site: Site, h: &Section<'_>) -> Self {
        let mut title = h.text;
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
        }
    }
}

#[cfg(test)]
mod tests;
