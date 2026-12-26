//! What `search` finds over a whole project. The tests call the library and start no program, per
//! `design@testing@nested-cargo-builds-the-binary`. How words are ranked and how a phrase is compared
//! is tested beside the code, in `path@query@src/search/rank.rs` and `path@query@src/search/phrase.rs`.

mod support;

use knowledge_architect_query::{self as query, Closest, Match, Places};
use support::Sandbox;

fn closest(sandbox: &Sandbox, question: &str) -> Closest {
    query::search(&sandbox.manifest(), question, 10, &[])
        .expect("an answer")
        .found
}

fn places(sandbox: &Sandbox, phrase: &str) -> Places {
    query::find_phrase(&sandbox.manifest(), phrase, &[])
        .expect("an answer")
        .found
}

/// The citation, or the place with the name of the item, then the line of the sentence.
fn rows(matches: &[Match]) -> Vec<String> {
    let row = |m: &Match| match &m.citation {
        Some(citation) => format!("{citation} | {} | {} | {}", m.title, m.site, m.excerpt),
        None => format!("{} | {} | {}", m.site, m.title, m.excerpt),
    };
    matches.iter().map(row).collect()
}

/// A project whose record, code and guide each have something about gaps in a series of readings.
fn readings(tag: &str) -> Sandbox {
    let sandbox = Sandbox::new(tag, "dirhome");
    sandbox.write(
        "docs/open-issues/empty-fields.md",
        "---\nkind: defect\n---\n# The importer counts a blank field as corrupt\n\n\
         An instrument leaves it blank when it takes no sample.\nThe parser then\nrejects a gap.\n\n\
         ## Leads\n\nCompare the original export.\n",
    );
    sandbox.write(
        "src/parse.rs",
        "//! Read an export.\n\n/// A gap means that no sample was taken.\n/// Keep it apart from corrupt data.\n\
         fn field() {\n    // Trim first, or a gap of two spaces is lost.\n}\n\n\
         #[test]\nfn a_blank_field_is_a_gap() {}\n\nfn gap() {}\n",
    );
    sandbox.write(
        "guide.md",
        "# Guide\n\nHow to install.\n\n## Reading a plot\n\nA gap in the curve is a missing sample.\n",
    );
    sandbox.write(
        "tools/run.toml",
        "# How long to wait.\nwait = 3\n\n# A gap longer than this ends a series.\ngap = 5\n",
    );
    sandbox.stage();
    sandbox
}

/// Somebody who asks in words of their own gets the entry to open, and apart from it the function, the
/// test, the comment and the page. A function whose name says little and that has no comment is no
/// answer.
#[test]
fn a_search_gives_entries_and_items_with_the_sentence_that_fits() {
    let sandbox = readings("search-ranked");
    let found = closest(&sandbox, "gap samples rejected zebra");
    assert_eq!(
        rows(&found.record.shown),
        [
            "issue@dirhome@empty-fields | The importer counts a blank field as corrupt | \
          docs/open-issues/empty-fields.md:7 | The parser then rejects a gap."
        ]
    );
    let mut elsewhere = rows(&found.elsewhere.shown);
    elsewhere.sort();
    assert_eq!(
        elsewhere,
        [
            "guide.md:7 | Reading a plot | A gap in the curve is a missing sample.",
            "src/parse.rs:3 | field | A gap means that no sample was taken.",
            "src/parse.rs:9 | a_blank_field_is_a_gap | ",
            "tools/run.toml:4 |  | A gap longer than this ends a series.",
        ]
    );
    assert_eq!((found.record.total, found.elsewhere.total), (1, 4));
    assert_eq!(found.missing, ["zebra"]);
}

/// The rows stop at the limit and the count goes on, so that a reader knows that there is more.
#[test]
fn a_search_shows_as_many_as_asked_and_counts_all() {
    let sandbox = readings("search-limit");
    let found = query::search(&sandbox.manifest(), "gap", 2, &[]).expect("an answer");
    assert_eq!(found.found.elsewhere.shown.len(), 2);
    assert_eq!(found.found.elsewhere.total, 4);
    let none = closest(&sandbox, "zebra");
    assert!(none.found_nothing());
    let refused = query::search(&sandbox.manifest(), " - ", 2, &[]);
    assert!(refused.unwrap_err().contains("no word"));
}

