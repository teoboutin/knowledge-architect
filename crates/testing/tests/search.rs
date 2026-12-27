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

/// A branch of [`readings`] that changes the design of gaps, removes a rule from a comment, adds a
/// function and leaves part of that uncommitted.
fn branch(tag: &str) -> Sandbox {
    let sandbox = readings(tag);
    sandbox.write(
        "docs/design/README.md",
        "# Design\n\nHow it works.\n\n- `design-area@dirhome@one-subject`\n- `design-area@dirhome@gaps`\n",
    );
    sandbox.write(
        "docs/design/gaps.md",
        "# Gaps\n\n## Why keep a gap? `subject:keep-a-gap`\n\n### It is a reading\n\nA gap counts as a reading.\n\n\
         ## How is a gap drawn? `subject:draw-a-gap`\n\n### As a break\n\n\
         The curve stops there. It can stop, because a gap counts as a reading, per `design@dirhome@keep-a-gap`.\n\n\
         ## Which file holds it? `subject:gap-file`\n\n### One file\n\nThere is one per series, unlike zebra crossings.\n",
    );
    sandbox.write(
        "src/plot.rs",
        "/// Break the curve.\n/// See `design@dirhome@keep-a-gap`.\nfn curve() {}\n",
    );
    sandbox.write("tools/plot.sh", "# as in design@dirhome@keep-a-gap\n");
    sandbox.write(
        "src/store.rs",
        "// One file, per `design@dirhome@gap-file`.\nfn store() {}\n",
    );
    sandbox.stage();
    sandbox.git(&["commit", "-q", "-m", "The base"]);
    sandbox.git(&["branch", "cut-here"]);

    let gaps = std::fs::read_to_string(sandbox.path("docs/design/gaps.md")).expect("the design");
    sandbox.write(
        "docs/design/gaps.md",
        &gaps.replace("A gap counts as a reading.", "A gap is no reading at all."),
    );
    sandbox.stage();
    sandbox.git(&[
        "commit",
        "-q",
        "-m",
        "Count no gap\n\nAn instrument samples nothing there.",
    ]);
    sandbox.write(
        "src/store.rs",
        "fn store() {}\n// New, per `design@dirhome@keep-a-gap`.\nfn other() {}\n",
    );
    sandbox
}

fn affected(sandbox: &Sandbox) -> query::Affected {
    query::affected(&sandbox.manifest(), Some("cut-here"), 10, &[])
        .expect("an answer")
        .found
}

/// Somebody who changed a premise gets each sentence that rests on it, and none that they wrote.
#[test]
fn a_change_gives_the_sentences_that_cite_what_it_edits() {
    let sandbox = branch("search-change");
    let found = affected(&sandbox);
    let [used] = found.used.as_slice() else {
        panic!("{:?}", found.used)
    };
    assert_eq!(used.changed, "design@dirhome@keep-a-gap");
    let places: Vec<String> = used
        .places
        .iter()
        .map(|p| {
            let citation = p.citation.as_deref().unwrap_or("-");
            format!("{} {citation} {}", p.site, p.sentence)
        })
        .collect();
    assert_eq!(
        places,
        [
            "docs/design/gaps.md:13 design@dirhome@draw-a-gap It can stop, because a gap counts as a \
             reading, per `design@dirhome@keep-a-gap`.",
            "src/plot.rs:2 - Break the curve. See `design@dirhome@keep-a-gap`.",
            "tools/plot.sh:1 - # as in design@dirhome@keep-a-gap",
        ]
    );
    assert!(used.places.iter().all(|p| !p.edited && !p.relies));
    assert_eq!((found.files, found.unused), (2, 0));
}

