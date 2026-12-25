//! What the recorded entries hold, for the commands that print them: where an entry is defined,
//! what it says and what points at it.
//!
//! The definitions come from the entity table of `path@model@src/entity.rs`, so a listing and a
//! check agree on what an entry is. An entry of a file register is the whole file, an entry of a
//! heading or a subject register is its section, and a working document is its README.
//!
//! Every function here is a pure function of the model.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::entity::{candidate, Anchors, Candidate, Entities, Kind, Site};
use crate::manifest::{Shape, ISSUE_REGISTER, WORK_DIR, WORK_HEADING, WORK_REGISTER};
use crate::model::{Document, Model};
use crate::scan::Observation;

/// How an issue starts. The introduction is given by its lines, so that a caller can take it from
/// the document's text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IssueBody {
    /// Inclusive lines containing the introduction before any further heading.
    Introduction {
        /// First line of introductory prose.
        first: u32,
        /// Last line of introductory prose.
        last: u32,
    },
    /// The first heading is absent or not a title.
    MissingTitle,
    /// No introductory prose precedes the first section or the end of the document.
    MissingIntroduction,
}

impl IssueBody {
    /// Read the start of `doc`. A fence or an HTML comment is no introduction.
    pub fn read(doc: &Document) -> Self {
        let mut headings = doc.observations_of(|what| match what {
            Observation::Heading { level, text } => Some((*level, text.as_str())),
            _ => None,
        });
        let Some((title, (1, _))) = headings.next() else {
            return Self::MissingTitle;
        };
        let next = headings.next();
        let end = next.map_or(u32::MAX, |(line, _)| line);
        let mut prose = (1u32..)
            .zip(doc.text.lines())
            .take_while(|(line, _)| *line < end)
            .filter(|(line, text)| {
                *line > title
                    && !text.trim().is_empty()
                    && !doc.parsed.fenced.contains(line)
                    && !doc.parsed.inert.contains(line)
            })
            .map(|(line, _)| line);
        if let Some(first) = prose.next() {
            return Self::Introduction {
                first,
                last: prose.last().unwrap_or(first),
            };
        }
        Self::MissingIntroduction
    }
}

/// One recorded entry, as a row and as a body.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
    /// The anchor that defines the entry.
    pub anchor: String,
    /// The entry's id, as a reference writes it after the anchor.
    pub id: String,
    /// The entry's title: a file entry's level-one heading, a heading entry's heading text
    /// without its slug. The id where the entry carries neither.
    pub title: String,
    /// Where the entry is defined.
    pub site: Site,
    /// The group subdirectory of a file entry, `None` at an instance's top level and for
    /// every heading entry.
    pub group: Option<String>,
    /// The entry whole: a file's text, or a heading's section.
    pub body: String,
    /// The value of the register's first declared metadata key. `None` where the entry declares
    /// none or its frontmatter was refused, which `registers` reports.
    pub metadata: Option<String>,
    /// An issue entry's `## Supplement`, where it carries one; `None` for every other entry.
    pub supplement: Option<Supplement>,
}

/// The title of the optional last level-two section of an issue entry, which someone judging
/// whether the issue matters to them can skip, per
/// `design@methodology@an-issue-supplement-holds-what-no-verdict-needs`.
pub const SUPPLEMENT_SECTION: &str = "Supplement";

/// Where an issue entry's `## Supplement` opens, and what it cites.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Supplement {
    /// The one-based line of the heading, in the entry's file, which is its body.
    pub line: u32,
    /// Every reference from the heading to the end of the entry, as written, once each, in the
    /// order they appear.
    pub references: Vec<String>,
}

/// Every entry of one register kind, in `(anchor, id)` order. An entry defined in no walked
/// document is left out, since it has no body to give.
pub fn records(model: &Model, anchors: &Anchors, entities: &Entities, kind: &Kind) -> Vec<Record> {
    let by_path: BTreeMap<&Path, &Document> = model
        .documents()
        .iter()
        .map(|d| (d.rel.as_path(), d))
        .collect();
    let mut out = Vec::new();
    for (anchor_name, id, sites) in entities.of_kind(kind) {
        // The first site alone. A second definition is a finding of its own, and a second row would
        // make one entry look like two.
        let Some(site) = sites.first() else { continue };
        let Some(doc) = by_path.get(site.file.as_path()) else {
            continue;
        };
        let shape = anchors
            .by_name(anchor_name)
            .and_then(|a| anchors.home(a, kind))
            .map(|home| home.shape);
        // A new `Shape` falls through to a heading's section, here and in `edges_with_missing`.
        let record = match shape {
            _ if kind.name() == crate::entity::AREA
                || anchors.registers().area_register(kind.name()).is_some() =>
            {
                Record {
                    body: doc.text.clone(),
                    title: heading_text(doc, 1).unwrap_or_else(|| id.to_string()),
                    ..heading_record(anchor_name, id, site, doc)
                }
            }
            _ if shape == Some(Shape::Subject)
                || crate::design::DeclarationKind::named(kind.name()).is_some() =>
            {
                let mut record = heading_record(anchor_name, id, site, doc);
                if let Some((title, _)) = crate::design::marker(&record.title, "") {
                    record.title = title.into();
                }
                record
            }
            Some(Shape::File) => file_record(anchors, kind, anchor_name, id, site, doc),
            // The README represents the whole working document, whose directory gives its id.
            Some(Shape::Document) => Record {
                group: None,
                ..file_record(anchors, kind, anchor_name, id, site, doc)
            },
            _ => heading_record(anchor_name, id, site, doc),
        };
        out.push(record);
    }
    out
}

