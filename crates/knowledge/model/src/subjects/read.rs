//! Read a register of subjects. Files are collected by their paths first, and the maps then give
//! the order, so that a document missing from its map is still read and reported.
use super::{
    Area, AreaContents, CustomAnnotation, Explanations, GroundingAnnotation, Landmark, Opening,
    StructureProblem, Subject, SubjectInspection, SubjectRegister,
};
use crate::design::{
    marker, sections, DesignDeclaration, DesignHeading, DesignTag, HeadingMeaning, Section,
    TrailingMarker, TrailingMarkers,
};
use crate::entity::{is_entity_id, is_entry_id, Anchors, Kind, Site};
use crate::finding::slashed;
use crate::model::Document;
use crate::records::EntryKey;
use crate::reliance::{DirectReliances, RelianceReason};

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

#[derive(Default)]
struct Observed<'a> {
    map: Option<&'a Document>,
    leaf: Option<&'a Document>,
    children: BTreeMap<String, Observed<'a>>,
}

struct Validation<'a> {
    anchors: &'a Anchors,
    dependencies: DirectReliances,
    // The subjects and declarations of the leaf being read with their line ranges, outermost
    // first.
    owners: Vec<(std::ops::RangeInclusive<u32>, EntryKey)>,
    anchor: &'a str,
    kind: &'a str,
    problems: Vec<StructureProblem>,
    definitions: BTreeMap<EntryKey, Vec<Site>>,
    missing_headings: Vec<Site>,
}

// Every marker that a heading of any register can end in. Add a new one here too. A misplaced
// marker that is missing here passes as part of a title, and one on a heading that Markdown missed
// goes unreported.
const MARKERS: [&str; 5] = ["subject:", "group:", "principle:", "assumption:", "tag:"];

fn navigation<'a>(
    doc: &'a Document,
    lines: &'a [&str],
    prefix: &'a str,
) -> impl Iterator<Item = (u32, &'a str)> {
    doc.parsed.list_items.iter().filter_map(move |&line| {
        let item = lines[line as usize - 1]
            .trim_start()
            .strip_prefix(['-', '+', '*'])?;
        let (id, _) = item
            .trim_start()
            .strip_prefix('`')?
            .strip_prefix(prefix)?
            .split_once('`')?;
        Some((line, id))
    })
}

