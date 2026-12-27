//! What a changed heading leaves behind: links to its section, and text that names it. No citation
//! connects these with the change. See `design@query@search-starts-from-a-change`.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};

use knowledge_architect_git as git;

use super::change::Change;
use super::passages::without_marker;
use super::phrase::Phrase;
use crate::model::document::{md, Observation, Parsed, ScopeKind};
use crate::model::handbook;
use crate::model::resolve::{has_scheme, link_target};
use crate::model::table::{Anchors, Site};
use crate::{Manifest, Model};

/// How many words a heading has at least for its name to be looked for. "Limits" is in every text.
const TELLING: usize = 3;

/// Something that the change did to a page, with the places that may count on how it was.
pub(super) struct Left {
    /// Whether it removed a heading, so that whoever counts on it is wrong.
    pub(super) is_gone: bool,
    /// What the change did, for the answer.
    pub(super) what: String,
    pub(super) places: Vec<Named>,
}

/// One place that links to a section or names it.
pub(super) struct Named {
    pub(super) site: Site,
    /// The link or the heading as the text has it, up to the end of the line.
    pub(super) words: String,
}

/// A changed page, by its headings.
struct Page {
    /// The anchor of each heading that it had and has no more, with its text.
    gone: BTreeMap<String, String>,
    /// The anchors of the sections with another text than before.
    changed: HashSet<String>,
}

/// The places that link to a changed or lost section of a page, or name a heading that no page has any
/// more. Generated pages count too, since a link to a page of the handbook leads to one.
pub(super) fn left_behind(
    manifest: &Manifest,
    model: &Model,
    anchors: &Anchors,
    outside: &[(PathBuf, String)],
    since: &git::ObjectId,
    change: &Change,
) -> Result<Vec<Left>, String> {
    let old = change.old_texts(manifest, since)?;
    let pages = pages(manifest, &old)?;
    let mut lost: BTreeMap<String, Vec<Named>> = BTreeMap::new();
    let mut linked: BTreeMap<String, Vec<Named>> = BTreeMap::new();
    let documents = || {
        let mut kept = model.documents().iter();
        std::iter::from_fn(move || kept.find(|d| !change.generated.contains(&d.rel)))
    };

    for doc in documents().filter(|d| d.is_markdown()) {
        for seen in &doc.observations {
            let Observation::Link(target) = &seen.what else {
                continue;
            };
            let (file, anchor) = target.split_once('#').unwrap_or((target, ""));
            let Some((rel, name)) = linked_page(anchors, &doc.rel, file) else {
                continue;
            };
            let Some(page) = pages.get(&rel) else {
                continue;
            };
            let named = Named {
                site: Site {
                    file: doc.rel.clone(),
                    line: seen.line,
                },
                words: target.clone(),
            };
            if let Some(heading) = page.gone.get(anchor) {
                // It is dead even if the change wrote it, for instance after a rename of the page.
                lost.entry(heading.clone()).or_default().push(named);
            } else if rel == doc.rel || change.wrote(&named.site, target) {
                // Its author has just had it before them.
            } else if page.changed.contains(anchor) {
                let what = format!("{name}#{anchor}");
                linked.entry(what).or_default().push(named);
            } else if anchor.is_empty() && !page.gone.is_empty() {
                let what = format!("{name}, which lost a heading");
                linked.entry(what).or_default().push(named);
            }
        }
    }

    let mut known: HashSet<String> = documents()
        .filter(|d| d.is_markdown())
        .flat_map(|d| headings(&d.parsed))
        .map(|h| h.text.to_lowercase())
        .collect();
    // A heading can move to another published page. The model does not hold these.
    for rel in change.generated.iter().filter(|rel| is_markdown(rel)) {
        let published = headings(&md::parse(&text_now(manifest, rel)?));
        known.extend(published.into_iter().map(|h| h.text.to_lowercase()));
    }
    let names: BTreeSet<&String> = pages
        .values()
        .flat_map(|page| page.gone.values())
        .filter(|text| text.split_whitespace().count() >= TELLING)
        .filter(|text| !known.contains(&text.to_lowercase()))
        .collect();
    let names: Vec<(&String, Phrase)> = names
        .into_iter()
        .filter_map(|text| Some((text, Phrase::new(text)?)))
        .collect();
    let phrases: Vec<&Phrase> = names.iter().map(|(_, phrase)| phrase).collect();
    let texts = documents()
        .map(|d| (&d.rel, &d.text))
        .chain(outside.iter().map(|(rel, text)| (rel, text)));
    for (rel, text) in texts {
        for ((name, phrase), places) in names.iter().zip(Phrase::places_of(&phrases, text)) {
            if places.is_empty() {
                continue;
            }
            // Without it before, the change itself wrote it, for instance to say that the heading is gone.
            if change.has(rel) && !old.get(rel).is_some_and(|b| !phrase.places(b).is_empty()) {
                continue;
            }
            // "Draw the line first" is a heading of today, and has the words of "Draw the line".
            let lower = name.to_lowercase();
            let longer = known.iter().filter(|k| k.contains(&lower));
            let longer: Vec<Phrase> = longer.filter_map(|k| Phrase::new(k)).collect();
            let of_longer: Vec<_> = longer.iter().flat_map(|k| k.places(text)).collect();
            for place in places {
                if of_longer
                    .iter()
                    .any(|l| l.start <= place.start && place.end <= l.end)
                {
                    continue;
                }
                let site = Site {
                    file: rel.clone(),
                    line: text[..place.start].matches('\n').count() as u32 + 1,
                };
                let of_name = lost.entry(name.to_string()).or_default();
                // A link often has the heading for its text.
                if !of_name.iter().any(|n| n.site == site) {
                    // The end is the last character, and the row needs the first line alone.
                    let from = &text[place.start..];
                    let end = place.end - place.start;
                    let end = end + from[end..].chars().next().map_or(0, char::len_utf8);
                    let words = from[..end].lines().next().unwrap_or_default();
                    let words = words.trim_end().to_string();
                    of_name.push(Named { site, words });
                }
            }
        }
    }

    let lost = lost.into_iter().map(|(heading, places)| Left {
        is_gone: true,
        what: format!("the heading “{heading}”, which is gone"),
        places,
    });
    let linked = linked.into_iter().map(|(what, places)| Left {
        is_gone: false,
        what,
        places,
    });
    Ok(lost.chain(linked).collect())
}