/// A file register's entry: the file whole.
fn file_record(
    anchors: &Anchors,
    kind: &Kind,
    anchor: &str,
    id: &str,
    site: &Site,
    doc: &Document,
) -> Record {
    let dir = anchors
        .by_name(anchor)
        .and_then(|a| anchors.home(a, kind))
        .map(|home| home.dir);
    let group = dir.and_then(|dir| {
        let inside = doc.rel.strip_prefix(&dir).ok()?;
        let parts: Vec<_> = inside.components().collect();
        (parts.len() > 1).then(|| parts[0].as_os_str().to_string_lossy().into_owned())
    });
    let key = anchors
        .registers()
        .by_name(kind.name())
        .and_then(|r| r.metadata.first())
        .map(|(k, _)| k.clone());
    Record {
        anchor: anchor.to_string(),
        id: id.to_string(),
        title: heading_text(doc, 1).unwrap_or_else(|| id.to_string()),
        site: site.clone(),
        group,
        body: doc.text.clone(),
        metadata: key.and_then(|k| value_of(doc, &k)),
        supplement: (kind.name() == ISSUE_REGISTER)
            .then(|| supplement(anchors, doc))
            .flatten(),
    }
}

/// The line of a document's first level-two heading `Supplement` outside a fence. The cut of
/// `show --without-supplement` and the check that the section comes last must find the same
/// heading, so both use this.
pub fn supplement_heading(doc: &Document) -> Option<u32> {
    doc.observations.iter().find_map(|l| match &l.what {
        Observation::Heading { level: 2, text } if text == SUPPLEMENT_SECTION => Some(l.line),
        _ => None,
    })
}

/// An issue's supplement, with every reference from its heading to the end of the file. A section
/// that follows it is included, and the check reports it.
fn supplement(anchors: &Anchors, doc: &Document) -> Option<Supplement> {
    let line = supplement_heading(doc)?;
    let mut references: Vec<String> = Vec::new();
    for l in doc.observations.iter().filter(|l| l.line > line) {
        let Observation::Span(span) = &l.what else {
            continue;
        };
        let reads = matches!(
            candidate(span, anchors),
            Candidate::Reference { .. } | Candidate::Harness { .. }
        );
        if reads && !references.contains(span) {
            references.push(span.clone());
        }
    }
    Some(Supplement { line, references })
}

/// A heading register's entry: the heading's own section.
fn heading_record(anchor: &str, id: &str, site: &Site, doc: &Document) -> Record {
    let (from, to) = section(doc, site.line);
    Record {
        anchor: anchor.to_string(),
        id: id.to_string(),
        title: strip_slug(&heading_at(doc, from).unwrap_or_else(|| id.to_string())),
        site: site.clone(),
        group: None,
        body: lines(doc, from, to),
        metadata: None,
        supplement: None,
    }
}

impl Record {
    /// The body up to the supplement's heading, or whole where there is none, with no trailing
    /// blank line.
    pub fn before_supplement(&self) -> &str {
        let at = match &self.supplement {
            Some(s) => self
                .body
                .split_inclusive('\n')
                .take(s.line.saturating_sub(1) as usize)
                .map(str::len)
                .sum(),
            None => self.body.len(),
        };
        self.body[..at].trim_end()
    }

    /// The supplement from its heading to the end of the entry. Empty where there is none.
    pub fn supplement_text(&self) -> &str {
        match &self.supplement {
            Some(_) => self.body[self.before_supplement().len()..].trim(),
            None => "",
        }
    }

    /// Whether the entry's id or title holds `needle`, case-insensitively.
    pub fn matches(&self, needle: &str) -> bool {
        let needle = needle.to_lowercase();
        self.id.to_lowercase().contains(&needle) || self.title.to_lowercase().contains(&needle)
    }
}

/// Every site that references an entity, by the entity it names, built in one pass over the model.
///
/// The same grammar decides here and in the check of references what is a reference.
///
/// The key is a kind, an anchor and an id. A harness kind has its owner in place of the anchor. A
/// path is keyed without its trailing slash, since `x` and `x/` name one target. A planned citation
/// is keyed under `planned`, and [`Inbound::of`] adds it to the path it will name.
pub struct Inbound(BTreeMap<(Kind, String, String), Vec<Site>>);

impl Inbound {
    /// Every reference span of every document of the model, keyed by what it names.
    pub fn build(model: &Model, anchors: &Anchors) -> Inbound {
        let mut by_entity: BTreeMap<(Kind, String, String), Vec<Site>> = BTreeMap::new();
        for doc in model.documents() {
            for l in &doc.observations {
                let Observation::Span(span) = &l.what else {
                    continue;
                };
                let (kind, anchor, id) = match candidate(span, anchors) {
                    Candidate::Harness { kind, owner, id } => (kind, owner, id),
                    Candidate::Reference { kind, anchor, id } => {
                        let id = if kind.takes_a_path() {
                            id.trim_end_matches('/')
                        } else {
                            id
                        };
                        (kind, anchor, id)
                    }
                    _ => continue,
                };
                by_entity
                    .entry((kind, anchor.to_string(), id.to_string()))
                    .or_default()
                    .push(Site {
                        file: doc.rel.clone(),
                        line: l.line,
                    });
            }
        }
        Inbound(by_entity)
    }

