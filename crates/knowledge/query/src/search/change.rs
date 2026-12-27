//! What a change may affect: what cites, links to or names something it touches, what is cited beside it, and what uses
//! its words. See `design@query@search-starts-from-a-change`.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::ops::RangeInclusive;
use std::path::{Path, PathBuf};

use knowledge_architect_git as git;

use super::headings::{left_behind, Left, Named};
use super::passages::{Cut, MARKERS};
use super::rank::Question;
use super::{ranked, shortened, Closest};
use crate::model::changelog::CHANGELOG_FILE;
use crate::model::document::Observation;
use crate::model::table::{candidate, spelled, Anchors, Candidate, EntryKey, Holders, Kind, Site};
use crate::model::Document;
use crate::reverse::ReverseIndex;
use crate::{Answer, Manifest, Model};

/// What [`affected`] found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Affected {
    /// The commit that the working tree was compared with.
    pub since: String,
    /// How many files differ, without the generated ones and the changelogs.
    pub files: usize,
    /// What was changed and is cited, linked or named elsewhere. Lost headings come first, then entries,
    /// linked pages and files. Among each, the least used first.
    pub used: Vec<Used>,
    /// How many of the changed entries nothing else cites.
    pub unused: usize,
    /// The entries cited in a changed entry, in a changed section of another document, by a comment near
    /// changed code, or in a removed line. Those that the change edits itself are left out.
    pub cited: Vec<Cited>,
    /// What shares words with the changed lines and is in none of the lists above.
    pub closest: Closest,
}

/// Something that was changed, with the places that cite it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Used {
    /// The citation of the entry or the file, the link to a section, or the heading that is gone.
    pub changed: String,
    /// The places, in the order of the files.
    pub places: Vec<Use>,
}

/// One place that cites, links to or names something that was changed, and did so before the
/// change. A lost heading is the exception: a dead link counts whoever wrote it, and so does each mention in a
/// file that named the heading before.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Use {
    /// The narrowest entry of the record around it.
    pub citation: Option<String>,
    /// Where it cites.
    pub site: Site,
    /// The sentence that does, shortened if it is long. Another sentence of the entry can be the false one.
    pub sentence: String,
    /// Whether it declares its reliance.
    pub relies: bool,
    /// Whether the change edits another part of the same entry.
    pub edited: bool,
}

/// An entry that something in the change cites.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cited {
    /// The citation of the entry.
    pub citation: String,
    /// Its title.
    pub title: String,
    /// The first place that cites it. `None` if the change removed the citation.
    pub site: Option<Site>,
}

/// The order in which what was changed is listed, the most telling first.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Rank {
    /// Whoever names a lost heading is wrong.
    Gone,
    Entry,
    Linked,
    /// A citation of a whole file says least about what in it matters.
    File,
}

/// How far from a changed line of code a comment can stand to be read for its citations. See
/// `design@query@search-starts-from-a-change`.
const NEAR: u32 = 30;

impl Affected {
    /// Whether nothing is left to look at.
    pub fn found_nothing(&self) -> bool {
        let nothing = self.used.is_empty() && self.cited.is_empty() && self.closest.found_nothing();
        // The messages of the commits alone can still resemble something.
        nothing || (self.files == 0 && self.used.is_empty())
    }
}

