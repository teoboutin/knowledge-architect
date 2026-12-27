//! Print the answer of a command and choose the exit code, per `design@cli@exit-code-ladder`. The
//! commands themselves print nothing, per
//! `design@knowledge-architect@a-typed-command-returns-its-outcome`.
//!
//! If stdout cannot be written, as when nobody reads it any more, these functions end the process
//! with exit 2.

use std::io::Write as _;
use std::process::ExitCode;

use crate::output::{line, write};
use crate::{
    Affected, Answer, ChangesInRange, Cited, Closest, IdLookup, IdState, Listing, Match, Matches,
    Partitions, Places, ProjectMap, Shown,
};

/// 1 for a negative answer.
fn exit(negative: bool) -> ExitCode {
    ExitCode::from(u8::from(negative))
}

/// Tell on stderr that the answer can lack something. It comes before the answer, so that it stands at
/// the top where a caller joins the two streams and cuts the end off.
fn warn_of_broken_citations<T>(answer: &Answer<T>) {
    if !answer.broken.is_empty() {
        // `eprint!` would panic if nobody reads stderr.
        let _ = write!(std::io::stderr(), "{}", broken_text(answer));
    }
}

fn broken_text<T>(answer: &Answer<T>) -> String {
    let count = match answer.broken.len() {
        1 => "1 citation in the record names".to_string(),
        n => format!("{n} citations in the record name"),
    };
    let mut text = String::new();
    line!(
        text,
        "warning: {count} nothing, so a list of references can be incomplete. `{} check` gives each \
         with its repair:",
        answer.command
    );
    for broken in answer.broken.iter().take(NAMED) {
        line!(text, "  {}  `{}`", broken.site, broken.text);
    }
    if answer.broken.len() > NAMED {
        line!(text, "  and {} more", answer.broken.len() - NAMED);
    }
    text
}

/// How many broken citations a warning names. It comes with every lookup, and after a rename there can
/// be dozens.
const NAMED: usize = 3;

/// Print the answers of [`show`](crate::show()) with a blank line between two. Returns exit 1 unless
/// everything was found.
pub fn show(answer: &Answer<Vec<Shown>>) -> ExitCode {
    warn_of_broken_citations(answer);
    let answers = &answer.found;
    let texts: Vec<&str> = answers.iter().map(|a| a.text.as_str()).collect();
    write(&texts.join("\n"));
    exit(answers.iter().any(|a| !a.found))
}

/// Print a line for each entry, and those with a `kind` under it. A note goes to stderr if one of the
/// words is the name of a component. Returns exit 1 for a search that found nothing.
pub fn list(answer: &Answer<Listing>) -> ExitCode {
    warn_of_broken_citations(answer);
    let listing = &answer.found;
    write(&listing_text(listing));
    if let Some(name) = &listing.component_among_words {
        // `eprintln!` would panic if nobody reads stderr.
        let _ = writeln!(
            std::io::stderr(),
            "note: {name} was looked for in the titles; `--in {name}` lists the entries it keeps"
        );
    }
    exit(listing.found_nothing())
}

fn listing_text(listing: &Listing) -> String {
    let mut text = String::new();
    if let Some(home) = &listing.home {
        line!(text, "in {home}");
    }
    let indent = if listing.by_kind { "  " } else { "" };
    let mut kind = None;
    for entry in &listing.entries {
        if listing.by_kind && kind != Some(&entry.kind) {
            line!(
                text,
                "{}",
                entry.kind.as_deref().unwrap_or("[missing kind]")
            );
            kind = Some(&entry.kind);
        }
        line!(text, "{indent}{}  {}", entry.citation, entry.title);
        for heading in &entry.headings {
            line!(text, "{indent}    under it: {heading}");
        }
    }
    // The last line shows a reader that the list was not cut short.
    if listing.entries.is_empty() {
        line!(text, "(no entry)");
    } else {
        line!(text, "{} in all", listing.entries.len());
    }
    text
}