impl Validation<'_> {
    fn define(&mut self, kind: &str, anchor: &str, id: &str, site: Site) {
        let sites = self
            .definitions
            .entry((Kind::new(kind), anchor.into(), id.into()))
            .or_default();
        if let Some(first) = sites.first() {
            let remedy = if kind.strip_suffix("-area") != Some(self.kind) {
                "give each definition a distinct identifier"
            } else {
                "choose a leaf or a directory for this area"
            };
            self.problems.push(StructureProblem {
                site: site.clone(),
                reason: format!("{kind} {id} already defined at {first}, {remedy}"),
            });
        }
        sites.push(site);
    }

    fn read_dependencies(&mut self, doc: &Document, lines: &[&str]) {
        let owners = std::mem::take(&mut self.owners);
        self.dependencies.observe(doc, self.anchors, lines, |line| {
            owners
                .iter()
                .rev()
                .find(|(range, _)| range.contains(&line))
                .map(|(_, key)| key.clone())
        });
    }

    fn report(&mut self, file: &Path, line: u32, reason: impl Into<String>) {
        self.problems.push(StructureProblem {
            site: Site {
                file: file.into(),
                line,
            },
            reason: reason.into(),
        });
    }

    fn observe<'a>(&mut self, root: &mut Observed<'a>, relative: &Path, doc: &'a Document) {
        let mut node = root;
        for segment in relative.parent().into_iter().flat_map(Path::iter) {
            let name = segment.to_string_lossy();
            if name == "material" {
                return;
            }
            if !is_entity_id(&name) {
                self.report(&doc.rel, 1, format!("invalid area name {name}"));
                return;
            }
            node = node.children.entry(name.into_owned()).or_default();
        }
        // A heading that Markdown missed would fold the next explanation into the one before it,
        // and the register would look complete. Prose that mentions a marker and code examples are
        // left alone.
        for (index, text) in doc.text.lines().enumerate() {
            let line = index as u32 + 1;
            if text.trim_start().starts_with('#')
                && MARKERS.iter().any(|prefix| marker(text, prefix).is_some())
                && doc.parsed.section_starting_at(line).is_none()
                && !doc.parsed.fenced.contains(&line)
                && !doc.parsed.inert.contains(&line)
            {
                self.report(&doc.rel, line, "this declaration opens no Markdown section. Separate the hashes from the title and check surrounding blocks");
            }
        }
        for line in crate::scan::unread_headings(&doc.parsed) {
            self.report(&doc.rel, line, "use a supported hash-prefixed heading");
        }
        if doc.parsed.trouble.is_some() {
            self.report(&doc.rel, 1, "cannot read this document");
            return;
        }
        if relative.file_name().is_some_and(|s| s == "README.md") {
            if node.map.is_some() {
                self.report(&doc.rel, 1, "duplicate area map");
            } else {
                node.map = Some(doc);
            }
        } else if let Some(name) = relative
            .file_stem()
            .and_then(|s| s.to_str())
            .filter(|s| is_entity_id(s))
        {
            let slot = &mut node.children.entry(name.into()).or_default().leaf;
            if slot.is_some() {
                self.report(&doc.rel, 1, "duplicate area file");
            } else {
                *slot = Some(doc);
            }
        } else {
            self.report(
                &doc.rel,
                1,
                "use a lowercase area name with hyphens between words",
            );
        }
    }

    fn map(
        &mut self,
        doc: &Document,
        prefix: &str,
        path: &Path,
        children: &BTreeMap<String, Observed<'_>>,
    ) -> Vec<String> {
        let lines: Vec<_> = doc.text.lines().collect();
        self.read_dependencies(doc, &lines);
        let mut seen = BTreeSet::new();
        let mut order = Vec::new();
        for (line, id) in navigation(doc, &lines, prefix) {
            let name = id.rsplit('/').next().unwrap_or_default();
            if !children.contains_key(name) || slashed(&path.join(name)) != id {
                self.report(
                    &doc.rel,
                    line,
                    format!("{id} is not an immediate child of this map"),
                );
            } else if !seen.insert(name) {
                self.report(&doc.rel, line, format!("list {id} only once"));
            } else {
                order.push(name.to_owned());
            }
        }
        for name in children.keys().filter(|n| !seen.contains(n.as_str())) {
            let id = slashed(&path.join(name));
            self.report(
                &doc.rel,
                1,
                format!("add a map bullet starting with `{prefix}{id}`"),
            );
            // Continue checking the unlisted subtree too.
            order.push(name.clone());
        }
        order
    }
}

struct Reader<'a, H> {
    directory: &'a Path,
    prefix: String,
    landmark: fn(&mut Validation, Site, &Section<'_>, &[&str]) -> H,
}

