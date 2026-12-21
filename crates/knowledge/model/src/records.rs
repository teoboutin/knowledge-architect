//! What the recorded entries hold, for the commands that print them.
//!
//! `show`, `issues` and `tripwires` all ask the same three questions of an entity: where it is
//! defined, what it says, and what points at it. This module answers them over the entity table
//! `path@model@src/entity.rs` builds, so a listing reads the same definition sites
//! every check resolves against and no command holds a second notion of what an entry is.
//!
//! **A file register's entry is its file; a heading register's entry is its section.** That is
//! the whole of the difference between the two shapes here: the body of the first is the file's
//! text, and the body of the second is the heading line through to the next heading at or above
//! its level. A Directory register's entry, and a plan document, is its README's file.
//!
//! Nothing here reads the filesystem or spawns a process. The last-change column a listing
//! prints comes from `git::last_changed`, which `issues` of `query` calls beside these; every function
//! here is a pure function of the model, so a test states its project as text.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::entity::{candidate, Anchors, Candidate, Entities, Kind, Site};
use crate::manifest::{Registers, Shape, ISSUE_REGISTER, REJECTED_REGISTER, TRIPWIRE_REGISTER};
use crate::model::{Document, Model};
use crate::scan::Observation;

/// How an issue starts, independent of whether the project accepts older records.
/// Preserve source lines so a caller can retrieve the introduction from the document.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IssueBody {
    /// Inclusive lines containing the introduction before any further heading.
    Introduction {
        /// First line of introductory prose.
        first: u32,
        /// Last line of introductory prose.
        last: u32,
    },
    /// A leading Summary section. During migration the checker verifies the old Details structure.
    LegacySummary,
    /// The first heading is absent or not a title.
    MissingTitle,
    /// No introductory prose precedes the first section or the end of the document.
    MissingIntroduction,
}

impl IssueBody {
    /// Inspect the same headings and prose boundaries used by the rest of the model.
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
        if matches!(next, Some((_, (2, "Summary")))) {
            Self::LegacySummary
        } else {
            Self::MissingIntroduction
        }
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
    /// The value of the register's first declared metadata key, where the entry carries one.
    ///
    /// `None` covers both an entry that declares no value and one whose frontmatter was
    /// refused, which are the same thing to a listing and each a `registers` finding.
    pub metadata: Option<String>,
    /// Every reference to a guarded kind the entry's body carries, as written, in the order
    /// they appear. `guarded` says which kinds those are.
    pub guards: Vec<String>,
    /// An issue entry's `## Supplement`, where it carries one; `None` for every other entry.
    pub supplement: Option<Supplement>,
}

/// The title of the optional last level-two section of an issue entry, which holds what the
/// record search needs to give none of its verdicts, per
/// `design@methodology@an-issue-supplement-holds-what-no-verdict-needs`.
pub const SUPPLEMENT_SECTION: &str = "Supplement";

/// Where an issue entry's `## Supplement` opens, and what it cites.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Supplement {
    /// The one-based line of the heading, in the entry's file, which is its body.
    pub line: u32,
    /// Every reference written from the heading to the end of the entry, as written, once each, in
    /// the order they appear: a backticked span the reference grammar reads as one.
    pub references: Vec<String>,
}

/// Whether a reference of this kind names something a tripwire guards.
///
/// A tripwire guards what is recorded as settled: a decision, a goal, or the entry of a
/// register a project declares, such as a reading of a specification. Every register kind but
/// three, then. An `issue` reference in a tripwire names what its response opens, a `tripwire`
/// reference names another guard, and a `rejected` reference names a design the project did not
/// keep, which is no decision, per `design@query@tripwire-guards-no-rejected-entry`; none is
/// guarded. `path` is no register.
pub(crate) fn guarded(registers: &Registers, kind: &str) -> bool {
    kind != ISSUE_REGISTER
        && kind != TRIPWIRE_REGISTER
        && kind != REJECTED_REGISTER
        && registers.by_name(kind).is_some()
}