/// Print the closest entries of the record, then the closest passages elsewhere, two lines for each.
/// Returns exit 1 if nothing has any of the words.
pub fn search(answer: &Answer<Closest>) -> ExitCode {
    warn_of_broken_citations(answer);
    write(&closest_text(&answer.found));
    exit(answer.found.found_nothing())
}

fn closest_text(found: &Closest) -> String {
    let mut text = String::new();
    append_matches(&mut text, "In the record", &found.record);
    append_matches(&mut text, "In code and other documents", &found.elsewhere);
    if !found.missing.is_empty() {
        line!(text, "No passage has: {}", found.missing.join(" "));
    }
    // A reader who stops at the last row could take the list for everything that matters.
    line!(
        text,
        "Something that matters can be missing. Try other words too."
    );
    text
}

/// Print what cites something that was changed, what is cited beside the change, and what shares its
/// words. Returns exit 1 if there is nothing.
pub fn affected(answer: &Answer<Affected>) -> ExitCode {
    warn_of_broken_citations(answer);
    write(&affected_text(&answer.found));
    exit(answer.found.found_nothing())
}

fn affected_text(found: &Affected) -> String {
    let mut text = String::new();
    if found.files == 0 && found.used.is_empty() {
        line!(
            text,
            "No file differs from {}, generated files and changelogs apart.",
            found.since
        );
        return text;
    }
    let places: usize = found.used.iter().map(|u| u.places.len()).sum();
    // A harness can cut a long answer, so the first lines say what follows.
    line!(
        text,
        "What the changes since {} may make false: {places} places that cite, link to or name what you \
         changed, {} entries cited in it or beside it, and what only shares its words. Most of it will still be \
         true. Each place shows one sentence, and another one of the same entry can be the false one. So open \
         the entries that your change could concern.",
        found.since,
        found.cited.len()
    );
    line!(text);
    if places > 0 {
        line!(
            text,
            "Places that cite, link to or name what you changed. A * marks an entry that you also edited."
        );
        for used in &found.used {
            line!(text, "\n{}", used.changed);
            for place in &used.places {
                let mark = if place.edited { '*' } else { ' ' };
                let citation = match &place.citation {
                    Some(citation) => format!("{citation}  {}", place.site),
                    None => place.site.to_string(),
                };
                let relies = if place.relies { "  relies on it" } else { "" };
                line!(text, "  {mark} {citation}{relies}");
                if !place.sentence.is_empty() {
                    line!(text, "        {}", place.sentence);
                }
            }
        }
        line!(text);
    }
    if found.unused > 0 {
        line!(
            text,
            "Changed entries that nothing else cites: {}\n",
            found.unused
        );
    }
    if !found.cited.is_empty() {
        line!(text, "Entries cited in what you changed or beside it");
        for Cited {
            citation,
            title,
            site,
        } in &found.cited
        {
            let site = match site {
                Some(site) => site.to_string(),
                None => "in a line you removed".to_string(),
            };
            line!(text, "  {citation}  {title}\n      {site}");
        }
        line!(text);
    }
    append_matches(
        &mut text,
        "Not linked, in the record",
        &found.closest.record,
    );
    append_matches(
        &mut text,
        "Not linked, in code and other documents",
        &found.closest.elsewhere,
    );
    line!(
        text,
        "Something that your change makes false can be missing here."
    );
    text
}

/// Two lines for each match. Nothing if there is none.
fn append_matches(text: &mut String, place: &str, matches: &Matches) {
    if matches.total == 0 {
        return;
    }
    line!(
        text,
        "{place}, the closest {} of {} with any of the words",
        matches.shown.len(),
        matches.total
    );
    for found in &matches.shown {
        let Match {
            citation,
            title,
            site,
            excerpt,
        } = found;
        let (first, second) = match citation {
            Some(citation) => (format!("{citation}  {title}"), format!("{site}  {excerpt}")),
            None => (format!("{site}  {title}"), excerpt.clone()),
        };
        line!(text, "  {}", first.trim_end());
        if !second.is_empty() {
            line!(text, "      {}", second.trim_end());
        }
    }
    line!(text);
}