/// What the difference between the working tree and `base` may make false: every place that cites an
/// entry or a file it changed, links to a section it changed or names a heading it removed, every entry cited beside it, and at most `limit` entries of the record
/// and as many other passages that share the most telling words with it.
///
/// The comparison starts at the merge base of `base` and HEAD. Uncommitted edits and untracked files
/// count, so an answer can be had from a first draft. `base` replaces the one in the manifest.
///
/// Generated files and changelogs do not count as changed. But links to a changed or lost
/// section of a generated page are listed, since a link to the handbook leads to one.
///
/// # Errors
///
/// `klarch` prints the message and exits 2.
///
/// - The project cannot be read, or one of the first three phases of the check found something.
/// - Neither `base` nor the manifest names a commit, or it has no merge base with HEAD.
pub fn affected(
    manifest: &Manifest,
    base: Option<&str>,
    limit: usize,
    checker: &[&Path],
) -> Result<Answer<Affected>, String> {
    let since = merge_base(manifest, base)?;
    let model = Model::build(manifest, checker).map_err(|e| e.to_string())?;
    let (gathered, checked) = crate::model::foundation::complete_working_tree(manifest, &model)?;
    let (anchors, entities) = (checked.anchors(), checked.entities());
    let index = ReverseIndex::build(&model, anchors, entities, gathered.inputs().outside)?;
    let holders = Holders::build(&model, anchors, entities);
    let cut = Cut::of(&model, anchors, entities, &holders);
    let change = Change::read(manifest, &model, &since)?;
    let documents: HashMap<&Path, &Document> = model
        .documents()
        .iter()
        .map(|d| (d.rel.as_path(), d))
        .collect();

    let mut touched: Vec<EntryKey> = Vec::new();
    let mut units: HashSet<usize> = HashSet::new();
    for (rel, file) in &change.files {
        let Some(doc) = documents.get(rel.as_path()) else {
            continue;
        };
        for line in file.lines() {
            for entry in entries_at(&holders, rel, line) {
                if !touched.contains(entry) {
                    touched.push(entry.clone());
                }
            }
            units.extend(cut.unit_at(doc, &holders, line));
        }
    }

    let outside = gathered.inputs().outside;
    let text_of = |file: &Path| match documents.get(file) {
        Some(doc) => Some(doc.text.as_str()),
        None => outside.iter().find(|(rel, _)| rel == file)?.1.text(),
    };

    let mut used = Vec::new();
    let mut unused = 0;
    // One sentence can cite several of them, and is judged once.
    let mut seen = HashSet::new();
    let paths = change.files.keys().map(|rel| path_key(anchors, rel));
    for key in touched.iter().cloned().chain(paths) {
        let is_entry = !key.0.is_path();
        let mut sites: Vec<(Site, bool)> = Vec::new();
        if is_entry {
            let lookup = index.lookup(&key);
            sites.extend(
                lookup
                    .applications
                    .iter()
                    .map(|a| (a.claim.site.clone(), true)),
            );
            sites.extend(lookup.references.into_iter().map(|r| (r.site, false)));
            sites.extend(lookup.unread.into_iter().map(|site| (site, false)));
        } else {
            sites.extend(
                index
                    .naming_file(&key)
                    .into_iter()
                    .map(|site| (site, false)),
            );
        }
        let is_cited = sites.iter().any(|(site, _)| holders.of(site) != Some(&key));
        let mut places = Vec::new();
        for (site, relies) in sites {
            let holder = holders.of(&site);
            let written = |f: &File| f.wrote(site.line, &key.2);
            if holder == Some(&key) || change.files.get(&site.file).is_some_and(written) {
                continue;
            }
            let sentence = cut
                .sentence_at(&site, &key.2)
                .or_else(|| line_of(text_of(&site.file)?, site.line))
                .unwrap_or_default();
            if !seen.insert((site.clone(), sentence.clone())) {
                continue;
            }
            let doc = documents.get(site.file.as_path());
            units.extend(doc.and_then(|doc| cut.unit_at(doc, &holders, site.line)));
            places.push(Use {
                citation: holder.map(citation),
                sentence,
                relies,
                edited: holder.is_some_and(|h| touched.contains(h)),
                site,
            });
        }
        places.sort_by(|a, b| (&a.site.file, a.site.line).cmp(&(&b.site.file, b.site.line)));
        if !places.is_empty() {
            let rank = if is_entry { Rank::Entry } else { Rank::File };
            let changed = citation(&key);
            used.push((rank, Used { changed, places }));
        } else if is_entry && !is_cited {
            unused += 1;
        }
    }
    let texts: Vec<(PathBuf, String)> = outside
        .iter()
        .filter_map(|(rel, file)| Some((rel.clone(), file.text()?.to_string())))
        .filter(|(rel, _)| !change.generated.contains(rel))
        .collect();
    let left = left_behind(manifest, &model, anchors, &texts, &since, &change)?;
    let mut headings = Vec::new();
    for Left {
        is_gone,
        what,
        places,
    } in left
    {
        let mut found = Vec::new();
        for Named { site, words } in places {
            let sentence = cut.sentence_at(&site, &words).or_else(|| {
                let text = text_of(&site.file)?;
                let line = text.lines().nth(site.line.checked_sub(1)? as usize)?;
                let place = line.find(&words).map_or(0..0, |at| at..at + words.len());
                Some(super::with_in_sight(line.trim_end(), &place))
            });
            let sentence = sentence.unwrap_or_default();
            if !seen.insert((site.clone(), sentence.clone())) {
                continue;
            }
            let holder = holders.of(&site);
            let doc = documents.get(site.file.as_path());
            units.extend(doc.and_then(|doc| cut.unit_at(doc, &holders, site.line)));
            found.push(Use {
                citation: holder.map(citation),
                sentence,
                relies: false,
                edited: holder.is_some_and(|h| touched.contains(h)),
                site,
            });
        }
        if !found.is_empty() {
            let used = Used {
                changed: what,
                places: found,
            };
            headings.push((if is_gone { Rank::Gone } else { Rank::Linked }, used));
        }
    }
    used.extend(headings);
    used.sort_by_key(|(rank, u)| (*rank, u.places.len()));
    let used = used.into_iter().map(|(_, used)| used).collect();

    let mut cited = Vec::new();
    for (key, site) in change.cites(&documents, &holders, anchors, &touched) {
        let defined = entities.sites(&key.0, &key.1, &key.2).first();
        let (Some(defined), false) = (defined, touched.contains(&key)) else {
            continue;
        };
        let unit = documents
            .get(defined.file.as_path())
            .and_then(|doc| cut.unit_at(doc, &holders, defined.line));
        units.extend(unit);
        let citation = citation(&key);
        cited.push(Cited {
            title: cut.title(&citation).unwrap_or_default().to_string(),
            citation,
            site,
        });
    }

    let mut closest = ranked(&cut, &Question::new(&change.text), limit, &units);
    // The change has the words that nothing else has, and they lead nowhere.
    closest.missing.clear();
    let found = Affected {
        since: since.as_str().chars().take(12).collect(),
        files: change.files.len(),
        used,
        unused,
        cited,
        closest,
    };
    Ok(Answer::new(found, manifest, &checked, &gathered.inputs()))
}