/// The removed comment stated a rule that the design it cites may still give.
#[test]
fn a_change_gives_the_entries_cited_beside_it_and_those_that_share_its_words() {
    let sandbox = branch("search-beside");
    let found = affected(&sandbox);
    let cited: Vec<_> = found
        .cited
        .iter()
        .map(|c| (c.citation.as_str(), c.title.as_str(), c.site.is_some()))
        .collect();
    assert_eq!(
        cited,
        [("design@dirhome@gap-file", "Which file holds it?", false)]
    );
    let near: Vec<_> = found
        .closest
        .record
        .shown
        .iter()
        .map(|m| m.citation.as_deref())
        .collect();
    assert!(
        near.contains(&Some("issue@dirhome@empty-fields")),
        "{near:?}"
    );
    // What the lists above have is not repeated, and neither is the change itself.
    assert!(
        !near.iter().flatten().any(|c| c.starts_with("design@")),
        "{near:?}"
    );
    let elsewhere = rows(&found.closest.elsewhere.shown);
    assert!(
        elsewhere.iter().any(|r| r.starts_with("guide.md:7 ")),
        "{elsewhere:?}"
    );
    assert!(
        !elsewhere
            .iter()
            .any(|r| r.contains("plot.rs") || r.contains("store.rs")),
        "{elsewhere:?}"
    );
}

/// An entry that the change edits elsewhere is marked, since its author was there and may have
/// overlooked the sentence. A declared reliance is marked too.
#[test]
fn a_place_in_an_edited_entry_and_a_reliance_are_marked() {
    let sandbox = branch("search-marks");
    let gaps = std::fs::read_to_string(sandbox.path("docs/design/gaps.md")).expect("the design");
    let gaps = gaps.replace("### As a break\n", "### As a break in the curve\n");
    sandbox.write("docs/design/gaps.md", &gaps);
    sandbox.write(
        "docs/design/gaps.md",
        &gaps.replace(
            "unlike zebra crossings.",
            "unlike zebra crossings.\n\n- `relies-on` `design@dirhome@draw-a-gap`",
        ),
    );
    let found = affected(&sandbox);
    let of = |id: &str| found.used.iter().find(|u| u.changed.ends_with(id));
    let kept = of("@keep-a-gap").expect("a use");
    assert_eq!(
        kept.places.iter().map(|p| p.edited).collect::<Vec<_>>(),
        [true, false, false]
    );
    // The change wrote this reliance itself. Only the third subject has no citation at all.
    assert!(of("@draw-a-gap").is_none());
    assert_eq!(found.unused, 1);
    sandbox.stage();
    sandbox.git(&["commit", "-q", "-m", "Rely"]);
    sandbox.git(&["branch", "-f", "cut-here"]);
    let gaps = std::fs::read_to_string(sandbox.path("docs/design/gaps.md")).expect("the design");
    sandbox.write(
        "docs/design/gaps.md",
        &gaps.replace("The curve stops there.", "The curve goes on."),
    );
    let found = affected(&sandbox);
    let [used] = found.used.as_slice() else {
        panic!("{:?}", found.used)
    };
    assert!(used.places[0].relies && !used.places[0].edited, "{used:?}");
}

#[test]
fn a_change_needs_a_base_and_may_be_empty() {
    let sandbox = branch("search-base");
    let of = |base| query::affected(&sandbox.manifest(), base, 10, &[]);
    assert!(of(Some("nowhere"))
        .unwrap_err()
        .contains("`nowhere` names no commit"));
    sandbox.stage();
    sandbox.git(&["commit", "-q", "-m", "All"]);
    let found = of(Some("HEAD")).expect("an answer").found;
    assert!(found.found_nothing() && found.files == 0);
}

/// A comment some lines away can state what the changed code does. One far away in a long file is
/// about something else.
#[test]
fn a_citation_near_changed_code_counts_and_a_distant_one_does_not() {
    let sandbox = branch("search-near");
    let filler = "\n".repeat(20);
    let code = |body: &str| {
        format!(
            "// Far, per `design@dirhome@gap-file`.\n{filler}{filler}\
             // Near, per `design@dirhome@draw-a-gap`.\n{filler}fn long() {{{body}}}\n"
        )
    };
    sandbox.write("src/store.rs", "fn store() {}\n");
    sandbox.write("src/long.rs", &code(""));
    sandbox.stage();
    sandbox.git(&["commit", "-q", "-m", "Long"]);
    sandbox.git(&["branch", "-f", "cut-here"]);
    sandbox.write("src/long.rs", &code(" 1 "));
    let cited = affected(&sandbox).cited;
    let cited: Vec<&str> = cited.iter().map(|c| c.citation.as_str()).collect();
    assert_eq!(cited, ["design@dirhome@draw-a-gap"]);
}