/// Print a line for each place that has the phrase, with the entry around it and the text below, then
/// what was read. Returns exit 1 if there is none.
pub fn places(answer: &Answer<Places>) -> ExitCode {
    warn_of_broken_citations(answer);
    write(&places_text(&answer.found));
    exit(answer.found.places.is_empty())
}

fn places_text(found: &Places) -> String {
    let mut text = String::new();
    for place in &found.places {
        let citation = place.citation.as_deref().unwrap_or_default();
        line!(text, "{}", format!("{}  {citation}", place.site).trim_end());
        line!(text, "    {}", place.excerpt);
    }
    let count = match found.places.len() {
        0 => "nowhere".to_string(),
        1 => "1 place".to_string(),
        n => format!("{n} places"),
    };
    if found.only_generated {
        line!(
            text,
            "Only generated files have it. Their source can word it differently, or belong to a dependency."
        );
    }
    let left_out = &found.unread;
    let left_out: Vec<String> = [
        (left_out.generated, "generated"),
        (
            left_out.historical,
            "in the material of working documents or in saved discussions",
        ),
        (left_out.binary, "binary or not UTF-8"),
        (left_out.linked, "links or other repositories"),
    ]
    .iter()
    .filter(|(n, _)| *n > 0)
    .map(|(n, what)| format!("{n} {what}"))
    .collect();
    let left_out = if left_out.is_empty() {
        String::new()
    } else {
        format!(". Not read: {}", left_out.join(", "))
    };
    line!(text, "{count}, in {} files read{left_out}", found.read);
    text
}

/// Print a line for each component and location, then where a component keeps its registers.
pub fn components(answer: &Answer<ProjectMap>) -> ExitCode {
    warn_of_broken_citations(answer);
    let map = &answer.found;
    write(&map_text(map));
    ExitCode::SUCCESS
}

fn map_text(map: &ProjectMap) -> String {
    let mut text = String::new();
    for anchor in &map.anchors {
        let held: Vec<String> = anchor
            .registers
            .iter()
            .map(|held| match &held.home {
                Some(home) => format!("{} {} in {home}", held.register, held.entries),
                None => format!("{} {}", held.register, held.entries),
            })
            .collect();
        let description = match anchor.description.trim() {
            "" => String::new(),
            text => format!("  — {text}"),
        };
        line!(
            text,
            "{}{}  {}  {}{description}",
            anchor.prefix,
            anchor.name,
            anchor.path,
            held.join(", ")
        );
    }
    line!(text);
    let places: Vec<String> = map
        .places
        .iter()
        .map(|(name, inside)| format!("{name} {inside}"))
        .collect();
    line!(text, "Places inside a component: {}", places.join(", "));
    line!(
        text,
        "`{} list <register> --in <component>` lists one register.",
        map.command
    );
    text
}

/// Print for each id that it is free, the citations of the entries that have it, or why it is no id.
/// Returns exit 1 unless all of them are free.
pub fn id(answer: &Answer<IdLookup>) -> ExitCode {
    warn_of_broken_citations(answer);
    let lookup = &answer.found;
    write(&ids_text(lookup));
    exit(!lookup.all_free())
}

fn ids_text(lookup: &IdLookup) -> String {
    let width = lookup.ids.iter().map(|(id, _)| id.len()).max().unwrap_or(0);
    let indent = " ".repeat(width + 2);
    let mut text = String::new();
    for (id, state) in &lookup.ids {
        let pad = " ".repeat(width - id.len());
        let answer = match state {
            IdState::Free => "free".to_string(),
            IdState::Taken(citations) => citations.join(&format!("\n{indent}")),
            IdState::Invalid => not_an_id(id),
        };
        line!(text, "{id}{pad}  {answer}");
    }
    text
}

/// Why `candidate` is refused. Somebody who pasted a whole citation is told what part to give.
fn not_an_id(candidate: &str) -> String {
    // Do not offer the last segment as the id to try, since it may be malformed too. Do not speak
    // of an anchor, since the citation of a goal has none.
    let repair = if candidate.contains('@') {
        "; give the id alone, the part after the last `@`"
    } else {
        ""
    };
    format!("not an id: an id matches [a-z0-9]+(-[a-z0-9]+)+{repair}")
}