/// Where the branch left the base.
fn merge_base(manifest: &Manifest, base: Option<&str>) -> Result<git::ObjectId, String> {
    let root = manifest.root();
    let base = base.or_else(|| manifest.base()).ok_or(
        "no base to compare with: pass `--base <rev>`, or set `base` in the `[project]` table of the \
         project's manifest",
    )?;
    let of = |revision: &str| {
        git::resolve_revision(root, revision)
            .map(|r| r.commit)
            .map_err(|e| format!("`{revision}` names no commit: {e}"))
    };
    git::merge_base(root, &of(base)?, &of("HEAD")?)
        .map_err(|e| format!("cannot read the merge base of `{base}` and HEAD: {e}"))?
        .ok_or_else(|| {
            format!("`{base}` and HEAD have no merge base. A shallow clone may need more history")
        })
}

/// The files that differ.
pub(super) struct Change {
    files: BTreeMap<PathBuf, File>,
    /// The generated files and the changelogs that differ, which do not count as changed.
    others: BTreeMap<PathBuf, File>,
    /// The generated files of the project, whether they differ or not.
    pub(super) generated: HashSet<PathBuf>,
    /// The path that a renamed file had, by the one it has.
    renamed: HashMap<PathBuf, PathBuf>,
    /// The words to look for elsewhere: the messages of the commits, and the changed lines of documents
    /// and comments.
    text: String,
    /// The text of the removed lines.
    removed: String,
}

/// The lines of one file that differ, as the working tree counts them.
#[derive(Default)]
struct File {
    /// Each range of added lines, with the text that stood there before.
    added: Vec<(RangeInclusive<u32>, String)>,
    /// The line before each place where lines were removed, if it belongs to the same entry as they did.
    cuts: Vec<u32>,
}

impl File {
    fn lines(&self) -> impl Iterator<Item = u32> + '_ {
        let cuts = self.cuts.iter().map(|&line| line.max(1));
        let added = self.added.iter().flat_map(|(lines, _)| lines.clone());
        added.chain(cuts)
    }

    fn has(&self, line: u32) -> bool {
        self.added.iter().any(|(lines, _)| lines.contains(&line))
    }

    /// Whether the change itself wrote what a line says of `id`. A line can hold several sentences, or be
    /// wrapped anew, so one that named it before does not count.
    fn wrote(&self, line: u32, id: &str) -> bool {
        let mut added = self.added.iter();
        added.any(|(lines, before)| lines.contains(&line) && !before.contains(id))
    }
}

impl Change {
    /// Whether the file differs, generated files and changelogs included.
    pub(super) fn has(&self, rel: &Path) -> bool {
        self.files.contains_key(rel) || self.others.contains_key(rel)
    }

