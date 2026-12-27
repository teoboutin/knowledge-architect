//! Cut the documents of a project into passages, and say where each belongs.

use std::collections::HashMap;
use std::ops::Range;

use crate::model::changelog::CHANGELOG_FILE;
use crate::model::document::ScopeKind;
use crate::model::table::{spelled, Anchors, Entities, EntryKey, Holders, Site};
use crate::model::Document;
use crate::Model;

use super::words::words;

/// Something that a search can name: an entry of the record, a section of another document, an item of
/// a Rust file or a comment.
pub(super) struct Unit {
    /// The citation of an entry.
    pub(super) citation: Option<String>,
    /// The title of an entry or a section, or the name of an item. Empty for a comment that stands
    /// alone.
    pub(super) title: String,
}

/// A few paragraphs of one unit. A search compares passages, since a long explanation would lose
/// against a short one that has the same words.
pub(super) struct Passage {
    /// The position of its unit.
    pub(super) unit: usize,
    /// The heading inside an entry that it stands under.
    pub(super) heading: String,
    /// Its text, with one space for each line break.
    pub(super) text: String,
    /// Where each line of `text` begins, with its line in the file.
    starts: Vec<(usize, u32)>,
    /// Its file, and the line to give if none of its own fits better.
    pub(super) site: Site,
}

/// How many words a passage has before the next blank line ends it.
const PASSAGE: usize = 160;

/// From how many words the name of a function says something without a comment. The names of our tests
/// are sentences.
const SENTENCE: usize = 4;

impl Passage {
    fn new(unit: usize, site: Site) -> Self {
        Self {
            unit,
            heading: String::new(),
            text: String::new(),
            starts: Vec::new(),
            site,
        }
    }

    fn push(&mut self, line: &str, n: u32) {
        if !self.text.is_empty() {
            self.text.push(' ');
        }
        self.starts.push((self.text.len(), n));
        self.text.push_str(line.trim());
    }

    fn words(&self) -> usize {
        self.text.split_whitespace().count()
    }

    /// The sentences of the text. A list item, a table row and a paragraph end one too.
    pub(super) fn sentences(&self) -> Vec<Range<usize>> {
        let mut cuts = vec![0];
        for (at, _) in self.text.match_indices([' ']) {
            let before = &self.text[..at];
            let ends = before
                .trim_end_matches(['*', '`', '"', '”', ')', '_'])
                .ends_with(['.', '?', '!']);
            let begins = self.starts.iter().any(|&(start, _)| start == at + 1)
                && self.text[at + 1..].starts_with(['-', '|', '*']);
            if ends || begins {
                cuts.push(at + 1);
            }
        }
        cuts.push(self.text.len());
        cuts.windows(2)
            .map(|w| w[0]..w[1])
            .filter(|r| !self.text[r.clone()].trim().is_empty())
            .collect()
    }

    /// The line of the file that holds a byte of the text.
    pub(super) fn line_at(&self, offset: usize) -> u32 {
        let after = self.starts.partition_point(|&(start, _)| start <= offset);
        match after.checked_sub(1) {
            Some(i) => self.starts[i].1,
            None => self.site.line,
        }
    }
}

/// What tells two units apart.
#[derive(PartialEq, Eq, Hash)]
enum Key {
    Entry(EntryKey),
    /// The file and the first line of the section, the item or the comment.
    At(std::path::PathBuf, u32),
}

/// Every unit of the project and its passages.
#[derive(Default)]
pub(super) struct Cut {
    pub(super) units: Vec<Unit>,
    pub(super) passages: Vec<Passage>,
    known: HashMap<Key, usize>,
    /// The titles of the entries, as `list` prints them.
    titles: HashMap<String, String>,
}

impl Cut {
    pub(super) fn of(
        model: &Model,
        anchors: &Anchors,
        entities: &Entities,
        holders: &Holders,
    ) -> Self {
        let mut cut = Self {
            titles: crate::list::titles(model, anchors, entities),
            ..Self::default()
        };
        for doc in model.documents() {
            // It tells what was true in each release, and would stand among what holds today.
            if doc.rel.ends_with(CHANGELOG_FILE) {
                continue;
            }
            if doc.is_markdown() {
                cut.markdown(doc, entities, holders);
            } else {
                cut.comments(doc);
            }
        }
        cut
    }

