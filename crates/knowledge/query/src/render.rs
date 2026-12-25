//! Print the answer of a command and choose the exit code, per `design@cli@exit-code-ladder`. The
//! commands themselves print nothing, per
//! `design@knowledge-architect@a-typed-command-returns-its-outcome`.
//!
//! If stdout cannot be written, as when nobody reads it any more, these functions end the process
//! with exit 2.

use std::io::Write as _;
use std::process::ExitCode;

use crate::output::{line, write};
use crate::{Answer, ChangesInRange, IdLookup, IdState, Listing, Partitions, ProjectMap, Shown};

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
    use crate::{Held, Listed, Mapped, Partition};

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