    /// Every site that references the entity, in document and line order.
    ///
    /// For a path this includes its planned citations, which someone has to convert once the file
    /// exists, per `design@model@planned-path-form`. For a working document it includes the
    /// citations of its headings from other documents, which someone about to retire it needs as
    /// well.
    pub fn of(&self, kind: &Kind, anchor: &str, id: &str) -> Vec<Site> {
        let id = if kind.takes_a_path() {
            id.trim_end_matches('/')
        } else {
            id
        };
        let at = |k: Kind| {
            self.0
                .get(&(k, anchor.to_string(), id.to_string()))
                .cloned()
                .unwrap_or_default()
        };
        let mut out = at(kind.clone());
        if kind.is_path() {
            out.extend(at(Kind::planned()));
        }
        if kind.name() == WORK_REGISTER {
            let own = Path::new(WORK_DIR).join(id);
            let headings = self
                .0
                .iter()
                .filter(|((kind, document, _), _)| kind.name() == WORK_HEADING && document == id);
            out.extend(
                headings
                    .flat_map(|(_, sites)| sites)
                    .filter(|site| !site.file.starts_with(&own))
                    .cloned(),
            );
        }
        out.sort_by(|a, b| (&a.file, a.line).cmp(&(&b.file, b.line)));
        out
    }
}

/// The former label of the scope of a principle or an assumption, recognized only to report what
/// has to be migrated.
pub const RETIRED_CONSTRAINS_LABEL: &str = "**Constrains:**";

/// The former label of a list of premises, recognized only to report what has to be migrated. A
/// premise is declared by a `relies-on` bullet today, per `design@model@relies-on-list`.
pub const RELIES_ON_LABEL: &str = "**Relies on:**";

/// A labelled bullet list written in an entry's body: the label alone on its line, then a bullet
/// list, blank lines allowed between them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LabelledList {
    /// The line of the label.
    pub line: u32,
    /// Each item, in order; empty where no bullet follows the label.
    pub items: Vec<ListItem>,
    /// The first line after the list, in the entry's section, that is not blank, even if it opens a
    /// fence or an HTML comment. `None` where the list is the entry's last block.
    pub followed_by: Option<u32>,
}

/// One item of a [`LabelledList`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListItem {
    /// The line of its bullet.
    pub line: u32,
    /// Its text after the bullet marker, its continuation lines joined by a space, trimmed.
    pub text: String,
}

impl ListItem {
    /// The text inside the item's backticks, if the item is one code span and nothing else.
    pub fn backticked(&self) -> Option<&str> {
        let inner = self.text.strip_prefix('`')?.strip_suffix('`')?;
        (!inner.is_empty() && !inner.contains('`')).then_some(inner)
    }
}

/// Every list labelled `label` in the section of the entry defined at `site`, which is the body
/// [`records`] gives for a heading entry. Empty where the site is in no document of the model.
///
/// The label stands alone on its line, except for HTML comments, and outside every fence and
/// comment. The bullets after it are its items, and blank lines may stand between them. A bullet is
/// `-`, `*` or `+` with a space after it, at most three spaces in. A line that is no bullet
/// continues the item above if it is indented by two spaces or more. It also does if it comes right
/// after a line of the item and opens no heading, quote or ordered list, as Markdown's lazy
/// continuation has it. Any other line ends the list, and so do a thematic break, a fence and a
/// comment.
///
/// A label with no bullet after it gives a list with no item.
pub fn labelled_lists(model: &Model, site: &Site, label: &str) -> Vec<LabelledList> {
    let Some(doc) = model.documents().iter().find(|d| d.rel == site.file) else {
        return Vec::new();
    };
    let (from, to) = section(doc, site.line);
    lists_in(doc, from, to, label)
}

/// Every list labelled `label` in the document at `file`, whatever entry holds it, by the grammar
/// of [`labelled_lists`]. Empty where no document of the model is at `file`.
pub fn labelled_lists_in(model: &Model, file: &Path, label: &str) -> Vec<LabelledList> {
    let Some(doc) = model.documents().iter().find(|d| d.rel == file) else {
        return Vec::new();
    };
    lists_in(doc, 1, doc.text.lines().count() as u32, label)
}

/// The lines a reader could take for the label and that [`labelled_lists`] does not. Such a line
/// opens with the label's words in any case and a colon, inside or outside the bold or without any
/// bold. It may stand in a block quote and have text after the colon. Lines in a fence or an HTML
/// comment are left out. Empty where no document of the model is at `file`.
pub fn near_labels(model: &Model, file: &Path, label: &str) -> Vec<u32> {
    let Some(doc) = model.documents().iter().find(|d| d.rel == file) else {
        return Vec::new();
    };
    let words = label.trim_matches('*').trim_end_matches(':').to_lowercase();
    doc.text
        .lines()
        .enumerate()
        .map(|(i, l)| (i as u32 + 1, l))
        .filter(|(n, _)| !doc.parsed.fenced.contains(n) && !doc.parsed.inert.contains(n))
        .filter(|(_, l)| !is_label(l, label))
        .filter(|(_, l)| {
            let mut text = without_comments(l);
            loop {
                let opened = text.trim_start();
                match opened.strip_prefix('>') {
                    Some(rest) => text = rest.to_string(),
                    None => break,
                }
            }
            let text = text.replace("**", "").replace("__", "").to_lowercase();
            text.trim_start()
                .strip_prefix(&words)
                .is_some_and(|rest| rest.trim_start().starts_with(':'))
        })
        .map(|(n, _)| n)
        .collect()
}

/// Whether `text` is the label `label` alone, an HTML comment on the line removed.
fn is_label(text: &str, label: &str) -> bool {
    without_comments(text).trim() == label
}

/// `text` with every HTML comment that opens and closes on it removed.
fn without_comments(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(open) = rest.find("<!--") {
        let Some(close) = rest[open..].find("-->") else {
            break;
        };
        out.push_str(&rest[..open]);
        rest = &rest[open + close + 3..];
    }
    out.push_str(rest);
    out
}