impl Explanations {
    /// Read the Markdown documents of one anchor under a subject register's home.
    ///
    /// Pass only the files that belong to that anchor. `present` says whether the listing holds
    /// the directory. A present one needs a map even when it holds nothing but material, which
    /// `documents` cannot show. The register `design` needs one even where the directory is absent.
    ///
    /// A subject with no internal heading is no structural problem here. See
    /// `design@model@files-found-first-maps-give-the-order`.
    pub fn read<'a>(
        manifest: &crate::Manifest,
        directory: &Path,
        anchor: &str,
        kind: &str,
        present: bool,
        documents: impl IntoIterator<Item = &'a Document>,
    ) -> SubjectInspection {
        Self::inspect(
            &Anchors::of(manifest, &[] as &[std::path::PathBuf]),
            directory,
            anchor,
            kind,
            present,
            documents,
        )
    }

    pub(crate) fn inspect<'a>(
        anchors: &Anchors,
        directory: &Path,
        anchor: &str,
        kind: &str,
        present: bool,
        documents: impl IntoIterator<Item = &'a Document>,
    ) -> SubjectInspection {
        let mut validation = Validation {
            anchors,
            dependencies: DirectReliances::default(),
            owners: Vec::new(),
            anchor,
            kind,
            problems: Vec::new(),
            definitions: BTreeMap::new(),
            missing_headings: Vec::new(),
        };
        let mut root = Observed::default();
        let mut required = present || kind == "design";
        for doc in documents {
            if let Ok(rel) = doc.rel.strip_prefix(directory) {
                required = true;
                if doc.is_markdown() {
                    validation.observe(&mut root, rel, doc);
                }
            }
        }
        let prefix = format!("{kind}-area@{anchor}@");
        let register = match kind {
            "design" => Self::Design(
                Reader {
                    directory,
                    prefix,
                    landmark: design_heading,
                }
                .read(&mut validation, root, required),
            ),
            "grounding" => Self::Grounding(
                Reader {
                    directory,
                    prefix,
                    landmark: grounding_heading,
                }
                .read(&mut validation, root, required),
            ),
            // Any other kind is read as a register that a project declares, a new built-in one too.
            _ => Self::Custom(
                Reader {
                    directory,
                    prefix,
                    landmark: custom_heading,
                }
                .read(&mut validation, root, required),
            ),
        };
        for problem in &validation.dependencies.problems {
            let reason = match &problem.reason {
                RelianceReason::Elsewhere => "declare reliance only inside a subject",
                RelianceReason::WrongKind(_) => "rely on a subject, a principle or an assumption. Cite anything else, such as a goal or an issue, in prose",
                RelianceReason::NamesItself => "remove the entry’s reliance on itself",
                RelianceReason::NamedTwice(_) => "combine the reasons for this reliance in one declaration",
                // A new `RelianceReason` lands here and gets the advice about spelling.
                _ => "start the line with - `relies-on` and one complete citation in backticks. Indent any explanation on following lines by two spaces",
            };
            validation.problems.push(StructureProblem {
                site: problem.site.clone(),
                reason: reason.into(),
            });
        }
        SubjectInspection {
            dependencies: validation.dependencies,
            register: if validation.problems.is_empty() {
                Ok(register)
            } else {
                Err(validation.problems)
            },
            definitions: validation.definitions,
            missing_headings: validation.missing_headings,
        }
    }
}

impl<H> Reader<'_, H> {
    fn read(
        &self,
        v: &mut Validation,
        root: Observed<'_>,
        required: bool,
    ) -> SubjectRegister<Subject<H>> {
        if !required {
            return SubjectRegister {
                opening: None,
                areas: vec![],
            };
        }
        let (opening, areas) = self.branch(v, Path::new(""), root);
        SubjectRegister { opening, areas }
    }

    fn branch(
        &self,
        v: &mut Validation,
        path: &Path,
        mut node: Observed<'_>,
    ) -> (Option<Opening>, Vec<Area<Subject<H>>>) {
        let (opening, order) = if let Some(doc) = node.map {
            let order = v.map(doc, &self.prefix, path, &node.children);
            (v.opening(doc, &sections(doc), Some(&self.prefix)), order)
        } else {
            v.report(
                &self.directory.join(path).join("README.md"),
                1,
                "introduce this area and list its children in reading order",
            );
            (None, node.children.keys().cloned().collect())
        };
        if let Some(map) = &opening {
            if !path.as_os_str().is_empty() {
                v.define(
                    &format!("{}-area", v.kind),
                    v.anchor,
                    &slashed(path),
                    map.site.clone(),
                );
            }
        }
        let mut areas = Vec::new();
        for name in order {
            let child = node
                .children
                .remove(&name)
                .expect("map order contains each child once");
            let at = path.join(name);
            let id = slashed(&at);
            let (intro, contents) = if let Some(doc) = child.leaf {
                if child.map.is_some() || !child.children.is_empty() {
                    // The area has two layouts. Read the directory too, so that its definitions
                    // are known to whoever repairs this.
                    self.branch(v, &at, child);
                }
                let headings = sections(doc);
                let intro = v.opening(doc, &headings, None);
                if let Some(leaf) = &intro {
                    v.define(
                        &format!("{}-area", v.kind),
                        v.anchor,
                        &id,
                        leaf.site.clone(),
                    );
                }
                let subjects = self.leaf(v, doc, &headings);
                (intro, AreaContents::Subjects(subjects))
            } else {
                let (intro, children) = self.branch(v, &at, child);
                (intro, AreaContents::Subareas(children))
            };
            if let Some(opening) = intro {
                areas.push(Area {
                    path: id,
                    opening,
                    contents,
                });
            }
        }
        (opening, areas)
    }

    fn leaf(
        &self,
        v: &mut Validation,
        doc: &Document,
        headings: &[Section<'_>],
    ) -> Vec<Subject<H>> {
        let lines: Vec<_> = doc.text.lines().collect();
        let mut subjects = Vec::new();
        let site = |line| Site {
            file: doc.rel.clone(),
            line,
        };
        for (i, h) in headings.iter().enumerate().filter(|(_, h)| h.level == 2) {
            let Some((title, id)) = marker(h.text, "subject:").filter(|(_, id)| is_entry_id(id))
            else {
                v.report(&doc.rel, h.line, "end this heading with a subject identifier of at least two hyphen-separated words in backticks, e.g. `subject:clock-offset`");
                continue;
            };
            v.define(v.kind, v.anchor, id, site(h.line));
            v.owners.push((
                h.line..=h.last,
                (Kind::new(v.kind), v.anchor.into(), id.into()),
            ));
            v.title(&doc.rel, h.line, title);
            let landmarks: Vec<_> = headings[i + 1..]
                .iter()
                .take_while(|next| next.line <= h.last)
                .map(|next| (self.landmark)(v, site(next.line), next, &lines))
                .collect();
            if landmarks.is_empty() {
                v.missing_headings.push(site(h.line));
            }
            subjects.push(Subject {
                id: id.into(),
                site: site(h.line),
                last: h.last,
                title: title.into(),
                body: lines[h.line as usize - 1..h.last as usize].join("\n"),
                headings: landmarks,
            });
        }
        v.read_dependencies(doc, &lines);
        subjects
    }
}