/// The reason of a change is often in its message, and what it used to be only in the lines it removed.
#[test]
fn a_change_is_compared_by_its_messages_and_removed_lines_too() {
    let sandbox = branch("search-words");
    for word in ["barometer", "thermometer"] {
        sandbox.write(
            &format!("docs/open-issues/a-{word}.md"),
            &format!("---\nkind: question\n---\n# Another device\n\nWho reads the {word}?\n"),
        );
    }
    sandbox.write("src/store.rs", "// Fed by a thermometer.\nfn store() {}\n");
    sandbox.stage();
    sandbox.git(&["commit", "-q", "-m", "Issues"]);
    sandbox.git(&["branch", "-f", "cut-here"]);
    sandbox.write("src/store.rs", "fn store() {}\n");
    sandbox.stage();
    sandbox.git(&["commit", "-q", "-m", "Simplify\n\nThe barometer is gone."]);
    let near = affected(&sandbox).closest.record.shown;
    let near: Vec<_> = near.into_iter().filter_map(|m| m.citation).collect();
    for id in ["issue@dirhome@a-barometer", "issue@dirhome@a-thermometer"] {
        assert!(near.iter().any(|c| c == id), "{near:?}");
    }
}

/// The text of a principle belongs to the subject around it too, and somebody can cite either.
#[test]
fn a_changed_principle_changes_the_subject_around_it() {
    let sandbox = branch("search-principle");
    let with = |rule: &str| {
        format!(
            "# Gaps\n\n## Why keep a gap? `subject:keep-a-gap`\n\n\
             ### Lose no reading `principle:lose-no-reading`\n\n{rule}\n\n\
             ## How is a gap drawn? `subject:draw-a-gap`\n\n### As a break\n\n\
             See `principle@lose-no-reading` before you smooth a curve.\n\n\
             ## Which file holds it? `subject:gap-file`\n\n### One file\n\nPer series.\n"
        )
    };
    sandbox.write("docs/design/gaps.md", &with("Say what is missing."));
    sandbox.stage();
    sandbox.git(&["commit", "-q", "-m", "A principle"]);
    sandbox.git(&["branch", "-f", "cut-here"]);
    sandbox.write("docs/design/gaps.md", &with("Guess what is missing."));
    let used = affected(&sandbox).used;
    let used: Vec<&str> = used.iter().map(|u| u.changed.as_str()).collect();
    assert_eq!(
        used,
        ["principle@lose-no-reading", "design@dirhome@keep-a-gap"]
    );
}

/// Their text follows from another file, which the change has too.
#[test]
fn a_generated_file_and_a_changelog_do_not_count_as_changed() {
    let sandbox = branch("search-written");
    sandbox.stage();
    sandbox.git(&["commit", "-q", "-m", "All"]);
    sandbox.git(&["branch", "-f", "cut-here"]);
    let page = std::fs::read_to_string(sandbox.path("AGENTS.md")).expect("the introduction");
    sandbox.write("AGENTS.md", &format!("{page}\nMore.\n"));
    sandbox.write("CHANGELOG.md", "# Changelog\n");
    let found = affected(&sandbox);
    assert!(found.files == 0 && found.found_nothing(), "{found:?}");
}