/// The lists labelled `label` between the lines `from` and `to` of `doc`, by the grammar of
/// [`labelled_lists`].
fn lists_in(doc: &Document, from: u32, to: u32, label: &str) -> Vec<LabelledList> {
    // A fence or an HTML comment ends a list, as it does for a renderer. Reading past one would
    // join two lists into one.
    let raw: Vec<(u32, &str)> = doc
        .text
        .lines()
        .enumerate()
        .map(|(i, l)| (i as u32 + 1, l))
        .filter(|(n, _)| *n >= from && *n <= to)
        .collect();
    let lines: Vec<(u32, Option<&str>)> = raw
        .iter()
        .map(|&(n, l)| {
            let read = !doc.parsed.fenced.contains(&n) && !doc.parsed.inert.contains(&n);
            (n, read.then_some(l))
        })
        .collect();
    let mut out = Vec::new();
    let mut at = 0;
    while at < lines.len() {
        let (line, text) = lines[at];
        at += 1;
        if !text.is_some_and(|t| is_label(t, label)) {
            continue;
        }
        let mut items: Vec<ListItem> = Vec::new();
        // Whether the line before belongs to the last item, so that this one can continue it
        // lazily.
        let mut in_item = false;
        while at < lines.len() {
            let (n, Some(text)) = lines[at] else {
                break;
            };
            if text.trim().is_empty() {
                in_item = false;
                at += 1;
                continue;
            }
            if thematic_break(text) {
                break;
            }
            let lazy = in_item && !interrupts_a_paragraph(text);
            if let Some(item) = bullet(text) {
                items.push(ListItem {
                    line: n,
                    text: item.trim().to_string(),
                });
            } else if let (Some(last), true) = (items.last_mut(), text.starts_with("  ") || lazy) {
                last.text.push(' ');
                last.text.push_str(text.trim());
            } else {
                break;
            }
            in_item = true;
            at += 1;
        }
        // Search the raw text, since a fence or a comment after the list is a block after it too.
        let followed_by = raw[at..]
            .iter()
            .find(|(_, l)| !l.trim().is_empty())
            .map(|&(n, _)| n);
        out.push(LabelledList {
            line,
            items,
            followed_by,
        });
    }
    out
}

/// Whether `text` opens a block that ends a paragraph in Markdown and so cannot continue an item: a
/// heading, a block quote or an ordered list item, at most three spaces in. The caller deals with
/// bullets, thematic breaks, fences and HTML comments.
fn interrupts_a_paragraph(text: &str) -> bool {
    let indent = text.len() - text.trim_start_matches(' ').len();
    if indent > 3 {
        return false;
    }
    let rest = &text[indent..];
    let hashes = rest.len() - rest.trim_start_matches('#').len();
    let heading = (1..=6).contains(&hashes)
        && rest[hashes..]
            .chars()
            .next()
            .is_none_or(|c| c == ' ' || c == '\t');
    let digits = rest.len() - rest.trim_start_matches(|c: char| c.is_ascii_digit()).len();
    let ordered = (1..=9).contains(&digits)
        && (rest[digits..].starts_with(". ") || rest[digits..].starts_with(") "));
    heading || rest.starts_with('>') || ordered
}

/// The text after a bullet marker, at most three spaces in and followed by a space, or `None` where
/// the line opens no bullet. Ask [`thematic_break`] first, since `* * *` opens with a marker and a
/// space.
fn bullet(text: &str) -> Option<&str> {
    let indent = text.len() - text.trim_start_matches(' ').len();
    if indent > 3 {
        return None;
    }
    let rest = &text[indent..];
    ["- ", "* ", "+ "]
        .iter()
        .find_map(|marker| rest.strip_prefix(marker))
}

/// Whether `text` is a thematic break as CommonMark reads one, such as `---` or `* * *`.
fn thematic_break(text: &str) -> bool {
    let indent = text.len() - text.trim_start_matches(' ').len();
    if indent > 3 {
        return false;
    }
    let marks: Vec<char> = text.chars().filter(|c| *c != ' ' && *c != '\t').collect();
    marks.len() >= 3 && ['*', '-', '_'].contains(&marks[0]) && marks.iter().all(|c| *c == marks[0])
}

/// One entry, by the three segments of its reference: its kind, its anchor and its id.
pub type EntryKey = (Kind, String, String);

/// Every edge among the entries of `kinds`: an entry, and an entry of `kinds` it cites.
///
/// A reference counts for the entry whose body holds it, as [`records`] reads bodies. Prose outside
/// every entry yields no edge, and neither does a reference to the entry itself or to one that is
/// not defined. An entry defined twice is read at its first site, which is the one [`records`]
/// prints.
pub fn edges(
    model: &Model,
    anchors: &Anchors,
    entities: &Entities,
    kinds: &[Kind],
) -> BTreeSet<(EntryKey, EntryKey)> {
    edges_with_missing(model, anchors, entities, kinds, |_, _, _| {})
}

