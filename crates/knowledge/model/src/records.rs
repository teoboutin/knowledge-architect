//! What the recorded entries hold, for the commands that print them: where an entry is defined,
//! what it says and what points at it.
//!
//! The definitions come from the entity table of `path@model@src/entity.rs`, so a listing and a
//! check agree on what an entry is. An entry of a file register is the whole file, an entry of a
//! heading or a subject register is its section, and a working document is its README.
//!
//! Every function here is a pure function of the model.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use crate::entity::{candidate, Anchors, Candidate, Entities, Kind, Site};
use crate::manifest::{Shape, ISSUE_REGISTER, WORK_DIR, WORK_HEADING, WORK_REGISTER};
use crate::model::{historical_excerpt, work_material, Document, Model};
use crate::scan::Observation;
use crate::survey::Outside;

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
        let mut out = Inbound(BTreeMap::new());
        for doc in model.documents() {
            for l in &doc.observations {
                if let Observation::Span(span) = &l.what {
                    out.add(span, &doc.rel, l.line, anchors);
                }
            }
        }
        out
    }

    /// The references in files that the walk does not read, such as a CI workflow. Material and
    /// historical excerpts are left out, since they tell of the past and nobody updates them.
    ///
    /// Nothing here knows the language of a file. Any word that reads as a reference counts, with
    /// or without backticks, in a string as in a comment.
    pub fn outside(files: &[(PathBuf, Outside)], anchors: &Anchors) -> Inbound {
        let mut out = Inbound(BTreeMap::new());
        for (rel, read) in files {
            if work_material(rel) || historical_excerpt(rel) {
                continue;
            }
            for (line, text) in (1..).zip(read.text().unwrap_or_default().lines()) {
                for word in text.split(|c: char| c.is_whitespace() || "`'\"()[]{}<>,;".contains(c))
                {
                    out.add(word.trim_end_matches(['.', ':']), rel, line, anchors);
                }
            }
        }
        out
    }

    /// Add the site under what `text` names, if it is a reference.
    fn add(&mut self, text: &str, file: &Path, line: u32, anchors: &Anchors) {
        let (kind, anchor, id) = match candidate(text, anchors) {
            Candidate::Harness { kind, owner, id } => (kind, owner, id),
            Candidate::Reference { kind, anchor, id } => {
                let id = if kind.takes_a_path() {
                    id.trim_end_matches('/')
                } else {
                    id
                };
                (kind, anchor, id)
            }
            _ => return,
        };
        self.0
            .entry((kind, anchor.to_string(), id.to_string()))
            .or_default()
            .push(Site {
                file: file.to_path_buf(),
                line,
            });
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

/// The lines that hold `label` alone, except for HTML comments on the line. Lines in a fence or an
/// HTML comment are left out. Empty where no document of the model is at `file`.
pub fn labels(model: &Model, file: &Path, label: &str) -> Vec<u32> {
    read_lines(model, file)
        .filter(|(_, l)| is_label(l, label))
        .map(|(n, _)| n)
        .collect()
}

/// The lines a reader could take for the label and that [`labels`] does not. Such a line opens with
/// the label's words in any case and a colon, inside or outside the bold or without any bold. It
/// may stand in a block quote and have text after the colon. Lines in a fence or an HTML comment
/// are left out. Empty where no document of the model is at `file`.
pub fn near_labels(model: &Model, file: &Path, label: &str) -> Vec<u32> {
    let words = label.trim_matches('*').trim_end_matches(':').to_lowercase();
    read_lines(model, file)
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

/// The numbered lines of the document at `file` that stand outside every fence and HTML comment.
fn read_lines<'a>(model: &'a Model, file: &Path) -> impl Iterator<Item = (u32, &'a str)> {
    let doc = model.documents().iter().find(|d| d.rel == file);
    doc.into_iter().flat_map(|doc| {
        (1..)
            .zip(doc.text.lines())
            .filter(|(n, _)| !doc.parsed.fenced.contains(n) && !doc.parsed.inert.contains(n))
    })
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
            let (from, to) = entry_lines(doc, anchors, kind, anchor, site);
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

/// The inclusive line range of the entry defined at `site`, which is the text that [`records`] gives
/// for it.
fn entry_lines(
    doc: &Document,
    anchors: &Anchors,
    kind: &Kind,
    anchor: &str,
    site: &Site,
) -> (u32, u32) {
    let shape = anchors
        .by_name(anchor)
        .and_then(|a| anchors.home(a, kind))
        .map(|home| home.shape);
    match shape {
        Some(Shape::File) | Some(Shape::Document) => (1, u32::MAX),
        _ => section(doc, site.line),
    }
}

/// The entry that holds each line of the walked documents.
pub struct Holders(BTreeMap<PathBuf, Vec<Held>>);

/// The inclusive lines of one entry.
struct Held {
    from: u32,
    to: u32,
    entry: EntryKey,
}

impl Holders {
    /// Read the lines of every entry, areas and declarations included.
    pub fn build(model: &Model, anchors: &Anchors, entities: &Entities) -> Self {
        let mut out: BTreeMap<PathBuf, Vec<Held>> = BTreeMap::new();
        let by_path: BTreeMap<&Path, &Document> = model
            .documents()
            .iter()
            .map(|d| (d.rel.as_path(), d))
            .collect();
        for (id, entries) in entities.by_id() {
            for (kind, anchor) in entries {
                let Some(site) = entities.sites(kind, anchor, id).first() else {
                    continue;
                };
                let Some(doc) = by_path.get(site.file.as_path()) else {
                    continue;
                };
                let (from, to) = entry_lines(doc, anchors, kind, anchor, site);
                out.entry(site.file.clone()).or_default().push(Held {
                    from,
                    to,
                    entry: (kind.clone(), anchor.to_owned(), id.to_owned()),
                });
            }
        }
        Self(out)
    }

    /// The narrowest entry around the line, such as a principle inside a subject. `None` for source
    /// code, and for a document or a passage that belongs to no entry.
    pub fn of(&self, site: &Site) -> Option<&EntryKey> {
        self.0
            .get(&site.file)?
            .iter()
            .filter(|held| (held.from..=held.to).contains(&site.line))
            // The key settles a tie, since the entries come in no fixed order.
            .min_by_key(|held| (held.to - held.from, &held.entry))
            .map(|held| &held.entry)
    }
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

    /// A renderer hides a comment after the label, so that line shows the label alone. Neither
    /// function takes a sentence with the words further on, or a line in a fence or a comment.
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
                    ```text\n**Relies On:**\n**Relies on:**\n```\n\n\
                    <!--\n**Relies On:**\n**Relies on:**\n-->\n";
        let model =
            Model::from_documents(vec![(PathBuf::from("docs/design.md"), text.to_string())]);
        assert_eq!(
            near_labels(&model, Path::new("docs/design.md"), RELIES_ON_LABEL),
            vec![5, 6, 7, 8, 9]
        );
        assert_eq!(
            labels(&model, Path::new("docs/design.md"), RELIES_ON_LABEL),
            vec![10, 11]
        );
    }
}