/// Several sentences can stand on one line, and only one of them was edited.
#[test]
fn a_citation_that_stood_on_an_edited_line_stays() {
    let sandbox = branch("search-line");
    let path = "docs/design/gaps.md";
    let gaps = std::fs::read_to_string(sandbox.path(path)).expect("the design");
    sandbox.write(path, &gaps.replace("The curve stops there.", "It ends."));
    let used = affected(&sandbox).used;
    let place = &used[0].places[0];
    assert_eq!(place.site.to_string(), "docs/design/gaps.md:13");
    assert!(place.edited);
}

/// A page of a guide speaks of many things, and a changed section says little about the others.
#[test]
fn only_the_changed_section_of_a_guide_is_read_for_its_citations() {
    let sandbox = branch("search-section");
    let page = |step: &str| {
        format!(
            "# Guide\n\n## Draw\n\n{step} See `design@dirhome@draw-a-gap`.\n\n\
             ## Keep\n\nSee `design@dirhome@gap-file`.\n"
        )
    };
    sandbox.write("src/store.rs", "fn store() {}\n");
    sandbox.write("guide.md", &page("Pick a scale."));
    sandbox.stage();
    sandbox.git(&["commit", "-q", "-m", "Guide"]);
    sandbox.git(&["branch", "-f", "cut-here"]);
    sandbox.write("guide.md", &page("Pick a colour."));
    let cited = affected(&sandbox).cited;
    let cited: Vec<&str> = cited.iter().map(|c| c.citation.as_str()).collect();
    assert_eq!(cited, ["design@dirhome@draw-a-gap"]);
}

/// A comment can name a file that is no entry. An entry can lose a paragraph and gain nothing, and a
/// new document is part of the change before anybody adds it to Git.
#[test]
fn a_changed_file_a_deletion_and_a_new_document_all_count() {
    let sandbox = branch("search-kinds");
    sandbox.write(
        "docs/open-issues/an-old-plot.md",
        "---\nkind: question\n---\n# Old\n\n`path@dirhome@src/plot.rs` draws it.\n",
    );
    sandbox.write("src/store.rs", "fn store() {}\n");
    let gaps = std::fs::read_to_string(sandbox.path("docs/design/gaps.md")).expect("the design");
    let gaps = gaps.replace("no reading at all.", "no reading at all.\n\nIt never was.");
    sandbox.write("docs/design/gaps.md", &gaps);
    sandbox.stage();
    sandbox.git(&["commit", "-q", "-m", "More"]);
    sandbox.git(&["branch", "-f", "cut-here"]);
    sandbox.write(
        "docs/design/gaps.md",
        &gaps.replace("\n\nIt never was.", ""),
    );
    sandbox.write(
        "src/plot.rs",
        "/// See `design@dirhome@keep-a-gap`.\nfn curve() {}\nfn more() {}\n",
    );
    sandbox.write("notes.md", "# Notes\n\nPer `design@dirhome@gap-file`.\n");
    let found = affected(&sandbox);
    let used: Vec<&str> = found.used.iter().map(|u| u.changed.as_str()).collect();
    assert_eq!(
        used,
        ["design@dirhome@keep-a-gap", "path@dirhome@src/plot.rs"]
    );
    let cited: Vec<&str> = found.cited.iter().map(|c| c.citation.as_str()).collect();
    assert_eq!(cited, ["design@dirhome@gap-file"]);
}

/// Splitting a subject takes its last part away from it.
#[test]
fn an_entry_whose_end_becomes_a_new_entry_is_changed_too() {
    let sandbox = branch("search-split");
    let path = "docs/design/gaps.md";
    let gaps = std::fs::read_to_string(sandbox.path(path)).expect("the design");
    let split = gaps.replace(
        "A gap is no reading at all.",
        "## What is a reading? `subject:a-reading`\n\n### A sample\n\nA value.",
    );
    assert_ne!(split, gaps);
    sandbox.stage();
    sandbox.git(&["commit", "-q", "-m", "More"]);
    sandbox.git(&["branch", "-f", "cut-here"]);
    sandbox.write(path, &split);
    let used = affected(&sandbox).used;
    let used: Vec<&str> = used.iter().map(|u| u.changed.as_str()).collect();
    assert_eq!(used, ["design@dirhome@keep-a-gap"]);
}