/// The edges of [`edges`]. `missing` is called for each reference to an entry of `kinds` that is
/// not defined, at every line that holds one, so that a check can report it.
pub(crate) fn edges_with_missing(
    model: &Model,
    anchors: &Anchors,
    entities: &Entities,
    kinds: &[Kind],
    mut missing: impl FnMut(&EntryKey, EntryKey, Site),
) -> BTreeSet<(EntryKey, EntryKey)> {
    let by_path: BTreeMap<&Path, &Document> = model
        .documents()
        .iter()
        .map(|d| (d.rel.as_path(), d))
        .collect();
    let mut out = BTreeSet::new();
    for kind in kinds {
        for (anchor, id, sites) in entities.of_kind(kind) {
            let Some(site) = sites.first() else { continue };
            let Some(doc) = by_path.get(site.file.as_path()) else {
                continue;
            };
            let shape = anchors
                .by_name(anchor)
                .and_then(|a| anchors.home(a, kind))
                .map(|home| home.shape);
            let (from, to) = match shape {
                Some(Shape::File) | Some(Shape::Document) => (1, u32::MAX),
                _ => section(doc, site.line),
            };
            let citing: EntryKey = (kind.clone(), anchor.to_string(), id.to_string());
            for l in &doc.observations {
                if l.line < from || l.line > to {
                    continue;
                }
                let Observation::Span(span) = &l.what else {
                    continue;
                };
                let Candidate::Reference {
                    kind: k,
                    anchor: a,
                    id: i,
                } = candidate(span, anchors)
                else {
                    continue;
                };
                if !kinds.contains(&k) {
                    continue;
                }
                let cited: EntryKey = (k, a.to_string(), i.to_string());
                if !entities.defines(&cited.0, a, i) {
                    missing(
                        &citing,
                        cited,
                        Site {
                            file: doc.rel.clone(),
                            line: l.line,
                        },
                    );
                } else if cited != citing {
                    out.insert((citing.clone(), cited));
                }
            }
        }
    }
    out
}

/// The inclusive line range of the section holding `line`: from the nearest heading at or above it
/// to the line before the next heading at the same level or shallower.
pub(crate) fn section(doc: &Document, line: u32) -> (u32, u32) {
    // A file entry can start in frontmatter, which is no section. It then covers the whole
    // document.
    match doc.parsed.scope_at(line) {
        Some(scope) if matches!(scope.kind, crate::source::ScopeKind::Section(_)) => {
            (scope.first, scope.last)
        }
        _ => (1, doc.text.lines().count() as u32),
    }
}

/// The text of lines `from..=to`, one-based.
fn lines(doc: &Document, from: u32, to: u32) -> String {
    doc.text
        .lines()
        .skip(from.saturating_sub(1) as usize)
        .take((to.saturating_sub(from) + 1) as usize)
        .collect::<Vec<_>>()
        .join("\n")
}

/// The text of the first heading of `level` in the document.
pub(crate) fn heading_text(doc: &Document, level: u8) -> Option<String> {
    doc.observations.iter().find_map(|l| match &l.what {
        Observation::Heading { level: n, text } if *n == level => Some(text.clone()),
        _ => None,
    })
}

/// The text of the heading on `line`, where one is there.
fn heading_at(doc: &Document, line: u32) -> Option<String> {
    doc.observations.iter().find_map(|l| match &l.what {
        Observation::Heading { text, .. } if l.line == line => Some(text.clone()),
        _ => None,
    })
}

/// A heading's text without the slug that ends it, per `design@model@statement-precedes-the-slug`.
/// A last code span that does not open with `##` stays.
pub(crate) fn strip_slug(text: &str) -> String {
    let trimmed = text.trim_end();
    let Some(inner) = trimmed.strip_suffix('`') else {
        return trimmed.to_string();
    };
    let Some(at) = inner.rfind('`') else {
        return trimmed.to_string();
    };
    if !inner[at + 1..].starts_with("##") {
        return trimmed.to_string();
    }
    inner[..at].trim_end().to_string()
}