/// Print the inventory of each share, with its entries if `bodies` is set, or that there is nothing to
/// divide.
pub fn partitions(answer: &Answer<Partitions>, bodies: bool) -> ExitCode {
    warn_of_broken_citations(answer);
    let partitions = &answer.found;
    write(&partitions_text(partitions, bodies));
    ExitCode::SUCCESS
}

fn partitions_text(partitions: &Partitions, bodies: bool) -> String {
    let mut text = String::new();
    if partitions.parts.is_empty() {
        let under = partitions
            .component
            .as_ref()
            .map_or(String::new(), |c| format!(" under {c}"));
        line!(
            text,
            "The register {} has no entry{under} to divide.",
            partitions.register
        );
    }
    for part in &partitions.parts {
        line!(text, "{}", part.inventory);
        if bodies {
            line!(text, "{}", part.collection);
        }
    }
    text
}

/// Print the changes, then what could not be placed. Returns exit 1 if there is any of the latter.
pub fn changelog(changes: &ChangesInRange) -> ExitCode {
    write(&changes_text(changes));
    exit(!changes.unheld.is_empty())
}

fn changes_text(changes: &ChangesInRange) -> String {
    // The layout puts a blank line above each version, the first included.
    let body = changes.body.strip_prefix('\n').unwrap_or(&changes.body);
    let body = body.trim_end_matches('\n');
    let mut text = match (body.is_empty(), changes.unheld.is_empty()) {
        (false, _) => body.to_string(),
        (true, true) => "No entry of the selected changelogs is in the range.".to_string(),
        (true, false) => {
            "Nothing of the range is printed; what the layout cannot hold is listed below."
                .to_string()
        }
    };
    text.push('\n');
    if !changes.unheld.is_empty() {
        text.push_str("\nNot printed, since the layout has no place for it:\n");
        for unheld in &changes.unheld {
            text.push_str(unheld);
            text.push('\n');
        }
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::foundation::BrokenCitation;
    use crate::{Held, Listed, Mapped, Partition, Use, Used};

    /// The answer over a record without a broken citation.
    fn sound<T>(found: T) -> Answer<T> {
        Answer {
            found,
            broken: Vec::new(),
            command: "klarch".to_string(),
        }
    }

    /// A rename can break dozens at once, and the warning comes with every lookup.
    #[test]
    fn a_warning_names_three_citations_and_counts_the_rest() {
        let answer = |count: u32| Answer {
            found: (),
            broken: (1..=count)
                .map(|line| BrokenCitation {
                    site: crate::model::table::Site {
                        file: "notes.md".into(),
                        line,
                    },
                    text: "goal@old-name".to_string(),
                })
                .collect(),
            command: "klarch".to_string(),
        };
        let ends = |count, end: &str| {
            let text = broken_text(&answer(count));
            assert!(text.ends_with(end), "{text}");
        };
        ends(1, "repair:\n  notes.md:1  `goal@old-name`\n");
        ends(3, "\n  notes.md:3  `goal@old-name`\n");
        ends(5, "\n  notes.md:3  `goal@old-name`\n  and 2 more\n");
    }

    /// The advice about `@` would puzzle somebody who typed a plain word.
    #[test]
    fn not_an_id_adds_the_repair_for_a_reference_alone() {
        let grammar = "not an id: an id matches [a-z0-9]+(-[a-z0-9]+)+";
        let repair = "; give the id alone, the part after the last `@`";
        assert_eq!(
            not_an_id("design@core-mock@first-head"),
            format!("{grammar}{repair}")
        );
        assert_eq!(not_an_id("goal@top-goal"), format!("{grammar}{repair}"));
        assert_eq!(not_an_id("two"), grammar);
    }

    /// If nothing is printed, a reader has to know whether there is nothing to do or whether
    /// something could not be read.
    #[test]
    fn the_output_is_the_layout_then_what_it_cannot_hold() {
        let text = |body: &str, unheld: &[&str]| {
            changes_text(&ChangesInRange {
                body: body.to_string(),
                unheld: unheld.iter().map(|l| l.to_string()).collect(),
            })
        };
        let body = "\n## 0.2.0\n\n#### a\n\n- one\n";
        assert_eq!(text(body, &[]), "## 0.2.0\n\n#### a\n\n- one\n");
        assert_eq!(
            text("", &[]),
            "No entry of the selected changelogs is in the range.\n"
        );
        assert_eq!(
            text("", &["/r/a:9: x"]),
            "Nothing of the range is printed; what the layout cannot hold is listed below.\n\n\
             Not printed, since the layout has no place for it:\n/r/a:9: x\n"
        );
        assert_eq!(
            text(body, &["/r/a:3: x", "/r/b: y"]),
            "## 0.2.0\n\n#### a\n\n- one\n\nNot printed, since the layout has no place for \
             it:\n/r/a:3: x\n/r/b: y\n"
        );
    }

    fn found_at(file: &str, line: u32) -> crate::model::table::Site {
        crate::model::table::Site {
            file: file.into(),
            line,
        }
    }

    /// A reader decides from these lines which entry to open, and has to see that there are more.
    #[test]
    fn a_search_prints_the_record_apart_and_says_what_can_be_missing() {
        let matched = |citation: Option<&str>, title: &str, site, excerpt: &str| Match {
            citation: citation.map(str::to_string),
            title: title.to_string(),
            site,
            excerpt: excerpt.to_string(),
        };
        let mut found = Closest {
            record: Matches {
                shown: vec![matched(
                    Some("design@core@a-gap"),
                    "Why keep a gap?",
                    found_at("docs/design/a.md", 7),
                    "A gap is a reading nobody took.",
                )],
                total: 12,
            },
            elsewhere: Matches {
                shown: vec![
                    matched(None, "parse", found_at("src/a.rs", 3), "A gap is kept."),
                    matched(None, "", found_at("a.toml", 1), "Why the gap."),
                    matched(None, "a_gap_is_kept", found_at("src/a.rs", 9), ""),
                ],
                total: 3,
            },
            missing: vec!["blank".to_string()],
        };
        assert_eq!(
            closest_text(&found),
            "In the record, the closest 1 of 12 with any of the words\n  \
             design@core@a-gap  Why keep a gap?\n      \
             docs/design/a.md:7  A gap is a reading nobody took.\n\n\
             In code and other documents, the closest 3 of 3 with any of the words\n  \
             src/a.rs:3  parse\n      A gap is kept.\n  \
             a.toml:1\n      Why the gap.\n  \
             src/a.rs:9  a_gap_is_kept\n\n\
             No passage has: blank\n\
             Something that matters can be missing. Try other words too.\n"
        );
        found.record = Matches::default();
        found.elsewhere = Matches::default();
        assert_eq!(
            closest_text(&found),
            "No passage has: blank\nSomething that matters can be missing. Try other words too.\n"
        );
    }

    #[test]
    fn a_change_prints_what_to_judge_first_and_what_is_only_alike_last() {
        let place = |citation: Option<&str>, site, relies, edited| Use {
            citation: citation.map(str::to_string),
            site,
            sentence: "A gap counts.".to_string(),
            relies,
            edited,
        };
        let mut found = Affected {
            since: "0123456789ab".to_string(),
            files: 2,
            used: vec![Used {
                changed: "design@core@a-gap".to_string(),
                places: vec![
                    place(Some("design@core@b"), found_at("b.md", 7), true, true),
                    place(None, found_at("src/a.rs", 3), false, false),
                ],
            }],
            unused: 1,
            cited: vec![
                Cited {
                    citation: "design@core@c".to_string(),
                    title: "Why c?".to_string(),
                    site: Some(found_at("src/a.rs", 5)),
                },
                Cited {
                    citation: "design@core@d".to_string(),
                    title: "Why d?".to_string(),
                    site: None,
                },
            ],
            closest: Closest {
                record: Matches {
                    shown: vec![Match {
                        citation: Some("issue@core@e".to_string()),
                        title: "E".to_string(),
                        site: found_at("e.md", 4),
                        excerpt: "A gap.".to_string(),
                    }],
                    total: 1,
                },
                elsewhere: Matches::default(),
                missing: Vec::new(),
            },
        };
        assert_eq!(
            affected_text(&found),
            "What the changes since 0123456789ab may make false: 2 places that cite, link to or name what \
             you changed, 2 entries cited in it or beside it, and what only shares its words. Most of it \
             will still be true. Each place shows one sentence, and another one of the same entry can be \
             the false one. So open the entries that your change could concern.\n\n\
             Places that cite, link to or name what you changed. A * marks an entry that you also edited.\n\n\
             design@core@a-gap\n  \
             * design@core@b  b.md:7  relies on it\n        A gap counts.\n    \
             src/a.rs:3\n        A gap counts.\n\n\
             Changed entries that nothing else cites: 1\n\n\
             Entries cited in what you changed or beside it\n  \
             design@core@c  Why c?\n      src/a.rs:5\n  \
             design@core@d  Why d?\n      in a line you removed\n\n\
             Not linked, in the record, the closest 1 of 1 with any of the words\n  \
             issue@core@e  E\n      e.md:4  A gap.\n\n\
             Something that your change makes false can be missing here.\n"
        );
        found.files = 0;
        // An upgrade can change generated pages alone, and lose a heading that a link names.
        assert!(affected_text(&found).starts_with("What the changes"));
        found.used.clear();
        assert_eq!(
            affected_text(&found),
            "No file differs from 0123456789ab, generated files and changelogs apart.\n"
        );
    }

    /// Somebody who claims that a statement is gone relies on the last line.
    #[test]
    fn the_places_of_a_phrase_end_with_what_was_read() {
        let mut found = Places {
            places: vec![
                crate::Place {
                    citation: Some("design@core@a-gap".to_string()),
                    site: found_at("docs/design/a.md", 7),
                    excerpt: "a gap is kept".to_string(),
                },
                crate::Place {
                    citation: None,
                    site: found_at("src/a.rs", 3),
                    excerpt: "// a gap is kept".to_string(),
                },
            ],
            only_generated: false,
            read: 9,
            unread: crate::Unread {
                generated: 2,
                historical: 0,
                binary: 1,
                linked: 1,
            },
        };
        assert_eq!(
            places_text(&found),
            "docs/design/a.md:7  design@core@a-gap\n    a gap is kept\n\
             src/a.rs:3\n    // a gap is kept\n\
             2 places, in 9 files read. Not read: 2 generated, 1 binary or not UTF-8, 1 links or other repositories\n"
        );
        found.places.truncate(1);
        found.only_generated = true;
        assert!(places_text(&found).contains("\nOnly generated files have it. "));
        found.only_generated = false;
        found.places.clear();
        found.unread = crate::Unread::default();
        assert_eq!(places_text(&found), "nowhere, in 9 files read\n");
    }

    fn listed(id: &str, kind: Option<&str>, headings: &[&str]) -> Listed {
        Listed {
            citation: format!("issue@core@{id}"),
            title: format!("Title of {id}"),
            headings: headings.iter().map(|h| h.to_string()).collect(),
            kind: kind.map(str::to_string),
        }
    }

    /// Somebody looking for defects reads the lines under that word, so an entry must not stand under
    /// another kind, nor one without a kind under the last one.
    #[test]
    fn a_listing_puts_each_entry_under_its_kind() {
        let mut listing = Listing {
            home: Some("docs/open-issues/".to_string()),
            by_kind: true,
            entries: vec![
                listed("no-kind", None, &[]),
                listed("one-defect", Some("defect"), &[]),
                listed("two-defect", Some("defect"), &[]),
                listed("one-task", Some("task"), &[]),
            ],
            searched: false,
            component_among_words: None,
        };
        assert_eq!(
            listing_text(&listing),
            "in docs/open-issues/\n\
             [missing kind]\n  issue@core@no-kind  Title of no-kind\n\
             defect\n  issue@core@one-defect  Title of one-defect\n  \
             issue@core@two-defect  Title of two-defect\n\
             task\n  issue@core@one-task  Title of one-task\n\
             4 in all\n"
        );
        listing.home = None;
        listing.by_kind = false;
        listing.entries = vec![listed("a-subject", None, &["One heading", "Another"])];
        assert_eq!(
            listing_text(&listing),
            "issue@core@a-subject  Title of a-subject\n    under it: One heading\n    \
             under it: Another\n1 in all\n"
        );
        listing.entries.clear();
        assert_eq!(listing_text(&listing), "(no entry)\n");
        assert_eq!(list(&sound(listing.clone())), ExitCode::SUCCESS);
        listing.searched = true;
        assert_eq!(list(&sound(listing)), ExitCode::FAILURE);
    }

    #[test]
    fn a_map_gives_the_place_of_a_register_that_is_not_in_the_usual_one() {
        let held = |register: &str, entries, home: Option<&str>| Held {
            register: register.to_string(),
            entries,
            home: home.map(str::to_string),
        };
        let map = ProjectMap {
            anchors: vec![
                Mapped {
                    name: "part".to_string(),
                    prefix: "├─ ".to_string(),
                    path: "crates/part".to_string(),
                    registers: vec![
                        held("design", 3, None),
                        held("issue", 0, Some("crates/part/todo/")),
                    ],
                    description: "A part".to_string(),
                },
                Mapped {
                    name: "notes".to_string(),
                    prefix: String::new(),
                    path: "notes".to_string(),
                    registers: vec![held("rule", 1, Some("notes/rules.md"))],
                    description: String::new(),
                },
            ],
            places: vec![("design".to_string(), "docs/design/".to_string())],
            command: "klarch".to_string(),
        };
        assert_eq!(
            map_text(&map),
            "├─ part  crates/part  design 3, issue 0 in crates/part/todo/  — A part\n\
             notes  notes  rule 1 in notes/rules.md\n\n\
             Places inside a component: design docs/design/\n\
             `klarch list <register> --in <component>` lists one register.\n"
        );
    }

    /// The answers line up, and a second citation stands under the first.
    #[test]
    fn each_id_has_its_answer_in_one_column() {
        let taken = ["design@a@some-name", "issue@b@some-name"].map(str::to_string);
        let lookup = IdLookup {
            ids: vec![
                ("some-name".to_string(), IdState::Taken(taken.to_vec())),
                ("a-longer-name".to_string(), IdState::Free),
                ("two".to_string(), IdState::Invalid),
            ],
        };
        assert_eq!(
            ids_text(&lookup),
            "some-name      design@a@some-name\n               issue@b@some-name\n\
             a-longer-name  free\n\
             two            not an id: an id matches [a-z0-9]+(-[a-z0-9]+)+\n"
        );
        assert_eq!(id(&sound(lookup)), ExitCode::FAILURE);
    }

    #[test]
    fn a_partition_prints_its_entries_only_when_asked() {
        let mut shares = Partitions {
            register: "rule".to_string(),
            component: None,
            parts: vec![Partition {
                inventory: "one row\n".to_string(),
                collection: "one body\n".to_string(),
            }],
        };
        assert_eq!(partitions_text(&shares, false), "one row\n\n");
        assert_eq!(partitions_text(&shares, true), "one row\n\none body\n\n");
        shares.parts.clear();
        assert_eq!(
            partitions_text(&shares, false),
            "The register rule has no entry to divide.\n"
        );
        shares.component = Some("part".to_string());
        assert_eq!(
            partitions_text(&shares, false),
            "The register rule has no entry under part to divide.\n"
        );
    }

    /// A script that looks up several entries has to hear of the one that is gone.
    #[test]
    fn one_missing_reference_makes_the_exit_negative() {
        let shown = |found| Shown {
            reference: "goal@x".to_string(),
            found,
            text: String::new(),
        };
        assert_eq!(
            show(&sound(vec![shown(true), shown(true)])),
            ExitCode::SUCCESS
        );
        assert_eq!(
            show(&sound(vec![shown(false), shown(true)])),
            ExitCode::FAILURE
        );
    }
}