/// Every entry of one register kind, in `(anchor, id)` order.
///
/// Only entries with a definition in a walked document can supply a body.
pub fn records(model: &Model, anchors: &Anchors, entities: &Entities, kind: &Kind) -> Vec<Record> {
    let by_path: BTreeMap<&Path, &Document> = model
        .documents()
        .iter()
        .map(|d| (d.rel.as_path(), d))
        .collect();
    let mut out = Vec::new();
    for (anchor_name, id, sites) in entities.of_kind(kind) {
        // The first site: a second definition of one id is a finding of its own, and a listing
        // that printed two rows for one entity would hide it behind a duplicate.
        let Some(site) = sites.first() else { continue };
        let Some(doc) = by_path.get(site.file.as_path()) else {
            continue;
        };
        let shape = anchors
            .by_name(anchor_name)
            .and_then(|a| anchors.home(a, kind))
            .map(|home| home.shape);
        let record = match shape {
            _ if kind.name() == crate::entity::AREA
                || anchors.registers().area_register(kind.name()).is_some() =>
            {
                Record {
                    body: doc.text.clone(),
                    title: heading_text(doc, 1).unwrap_or_else(|| id.to_string()),
                    ..heading_record(anchors, anchor_name, id, site, doc)
                }
            }
            _ if kind.name() == crate::entity::GROUP => {
                let mut record = heading_record(anchors, anchor_name, id, site, doc);
                if let Some((title, _)) = crate::design::marker(&record.title, "group:") {
                    record.title = title.to_owned();
                }
                record
            }
            Some(Shape::Subject) => {
                let mut record = heading_record(anchors, anchor_name, id, site, doc);
                if let Some((title, _)) = crate::design::marker(&record.title, "subject:") {
                    record.title = title.into();
                }
                record
            }
            Some(Shape::File) => file_record(anchors, kind, anchor_name, id, site, doc),
            // A Directory entry and a plan document are their README, whole; the directory is
            // the entry, not a group.
            Some(Shape::Directory) | Some(Shape::Plan) => Record {
                group: None,
                ..file_record(anchors, kind, anchor_name, id, site, doc)
            },
            _ => heading_record(anchors, anchor_name, id, site, doc),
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
        guards: guards(anchors.registers(), doc, 1, u32::MAX),
        supplement: (kind.name() == ISSUE_REGISTER)
            .then(|| supplement(anchors, doc))
            .flatten(),
    }
}

/// The line of a document's first level-two heading `Supplement` outside a fence: where an issue
/// entry's supplement opens, for the cut that `show --without-supplement` and the record search
/// make and for the check that the section is the entry's last, which must find the same heading.
///
/// Read off the scanner's headings, so a line inside a fence is no heading here.
pub fn supplement_heading(doc: &Document) -> Option<u32> {
    doc.observations.iter().find_map(|l| match &l.what {
        Observation::Heading { level: 2, text } if text == SUPPLEMENT_SECTION => Some(l.line),
        _ => None,
    })
}

/// The first level-two heading `Supplement` of a document outside a fence, with the references
/// written from it to the end.
///
/// Read off the scanner's headings and spans, so a line inside a fence is no heading here, as it
/// is none to the check of an entry's sections. Every reference from the heading on is taken,
/// whatever follows it: where a section follows, the check reports it, and the entry is still
/// read whole up to the heading.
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
fn heading_record(
    anchors: &Anchors,
    anchor: &str,
    id: &str,
    site: &Site,
    doc: &Document,
) -> Record {
    let (from, to) = section(doc, site.line);
    Record {
        anchor: anchor.to_string(),
        id: id.to_string(),
        title: strip_slug(&heading_at(doc, from).unwrap_or_else(|| id.to_string())),
        site: site.clone(),
        group: None,
        body: lines(doc, from, to),
        metadata: None,
        guards: guards(anchors.registers(), doc, from, to),
        supplement: None,
    }
}

impl Record {
    /// The entry's body up to its supplement, without the heading and with no trailing blank
    /// line; the body whole where it carries none.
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

    /// The entry's supplement, from its heading to the end of the entry; empty where it carries
    /// none.
    pub fn supplement_text(&self) -> &str {
        match &self.supplement {
            Some(_) => self.body[self.before_supplement().len()..].trim(),
            None => "",
        }
    }

    /// The row a listing prints for a tripwire: the references it carries, joined.
    pub fn guarding(&self) -> String {
        if self.guards.is_empty() {
            "-".to_string()
        } else {
            self.guards.join(" ")
        }
    }

    /// Whether the entry's id or title holds `needle`, case-insensitively.
    pub fn matches(&self, needle: &str) -> bool {
        let needle = needle.to_lowercase();
        self.id.to_lowercase().contains(&needle) || self.title.to_lowercase().contains(&needle)
    }
}

/// Every site that references any entity, by the entity it names, built in one pass over the
/// model's observations.
///
/// The reference grammar's own resolver decides what is a reference, so a span this reports is
/// one the `references` family judged, and a span it passes over is one that family called
/// silent.
///
/// The key is what a span names: its kind, its anchor, or for a harness kind its owner, which the
/// table keys where an anchor goes, and its id. A path's id is keyed without its trailing slash:
/// `x` and `x/` name one target, and the slash is a kind claim the check judges. A planned
/// citation is keyed under `planned`, and [`Inbound::of`] adds it to the path it will name.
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

    /// Every site that references the entity, in document and line order. A path's planned
    /// citations are among them: a conversion edits them once the file exists, so `show` on the
    /// path lists them, per `design@model@planned-path-form`.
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
        out.sort_by(|a, b| (&a.file, a.line).cmp(&(&b.file, b.line)));
        out
    }
}