/// Each sentence is judged, and an entry whose citation stands beside another is not called unused.
#[test]
fn two_sentences_on_one_line_are_two_places() {
    let sandbox = branch("search-two");
    let path = "docs/design/gaps.md";
    sandbox.write(
        "guide.md",
        "# Guide\n\nA gap is kept, per `design@dirhome@keep-a-gap`. It has a file, per `design@dirhome@gap-file`.\n",
    );
    sandbox.write("src/store.rs", "fn store() {}\n");
    sandbox.stage();
    sandbox.git(&["commit", "-q", "-m", "More"]);
    sandbox.git(&["branch", "-f", "cut-here"]);
    let gaps = std::fs::read_to_string(sandbox.path(path)).expect("the design");
    let gaps = gaps
        .replace("no reading at all", "a hole")
        .replace("one per series", "one for all");
    sandbox.write(path, &gaps);
    let found = affected(&sandbox);
    let of_guide: Vec<&str> = found
        .used
        .iter()
        .flat_map(|u| &u.places)
        .filter(|p| p.site.file.ends_with("guide.md"))
        .map(|p| p.sentence.as_str())
        .collect();
    assert_eq!(of_guide.len(), 2, "{of_guide:?}");
    assert_eq!(found.unused, 0);
}

/// What was changed, with the site and the sentence of each place.
fn uses(found: &query::Affected) -> Vec<(String, Vec<String>)> {
    let place = |p: &query::Use| format!("{} {}", p.site, p.sentence);
    let used = found.used.iter();
    used.map(|u| (u.changed.clone(), u.places.iter().map(place).collect()))
        .collect()
}

/// No citation connects a page with a link to one of its sections, or with a note that names a heading.
/// Both are wrong once the heading is gone, and no check says so.
#[test]
fn a_lost_heading_gives_the_links_to_it_and_the_places_that_name_it() {
    let sandbox = branch("search-heading");
    let guide = |second: &str, step: &str| {
        format!(
            "# Guide\n\n## Pick a scale\n\nA scale.\n\n## {second}\n\nThe axis.\n\n\
             ## Limits\n\n{step}\n\n## Print the plot\n\nOn paper.\n"
        )
    };
    sandbox.write("src/store.rs", "fn store() {}\n");
    sandbox.write("guide.md", &guide("Draw the zero line", "Ten curves."));
    let notes = "# Notes\n\nSee [the axis](guide.md#draw-the-zero-line).\n\n\
                 For more curves see [there](guide.md#limits).\n\n\
                 On paper, see [printing](guide.md#print-the-plot).\n\n\
                 All of it is in [the guide](guide.md).\n";
    sandbox.write("notes.md", notes);
    sandbox.write(
        "CHANGELOG.md",
        "# Changelog\n\nFor the axis, see \"Draw the\nzero line\" in the guide.\n",
    );
    sandbox.stage();
    sandbox.git(&["commit", "-q", "-m", "Guide"]);
    sandbox.git(&["branch", "-f", "cut-here"]);
    sandbox.write("guide.md", &guide("Show the axis", "Twelve curves."));
    sandbox.write(
        "notes.md",
        &format!("{notes}\nNew, see [limits](guide.md#limits).\n"),
    );
    let expected = |changed: &str, places: &[&str]| {
        let places = places.iter().map(ToString::to_string).collect();
        (changed.to_string(), places)
    };
    assert_eq!(
        uses(&affected(&sandbox)),
        [
            expected(
                "the heading “Draw the zero line”, which is gone",
                &[
                    "notes.md:3 See [the axis](guide.md#draw-the-zero-line).",
                    "CHANGELOG.md:3 For the axis, see \"Draw the",
                ]
            ),
            expected(
                "guide.md#limits",
                &["notes.md:5 For more curves see [there](guide.md#limits)."]
            ),
            expected(
                "guide.md, which lost a heading",
                &["notes.md:9 All of it is in [the guide](guide.md)."]
            ),
        ]
    );

    // The heading is there again, so nobody has to look at what names it.
    sandbox.write("guide.md", &guide("Draw the zero line", "Twelve curves."));
    let changed: Vec<String> = uses(&affected(&sandbox)).into_iter().map(|u| u.0).collect();
    assert_eq!(changed, ["guide.md#limits"]);
}