impl Validation<'_> {
    fn title(&mut self, file: &Path, line: u32, title: &str) {
        if title.trim().is_empty() {
            self.report(file, line, "give this heading a title");
        }
        for span in title.split('`').skip(1).step_by(2) {
            if MARKERS.iter().any(|p| span.starts_with(p)) {
                self.report(
                    file,
                    line,
                    format!("misplaced or unsupported marker {span}"),
                );
            }
        }
    }

    fn opening(
        &mut self,
        doc: &Document,
        headings: &[Section<'_>],
        map_prefix: Option<&str>,
    ) -> Option<Opening> {
        let Some(title) = headings.first().filter(|h| h.level == 1) else {
            self.report(&doc.rel, 1, "start with a level-one title");
            return None;
        };
        self.title(&doc.rel, title.line, title.text);
        let mut in_subject = false;
        for h in &headings[1..] {
            if h.level == 1 {
                self.report(&doc.rel, h.line, "only the area title uses level one");
            } else if map_prefix.is_some() {
                self.title(&doc.rel, h.line, h.text);
            } else if h.level == 2 {
                in_subject = true;
            } else if !in_subject {
                self.report(&doc.rel, h.line, "put internal headings inside a subject");
            }
        }
        let lines: Vec<_> = doc.text.lines().collect();
        let mut end = headings.get(1).map_or(lines.len(), |h| h.line as usize - 1);
        if let Some(prefix) = map_prefix {
            if let Some((line, _)) = navigation(doc, &lines, prefix).next() {
                end = end.min(line as usize - 1);
            }
        }
        if end < title.line as usize
            || lines[..title.line as usize - 1]
                .iter()
                .any(|l| !l.trim().is_empty())
        {
            self.report(
                &doc.rel,
                1,
                "place the area title before its introduction and navigation",
            );
            return None;
        }
        Some(Opening {
            site: Site {
                file: doc.rel.clone(),
                line: title.line,
            },
            title: title.text.into(),
            introduction: lines[title.line as usize..end].join("\n").trim().into(),
        })
    }
}

/// Declarations open the sections directly inside a subject.
const DECLARATION_LEVEL: u8 = 3;