/// The `(anchor, id)` of every entry of kind `cited` that some entry of kind `within` cites
/// inside its own section, its heading and the body under it.
///
/// A reference counts only where it is written: in a design entry's or a principle's section, for
/// the orphan check of `design@check@orphan-rejected-entry`, and not in the citing register's
/// home outside any entry, nor in any other document. The anchor is the one the span writes,
/// which is the entry's own, since an entity belongs to its anchor.
pub fn cited_within(
    model: &Model,
    anchors: &Anchors,
    entities: &Entities,
    within: &Kind,
    cited: &Kind,
) -> BTreeSet<(String, String)> {
    let by_path: BTreeMap<&Path, &Document> = model
        .documents()
        .iter()
        .map(|d| (d.rel.as_path(), d))
        .collect();
    let mut out = BTreeSet::new();
    for (_, _, sites) in entities.of_kind(within) {
        for site in sites {
            let Some(doc) = by_path.get(site.file.as_path()) else {
                continue;
            };
            let (from, to) = section(doc, site.line);
            for l in &doc.observations {
                if l.line < from || l.line > to {
                    continue;
                }
                let Observation::Span(span) = &l.what else {
                    continue;
                };
                if let Candidate::Reference { kind, anchor, id } = candidate(span, anchors) {
                    if &kind == cited {
                        out.insert((anchor.to_string(), id.to_string()));
                    }
                }
            }
        }
    }
    out
}

/// The scope of a principle or assumption, alone on its line.
pub const APPLIES_TO_LABEL: &str = "**Applies to:**";

/// Former scope label, recognized only to report migration errors.
pub const RETIRED_CONSTRAINS_LABEL: &str = "**Constrains:**";

/// The label of the list of premises a decision stands on,
/// alone on its line.
pub const RELIES_ON_LABEL: &str = "**Relies on:**";

/// A labelled bullet list written in an entry's body: the label alone on its line, then a bullet
/// list, blank lines allowed between them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LabelledList {
    /// The line of the label.
    pub line: u32,
    /// Each item, in order; empty where no bullet follows the label.
    pub items: Vec<ListItem>,
    /// The first line after the list, in the entry's section, that is not blank, whatever it
    /// holds, a line of a fenced block or of an HTML comment included; `None` where the list is
    /// the entry's last block.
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
    /// The text inside the item's backticks, where the item is one backticked span and nothing
    /// else, as a Component's name or `*` is written in a `**Applies to:**` list.
    pub fn backticked(&self) -> Option<&str> {
        let inner = self.text.strip_prefix('`')?.strip_suffix('`')?;
        (!inner.is_empty() && !inner.contains('`')).then_some(inner)
    }
}

