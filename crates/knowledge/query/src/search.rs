//! `search`: the passages closest to some words, every place that has a phrase, or what a change may
//! affect.
//!
//! [`search`] ranks, so it answers from what the walk reads and promises nothing about what it leaves
//! out. [`find_phrase`] has to be complete, so it reads every file it can and counts the others.

mod change;
mod headings;
mod passages;
mod phrase;
mod rank;
mod words;

use std::collections::HashSet;
use std::ops::Range;
use std::path::{Path, PathBuf};

use crate::model::listing::{historical_excerpt, work_material, Outside};
use crate::model::table::{spelled, Holders, Site};
use crate::{Answer, Manifest};
pub use change::{affected, Affected, Cited, Use, Used};
use passages::{Cut, Passage};
use rank::{Index, Question};

/// What [`search`] found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Closest {
    /// Entries of the record, the closest first.
    pub record: Matches,
    /// Code and documents that are no entry, the closest first.
    pub elsewhere: Matches,
    /// The words of the question that no passage has. Code outside a comment can still have one.
    pub missing: Vec<String>,
}

/// The beginning of a ranked list.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Matches {
    /// As many as were asked for.
    pub shown: Vec<Match>,
    /// How many have at least one of the words.
    pub total: usize,
}

/// An entry of the record, a section of a document, an item of a Rust file or a comment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Match {
    /// What [`show`](crate::show()) takes, for an entry of the record.
    pub citation: Option<String>,
    /// The title, or the name of the item. Empty for a comment that stands alone.
    pub title: String,
    /// Where `excerpt` is.
    pub site: Site,
    /// The sentence with the most telling words of the question, shortened if it is long.
    pub excerpt: String,
}

impl Closest {
    /// Whether no passage has any of the words.
    pub fn found_nothing(&self) -> bool {
        self.record.total + self.elsewhere.total == 0
    }
}

/// The entries, the code and the other documents that share the most telling words with `question`,
/// at most `limit` of the record and as many others. A word tells more the fewer passages have it, and
/// a passage need not have all of them. See `design@query@search-ranks-by-words`.
///
/// It reads what the check reads. So a file that a `[walk]` row leaves out is not among the
/// answers, and neither is a generated one. Changelogs are left out too, since they tell what was true in
/// each release.
///
/// # Errors
///
/// `klarch` prints the message and exits 2.
///
/// - The project cannot be read, or one of the first three phases of the check found something.
/// - `question` has no word.
pub fn search(
    manifest: &Manifest,
    question: &str,
    limit: usize,
    checker: &[&Path],
) -> Result<Answer<Closest>, String> {
    let model = crate::Model::build(manifest, checker).map_err(|e| e.to_string())?;
    let (gathered, checked) = crate::model::foundation::complete_working_tree(manifest, &model)?;
    let asked = Question::new(question);
    if asked.is_empty() {
        return Err(format!(
            "there is no word to search for. `{} show` opens a citation",
            manifest.command()
        ));
    }
    let holders = Holders::build(&model, checked.anchors(), checked.entities());
    let cut = Cut::of(&model, checked.anchors(), checked.entities(), &holders);
    let found = ranked(&cut, &asked, limit, &HashSet::new());
    Ok(Answer::new(found, manifest, &checked, &gathered.inputs()))
}