    /// The text that every file which differs had in the commit, by the path it has now. What is new, and
    /// what is not UTF-8, is left out.
    pub(super) fn old_texts(
        &self,
        manifest: &Manifest,
        since: &git::ObjectId,
    ) -> Result<HashMap<PathBuf, String>, String> {
        let before = |rel: &PathBuf| self.renamed.get(rel).unwrap_or(rel).clone();
        let now: Vec<&PathBuf> = self.files.keys().chain(self.others.keys()).collect();
        let paths: Vec<PathBuf> = now.iter().map(|rel| before(rel)).collect();
        let texts = git::blobs(manifest.root(), git::Source::Commit(since), &paths)
            .map_err(|e| format!("cannot read the files of {since}: {e}"))?;
        Ok(now
            .into_iter()
            .filter_map(|rel| Some((rel.clone(), texts.get(&before(rel))?.clone())))
            .collect())
    }

    /// Whether the change itself wrote these words on that line.
    pub(super) fn wrote(&self, site: &Site, words: &str) -> bool {
        let file = self.files.get(&site.file);
        let file = file.or_else(|| self.others.get(&site.file));
        file.is_some_and(|f| f.wrote(site.line, words))
    }

    fn read(manifest: &Manifest, model: &Model, since: &git::ObjectId) -> Result<Self, String> {
        let generated = crate::model::generated::generated_paths(
            manifest,
            model.changelog_crates(),
            model.listing(),
        );
        let mut messages = String::new();
        for id in git::rev_list(manifest.root(), &format!("{since}..HEAD"))
            .map_err(|e| format!("cannot list the commits since {since}: {e}"))?
        {
            messages += &git::commit_message(manifest.root(), &id)
                .map_err(|e| format!("cannot read the message of {id}: {e}"))?;
        }
        let ours = |rel: &Path| !generated.contains(rel) && !rel.ends_with(CHANGELOG_FILE);
        let mut change = Self {
            files: BTreeMap::new(),
            others: BTreeMap::new(),
            generated: HashSet::new(),
            renamed: HashMap::new(),
            text: messages,
            removed: String::new(),
        };
        let changed = git::changed_lines(manifest.root(), since)
            .map_err(|e| format!("cannot compare the working tree with {since}: {e}"))?;
        let documents: HashMap<&Path, &Document> = model
            .documents()
            .iter()
            .map(|d| (d.rel.as_path(), d))
            .collect();
        for one in changed {
            // Such a path is in no document's citation either.
            let Ok(rel) = String::from_utf8(one.path).map(PathBuf::from) else {
                continue;
            };
            let old = one.renamed_from.and_then(|old| String::from_utf8(old).ok());
            if let Some(old) = old {
                change.renamed.insert(rel.clone(), old.into());
            }
            let is_ours = ours(&rel);
            let mut file = File::default();
            for hunk in &one.hunks {
                let before = String::from_utf8_lossy(&hunk.removed).into_owned();
                for line in before.lines() {
                    if is_ours && is_prose(&rel, line) {
                        change.removed.push_str(line);
                        change.removed.push('\n');
                    }
                }
                if hunk.added == 0 {
                    file.cuts.push(hunk.first);
                } else {
                    // The end of an entry can be replaced by a new entry, and is changed too.
                    if hunk.first > 1 && !before.trim().is_empty() && !opens_an_entry(&before) {
                        file.cuts.push(hunk.first - 1);
                    }
                    let lines = hunk.first..=hunk.first + hunk.added - 1;
                    file.added.push((lines, before));
                }
            }
            if !is_ours {
                change.others.insert(rel, file);
                continue;
            }
            if let Some(doc) = documents.get(rel.as_path()) {
                change.add_text(doc, &file);
            }
            change.files.insert(rel, file);
        }
        for doc in model.documents() {
            if model.untracked().contains(&doc.rel) && ours(&doc.rel) {
                let mut file = File::default();
                let lines = 1..=doc.text.lines().count().max(1) as u32;
                file.added.push((lines, String::new()));
                change.add_text(doc, &file);
                change.files.insert(doc.rel.clone(), file);
            }
        }
        change.text.push_str(&change.removed);
        change.generated = generated;
        Ok(change)
    }

    fn add_text(&mut self, doc: &Document, file: &File) {
        for region in &doc.parsed.prose {
            for (line, n) in region.text.split('\n').zip(&region.lines) {
                if file.has(*n) {
                    self.text.push_str(line);
                    self.text.push('\n');
                }
            }
        }
    }