/// Every list labelled `label` in the section of the heading entry defined at `site`: from the
/// nearest heading at or above the site, the entry's own, through the line before the next heading
/// at or above its level, as [`records`] reads its body, or the whole document where no heading is
/// at or above the site. Empty where the site is in no document of the model.
///
/// The label is a line holding the label alone, trimmed, an HTML comment on the same line removed
/// since a renderer shows nothing of it, outside a fenced block and outside an HTML comment, the
/// lines the scan reads as no prose. Its items are the bullets that follow it, `-`, `*` or `+` at
/// most three spaces in and followed by a space, blank lines allowed before the first and between
/// two. A line that is no bullet continues the item above it where it opens with two spaces or
/// more, and also, as markdown's lazy continuation, where it comes right after a line of the item
/// with no blank line between and opens no block that interrupts a paragraph: a heading, a block
/// quote or an ordered list item. The list ends at the first other line: a paragraph after a blank
/// line, a heading, a block quote, an ordered list, a line of a fenced block or of an HTML comment,
/// and a thematic break, such as `* * *` or `---`, which markdown reads as no item. A label with
/// no bullet after it gives a list with no item, and an entry may hold several labels: a check
/// reports both, since the parse decides no validity. Each list names the first line that follows
/// it in the section and is not blank, so a check tells whether it is the entry's last block.
pub fn labelled_lists(model: &Model, site: &Site, label: &str) -> Vec<LabelledList> {
    let Some(doc) = model.documents().iter().find(|d| d.rel == site.file) else {
        return Vec::new();
    };
    let (from, to) = section(doc, site.line);
    lists_in(doc, from, to, label)
}

/// Every list labelled `label` in the document at `file`, read from its first line to its last,
/// by the grammar of [`labelled_lists`], whatever entry holds it or none. Empty where no
/// document of the model is at `file`.
pub fn labelled_lists_in(model: &Model, file: &Path, label: &str) -> Vec<LabelledList> {
    let Some(doc) = model.documents().iter().find(|d| d.rel == file) else {
        return Vec::new();
    };
    lists_in(doc, 1, doc.text.lines().count() as u32, label)
}

/// The lines of the document at `file` that a reader takes for the label `label` and that
/// [`labelled_lists`] reads as none: outside a fenced block and an HTML comment, a line whose
/// text, its HTML comments, its block-quote markers and its bold markers removed, opens with the
/// label's words in any case, then a colon, whether the colon was inside or outside the bold
/// and whatever follows it on the line. The label alone, or followed by an HTML comment alone, is
/// the label, and no line of this list. Empty where no document of the model is at `file`.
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
    // A line of a fenced block or of an HTML comment carries no label and no item, and it ends a
    // list, as a renderer ends one there: read past, it would join two lists into one.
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
        // Whether the line before is a line of the last item, so a paragraph line right after
        // it continues the item, as markdown's lazy continuation reads it.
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
        // Read on the raw text: a fence or a comment after the list is a block after it, though
        // the parse reads no label or item in it. The line that ends the list is not blank, since
        // the loop above consumes every blank line it reads; the search skips a blank line only
        // where the parse reads none, as a blank line inside a comment opened at the list's end.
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

/// Whether `text`, a line that is no bullet and no thematic break, opens a block that ends a
/// paragraph in markdown, so it cannot continue an item lazily: a heading, a block quote or an
/// ordered list item, each at most three spaces in. A fence and an HTML comment are lines the
/// parse does not read, and end the list before this is asked.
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

/// The text after a bullet marker, `-`, `*` or `+` at most three spaces in and followed by a
/// space, or `None` where the line opens no bullet. The caller tells a thematic break apart first,
/// since `* * *` opens with a marker and a space.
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

/// Whether `text` is a thematic break as CommonMark reads one: at most three spaces in, then three
/// or more of one of `*`, `-` and `_`, with spaces or tabs between them and nothing else. A line
/// of bullet characters such as `* * *` or `- - -` is one, and opens no list item.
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
/// A reference counts where the citing entry is written, as [`records`] reads its body: a
/// heading entry's section, a file entry's file, a Directory entry's README. Prose of a home
/// outside every entry yields no edge, and neither does an entry's reference to itself. An entry
/// defined twice is read at its first site, which is the one [`records`] prints.
pub fn edges(
    model: &Model,
    anchors: &Anchors,
    entities: &Entities,
    kinds: &[Kind],
) -> BTreeSet<(EntryKey, EntryKey)> {
    edges_with_missing(model, anchors, entities, kinds, |_, _, _| {})
}

/// Keep every occurrence of an absent target available to callers that need diagnostics.
/// The checker can distinguish a bad suffix from an undefined id through the resolver.
/// Listings only need the distinct edges whose endpoints are present.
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
                Some(Shape::File) | Some(Shape::Directory) | Some(Shape::Plan) => (1, u32::MAX),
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