/// A link to the handbook names the published page. That page is generated, and an upgrade can change
/// nothing else.
#[test]
fn a_link_to_a_changed_page_of_the_handbook_is_found() {
    let sandbox = branch("search-handbook");
    let page = ".knowledge-architect/handbook/methods/plot.md";
    sandbox.write(page, "# Plot\n\n## Choose the colours\n\nBy hand.\n");
    sandbox.write(
        ".knowledge-architect/handbook-src/project.md",
        "# Project\n\nFor a plot, [choose](handbook:methods/plot.md#choose-the-colours).\n",
    );
    sandbox.stage();
    sandbox.git(&["commit", "-q", "-m", "All"]);
    sandbox.git(&["branch", "-f", "cut-here"]);
    assert!(affected(&sandbox).found_nothing());
    sandbox.write(page, "# Plot\n\n## Take the palette\n\nBy hand.\n");
    let found = affected(&sandbox);
    assert!(found.files == 0 && !found.found_nothing(), "{found:?}");
    assert_eq!(
        uses(&found),
        [(
            "the heading “Choose the colours”, which is gone".to_string(),
            vec![
                ".knowledge-architect/handbook-src/project.md:3 For a plot, \
                 [choose](handbook:methods/plot.md#choose-the-colours)."
                    .to_string()
            ]
        )]
    );

    // The section is on another published page now, where its name still finds it.
    let named = "# Notes\n\nIt is in \"Choose the colours\".\n";
    sandbox.write("notes.md", named);
    sandbox.stage();
    sandbox.git(&["commit", "-q", "-m", "Notes"]);
    let places = |found: &query::Affected| found.used[0].places.len();
    assert_eq!(places(&affected(&sandbox)), 1, "The change wrote the note.");
    sandbox.git(&["branch", "-f", "cut-here", "HEAD"]);
    sandbox.write(page, "# Plot\n\n## Choose the colours\n\nBy hand.\n");
    sandbox.stage();
    sandbox.git(&["commit", "-q", "-m", "Back"]);
    sandbox.git(&["branch", "-f", "cut-here", "HEAD"]);
    sandbox.write(page, "# Plot\n\n## Take the palette\n\nBy hand.\n");
    assert_eq!(places(&affected(&sandbox)), 2);
    let other = ".knowledge-architect/handbook/methods/colours.md";
    sandbox.write(other, "# Colours\n\n## Choose the colours\n\nBy hand.\n");
    assert_eq!(places(&affected(&sandbox)), 1);
}

/// The rows for headings, after a change of these files. `None` deletes one, and a path that begins with
/// `>` is where the first file moves to.
fn heading_rows(tag: &str, base: &[(&str, &str)], change: &[(&str, Option<&str>)]) -> Vec<String> {
    let sandbox = branch(tag);
    sandbox.write("src/store.rs", "fn store() {}\n");
    for (path, text) in base {
        sandbox.write(path, text);
    }
    sandbox.stage();
    sandbox.git(&["commit", "-q", "-m", "Pages"]);
    sandbox.git(&["branch", "-f", "cut-here"]);
    for (path, text) in change {
        match (path.strip_prefix('>'), text) {
            (Some(new), text) => {
                sandbox.git(&["mv", base[0].0, new]);
                sandbox.write(new, text.expect("a text"));
            }
            (None, Some(text)) => sandbox.write(path, text),
            (None, None) => std::fs::remove_file(sandbox.path(path)).expect("removed"),
        }
    }
    // The model refuses a deletion that is not staged.
    sandbox.stage();
    let rows = uses(&affected(&sandbox)).into_iter();
    rows.filter(|(changed, _)| !changed.contains('@'))
        .flat_map(|(changed, places)| places.into_iter().map(move |p| format!("{changed}: {p}")))
        .collect()
}