/// The changed documents that existed before, by the path that they have now.
fn pages(
    manifest: &Manifest,
    old: &HashMap<PathBuf, String>,
) -> Result<HashMap<PathBuf, Page>, String> {
    let mut pages = HashMap::new();
    for (rel, before) in old {
        if !is_markdown(rel) {
            continue;
        }
        let now = text_now(manifest, rel)?;
        let now_has = headings(&md::parse(&now));
        let had = headings(&md::parse(before));
        let mut page = Page {
            gone: BTreeMap::new(),
            changed: HashSet::new(),
        };
        for heading in had {
            let same = now_has.iter().find(|h| h.anchor == heading.anchor);
            match same {
                Some(same) if section(&now, same) != section(before, &heading) => {
                    page.changed.insert(heading.anchor);
                }
                Some(_) => {}
                None if now_has.iter().any(|h| h.text == heading.text) => {}
                None => {
                    page.gone.insert(heading.anchor, heading.text);
                }
            }
        }
        pages.insert(rel.clone(), page);
    }
    Ok(pages)
}

fn is_markdown(rel: &Path) -> bool {
    rel.extension().is_some_and(|e| e == "md")
}

/// The text that a file has on disk, and none if it is not there.
fn text_now(manifest: &Manifest, rel: &Path) -> Result<String, String> {
    match std::fs::read(manifest.root().join(rel)) {
        Ok(bytes) => Ok(String::from_utf8_lossy(&bytes).into_owned()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
        Err(e) => Err(format!("cannot read {}: {e}", crate::model::slashed(rel))),
    }
}

/// The lines of a section, without the blank ones at its end.
fn section<'t>(text: &'t str, heading: &Heading) -> Vec<&'t str> {
    let (first, last) = (heading.first as usize, heading.last as usize);
    let mut lines: Vec<&str> = text.lines().take(last).skip(first - 1).collect();
    while lines.last().is_some_and(|l| l.trim().is_empty()) {
        lines.pop();
    }
    lines
}

/// The page that a link leads to, and how to call it. `None` if it leads outside the project or cannot
/// be read from here.
fn linked_page(anchors: &Anchors, from: &Path, file: &str) -> Option<(PathBuf, String)> {
    if let Some(page) = file.strip_prefix("handbook:") {
        return Some((Path::new(handbook::OUTPUT).join(page), file.to_string()));
    }
    // Where such a page is published, its relative links lead somewhere else.
    if has_scheme(file) || anchors.handbook_source(from) {
        return None;
    }
    let rel = match file {
        "" => from.to_path_buf(),
        file => link_target(from, file).ok()?,
    };
    let name = match rel.strip_prefix(handbook::OUTPUT) {
        Ok(page) => format!("handbook:{}", crate::model::slashed(page)),
        Err(_) => crate::model::slashed(&rel).to_string(),
    };
    Some((rel, name))
}

/// A heading and the lines of its section, those of the sections inside it included.
struct Heading {
    /// The one that GitHub makes.
    anchor: String,
    text: String,
    first: u32,
    last: u32,
}

fn headings(parsed: &Parsed) -> Vec<Heading> {
    let mut seen: HashMap<String, usize> = HashMap::new();
    let mut found = Vec::new();
    for scope in &parsed.scopes {
        let ScopeKind::Section(_) = scope.kind else {
            continue;
        };
        let mut anchor: String = scope
            .name
            .trim()
            .to_lowercase()
            .chars()
            .filter(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_'))
            .map(|c| if c == ' ' { '-' } else { c })
            .collect();
        let count = seen.entry(anchor.clone()).or_default();
        if *count > 0 {
            anchor = format!("{anchor}-{count}");
        }
        *count += 1;
        found.push(Heading {
            anchor,
            text: without_marker(&scope.name).to_string(),
            first: scope.first,
            last: scope.last,
        });
    }
    found
}