    /// The unit that a line belongs to.
    pub(super) fn unit_at(&self, doc: &Document, holders: &Holders, line: u32) -> Option<usize> {
        let site = Site {
            file: doc.rel.clone(),
            line,
        };
        let key = match (holders.of(&site), doc.parsed.scope_at(line)) {
            (Some(entry), _) => Key::Entry(entry.clone()),
            (None, Some(scope)) => Key::At(site.file, scope.first),
            (None, None) => {
                let mut regions = doc.parsed.prose.iter();
                let comment = regions.find(|r| !doc.is_markdown() && r.lines.contains(&line));
                Key::At(site.file, comment.map_or(1, |r| r.lines[0]))
            }
        };
        self.known.get(&key).copied()
    }

    /// The title of an entry, by its citation.
    pub(super) fn title(&self, citation: &str) -> Option<&str> {
        let mut units = self.units.iter();
        let unit = units.find(|u| u.citation.as_deref() == Some(citation))?;
        Some(&unit.title)
    }

    /// The sentence on a line that has `word`, shortened.
    pub(super) fn sentence_at(&self, site: &Site, word: &str) -> Option<String> {
        self.passages.iter().find_map(|passage| {
            if passage.site.file != site.file {
                return None;
            }
            let &(start, _) = passage.starts.iter().find(|(_, n)| *n == site.line)?;
            let at = passage.text[start..]
                .find(word)
                .map_or(start, |i| start + i);
            let sentences = passage.sentences();
            let here = sentences.iter().position(|r| r.contains(&at))?;
            let text = |i: usize| passage.text[sentences[i].clone()].trim();
            // "See X." alone does not tell what could be false. It speaks of what stands before it. A
            // maintenance comment in a handbook source, which begins with `%%`, speaks of what follows.
            let shown = match (is_pointer(text(here)), text(here).starts_with("%%")) {
                (true, true) if here + 1 < sentences.len() => here..=here + 1,
                (true, false) if here > 0 => here - 1..=here,
                _ => here..=here,
            };
            let shown: Vec<&str> = shown.map(text).collect();
            let shown = shown.join(" ");
            let place = shown.find(word).map_or(0..0, |i| i..i + word.len());
            Some(super::with_in_sight(&shown, &place))
        })
    }

    fn unit(&mut self, key: Key, unit: impl FnOnce() -> Unit) -> usize {
        *self.known.entry(key).or_insert_with(|| {
            self.units.push(unit());
            self.units.len() - 1
        })
    }

    fn keep(&mut self, passage: Passage) {
        if !passage.text.trim().is_empty() {
            self.passages.push(passage);
        }
    }

    fn markdown(&mut self, doc: &Document, entities: &Entities, holders: &Holders) {
        let site = |line| Site {
            file: doc.rel.clone(),
            line,
        };
        let front = if doc.parsed.frontmatter.is_some() {
            let closing = doc.text.lines().skip(1).position(|l| l.trim_end() == "---");
            closing.map_or(0, |i| i as u32 + 2)
        } else {
            0
        };
        let mut current: Option<Passage> = None;
        for (n, line) in (1..).zip(doc.text.lines()).skip(front as usize) {
            if doc.parsed.inert.binary_search(&n).is_ok() {
                continue;
            }
            let heading = heading_on(doc, n);
            let full = current.as_ref().is_some_and(|p| p.words() >= PASSAGE);
            if current.is_none() || heading.is_some() || (full && line.trim().is_empty()) {
                let entry = holders.of(&site(n));
                let (key, first) = match (entry, doc.parsed.scope_at(n)) {
                    (Some(entry), _) => (Key::Entry(entry.clone()), n),
                    (None, Some(scope)) => (Key::At(doc.rel.clone(), scope.first), scope.first),
                    (None, None) => (Key::At(doc.rel.clone(), 1), 1),
                };
                let made = match entry {
                    Some(entry) => self.entry(doc, entities, entry),
                    None => Unit {
                        citation: None,
                        title: heading_on(doc, first).unwrap_or_default(),
                    },
                };
                let unit = self.unit(key, || made);
                let under = match (&heading, &current) {
                    (Some(heading), _) => heading.clone(),
                    (None, Some(previous)) => previous.heading.clone(),
                    (None, None) => String::new(),
                };
                let mut next = Passage::new(unit, site(n));
                // The heading that opens the unit is its title already.
                if words(&under) != words(&self.units[unit].title) {
                    next.heading = under;
                }
                if let Some(done) = current.replace(next) {
                    self.keep(done);
                }
            }
            if let (Some(passage), None) = (&mut current, heading) {
                if !line.trim().is_empty() {
                    passage.push(line, n);
                }
            }
        }
        if let Some(done) = current {
            self.keep(done);
        }
    }