const PAGE: &str = "# Guide\n\n## Pick a scale\n\nA scale fits the paper that the plot is for.\n\n\
                    ## Draw the zero line\n\nThe axis.\n\n## Limits\n\nTen curves fit on one page.\n";

/// The new path tells nothing of the old headings, and a repaired path can keep a dead anchor.
#[test]
fn a_page_that_is_moved_or_deleted_loses_headings_too() {
    let notes = "# Notes\n\nSee [it](guide.md#draw-the-zero-line).\n";
    let repaired = notes.replace("guide.md", "manual.md");
    let edited = PAGE.replace("Draw the zero line", "Show the axis");
    let gone = "the heading “Draw the zero line”, which is gone";
    assert_eq!(
        heading_rows(
            "heading-moved",
            &[("guide.md", PAGE), ("notes.md", notes)],
            &[(">manual.md", Some(&edited)), ("notes.md", Some(&repaired))],
        ),
        [format!(
            "{gone}: notes.md:3 See [it](manual.md#draw-the-zero-line)."
        )]
    );
    assert_eq!(
        heading_rows(
            "heading-deleted",
            &[
                ("guide.md", PAGE),
                ("notes.md", "# Notes\n\nIn \"Draw the zero line\".\n")
            ],
            &[("guide.md", None)],
        ),
        [format!("{gone}: notes.md:3 In \"Draw the zero line\".")]
    );
}

/// What stood there before stays although its line was edited. What names a heading of today is no trace of
/// the old one, and neither is a file that never named it before.
#[test]
fn a_name_counts_if_it_stood_there_before_and_no_heading_has_it_now() {
    let edited = PAGE.replace("Draw the zero line", "Draw the zero line first");
    let notes = "# Notes\n\nTo draw the zero line, use a ruler.\n\nIn \"Draw the zero line\". Its limits are few.\n";
    let after = notes.replace("ruler", "pencil") + "\nNow in \"Draw the zero line first\".\n";
    let gone = "the heading “Draw the zero line”, which is gone";
    assert_eq!(
        heading_rows(
            "heading-name",
            &[("guide.md", PAGE), ("notes.md", notes)],
            &[
                ("guide.md", Some(&edited)),
                ("notes.md", Some(&after)),
                (
                    "news.md",
                    Some("# News\n\n\"Draw the zero line\" is gone.\n")
                ),
            ],
        ),
        [
            format!("{gone}: notes.md:3 To draw the zero line, use a pencil."),
            format!("{gone}: notes.md:5 In \"Draw the zero line\"."),
        ]
    );
    // One word says little, and a section that moved to another page is still there to find by its name.
    let moved = PAGE.replace("## Draw the zero line\n\nThe axis.\n\n", "");
    let moved = moved.replace("## Limits", "## Bounds");
    assert_eq!(
        heading_rows(
            "heading-kept",
            &[("guide.md", PAGE), ("notes.md", notes)],
            &[
                ("guide.md", Some(&moved)),
                (
                    "axes.md",
                    Some("# Axes\n\n## Draw the zero line\n\nThe axis.\n")
                ),
            ],
        ),
        [""; 0]
    );
}

/// The lines around a renamed heading belong to a section that did not change.
#[test]
fn a_renamed_heading_does_not_change_the_section_before_it() {
    let notes = "# Notes\n\nSee [the scale](guide.md#pick-a-scale).\n";
    assert_eq!(
        heading_rows(
            "heading-before",
            &[("guide.md", PAGE), ("notes.md", notes)],
            &[(
                "guide.md",
                Some(&PAGE.replace("Draw the zero line", "Show the axis"))
            )],
        ),
        [""; 0]
    );
}