/// The units closest to a question, apart from those whose positions are in `without`.
fn ranked(cut: &Cut, asked: &Question, limit: usize, without: &HashSet<usize>) -> Closest {
    let (units, passages) = (&cut.units, &cut.passages);
    let mut index = Index::default();
    for passage in passages {
        index.add(&[
            (&units[passage.unit].title, 2.0),
            (&passage.heading, 1.0),
            (&passage.text, 1.0),
        ]);
    }

    // The closest passage speaks for its unit. Adding them up would favour what is long.
    let mut best: Vec<Option<(f64, usize)>> = vec![None; units.len()];
    for (at, score) in index.scores(asked).into_iter().enumerate() {
        let of_unit = &mut best[passages[at].unit];
        if score > 0.0
            && !without.contains(&passages[at].unit)
            && of_unit.is_none_or(|(b, _)| score > b)
        {
            *of_unit = Some((score, at));
        }
    }
    let mut ranked: Vec<(f64, usize)> = best.into_iter().flatten().collect();
    // Equal scores keep the order of the documents.
    ranked.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));

    let mut found = Closest {
        record: Matches::default(),
        elsewhere: Matches::default(),
        missing: index
            .missing(asked.text())
            .into_iter()
            .map(Into::into)
            .collect(),
    };
    for (_, at) in ranked {
        let passage = &passages[at];
        let unit = &units[passage.unit];
        let list = match unit.citation {
            Some(_) => &mut found.record,
            None => &mut found.elsewhere,
        };
        list.total += 1;
        if list.shown.len() < limit {
            let (line, excerpt) = excerpt(&index, asked, passage);
            list.shown.push(Match {
                citation: unit.citation.clone(),
                title: unit.title.clone(),
                site: Site {
                    file: passage.site.file.clone(),
                    line,
                },
                excerpt,
            });
        }
    }
    found
}

/// How many characters of a sentence are shown.
const EXCERPT: usize = 200;

/// The sentence of a passage that shows best why it was found, and its line.
fn excerpt(index: &Index, asked: &Question, passage: &Passage) -> (u32, String) {
    let sentences = passage.sentences();
    let best = index.best(asked, sentences.iter().map(|r| &passage.text[r.clone()]));
    let Some(range) = best.map(|i| sentences[i].clone()) else {
        return (passage.site.line, String::new());
    };
    (
        passage.line_at(range.start),
        shortened(passage.text[range].trim()),
    )
}

/// At most [`EXCERPT`] characters, with `…` if there are more.
fn shortened(text: &str) -> String {
    match text.char_indices().nth(EXCERPT) {
        Some((end, _)) => format!("{}…", text[..end].trim_end()),
        None => text.to_string(),
    }
}

/// How many characters are shown before a phrase that stands far inside a long line.
const BEFORE: usize = 60;

/// A sentence, shortened so that `place` is still in it.
fn with_in_sight(sentence: &str, place: &Range<usize>) -> String {
    if sentence[..place.end].chars().count() <= EXCERPT {
        shortened(sentence)
    } else {
        around(sentence, place)
    }
}

/// The lines that hold a place, joined, shortened and with the place in sight.
fn around(text: &str, place: &Range<usize>) -> String {
    let line = text[..place.start].rfind('\n').map_or(0, |at| at + 1);
    let end = text[place.end..]
        .find('\n')
        .map_or(text.len(), |at| place.end + at);
    let before = text[line..place.start].char_indices().rev().nth(BEFORE);
    let from = before.map_or(line, |(at, _)| line + at);
    let lines: Vec<&str> = text[from..end].lines().map(str::trim).collect();
    let open = if from > line { "…" } else { "" };
    format!("{open}{}", shortened(&lines.join(" ")))
}

/// What [`find_phrase`] found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Places {
    /// Every place, in the order of the files.
    pub places: Vec<Place>,
    /// The places are in generated files, and no other file that was read has the phrase. Their source can
    /// word it differently, for instance with a placeholder for the name of a command, or belong to a
    /// dependency.
    pub only_generated: bool,
    /// How many files were read.
    pub read: usize,
    /// The files that were not read, by reason.
    pub unread: Unread,
}

/// One place that has a phrase.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    /// The narrowest entry of the record around it.
    pub citation: Option<String>,
    /// Where the phrase begins.
    pub site: Site,
    /// The lines that hold the phrase, joined and shortened.
    pub excerpt: String,
}

/// How many files of the project [`find_phrase`] left out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Unread {
    /// Files that the project's tools write. They are read only if no other file has the phrase.
    pub generated: usize,
    /// The material of working documents and the saved discussions, which nobody keeps up to date.
    pub historical: usize,
    /// Binary files, and text that is not UTF-8.
    pub binary: usize,
    /// Symbolic links, submodules and other repositories. Git lists each as one entry without its text.
    pub linked: usize,
}