/// A changelog tells what was true in each release, and nobody corrects it.
#[test]
fn a_search_leaves_out_changelogs_and_the_metadata_of_an_issue() {
    let sandbox = readings("search-past");
    sandbox.write("CHANGELOG.md", "# Changelog\n\n## 1.0.0\n\nA zebra.\n");
    sandbox.stage();
    assert!(closest(&sandbox, "zebra").found_nothing());
    let found = closest(&sandbox, "defect");
    let rows = rows(&found.record.shown);
    assert!(!rows.iter().any(|r| r.contains("empty-fields")), "{rows:?}");
}

/// Whoever says that a statement is gone needs every copy, in code and in files that the check does not
/// read too.
#[test]
fn a_phrase_is_found_in_every_file_somebody_keeps_up_to_date() {
    let sandbox = readings("search-phrase");
    sandbox.write("tools/ci.sh", "# The parser then\n# rejects a gap.\n");
    sandbox.write(
        "src/text.rs",
        "const A: &str = \"the parser then \\\n    rejects\";\n",
    );
    sandbox.write(
        "CHANGELOG.md",
        "# Changelog\n\nThe parser then rejects it.\n",
    );
    sandbox.write(
        "docs/work/a-spec/material/old.md",
        "The parser then rejects.\n",
    );
    sandbox.write("logo.png", "\0the parser then rejects");
    sandbox.stage();
    let found = places(&sandbox, "the *Parser* then rejects");
    let sites: Vec<String> = found.places.iter().map(|p| p.site.to_string()).collect();
    assert_eq!(
        sites,
        [
            "CHANGELOG.md:3",
            "docs/open-issues/empty-fields.md:7",
            "src/text.rs:1",
            "tools/ci.sh:1",
        ]
    );
    assert_eq!(
        found.places[1].citation.as_deref(),
        Some("issue@dirhome@empty-fields")
    );
    assert_eq!(found.places[1].excerpt, "The parser then rejects a gap.");
    // The project has material of its own too.
    assert!(found.unread.historical > 1);
    assert!(found.unread.generated > 0);
    assert_eq!(found.unread.binary, 1);
    assert!(places(&sandbox, "the parser never rejects")
        .places
        .is_empty());
    assert!(query::find_phrase(&sandbox.manifest(), "**", &[]).is_err());
}

/// An agent copies the sentence from the page it has in front of it, and the source of that page can have
/// other words or be absent.
#[test]
fn a_phrase_that_only_a_generated_file_has_is_found_there() {
    let sandbox = readings("search-generated");
    let generated = std::fs::read_to_string(sandbox.path("AGENTS.md")).expect("the introduction");
    assert!(generated.contains("klarch show"), "{generated}");
    let found = places(&sandbox, "klarch show");
    assert!(found.only_generated && !found.places.is_empty());
    assert_eq!(found.unread.generated, 0);
    let found = places(&sandbox, "the parser then rejects");
    assert!(!found.only_generated && found.unread.generated > 0);
    assert!(!places(&sandbox, "zebra crossing").only_generated);
}

/// Git lists a link and not what it leads to. The check refuses one that no `[walk]` row names.
#[cfg(unix)]
#[test]
fn a_link_is_counted_as_left_out() {
    let sandbox = readings("search-link");
    std::os::unix::fs::symlink("../guide.md", sandbox.path("tools/same.sh")).expect("a link");
    let manifest =
        std::fs::read_to_string(sandbox.path("knowledge-architect.toml")).expect("a manifest");
    sandbox.write(
        "knowledge-architect.toml",
        &manifest.replace("skip-files = []", "skip-files = [\"tools/same.sh\"]"),
    );
    sandbox.stage();
    let found = places(&sandbox, "a gap in the curve");
    assert_eq!((found.places.len(), found.unread.linked), (1, 1));
}

/// The answer would otherwise say that a sentence is gone from a file that nobody read.
#[cfg(unix)]
#[test]
fn a_file_that_cannot_be_read_stops_the_search_for_a_phrase() {
    use std::os::unix::fs::PermissionsExt;
    let sandbox = readings("search-unreadable");
    sandbox.write("tools/ci.sh", "# a gap\n");
    sandbox.stage();
    let script = sandbox.path("tools/ci.sh");
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o000)).expect("a mode");
    if std::fs::read(&script).is_ok() {
        return; // The superuser reads it all the same.
    }
    let refused = query::find_phrase(&sandbox.manifest(), "a gap", &[]);
    let refused = refused.expect_err("an unread file");
    assert!(refused.contains("tools/ci.sh"), "{refused}");
}