    fn entry(&self, doc: &Document, entities: &Entities, entry: &EntryKey) -> Unit {
        let (kind, anchor, id) = entry;
        let citation = spelled(kind.name(), anchor, id);
        // `list` has no principle, no assumption and no area.
        let title = self.titles.get(&citation).cloned().or_else(|| {
            let defined = entities.sites(kind, anchor, id).first()?;
            heading_on(doc, defined.line)
        });
        Unit {
            citation: Some(citation),
            title: title.unwrap_or_default(),
        }
    }

    /// The comments of a Rust, TOML or YAML file. Those of one item belong together.
    fn comments(&mut self, doc: &Document) {
        let mut of_unit: HashMap<usize, usize> = HashMap::new();
        for region in &doc.parsed.prose {
            let Some(&first) = region.lines.first() else {
                continue;
            };
            let item = item_at(doc, first);
            let at = item.map_or(first, |(_, line)| line);
            let unit = self.unit(Key::At(doc.rel.clone(), at), || Unit {
                citation: None,
                title: item.map(|(name, _)| name.to_string()).unwrap_or_default(),
            });
            let passage = *of_unit.entry(unit).or_insert_with(|| {
                let site = Site {
                    file: doc.rel.clone(),
                    line: at,
                };
                self.passages.push(Passage::new(unit, site));
                self.passages.len() - 1
            });
            for (line, &n) in region.text.split('\n').zip(&region.lines) {
                if !line.trim().is_empty() {
                    self.passages[passage].push(line, n);
                }
            }
        }
        for scope in &doc.parsed.scopes {
            let sentence = scope.name.split('_').filter(|w| !w.is_empty()).count() >= SENTENCE;
            let key = Key::At(doc.rel.clone(), scope.first);
            if scope.kind == ScopeKind::Item && sentence && !self.known.contains_key(&key) {
                let unit = self.unit(key, || Unit {
                    citation: None,
                    title: scope.name.clone(),
                });
                let site = Site {
                    file: doc.rel.clone(),
                    line: scope.first,
                };
                self.passages.push(Passage::new(unit, site));
            }
        }
    }
}

/// Whether a sentence says hardly more than what to look up.
fn is_pointer(sentence: &str) -> bool {
    let outside = sentence.split('`').step_by(2);
    outside.map(|part| words(part).len()).sum::<usize>() < SENTENCE
}

/// The name of the innermost item around a line, and the line where the item begins.
fn item_at(doc: &Document, line: u32) -> Option<(&str, u32)> {
    let scope = doc.parsed.scope_at(line)?;
    (scope.kind == ScopeKind::Item).then_some((scope.name.as_str(), scope.first))
}

/// The text of the heading on a line, without the identifier or the tag that ends it.
fn heading_on(doc: &Document, line: u32) -> Option<String> {
    let mut scopes = doc.parsed.scopes.iter();
    let scope = scopes.find(|s| s.first == line && matches!(s.kind, ScopeKind::Section(_)))?;
    Some(without_marker(&scope.name).to_string())
}

/// The name of a section without the identifier or the tag that ends it.
pub(super) fn without_marker(name: &str) -> &str {
    // The scan has removed the backticks around the marker.
    let text = name.trim();
    let marked = text
        .rsplit_once(char::is_whitespace)
        .filter(|(_, last)| MARKERS.iter().any(|m| last.starts_with(m)));
    marked.map_or(text, |(title, _)| title.trim_end())
}

/// What begins the identifier or the tag at the end of a heading.
pub(super) const MARKERS: [&str; 5] = ["subject:", "principle:", "assumption:", "tag:", "##"];