fn design_heading(
    v: &mut Validation,
    site: Site,
    h: &Section<'_>,
    lines: &[&str],
) -> DesignHeading {
    let TrailingMarkers { title, markers } = TrailingMarkers::read(h.text);
    v.title(&site.file, h.line, title);
    // Of several markers the last sound one wins here. No caller sees it, since the report below
    // withholds the register.
    let mut meaning = HeadingMeaning::Ordinary;
    for (i, marker) in markers.iter().enumerate() {
        if markers[..i].contains(marker) {
            v.report(
                &site.file,
                h.line,
                format!("repeated marker {marker}, keep one"),
            );
            continue;
        }
        if let Some(read) = v.design_marker(&site, h, lines, *marker) {
            meaning = read;
        }
    }
    if let Some((first, other)) = markers
        .split_first()
        .and_then(|(first, rest)| Some((first, rest.iter().find(|m| *m != first)?)))
    {
        v.report(
            &site.file,
            h.line,
            format!(
                "{first} and {other} on one heading. Keep one marker here and move \
                 the passage the other describes under a heading of its own, inside this \
                 section if it qualifies it"
            ),
        );
    }
    DesignHeading {
        site,
        last: h.last,
        level: h.level,
        title: title.into(),
        meaning,
    }
}

impl Validation<'_> {
    /// Report a marker that is wrong here and return the meaning of a sound one. A sound
    /// declaration is defined even when it competes with another marker, so that its name and
    /// place can still be found.
    fn design_marker(
        &mut self,
        site: &Site,
        h: &Section<'_>,
        lines: &[&str],
        marker: TrailingMarker<'_>,
    ) -> Option<HeadingMeaning> {
        let (kind, id) = match marker {
            TrailingMarker::Tag(name) => {
                let tag = DesignTag::named(name);
                if tag.is_none() {
                    let known = DesignTag::ALL.map(|t| format!("tag:{}", t.name()));
                    self.report(
                        &site.file,
                        h.line,
                        format!(
                            "unknown design tag {name}. Use {}, or no tag for an ordinary heading",
                            known.join(" or ")
                        ),
                    );
                }
                return tag.map(HeadingMeaning::Tagged);
            }
            TrailingMarker::Declaration(kind, id) => (kind, id),
        };
        if h.level != DECLARATION_LEVEL {
            self.report(
                &site.file,
                h.line,
                format!(
                    "misplaced marker {marker}. Declare it on a level-three heading, \
                     directly inside the subject"
                ),
            );
            return None;
        }
        if !is_entry_id(id) {
            self.report(
                &site.file,
                h.line,
                format!("invalid {} identifier {id}", kind.name()),
            );
            return None;
        }
        let root = self.anchors.root_name();
        self.define(kind.name(), root, id, site.clone());
        self.owners.push((
            h.line..=h.last,
            (Kind::new(kind.name()), root.into(), id.into()),
        ));
        Some(HeadingMeaning::Declaration(DesignDeclaration {
            kind,
            id: id.into(),
            body: lines[h.line as usize..h.last as usize].join("\n"),
        }))
    }
}

fn grounding_heading(
    v: &mut Validation,
    site: Site,
    h: &Section<'_>,
    _: &[&str],
) -> Landmark<GroundingAnnotation> {
    let (title, annotation) = match marker(h.text, "tag:") {
        Some((title, "applicability")) => (title, GroundingAnnotation::Applicability),
        // Another tag stays in the title, and `title` below reports it.
        _ => (h.text, GroundingAnnotation::Ordinary),
    };
    v.title(&site.file, h.line, title);
    Landmark {
        site,
        title: title.into(),
        last: h.last,
        level: h.level,
        annotation,
    }
}

fn custom_heading(
    v: &mut Validation,
    site: Site,
    h: &Section<'_>,
    _: &[&str],
) -> Landmark<CustomAnnotation> {
    let (title, tag) = marker(h.text, "tag:").map_or((h.text, None), |(t, tag)| (t, Some(tag)));
    let known = DesignTag::Warning.name();
    if let Some(other) = tag.filter(|tag| *tag != known) {
        // The software falls short of an explanation, and the design that applies it says so.
        let elsewhere = if other == DesignTag::ImplementationGap.name() {
            ". Mark the gap in the design subject that applies this explanation"
        } else {
            ""
        };
        v.report(
            &site.file,
            h.line,
            format!(
                "tag:{other} has no meaning in the {} register. Use tag:{known}, or no tag \
                 for an ordinary heading{elsewhere}",
                v.kind
            ),
        );
    }
    v.title(&site.file, h.line, title);
    Landmark {
        site,
        title: title.into(),
        last: h.last,
        level: h.level,
        annotation: if tag == Some(known) {
            CustomAnnotation::Warning
        } else {
            CustomAnnotation::Ordinary
        },
    }
}