    /// The entries that the change cites, each with the first place that does: anywhere in a
    /// changed entry, in a changed section of another document, near changed code, or in a removed line.
    /// A principle inside a changed subject speaks for itself, so what it cites is left out.
    fn cites(
        &self,
        documents: &HashMap<&Path, &Document>,
        holders: &Holders,
        anchors: &Anchors,
        touched: &[EntryKey],
    ) -> Vec<(EntryKey, Option<Site>)> {
        let mut found: Vec<(EntryKey, Option<Site>)> = Vec::new();
        let mut add = |text: &str, site: Option<Site>| {
            if let Some(key) = entry_named(text, anchors) {
                if !found.iter().any(|(known, _)| *known == key) {
                    found.push((key, site));
                }
            }
        };
        for (rel, file) in &self.files {
            let Some(doc) = documents.get(rel.as_path()) else {
                continue;
            };
            let near = |line: u32| {
                let close = |from: u32, to: u32| from <= line + NEAR && line <= to + NEAR;
                // A guide of a hundred lines has sections on different things.
                if doc.is_markdown() {
                    let section = |line| doc.parsed.scope_at(line).map(|s| s.first);
                    return file
                        .lines()
                        .any(|changed| section(changed) == section(line));
                }
                file.added.iter().any(|(r, _)| close(*r.start(), *r.end()))
                    || file.cuts.iter().any(|&cut| close(cut, cut))
            };
            for seen in &doc.observations {
                let Observation::Span(span) = &seen.what else {
                    continue;
                };
                let site = Site {
                    file: rel.clone(),
                    line: seen.line,
                };
                let inside = match holders.of(&site) {
                    Some(entry) => touched.contains(entry),
                    None => near(seen.line),
                };
                if inside {
                    add(span, Some(site));
                }
            }
        }
        for word in self.removed.split(['`', '\n']) {
            add(word, None);
        }
        found
    }
}

/// Whether removed lines begin with the heading of an entry, so that the line before belonged to
/// another.
fn opens_an_entry(removed: &str) -> bool {
    let first = removed.lines().find(|l| !l.trim().is_empty());
    // A tag stands at a heading inside an entry.
    let mut names = MARKERS.iter().filter(|m| **m != "tag:");
    first.is_some_and(|l| l.starts_with('#') && names.any(|m| l.contains(&format!("`{m}"))))
}

/// Whether a line that no longer exists was text for a reader. No parser can tell for a line without its
/// file, so in code this goes by the sign of a comment. The words of code itself lead to the examples in
/// our documentation.
fn is_prose(rel: &Path, line: &str) -> bool {
    match rel.extension().and_then(|e| e.to_str()) {
        Some("md") => true,
        Some("rs") => line.contains("//"),
        Some("toml" | "yml" | "yaml") => line.contains('#'),
        _ => false,
    }
}

/// The entry that a text cites. `None` for a path, a register or an area, which say little about what
/// may be false.
fn entry_named(text: &str, anchors: &Anchors) -> Option<EntryKey> {
    match candidate(text, anchors) {
        Candidate::Reference { kind, anchor, id }
            if !kind.takes_a_path() && !kind.is_register() && !kind.is_planned() =>
        {
            Some((kind, anchor.to_string(), id.to_string()))
        }
        _ => None,
    }
}

/// The narrowest entry around a line, and the subject around a principle or an assumption, whose
/// text it is part of too.
fn entries_at<'h>(
    holders: &'h Holders,
    rel: &Path,
    line: u32,
) -> impl Iterator<Item = &'h EntryKey> {
    let around = holders.around(&Site {
        file: rel.to_path_buf(),
        line,
    });
    let declaration = |(kind, ..): &&EntryKey| ["principle", "assumption"].contains(&kind.name());
    let count = match around.first() {
        Some(first) if declaration(first) => 2,
        _ => 1,
    };
    around.into_iter().take(count)
}

/// What a citation of the file names.
fn path_key(anchors: &Anchors, rel: &Path) -> EntryKey {
    let owner = anchors.owning(rel);
    let inside = rel.strip_prefix(&owner.path).unwrap_or(rel);
    (
        Kind::new("path"),
        owner.name.clone(),
        crate::model::slashed(inside).to_string(),
    )
}

fn citation((kind, anchor, id): &EntryKey) -> String {
    spelled(kind.name(), anchor, id)
}

/// A line as it stands, for a place that is in no passage.
fn line_of(text: &str, line: u32) -> Option<String> {
    let text = text.lines().nth(line.checked_sub(1)? as usize)?;
    Some(shortened(text.trim()))
}