/// One frontmatter value of a document, where the block parsed and carries the key.
pub(crate) fn value_of(doc: &Document, key: &str) -> Option<String> {
    doc.parsed
        .frontmatter
        .as_ref()?
        .as_ref()
        .ok()?
        .iter()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v.clone())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifest::Manifest;
    use std::path::PathBuf;

    // The checker reads no string literal of its own source, per
    // `design@check@checker-source-literals-are-data`, so the fixtures here spell their citations
    // whole.

    /// A project whose root component is `a-project`, with one location carrying the issue
    /// register and a declared `reading` register.
    fn anchors() -> Anchors {
        Anchors::declared(&manifest(""))
    }

    /// The declaration of [`anchors`], with `project` added to its `[project]` table.
    fn manifest(project: &str) -> Manifest {
        let text = format!(
            "[project]\nchecker-version = \"fixture\"\nname = \"a-project\"\ncomponents = []\n\
             {project}\n\
             [locations.notes]\npath = \"notes\"\nregisters = [\"issue\", \"reading\"]\n\n\
             [registers.reading]\nscope = \"opt-in\"\nshape = \"file\"\ndir = \"readings\"\n\
             sections = [\"Reading\"]\n\n\
             [walk]\nskip-dirs = []\nskip-files = []\n\n\
             "
        );
        Manifest::parse(Path::new("/nowhere"), &text).expect("a declaration")
    }

    fn rows(docs: Vec<(&str, &str)>, kind: &str) -> Vec<Record> {
        rows_under(docs, kind, &anchors())
    }

    fn rows_under(docs: Vec<(&str, &str)>, kind: &str, anchors: &Anchors) -> Vec<Record> {
        let model = Model::from_documents(
            docs.into_iter()
                .map(|(p, t)| (PathBuf::from(p), t.to_string()))
                .collect(),
        );
        let entities = Entities::build(&model, anchors);
        records(&model, anchors, &entities, &Kind::new(kind))
    }

    /// The text has two level-one headings, since a README read as a section would stop at the
    /// second.
    #[test]
    fn a_working_document_s_record_is_its_readme_whole() {
        let text = "# A milestone\n\nIts plan.\n\n# A second top heading\n\nMore of it.\n";
        let docs = [("docs/work/m-one/README.md", text)];
        let tree: Vec<PathBuf> = docs.iter().map(|(p, _)| PathBuf::from(p)).collect();
        let manifest = Manifest::parse(
            Path::new("/nowhere"),
            "[project]\nhandbook = 'v1'\nchecker-version = \"fixture\"\nname = \"a-project\"\ncomponents = []\n\n\
             [walk]\nskip-dirs = []\nskip-files = []\n\n",
        )
        .expect("a declaration");
        let anchors = Anchors::of(&manifest, &tree);
        let model = Model::from_documents(
            docs.iter()
                .map(|(p, t)| (PathBuf::from(p), t.to_string()))
                .collect(),
        );
        let entities = Entities::build(&model, &anchors);
        let found = records(&model, &anchors, &entities, &Kind::new(WORK_REGISTER));
        assert_eq!(found.len(), 1, "{found:#?}");
        assert_eq!(
            (found[0].anchor.as_str(), found[0].id.as_str()),
            ("a-project", "m-one")
        );
        assert_eq!(found[0].title, "A milestone");
        assert_eq!(found[0].group, None);
        assert_eq!(found[0].body, text);
    }

    #[test]
    fn a_file_entry_is_the_file_whole_and_carries_its_own_metadata() {
        let text = "---\nkind: defect\n---\n# A broken thing\n\n## Summary\n\nIt broke.\n";
        let found = rows(vec![("notes/open-issues/a-broken-thing.md", text)], "issue");
        assert_eq!(found.len(), 1, "{found:#?}");
        assert_eq!(found[0].anchor, "notes");
        assert_eq!(found[0].id, "a-broken-thing");
        assert_eq!(found[0].title, "A broken thing");
        assert_eq!(found[0].metadata.as_deref(), Some("defect"));
        assert_eq!(found[0].group, None);
        assert_eq!(found[0].body, text, "the file whole, frontmatter included");
    }

    /// The text also holds the heading in a fence and at level three, neither of which opens a
    /// supplement. A paragraph line stands right above the real one and must stay in the text
    /// before it. A register other than the issues has no supplement, even with the same section.
    #[test]
    fn an_issue_s_supplement_opens_at_its_heading_outside_a_fence_and_cuts_the_body_there() {
        let text = "---\nkind: defect\n---\n# A broken thing\n\n## Summary\n\nSee `issue@notes@other-thing`.\n\n\
                    ```md\n## Supplement\n```\n\n### Supplement\n\nNot one.\n## Supplement\n\nRuns: \
                    `path@notes@runs.txt`, `issue@notes@other-thing`, `path@notes@runs.txt`, `a@b`, \
                    `skill@knowledge-architect-design`.\n";
        let found = rows(vec![("notes/open-issues/a-broken-thing.md", text)], "issue");
        let supplement = found[0].supplement.as_ref().expect("a supplement");
        assert_eq!(supplement.line, 17, "{text}");
        assert_eq!(
            supplement.references,
            [
                "path@notes@runs.txt",
                "issue@notes@other-thing",
                "skill@knowledge-architect-design"
            ]
            .map(String::from)
            .to_vec()
        );
        assert_eq!(
            found[0].before_supplement(),
            "---\nkind: defect\n---\n# A broken thing\n\n## Summary\n\nSee `issue@notes@other-thing`.\n\n\
             ```md\n## Supplement\n```\n\n### Supplement\n\nNot one."
        );
        assert!(found[0]
            .supplement_text()
            .starts_with("## Supplement\n\nRuns:"));
        assert!(found[0]
            .supplement_text()
            .ends_with("`skill@knowledge-architect-design`."));
        let reading = "# A reading\n\n## Reading\n\nIt reads.\n\n## Supplement\n\nMore.\n";
        let found = rows(vec![("notes/readings/a-reading.md", reading)], "reading");
        assert_eq!(found.len(), 1, "{found:#?}");
        assert_eq!(found[0].supplement, None);
        assert_eq!(found[0].before_supplement(), reading.trim_end());
        assert_eq!(found[0].supplement_text(), "");
    }

    #[test]
    fn an_entry_in_a_group_names_it_and_a_refused_block_leaves_the_kind_unread() {
        let two_kinds = "---\nkind: defect\nkind: todo\n---\n# Two values for one thing\n";
        let found = rows(
            vec![("notes/open-issues/a-group/two-kinds.md", two_kinds)],
            "issue",
        );
        assert_eq!(found.len(), 1, "{found:#?}");
        assert_eq!(found[0].group.as_deref(), Some("a-group"));
        // The block names two kinds and was refused. Showing the first would choose between them.
        assert_eq!(found[0].metadata, None);
    }

    #[test]
    fn a_heading_entry_is_its_own_section_and_loses_the_slug_from_its_title() {
        let home = "# Goals\n\n### The first one `##first-one`\n\nIt fires.\n\n\
                    ### The second one `##second-one`\n\nSomething else.\n";
        let found = rows(vec![("docs/goals.md", home)], "goal");
        assert_eq!(found.len(), 2, "{found:#?}");
        let first = found
            .iter()
            .find(|r| r.id == "first-one")
            .expect("the first");
        assert_eq!(first.title, "The first one");
        assert_eq!(first.site.line, 3);
        // The section stops at the next heading of the same level.
        assert!(first.body.contains("It fires"), "{}", first.body);
        assert!(!first.body.contains("Something else"), "{}", first.body);
        assert!(!first.body.contains("# Goals"), "{}", first.body);
    }

    #[test]
    fn inbound_names_every_site_that_references_the_entity_and_nothing_else() {
        let anchors = anchors();
        let model = Model::from_documents(vec![
            (
                PathBuf::from("docs/design.md"),
                "# Decisions\n\n## A decision `##a-decision`\n\nIt holds.\n".to_string(),
            ),
            (
                PathBuf::from("docs/tripwires.md"),
                "# Tripwires\n\n## One `##tripwire-one`\n\nGuarding `design@a-project@a-decision`.\n"
                    .to_string(),
            ),
            (
                PathBuf::from("README.md"),
                // One reference to the entry, and three that each differ from it in one part of the
                // key.
                "See `design@a-project@a-decision`, `design@a-project@another`, \
                 `design@notes@a-decision` and `tripwire@a-project@a-decision`.\n"
                    .to_string(),
            ),
        ]);
        let sites =
            Inbound::build(&model, &anchors).of(&Kind::new("design"), "a-project", "a-decision");
        assert_eq!(
            sites.iter().map(Site::to_string).collect::<Vec<_>>(),
            vec!["README.md:1", "docs/tripwires.md:5"]
        );
        // The other three on that line name other entities.
        assert_eq!(
            sites
                .iter()
                .filter(|s| s.file.ends_with("README.md"))
                .count(),
            1
        );
        // The definition site is not an inbound reference.
        assert!(!sites.iter().any(|s| s.file.ends_with("design.md")));
    }

    #[test]
    fn a_title_keeps_every_backticked_span_that_is_not_its_slug() {
        assert_eq!(strip_slug("A statement `##the-slug`"), "A statement");
        assert_eq!(
            strip_slug("A statement about `code`"),
            "A statement about `code`"
        );
        assert_eq!(strip_slug("A plain statement"), "A plain statement");
        assert_eq!(strip_slug("`##only-a-slug`"), "");
    }

    #[test]
    fn a_needle_matches_the_id_or_the_title_in_either_case() {
        let found = rows(
            vec![(
                "notes/open-issues/a-broken-thing.md",
                "---\nkind: defect\n---\n# A Broken Thing\n",
            )],
            "issue",
        );
        assert!(found[0].matches("BROKEN"));
        assert!(found[0].matches("a-broken"));
        assert!(
            !found[0].matches("defect"),
            "the kind is a column, not the text"
        );
    }

    /// A bullet three spaces in still belongs to the list. The label in the fence and the list of
    /// the next entry do not belong to this entry.
    #[test]
    fn a_labelled_list_is_read_from_its_entry_s_section_alone() {
        let text = "# Principles\n\n\
                    ### One rule `##one-rule`\n\n\
                    Its argument.\n\n\
                    **Constrains:**\n\n\
                    - `check`\n\n\
                    \x20\x20\x20- `model`,\n\
                    \x20\x20\x20\x20\x20continued\n\n\
                    A paragraph that ends it.\n\n\
                    - `after`\n\n\
                    **Constrains:**\n\n\
                    More prose.\n\n\
                    ```markdown\n**Constrains:**\n- `fenced`\n```\n\n\
                    ### Another rule `##another-rule`\n\n\
                    **Constrains:**\n\n\
                    - `*`\n";
        let model = Model::from_documents(vec![(
            PathBuf::from("docs/principles.md"),
            text.to_string(),
        )]);
        let site = Site {
            file: PathBuf::from("docs/principles.md"),
            line: 3,
        };
        let found = labelled_lists(&model, &site, RETIRED_CONSTRAINS_LABEL);
        let items: Vec<Vec<(u32, &str)>> = found
            .iter()
            .map(|l| l.items.iter().map(|i| (i.line, i.text.as_str())).collect())
            .collect();
        assert_eq!(
            items,
            vec![vec![(9, "`check`"), (11, "`model`, continued")], vec![]],
            "{found:#?}"
        );
        assert_eq!(
            found.iter().map(|l| l.line).collect::<Vec<_>>(),
            vec![7, 18]
        );
        assert_eq!(found[0].items[0].backticked(), Some("check"));
        assert_eq!(found[0].items[1].backticked(), None);
    }

    /// The lists of one principles home holding `text`, read at the entry whose heading is on
    /// line 3.
    fn lists_of(text: &str) -> Vec<LabelledList> {
        let model = Model::from_documents(vec![(
            PathBuf::from("docs/principles.md"),
            text.to_string(),
        )]);
        let site = Site {
            file: PathBuf::from("docs/principles.md"),
            line: 3,
        };
        labelled_lists(&model, &site, RETIRED_CONSTRAINS_LABEL)
    }

    /// The items of each list, as their texts.
    fn texts(lists: &[LabelledList]) -> Vec<Vec<&str>> {
        lists
            .iter()
            .map(|l| l.items.iter().map(|i| i.text.as_str()).collect())
            .collect()
    }

    /// Read past the fence, the bullet after it would join the list. `* * *` and `- - -` look like
    /// bullets.
    #[test]
    fn a_labelled_list_ends_at_a_fence_a_comment_and_a_thematic_break() {
        let fence = "# Principles\n\n### A rule `##a-rule`\n\n**Constrains:**\n\n- `part`\n\n\
                     ```rust\nfn x() {}\n```\n\n- a second list\n";
        assert_eq!(texts(&lists_of(fence)), vec![vec!["`part`"]]);
        for rule in ["* * *", "- - -", "___", "  * * *"] {
            let text = format!(
                "# Principles\n\n### A rule `##a-rule`\n\n**Constrains:**\n\n- `part`\n{rule}\n\
                 - after the break\n"
            );
            assert_eq!(texts(&lists_of(&text)), vec![vec!["`part`"]], "{rule}");
        }
        let comment = "# Principles\n\n### A rule `##a-rule`\n\nIts argument.\n\n<!--\n\
                       **Constrains:**\n\n- `part`\n-->\n";
        assert_eq!(lists_of(comment), Vec::new());
    }

    #[test]
    fn a_labelled_list_takes_each_bullet_marker_and_a_two_space_continuation() {
        let text = "# Principles\n\n### A rule `##a-rule`\n\n**Constrains:**\n\n- `one`\n\
                    * `two`,\n  continued\n+ `three`\n";
        assert_eq!(
            texts(&lists_of(text)),
            vec![vec!["`one`", "`two`, continued", "`three`"]]
        );
    }

    /// A label with its items on the same line is none, and neither is one inside a sentence.
    #[test]
    fn a_label_is_a_line_holding_it_alone() {
        let text = "# Principles\n\n### A rule `##a-rule`\n\n**Constrains:** `part`\n\n\
                    Its **Constrains:** list is below.\n\n- `part`\n";
        assert_eq!(lists_of(text), Vec::new());
    }

    /// A fence or a comment after the list counts as a block. The heading of the next entry does
    /// not.
    #[test]
    fn a_labelled_list_names_the_block_that_follows_it_in_its_entry() {
        let followed = |text: &str| -> Vec<Option<u32>> {
            lists_of(text).iter().map(|l| l.followed_by).collect()
        };
        let last = "# Principles\n\n### A rule `##a-rule`\n\nIts argument.\n\n**Constrains:**\n\n\
                    - `part`\n\n   \n\n### The next rule `##next-rule`\n\nIts body.\n";
        assert_eq!(followed(last), vec![None]);
        let paragraph = "# Principles\n\n### A rule `##a-rule`\n\n**Constrains:**\n\n- `part`\n\n\
                         More argument.\n";
        assert_eq!(followed(paragraph), vec![Some(9)]);
        let fence = "# Principles\n\n### A rule `##a-rule`\n\n**Constrains:**\n\n- `part`\n\n\
                     ```text\nfenced\n```\n";
        assert_eq!(followed(fence), vec![Some(9)]);
        let comment = "# Principles\n\n### A rule `##a-rule`\n\n**Constrains:**\n\n- `part`\n\n\
                       <!-- a note -->\n";
        assert_eq!(followed(comment), vec![Some(9)]);
        let empty = "# Principles\n\n### A rule `##a-rule`\n\n**Constrains:**\n";
        assert_eq!(followed(empty), vec![None]);
    }

    /// Four spaces in, either one continues the item above.
    #[test]
    fn a_bullet_and_a_thematic_break_open_at_most_three_spaces_in() {
        let bullet = "# Principles\n\n### A rule `##a-rule`\n\n**Constrains:**\n\n- `one`\n\
                      \x20\x20\x20\x20- `two`\n";
        assert_eq!(texts(&lists_of(bullet)), vec![vec!["`one` - `two`"]]);
        let rule = "# Principles\n\n### A rule `##a-rule`\n\n**Constrains:**\n\n- `part`\n\
                    \x20\x20\x20\x20* * *\n";
        assert_eq!(texts(&lists_of(rule)), vec![vec!["`part` * * *"]]);
    }

    /// This is Markdown's lazy continuation. A line that opens a block ends the list, and so does a
    /// paragraph after a blank line.
    #[test]
    fn a_line_right_after_an_item_continues_it_unless_it_opens_a_block() {
        let lists = |after: &str| {
            let text = format!(
                "# Principles\n\n### A rule `##a-rule`\n\n**Constrains:**\n\n- `part`\n{after}"
            );
            lists_of(&text)
                .iter()
                .map(|l| {
                    let items: Vec<String> = l.items.iter().map(|i| i.text.clone()).collect();
                    (items, l.followed_by)
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(
            lists("more words\n"),
            vec![(vec!["`part` more words".to_string()], None)]
        );
        for block in [
            "#### A subheading\n",
            "> quoted\n",
            "1. first\n",
            "\nA paragraph.\n",
        ] {
            let ends = lists(block);
            assert_eq!(ends[0].0, vec!["`part`".to_string()], "{block:?}");
            assert!(ends[0].1.is_some(), "{block:?}");
        }
    }

    /// A renderer shows the label alone.
    #[test]
    fn a_label_followed_by_a_comment_alone_is_the_label() {
        let text =
            "# Principles\n\n### A rule `##a-rule`\n\n**Constrains:** <!-- the parts -->\n\n\
                    - `part`\n";
        assert_eq!(texts(&lists_of(text)), vec![vec!["`part`"]]);
    }

    /// The label itself, a sentence with the words further on and a line in a fence are no near
    /// labels.
    #[test]
    fn a_line_a_reader_takes_for_the_label_is_a_near_label() {
        let text = "# Design\n\n### A decision `##a-decision`\n\n\
                    **Relies on**:\n\
                    **Relies On:**\n\
                    > **Relies on:**\n\
                    **Relies on:** `design@a@b`\n\
                    Relies on: plain words\n\
                    **Relies on:**\n\
                    **Relies on:** <!-- a note -->\n\
                    It relies on: nothing here.\n\
                    ```text\n**Relies On:**\n```\n";
        let model =
            Model::from_documents(vec![(PathBuf::from("docs/design.md"), text.to_string())]);
        assert_eq!(
            near_labels(&model, Path::new("docs/design.md"), RELIES_ON_LABEL),
            vec![5, 6, 7, 8, 9]
        );
        assert_eq!(
            labelled_lists_in(&model, Path::new("docs/design.md"), RELIES_ON_LABEL)
                .iter()
                .map(|l| l.line)
                .collect::<Vec<_>>(),
            vec![10, 11]
        );
    }

    #[test]
    fn backticked_takes_one_span_alone() {
        let item = |text: &str| ListItem {
            line: 1,
            text: text.to_string(),
        };
        assert_eq!(item("`check`").backticked(), Some("check"));
        assert_eq!(item("``").backticked(), None);
        assert_eq!(item("`a` `b`").backticked(), None);
        assert_eq!(item("check").backticked(), None);
    }
}