/// The inclusive line range of the section holding `line`: the nearest heading at or above it,
/// through to the next heading at the same level or shallower.
///
/// An entry is its heading and the body under it, so the section rather than the line is what
/// a reader is shown.
pub(crate) fn section(doc: &Document, line: u32) -> (u32, u32) {
    // A file entry can start in frontmatter. Its preamble does not
    // bound the record, which includes the sections following it.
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

/// A heading's text without the slug that ends it.
///
/// The statement comes first and the slug last, per `design@model@statement-precedes-the-slug`, so
/// the title is everything before the last backticked span opening with `##`.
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

/// Every span of a [`guarded`] kind written between `from` and `to`, as written.
///
/// Read off the scanner's spans rather than off the text, so a rule about what is a reference
/// lives in one place.
fn guards(registers: &Registers, doc: &Document, from: u32, to: u32) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for l in &doc.observations {
        if l.line < from || l.line > to {
            continue;
        }
        let Observation::Span(span) = &l.what else {
            continue;
        };
        let kind = span.split('@').next().unwrap_or_default();
        if guarded(registers, kind) && !out.contains(span) {
            out.push(span.clone());
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifest::Manifest;
    use std::path::PathBuf;

    // Every fixture is inline: the checker reads no string literal of its own source, per
    // `design@check@checker-source-literals-are-data`.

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
        Manifest::parse_legacy(Path::new("/nowhere"), &text).expect("a declaration")
    }

    fn rows(docs: Vec<(&str, &str)>, kind: &str) -> Vec<Record> {
        rows_under(docs, kind, &anchors())
    }

    /// The rows of `docs` under `[project] legacy-records = true`, the anchors read off the
    /// documents' own paths: a retiring register's home is an anchor's only where the tree
    /// holds it.
    fn legacy_rows(docs: Vec<(&str, &str)>, kind: &str) -> Vec<Record> {
        let paths: Vec<PathBuf> = docs.iter().map(|(p, _)| PathBuf::from(p)).collect();
        let anchors = Anchors::of(&manifest("legacy-records = true\n"), &paths);
        rows_under(docs, kind, &anchors)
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

    /// The claim: a milestone's record is its README whole, under no group, whatever headings
    /// it holds. Mutation checked: the Directory arm of `records` removed, which reads the
    /// README as a heading section and stops at its second level-one heading.
    #[test]
    fn a_milestone_entry_is_its_readme_whole() {
        let text = "# A milestone\n\nIts plan.\n\n# A second top heading\n\nMore of it.\n";
        let docs = [("docs/plans/m-one/README.md", text)];
        let tree: Vec<PathBuf> = docs.iter().map(|(p, _)| PathBuf::from(p)).collect();
        let manifest = Manifest::parse(
            Path::new("/nowhere"),
            "[project]\nchecker-version = \"fixture\"\nname = \"a-project\"\ncomponents = []\n\n\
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
        let found = records(&model, &anchors, &entities, &Kind::new("plan"));
        assert_eq!(found.len(), 1, "{found:#?}");
        assert_eq!(
            (found[0].anchor.as_str(), found[0].id.as_str()),
            ("plans", "m-one")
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

    /// The claim: an issue entry's supplement opens at its first level-two heading `Supplement`
    /// outside a fence, a `### Supplement` opening none, holds the references written from there
    /// on, a harness reference among them, once each, and the text before it is the body cut at the
    /// heading's line, a paragraph line right above it kept; an entry of another file register
    /// carries none, and its supplement text is empty. Mutations checked with `cargo x mutate`, each
    /// caught: in `file_record`, `(kind.name() == ISSUE_REGISTER)` made `(true)`; in
    /// `supplement_heading`, `level: 2` made `level: _`; in `supplement`, the filter `l.line > line`
    /// made `l.line >= 1`, `reads && !references.contains(span)` made `reads`, and
    /// `Candidate::Reference { .. } | Candidate::Harness { .. }` made `Candidate::Reference { .. }`;
    /// in `before_supplement`, `take(s.line.saturating_sub(1) as usize)` made
    /// `take(s.line as usize)` and made `take(s.line.saturating_sub(2) as usize)`; in
    /// `supplement_text`, `None => ""` made `None => self.body.as_str()`. The fence is the
    /// scanner's, which reads no heading in one.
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
        // The block was refused, so there is no value to print. A listing showing the first of
        // two would be choosing between them, which is what the refusal exists to avoid.
        assert_eq!(found[0].metadata, None);
    }

    #[test]
    fn a_heading_entry_is_its_own_section_and_loses_the_slug_from_its_title() {
        let home = "# Tripwires\n\n\
                    ## The first one `##first-one`\n\n\
                    **Fires when:** it fires, guarding `design@a-project@a-decision`, and see \
                    `path@a-project@docs/design.md` and `issue@notes@a-thing`.\n\n\
                    **Response:** reopen `design@a-project@a-decision`, and read \
                    `design@a-project@another-one`, `reading@notes@a-reading`, \
                    `goal@a-goal`, `tripwire@a-project@second-one` and \
                    `rejected@a-project@not-kept`.\n\n\
                    ## The second one `##second-one`\n\n\
                    **Fires when:** something else.\n";
        // The tripwire register exists under `legacy-records` alone.
        let found = legacy_rows(vec![("docs/tripwires.md", home)], "tripwire");
        assert_eq!(found.len(), 2, "{found:#?}");
        let first = found
            .iter()
            .find(|r| r.id == "first-one")
            .expect("the first");
        assert_eq!(first.title, "The first one");
        assert_eq!(first.site.line, 3);
        // The section stops at the next heading of the same level, so the second entry's body
        // is not in the first's.
        assert!(first.body.contains("it fires"), "{}", first.body);
        assert!(!first.body.contains("something else"), "{}", first.body);
        assert!(!first.body.contains("# Tripwires"), "{}", first.body);
        // Every guarded kind, a declared register's included: a path, an issue, a tripwire and a
        // `rejected` reference sit beside them and are not what this tripwire guards, a `rejected`
        // entry being no decision, per `design@query@tripwire-guards-no-rejected-entry`. Mutation
        // checked: the `rejected` exclusion removed from `guarded` lists the `rejected` reference.
        // The first is written twice in the section and appears once, in the order the entry names
        // them.
        assert_eq!(
            first.guards,
            vec![
                "design@a-project@a-decision".to_string(),
                "design@a-project@another-one".to_string(),
                "reading@notes@a-reading".to_string(),
                "goal@a-goal".to_string(),
            ]
        );
        assert_eq!(
            first.guarding(),
            "design@a-project@a-decision design@a-project@another-one \
             reading@notes@a-reading goal@a-goal"
        );
        let second = found
            .iter()
            .find(|r| r.id == "second-one")
            .expect("the second");
        assert!(second.guards.is_empty(), "{second:#?}");
        assert_eq!(second.guarding(), "-");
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
                // Four references: the one asked for, and one differing in each segment of the
                // key. Each of the last three is one part of the key, so a resolver dropping
                // any comparison picks one of them up.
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
        // One occurrence on that line and not four: the other three are other entities.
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

    /// The claim: a labelled list is read from the entry's own section alone: its bullets after
    /// the label, blank lines between them allowed, a further-indented line continuing the item
    /// above, the list ending at the first other line; a label with no bullet after it is a list
    /// with no item; a label inside a fenced block, or in the next entry's section, is none.
    /// Mutations checked, each caught: in `lists_in`, `!doc.parsed.fenced.contains(&n) &&`
    /// removed, which reads the fenced label; `if text.trim().is_empty() {` made
    /// `if text.trim().is_empty() && false {`, which ends the list at its first blank line; and in
    /// `bullet`, `if indent > 3 {` made `if indent > 1 {`, which ends the list at a bullet three
    /// spaces in.
    #[test]
    fn a_labelled_list_is_read_from_its_entry_s_section_alone() {
        let text = "# Principles\n\n\
                    ### One rule `##one-rule`\n\n\
                    Its argument.\n\n\
                    **Applies to:**\n\n\
                    - `check`\n\n\
                    \x20\x20\x20- `model`,\n\
                    \x20\x20\x20\x20\x20continued\n\n\
                    A paragraph that ends it.\n\n\
                    - `after`\n\n\
                    **Applies to:**\n\n\
                    More prose.\n\n\
                    ```markdown\n**Applies to:**\n- `fenced`\n```\n\n\
                    ### Another rule `##another-rule`\n\n\
                    **Applies to:**\n\n\
                    - `*`\n";
        let model = Model::from_documents(vec![(
            PathBuf::from("docs/principles.md"),
            text.to_string(),
        )]);
        let site = Site {
            file: PathBuf::from("docs/principles.md"),
            line: 3,
        };
        let found = labelled_lists(&model, &site, APPLIES_TO_LABEL);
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
        labelled_lists(&model, &site, APPLIES_TO_LABEL)
    }

    /// The items of each list, as their texts.
    fn texts(lists: &[LabelledList]) -> Vec<Vec<&str>> {
        lists
            .iter()
            .map(|l| l.items.iter().map(|i| i.text.as_str()).collect())
            .collect()
    }

    /// The claim: a list ends where a renderer ends it, at a fenced block, at an HTML comment and
    /// at a thematic break, which is no item; and a label inside a comment is no label. Mutations
    /// checked, each caught: in `lists_in`, `let (n, Some(text)) = lines[at] else { break; };`
    /// made to read the line's text past a fence, `let (n, text) = (lines[at].0,
    /// lines[at].1.unwrap_or(""));`, which joins the bullet after the fence to the list;
    /// `&& !doc.parsed.inert.contains(&n)` removed, which reads the commented-out list; and
    /// `if thematic_break(text) {` made `if false {`, which reads `* * *` and `- - -` as items.
    #[test]
    fn a_labelled_list_ends_at_a_fence_a_comment_and_a_thematic_break() {
        let fence = "# Principles\n\n### A rule `##a-rule`\n\n**Applies to:**\n\n- `part`\n\n\
                     ```rust\nfn x() {}\n```\n\n- a second list\n";
        assert_eq!(texts(&lists_of(fence)), vec![vec!["`part`"]]);
        for rule in ["* * *", "- - -", "___", "  * * *"] {
            let text = format!(
                "# Principles\n\n### A rule `##a-rule`\n\n**Applies to:**\n\n- `part`\n{rule}\n\
                 - after the break\n"
            );
            assert_eq!(texts(&lists_of(&text)), vec![vec!["`part`"]], "{rule}");
        }
        let comment = "# Principles\n\n### A rule `##a-rule`\n\nIts argument.\n\n<!--\n\
                       **Applies to:**\n\n- `part`\n-->\n";
        assert_eq!(lists_of(comment), Vec::new());
    }

    /// The claim: a bullet opens with `-`, `*` or `+`, and a line that is no bullet and opens
    /// with two spaces continues the item above it. Mutations checked, each caught: in `bullet`,
    /// `["- ", "* ", "+ "]` made `["- "]`, which ends the list at the `*` bullet; and in
    /// `lists_in`, `text.starts_with("  ")` made `text.starts_with("     ")`, which ends
    /// the list at the two-space continuation.
    #[test]
    fn a_labelled_list_takes_each_bullet_marker_and_a_two_space_continuation() {
        let text = "# Principles\n\n### A rule `##a-rule`\n\n**Applies to:**\n\n- `one`\n\
                    * `two`,\n  continued\n+ `three`\n";
        assert_eq!(
            texts(&lists_of(text)),
            vec![vec!["`one`", "`two`, continued", "`three`"]]
        );
    }

    /// The claim: a label is a line holding the label alone: a label followed by items on its
    /// own line, and one inside a sentence, are none. Mutation checked: in `is_label`,
    /// `without_comments(text).trim() == label` made `without_comments(text).contains(label)`,
    /// which reads both; caught.
    #[test]
    fn a_label_is_a_line_holding_it_alone() {
        let text = "# Principles\n\n### A rule `##a-rule`\n\n**Applies to:** `part`\n\n\
                    Its **Applies to:** list is below.\n\n- `part`\n";
        assert_eq!(lists_of(text), Vec::new());
    }

    /// The claim: a list names the first line after it in the entry's section that is not blank,
    /// a paragraph, a fence or a comment alike, and none where only blank lines and the next
    /// entry's heading follow it. Mutations checked: in `lists_in`, the search over the
    /// lines the parse reads, `lines[at..]`, with `.find(|(_, l)| l.is_some_and(|l|
    /// !l.trim().is_empty()))`, which misses the fence and the comment; and `raw[at..]` made
    /// `raw[at + 1..]`, which skips the line that ends the list.
    #[test]
    fn a_labelled_list_names_the_block_that_follows_it_in_its_entry() {
        let followed = |text: &str| -> Vec<Option<u32>> {
            lists_of(text).iter().map(|l| l.followed_by).collect()
        };
        let last = "# Principles\n\n### A rule `##a-rule`\n\nIts argument.\n\n**Applies to:**\n\n\
                    - `part`\n\n   \n\n### The next rule `##next-rule`\n\nIts body.\n";
        assert_eq!(followed(last), vec![None]);
        let paragraph = "# Principles\n\n### A rule `##a-rule`\n\n**Applies to:**\n\n- `part`\n\n\
                         More argument.\n";
        assert_eq!(followed(paragraph), vec![Some(9)]);
        let fence = "# Principles\n\n### A rule `##a-rule`\n\n**Applies to:**\n\n- `part`\n\n\
                     ```text\nfenced\n```\n";
        assert_eq!(followed(fence), vec![Some(9)]);
        let comment = "# Principles\n\n### A rule `##a-rule`\n\n**Applies to:**\n\n- `part`\n\n\
                       <!-- a note -->\n";
        assert_eq!(followed(comment), vec![Some(9)]);
        let empty = "# Principles\n\n### A rule `##a-rule`\n\n**Applies to:**\n";
        assert_eq!(followed(empty), vec![None]);
    }

    /// The claim: a bullet and a thematic break open at most three spaces in: a line four spaces
    /// in is neither, and continues the item above it. Mutations checked: in `bullet`, `if indent
    /// > 3 {` made `if indent > 4 {`, which reads the four-space bullet as a second item; and in
    /// `thematic_break`, the same, which ends the list at the four-space break.
    #[test]
    fn a_bullet_and_a_thematic_break_open_at_most_three_spaces_in() {
        let bullet = "# Principles\n\n### A rule `##a-rule`\n\n**Applies to:**\n\n- `one`\n\
                      \x20\x20\x20\x20- `two`\n";
        assert_eq!(texts(&lists_of(bullet)), vec![vec!["`one` - `two`"]]);
        let rule = "# Principles\n\n### A rule `##a-rule`\n\n**Applies to:**\n\n- `part`\n\
                    \x20\x20\x20\x20* * *\n";
        assert_eq!(texts(&lists_of(rule)), vec![vec!["`part` * * *"]]);
    }

    /// The claim: a line right after a line of an item, with no blank line between, continues the
    /// item, as markdown's lazy continuation reads it, unless it opens a heading, a block quote or
    /// an ordered list item, which end the list; after a blank line, a paragraph ends the list.
    /// Mutations checked: in `lists_in`, `let lazy = in_item && !interrupts_a_paragraph(text);`
    /// made `let lazy = false;`, which ends the list at the lazy line; `in_item = false;` in the
    /// branch of a blank line removed, which joins the paragraph after the blank; and in
    /// `interrupts_a_paragraph`, `heading || rest.starts_with('>') || ordered` made `false`.
    #[test]
    fn a_line_right_after_an_item_continues_it_unless_it_opens_a_block() {
        let lists = |after: &str| {
            let text = format!(
                "# Principles\n\n### A rule `##a-rule`\n\n**Applies to:**\n\n- `part`\n{after}"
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

    /// The claim: a label followed on its line by an HTML comment alone is the label, since a
    /// renderer shows the label alone. Mutation checked: in `is_label`,
    /// `without_comments(text).trim() == label` made `text.trim() == label`; caught.
    #[test]
    fn a_label_followed_by_a_comment_alone_is_the_label() {
        let text =
            "# Principles\n\n### A rule `##a-rule`\n\n**Applies to:** <!-- the parts -->\n\n\
                    - `part`\n";
        assert_eq!(texts(&lists_of(text)), vec![vec!["`part`"]]);
    }

    /// The claim: a line a reader takes for the label and the parse reads as none is a near label:
    /// the colon outside the bold, another case, a block quote, text after the label, or no bold;
    /// the label alone, the label with a comment, a sentence that does not open with the label's
    /// words, and a fenced line are none. Mutations checked, each caught: in `near_labels`, the
    /// loop that strips the block-quote markers made to strip none,
    /// `Some(rest) => text = rest.to_string(),` made `Some(_) => break,`; `.replace("**", "")`
    /// removed; `.to_lowercase()` of the text removed; and `.filter(|(_, l)| !is_label(l, label))`
    /// removed.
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

    /// The claim: `backticked` gives the text of an item that is one backticked span and nothing
    /// else, and refuses an empty span and two spans. Mutation checked: in
    /// `ListItem::backticked`, `(!inner.is_empty() && !inner.contains('`')).then_some(inner)` made
    /// `Some(inner)`; caught.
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