/// Every place in the project that has `phrase`, whatever the case of its letters.
///
/// Only words are compared, so line breaks, the signs of a comment, punctuation and emphasis do not
/// matter, neither in the files nor in `phrase`. See `design@query@search-finds-a-phrase`.
///
/// It reads the whole text of every file that Git tracks or would add, also of those that the check
/// leaves out, since somebody who corrects a statement has to find all of its copies. [`Unread`] counts
/// the exceptions.
///
/// # Errors
///
/// `klarch` prints the message and exits 2.
///
/// - The project cannot be read, or one of the first three phases of the check found something.
/// - A file cannot be read. The answer would otherwise look complete.
/// - `phrase` has no word.
pub fn find_phrase(
    manifest: &Manifest,
    phrase: &str,
    checker: &[&Path],
) -> Result<Answer<Places>, String> {
    let model = crate::Model::build(manifest, checker).map_err(|e| e.to_string())?;
    let (gathered, checked) = crate::model::foundation::complete_working_tree(manifest, &model)?;
    let phrase = phrase::Phrase::new(phrase).ok_or("there is no word to search for")?;
    let holders = Holders::build(&model, checked.anchors(), checked.entities());
    let generated = crate::model::generated::generated_paths(
        manifest,
        model.changelog_crates(),
        model.listing(),
    );
    let mut found = Places {
        places: Vec::new(),
        only_generated: false,
        read: 0,
        unread: Unread::default(),
    };
    let mut files: Vec<&Path> = model.listing().iter().map(PathBuf::as_path).collect();
    files.sort();
    let (written, kept): (Vec<&Path>, Vec<&Path>) =
        files.into_iter().partition(|rel| generated.contains(*rel));
    for rel in kept {
        if historical_excerpt(rel) || work_material(rel) {
            found.unread.historical += 1;
        } else {
            found.look_in(rel, manifest.root(), &phrase, &holders)?;
        }
    }
    // Each sentence of a generated page would be listed twice, so they matter only when it is nowhere
    // else.
    if found.places.is_empty() {
        for rel in written {
            found.look_in(rel, manifest.root(), &phrase, &holders)?;
        }
        found.only_generated = !found.places.is_empty();
    } else {
        found.unread.generated = written.len();
    }
    Ok(Answer::new(found, manifest, &checked, &gathered.inputs()))
}

impl Places {
    /// Add the places in one file, or count it as unread.
    fn look_in(
        &mut self,
        rel: &Path,
        root: &Path,
        phrase: &phrase::Phrase,
        holders: &Holders,
    ) -> Result<(), String> {
        let path = root.join(rel);
        let refused = |e| format!("cannot read {}: {e}", crate::model::slashed(rel));
        match path.symlink_metadata() {
            Ok(meta) if meta.is_file() => {}
            Ok(_) => {
                self.unread.linked += 1;
                return Ok(());
            }
            // The index can still list a file that is deleted.
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(e) => return Err(refused(e)),
        }
        let bytes = std::fs::read(&path).map_err(refused)?;
        let binary = Outside::from_bytes(&bytes) == Outside::Binary;
        // Text in another encoding would lose its accents, and a phrase with one be missed unnoticed.
        let Some(text) = String::from_utf8(bytes).ok().filter(|_| !binary) else {
            self.unread.binary += 1;
            return Ok(());
        };
        self.read += 1;
        for place in phrase.places(&text) {
            let site = Site {
                file: rel.to_path_buf(),
                line: text[..place.start].matches('\n').count() as u32 + 1,
            };
            self.places.push(Place {
                citation: holders
                    .of(&site)
                    .map(|(kind, anchor, id)| spelled(kind.name(), anchor, id)),
                excerpt: around(&text, &place),
                site,
            });
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A paragraph can be one long line, and not the first of its file.
    #[test]
    fn the_text_around_a_phrase_far_inside_a_line_starts_a_little_before_it() {
        let text = format!("Élan\n{}a gap is kept\nand more\n", "é ".repeat(200));
        let start = text.find("a gap").expect("the phrase");
        let shown = around(&text, &(start..start + 4));
        assert_eq!(shown, format!("…{}a gap is kept", "é ".repeat(BEFORE / 2)));
        assert_eq!(around("Élan\n  a gap\n", &(8..12)), "a gap");
    }
}
