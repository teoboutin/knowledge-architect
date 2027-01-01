//! What `list`, `show` and `id` answer over a whole project. The tests call the library and start no
//! program, per `design@testing@nested-cargo-builds-the-binary`. That the program passes its options on
//! and prints the answers is tested in `path@testing@tests/binary.rs`, and the text of a listing
//! beside the renderer in `path@query@src/render.rs`.

mod support;

use knowledge_architect_query::{self as query, IdState, ListFilter, Listing, ShowView};
use support::fixtures::*;
use support::{core_with_a_part, project, worklist_issue, worklist_project, Sandbox};

const FIRST_ISSUE: &str = "\
---
kind: defect
---
# The first thing outstanding

## Summary

A body, so the entry is an entry.
";

const SECOND_ISSUE: &str = "\
---
kind: task
---
# The second thing outstanding

It explains itself here.

## Context

Another body, and a reference nothing defines: `design@minimal@no-such-decision`.
";

/// An issue that declares `kind` twice. Its block is refused, so its row has no kind.
const TWO_KINDS: &str = "\
---
kind: defect
kind: task
---
# The entry that declares two kinds

Two values for one thing, and whichever reader looks first decides.
";

/// A heading register that every component carries. The built-in one, `goal`, belongs to the root
/// alone.
const RULE_REGISTER: &str =
    "\n[registers.rule]\nscope = \"component\"\nshape = \"heading\"\ndir = \"rules\"\nlevel = 3\n";

/// A copy of `dirhome` that declares [`RULE_REGISTER`] and holds it as the one file docs/rules.md.
fn with_rules(tag: &str) -> Sandbox {
    let sandbox = Sandbox::new(tag, "dirhome");
    let manifest =
        std::fs::read_to_string(sandbox.path("knowledge-architect.toml")).expect("the manifest");
    sandbox.write(
        "knowledge-architect.toml",
        &format!("{manifest}{RULE_REGISTER}"),
    );
    sandbox.write("docs/rules.md", "# Rules\n");
    sandbox.stage();
    sandbox
}

/// The entries of `register` that `filter` keeps.
fn list(sandbox: &Sandbox, register: &str, filter: &ListFilter) -> Listing {
    query::list(&sandbox.manifest(), register, filter, &[])
        .expect("a listing")
        .found
}

/// Every entry of `register`.
fn all(sandbox: &Sandbox, register: &str) -> Listing {
    list(sandbox, register, &ListFilter::default())
}

/// The entries of `component` alone.
fn kept_by(component: &str) -> ListFilter {
    ListFilter {
        component: Some(component.to_string()),
        ..ListFilter::default()
    }
}

fn of_kind(kind: &str) -> ListFilter {
    ListFilter {
        kind: Some(kind.to_string()),
        ..ListFilter::default()
    }
}

fn in_group(group: &str) -> ListFilter {
    ListFilter {
        group: Some(group.to_string()),
        ..ListFilter::default()
    }
}

fn having(words: &[&str]) -> ListFilter {
    ListFilter {
        words: words.iter().map(|w| w.to_string()).collect(),
        ..ListFilter::default()
    }
}

/// Where a listing of one component says that it keeps the register.
fn home(sandbox: &Sandbox, register: &str, component: &str) -> String {
    let listing = list(sandbox, register, &kept_by(component));
    listing.home.expect("the home of a component's register")
}

fn citations(listing: &Listing) -> Vec<&str> {
    listing
        .entries
        .iter()
        .map(|e| e.citation.as_str())
        .collect()
}

/// What `id` finds for each of `ids`.
fn id(sandbox: &Sandbox, ids: &[&str]) -> Vec<IdState> {
    let ids: Vec<String> = ids.iter().map(|id| id.to_string()).collect();
    let lookup = query::id(&sandbox.manifest(), &ids, &[])
        .expect("an answer")
        .found;
    lookup.ids.into_iter().map(|(_, state)| state).collect()
}

/// Each filter keeps only what it names. The listing without a filter comes first, since a mistake in a
/// filter can also empty that one.
#[test]
fn list_gives_every_issue_and_each_filter_keeps_what_it_names() {
    let sandbox = Sandbox::new("list-issues", "minimal");
    // The mock's own entries go, so the rows below are this test's.
    std::fs::remove_file(sandbox.path("docs/open-issues/the-mock-has-one-issue.md"))
        .expect("the fixture's own entry");
    std::fs::remove_file(sandbox.path("notes/open-issues/the-notes-are-not-a-component.md"))
        .expect("the fixture's own entry");
    sandbox.write("docs/open-issues/the-first-thing.md", FIRST_ISSUE);
    sandbox.write("docs/open-issues/the-second-thing.md", SECOND_ISSUE);
    sandbox.write("notes/open-issues/two-kinds.md", TWO_KINDS);
    sandbox.stage();

    // By kind, whatever the component. A refused block has no kind, and comes first.
    let two_kinds = "issue@notes@two-kinds";
    let first = "issue@minimal@the-first-thing";
    let second = "issue@minimal@the-second-thing";
    let everything = all(&sandbox, "issue");
    assert_eq!(citations(&everything), [two_kinds, first, second]);
    let kinds: Vec<_> = everything
        .entries
        .iter()
        .map(|e| e.kind.as_deref())
        .collect();
    assert_eq!(kinds, [None, Some("defect"), Some("task")]);
    assert!(everything.by_kind && everything.home.is_none());
    assert_eq!(everything.entries[1].title, "The first thing outstanding");

    for (filter, expected) in [
        (of_kind("task"), second),
        (kept_by("notes"), two_kinds),
        // The words come in another order than in the title, and one is only in the identifier.
        (having(&["thing", "FIRST"]), first),
        (having(&["entry", "two-kinds"]), two_kinds),
    ] {
        assert_eq!(
            citations(&list(&sandbox, "issue", &filter)),
            [expected],
            "{filter:?}"
        );
    }
    assert_eq!(home(&sandbox, "issue", "notes"), "notes/open-issues/");
    // One word that occurs does not make up for one that does not.
    let none = list(&sandbox, "issue", &having(&["first", "nowhere"]));
    assert!(none.found_nothing(), "{none:?}");
    // The name of a component is a word like any other, and the empty answer could pass for "nothing
    // is open there".
    let mut filter = having(&["notes"]);
    let none = list(&sandbox, "issue", &filter);
    assert!(none.found_nothing(), "{none:?}");
    assert_eq!(none.component_among_words.as_deref(), Some("notes"));
    filter.component = Some("notes".to_string());
    let kept = list(&sandbox, "issue", &filter);
    assert_eq!(kept.component_among_words, None);

    // An empty list is an answer. A kind or a word makes it a search that found nothing, per
    // `design@cli@exit-code-ladder`.
    for entry in [
        "docs/open-issues/the-first-thing.md",
        "docs/open-issues/the-second-thing.md",
        "notes/open-issues/two-kinds.md",
    ] {
        std::fs::remove_file(sandbox.path(entry)).expect("an entry");
    }
    sandbox.stage();
    let anything_in_notes = ListFilter {
        words: vec!["anything".to_string()],
        ..kept_by("notes")
    };
    for (filter, nothing) in [
        (ListFilter::default(), false),
        (kept_by("notes"), false),
        (of_kind("task"), true),
        (anything_in_notes, true),
    ] {
        let listing = list(&sandbox, "issue", &filter);
        assert!(listing.entries.is_empty(), "{listing:?}");
        assert_eq!(listing.found_nothing(), nothing, "{filter:?}");
    }

    // A name that does not exist, or a location without that register, is refused. A typing mistake would
    // otherwise look like an answer.
    for (args, named) in [
        (
            &["list", "issues"][..],
            "the registers are goal, design, grounding, issue, work, note, reading",
        ),
        (
            &["list", "issue", "anything", "--in", "ntoes"],
            "there are minimal, notes",
        ),
        (
            &["list", "issue", "--kind", "defcet"],
            "defect, observation",
        ),
        (
            &["list", "issue", "--group", "housekeeping"],
            "no issue is in a group",
        ),
        (
            &["list", "design", "--in", "notes"],
            "notes has no register design, only issue",
        ),
        (
            &["partition", "design", "--anchor", "notes"],
            "notes has no register design, only issue",
        ),
    ] {
        let why = sandbox.refusal(args);
        assert!(why.contains(named), "{args:?}: {why}");
    }
}

/// `list` serves every register. In a register of subjects, here one that the project declares, a
/// search also finds a heading inside a subject, and gives it because the title does not show why
/// the subject was found.
#[test]
fn list_searches_every_register_and_the_headings_inside_its_subjects() {
    let sandbox = game_sandbox("list-registers");
    let sword = "game-design@gdd@sword-swing";
    // Areas are not among the entries.
    assert_eq!(
        citations(&all(&sandbox, "game-design")),
        [
            sword,
            "game-design@gdd@arrow-drop",
            "game-design@gdd@stamina-is-a-currency"
        ]
    );
    let nothing: &[&str] = &[];
    for (words, headings) in [(&["swing"][..], nothing), (&["cost", "sword"], &["Cost"])] {
        let listing = list(&sandbox, "game-design", &having(words));
        assert_eq!(citations(&listing), [sword], "{words:?}");
        assert_eq!(listing.entries[0].headings, headings, "{words:?}");
        assert!(!listing.by_kind, "{listing:?}");
    }
    // A heading has to have every word that the title lacks.
    let none = list(
        &sandbox,
        "game-design",
        &having(&["sword", "cost", "nowhere"]),
    );
    assert!(none.found_nothing(), "{none:?}");
    let sandbox = project("dirhome");
    assert!(citations(&all(&sandbox, "goal"))[0].starts_with("goal@"));
    assert!(citations(&all(&sandbox, "work")).contains(&"work@a-spec"));
}

/// `list` alone gives each component and location with the number of its entries, and a path only
/// for a register that is not at the same place in every component. The mock `planted` also has
/// working documents, which are entries of `work`.
#[test]
fn list_alone_gives_every_component_and_location_with_its_counts() {
    let sandbox = project("planted");
    let map = query::components(&sandbox.manifest(), &[])
        .expect("the map")
        .found;
    let anchor = |name: &str| {
        let mut anchors = map.anchors.iter();
        let anchor = anchors.find(|a| a.name == name);
        anchor.unwrap_or_else(|| panic!("no {name}: {map:#?}"))
    };
    let held = |name: &str, register: &str| {
        let mut registers = anchor(name).registers.iter();
        let held = registers.find(|h| h.register == register);
        held.unwrap_or_else(|| panic!("no {register} in {name}: {map:#?}"))
    };
    let work = all(&sandbox, "work");
    let documents = citations(&work);
    assert!(documents.contains(&"work@m-one") && documents.contains(&"work@a-spec"));
    assert_eq!(anchor("planted").path, ".");
    assert_eq!(
        held("planted", "goal").home.as_deref(),
        Some("docs/goals.md")
    );
    let kept = held("planted", "work");
    assert_eq!(kept.home.as_deref(), Some("docs/work/"));
    assert_eq!(kept.entries, documents.len());
    assert_eq!(anchor("widget").path, "parts/widget");
    assert_eq!(held("widget", "design").home, None);
    let issues = held("agent-config", "issue");
    assert_eq!(issues.home.as_deref(), Some("agent-config/open-issues/"));
    let mut names = map.anchors.iter().map(|a| a.name.as_str());
    assert!(!names.any(|name| ["m-one", "a-spec"].contains(&name)));
    let places: Vec<_> = map
        .places
        .iter()
        .map(|(register, inside)| (register.as_str(), inside.as_str()))
        .collect();
    assert!(places.contains(&("design", "docs/design/")), "{places:?}");
    assert!(
        places.contains(&("issue", "docs/open-issues/")),
        "{places:?}"
    );
    // Only the root carries `work`, so its place holds for no other component.
    assert!(!places.iter().any(|(register, _)| *register == "work"));
}

/// A reader finds an item of a working document, and who cites it, in whichever file of the
/// document's directory it is written: its deliberation.md, that of a nested document, or the title
/// of a nested document.
#[test]
fn show_prints_an_item_of_any_file_of_a_plan_s_directory_with_its_citers() {
    for (reference, site, citer) in [
        (
            "work@a-spec@one-thing",
            "docs/work/a-spec/deliberation.md:5",
            "docs/work/a-spec/README.md:",
        ),
        (
            "work@a-milestone@second-slice",
            "docs/work/a-milestone/b-step/deliberation.md:5",
            "docs/work/a-milestone/a-step/README.md:",
        ),
        (
            "work@a-milestone@a-step",
            "docs/work/a-milestone/a-step/README.md:1",
            "docs/work/a-milestone/README.md:",
        ),
    ] {
        let out = project("dirhome").show(reference);
        assert!(
            out.lines().next() == Some(&format!("{reference}  {site}")),
            "{reference}: {out}"
        );
        assert!(
            out.lines()
                .skip_while(|l| *l != "referenced at:")
                .any(|l| l.contains(&format!("  {citer}"))),
            "{reference}: {out}"
        );
    }
}

/// A home that is a directory is given as that directory, for a subject register and for a
/// heading register.
#[test]
fn list_gives_a_register_s_directory_home() {
    let sandbox = Sandbox::new("list-directory-home", "dirhome");
    for (register, home_dir) in [("design", "docs/design/"), ("goal", "docs/goals/")] {
        assert_eq!(home(&sandbox, register, "dirhome"), home_dir);
    }
}

/// One entry in a group makes the directory the home of a file register. It needs no README, no
/// register.toml and no entry directly in it.
#[test]
fn list_gives_a_file_register_s_home_holding_only_a_grouped_entry() {
    let sandbox = Sandbox::new("list-file-grouped-only", "dirhome");
    for file in ["README.md", "register.toml", "an-ungrouped-entry.md"] {
        std::fs::remove_file(sandbox.path(&format!("docs/open-issues/{file}")))
            .expect("the file is there");
    }
    sandbox.stage();
    assert_eq!(home(&sandbox, "issue", "dirhome"), "docs/open-issues/");
}

/// Someone about to retire a working document finds in one lookup every other document that cites
/// it, as a whole or by one of its headings. The citations it makes of its own headings are left
/// out.
#[test]
fn show_of_a_working_document_lists_the_citations_of_its_headings() {
    let out = project("dirhome").show("work@a-milestone");
    let sites = out.split("referenced at:").nth(1).expect("the sites");
    // Line 3 cites the whole document and line 4 one of its headings.
    let both = "work@a-spec  docs/work/a-spec/README.md:3, :4\n";
    assert!(sites.contains(both), "{sites}");
    assert!(
        !sites.contains("docs/work/a-milestone/README.md"),
        "{sites}"
    );
}

/// The directory docs/work/ is a home without its README too.
#[test]
fn list_gives_the_directory_of_working_documents_without_its_readme() {
    let sandbox = Sandbox::new("list-plans-no-readme", "dirhome");
    std::fs::remove_file(sandbox.path("docs/work/README.md")).expect("the file is there");
    sandbox.stage();
    assert_eq!(home(&sandbox, "work", "dirhome"), "docs/work/");
}

/// A directory that holds only its README is a home, although the register has no entry.
#[test]
fn list_gives_a_home_holding_only_its_readme() {
    let sandbox = Sandbox::new("list-readme-only", "dirhome");
    for file in [
        "register.toml",
        "an-ungrouped-entry.md",
        "housekeeping/a-grouped-entry.md",
    ] {
        std::fs::remove_file(sandbox.path(&format!("docs/open-issues/{file}")))
            .expect("the file is there");
    }
    sandbox.stage();
    assert_eq!(home(&sandbox, "issue", "dirhome"), "docs/open-issues/");
}

/// A directory whose name only begins with the home's name is not the home. The home of the issues
/// is renamed here. An empty file register may lack its directory, so the expected one is given.
#[test]
fn list_does_not_take_a_sibling_with_the_home_s_prefix_for_the_home() {
    let sandbox = Sandbox::new("list-prefix-sibling", "dirhome");
    std::fs::rename(
        sandbox.path("docs/open-issues"),
        sandbox.path("docs/open-issues-old"),
    )
    .expect("the directory is there");
    sandbox.stage();
    let listing = list(&sandbox, "issue", &kept_by("dirhome"));
    assert_eq!(listing.home.as_deref(), Some("docs/open-issues/"));
    assert_eq!(citations(&listing), [""; 0]);
}

/// A file at the path of a home's other shape is no home: docs/work.md for a register kept in a
/// directory, and a file docs/rules for one kept in docs/rules.md.
#[test]
fn list_takes_no_file_at_a_home_s_other_path_for_the_home() {
    let sandbox = with_rules("list-other-shape");
    sandbox.write("docs/work.md", "# Not the working documents\n");
    sandbox.write("docs/rules", "not the home of rules\n");
    sandbox.stage();
    for (register, home_dir) in [("work", "docs/work/"), ("rule", "docs/rules.md")] {
        assert_eq!(home(&sandbox, register, "dirhome"), home_dir);
    }
}

/// A group keeps its entries. The grouped entry is looked for too, since a filter that dropped every
/// entry would also drop the ungrouped one.
#[test]
fn list_group_filter_keeps_the_entries_of_the_group_it_names() {
    let sandbox = project("dirhome");
    let everything = all(&sandbox, "issue");
    let (grouped, ungrouped) = (
        "issue@dirhome@a-grouped-entry",
        "issue@dirhome@an-ungrouped-entry",
    );
    assert!(citations(&everything).contains(&grouped));
    assert!(citations(&everything).contains(&ungrouped));
    let kept = list(&sandbox, "issue", &in_group("housekeeping"));
    assert!(citations(&kept).contains(&grouped));
    assert!(!citations(&kept).contains(&ungrouped));
    // The message names the groups that exist.
    let why = sandbox.refusal(&["list", "issue", "--group", "no-such-group"]);
    assert!(why.contains("housekeeping"), "{why}");
}

/// `show` gives an issue whole and a goal with the opening above it, then every place that cites it. A
/// reference to nothing is an answer, and an argument that is no reference is refused.
#[test]
fn show_prints_the_entry_and_what_points_at_it() {
    let sandbox = Sandbox::new("show", "minimal");
    sandbox.write("docs/open-issues/the-second-thing.md", SECOND_ISSUE);

    let entry = sandbox.show("issue@minimal@the-second-thing");
    assert!(entry.contains("kind: task"), "{entry}");
    assert!(entry.contains("## Context"), "{entry}");
    assert!(
        entry.contains("docs/open-issues/the-second-thing.md:1"),
        "{entry}"
    );

    // The section of that heading, after the opening of its file.
    let heading = sandbox.show("goal@mock-goal");
    assert!(heading.contains("`##mock-goal`"), "{heading}");
    assert!(
        heading.contains("(docs/goals.md:1)"),
        "the opening names its source: {heading}"
    );

    // The note notes/a.md cites this decision.
    let inbound = sandbox.show("design@minimal@mock-anchor");
    assert!(inbound.contains("referenced at:"), "{inbound}");
    assert!(inbound.contains("notes/a.md:"), "{inbound}");

    // An entry that nothing cites says so instead of printing an empty list.
    let alone = sandbox.show("issue@minimal@the-second-thing");
    assert!(
        alone.contains("no reference found in the files that were read"),
        "{alone}"
    );

    let gone = sandbox.show_nothing("issue@minimal@no-such-entry");
    assert!(gone.contains("resolves to nothing"), "{gone}");
    for shape in ["not-a-reference", "design@minimal", "design@minimal@a@b"] {
        sandbox.refusal(&["show", shape]);
    }
}

/// An old citation often has the right identifier under a component that was renamed. The answer
/// stays negative, since the entry found can be about something else.
#[test]
fn show_says_where_a_missing_identifier_exists() {
    let sandbox = Sandbox::new("show-moved", "minimal");
    for (reference, answer) in [
        (
            "design@nope@mock-anchor",
            "design@nope@mock-anchor resolves to nothing: no component, location or working \
             document is named nope. This identifier exists as design@minimal@mock-anchor\n",
        ),
        (
            "issue@minimal@mock-anchor",
            "issue@minimal@mock-anchor resolves to nothing. This identifier exists as \
             design@minimal@mock-anchor\n",
        ),
        (
            "design@minimal@no-such-entry",
            "design@minimal@no-such-entry resolves to nothing\n",
        ),
    ] {
        let out = sandbox.show_nothing(reference);
        assert_eq!(out, answer);
    }
}

/// Each answer is the one the reference gets alone, so a reader can trust it as much. The absent
/// one stands between two others and does not stop the last.
#[test]
fn show_answers_several_references_in_order() {
    let sandbox = Sandbox::new("show-several", "minimal");
    let goal = "goal@mock-goal";
    let absent = "issue@minimal@no-such-entry";
    let design = "design@minimal@mock-anchor";
    let show = |references: &[&str]| {
        let references: Vec<String> = references.iter().map(|r| r.to_string()).collect();
        query::show(&sandbox.manifest(), &references, ShowView::Whole, &[])
            .expect("answers")
            .found
    };
    let together = show(&[goal, absent, design]);
    let alone = [goal, absent, design].map(|reference| show(&[reference]).remove(0));
    assert_eq!(together, alone);
    let found: Vec<bool> = together.iter().map(|shown| shown.found).collect();
    assert_eq!(found, [true, false, true]);

    // The second of each pair is refused for the reference, then for the tag.
    let register = "register@minimal@design";
    sandbox.refusal(&["show", goal, "design@minimal"]);
    sandbox.refusal(&["show", "--tag", "warning", register, goal]);
}

/// A subject or an area comes with the introductions above it, never with the navigation of a map
/// or the body of a neighbour.
#[test]
fn show_design_context_tracks_the_requested_scope() {
    let sandbox = Sandbox::new("design-context", "dirhome");
    let long = "A premise shared across the area. ".repeat(100);
    let subject = |title: &str, id: &str| {
        format!("\n## {title} `subject:{id}`\n\n### Why\n\n{title} body.\n")
    };
    sandbox.write(
        "docs/design/README.md",
        "# Reader guide\n\nRegister premise.\n\n\
         - `design-area@dirhome@one-subject` — navigation detail\n\
         - `design-area@dirhome@team` — navigation detail\n",
    );
    sandbox.write(
        "docs/design/one-subject.md",
        &format!(
            "# Other area\n\nUnrelated premise.\n{}",
            subject("Early", "early-one")
        ),
    );
    sandbox.write(
        "docs/design/team/README.md",
        "# Team\n\nTeam premise.\n\n- `design-area@dirhome@team/area` — navigation detail\n",
    );
    sandbox.write(
        "docs/design/team/area.md",
        &format!(
            "# Area title\n\n{long}End of area premise.\n{}{}",
            subject("Nearby", "nearby-one"),
            subject("Selected", "selected-one")
        ),
    );
    sandbox.stage();
    let show = |reference: &str| {
        let answer = sandbox.show(reference);
        assert!(answer.contains("docs/design/README.md"), "{answer}");
        assert!(!answer.contains("navigation detail"), "{answer}");
        answer
    };
    // Each part once, in this order.
    let in_order = |answer: &str, parts: &[&str]| {
        let mut rest = answer;
        for part in parts {
            assert_eq!(answer.matches(part).count(), 1, "{part}: {answer}");
            rest = rest
                .split_once(part)
                .unwrap_or_else(|| panic!("{part} out of order: {answer}"))
                .1;
        }
    };

    let outline = show("register@dirhome@design");
    in_order(
        &outline,
        &[
            "Register premise.",
            "`design@dirhome@early-one`",
            "`design-area@dirhome@team/area`",
            "`design@dirhome@selected-one`",
        ],
    );
    assert!(!outline.contains("Selected body.") && !outline.contains("Team premise."));

    let selected = show("design@dirhome@selected-one");
    in_order(
        &selected,
        &[
            "# Reader guide",
            "Register premise.",
            "# Team",
            "Team premise.",
            "# Area title",
            "End of area premise.",
            "Selected body.",
        ],
    );
    assert!(!selected.contains("Nearby body.") && !selected.contains("Unrelated premise."));

    let early = show("design@dirhome@early-one");
    in_order(
        &early,
        &["Register premise.", "Unrelated premise.", "Early body."],
    );
    assert!(!early.contains("Team premise.") && !early.contains("End of area premise."));

    let area = show("design-area@dirhome@team/area");
    in_order(
        &area,
        &[
            "Register premise.",
            "Team premise.",
            "# Area title",
            "End of area premise.",
            "Nearby body.",
            "Selected body.",
        ],
    );
    assert!(!area.contains("Unrelated premise."));
}

/// A reader of one goal receives the opening and the introduction of its group, never the condition
/// of another group. The listing shows each condition above the goals it governs, and points to the
/// file since it gives only titles.
#[test]
fn a_goal_comes_with_the_commitments_it_shares() {
    let sandbox = Sandbox::seeded(
        "goal-context",
        "minimal",
        &[(
            "docs/goals.md",
            "# Goals\n\nSafety before speed.\n\n### Ungrouped `##mock-goal`\n\nIt stands alone.\n\n\
             ## Tools\n\nEach works without the others.\n\n### Cut `##cut-things`\n\nIt cuts.\n\n\
             ## Service\n\nOnly while online.\n\n### Sync `##sync-things`\n\nIt syncs.\n",
        )],
    );
    let show = |reference: &str| sandbox.show(reference);
    let holds = |out: &str, parts: &[&str], absent: &[&str]| {
        let mut rest = out;
        for part in parts {
            rest = rest
                .split_once(part)
                .unwrap_or_else(|| panic!("{part} is missing or out of order in {out}"))
                .1;
        }
        for part in absent {
            assert!(!out.contains(part), "{part} in {out}");
        }
    };
    holds(
        &show("goal@cut-things"),
        &["Safety before speed.", "## Tools", "Each works", "It cuts."],
        &["Only while online.", "It syncs.", "It stands alone."],
    );
    holds(
        &show("goal@mock-goal"),
        &["Safety before speed.", "It stands alone."],
        &["Each works", "Only while online."],
    );
    holds(
        &show("register@goal"),
        &[
            "Read docs/goals.md",
            "Safety before speed.",
            "goal@mock-goal",
            "Each works",
            "goal@cut-things",
            "Only while online.",
            "goal@sync-things",
        ],
        &["It cuts."],
    );
}

/// A file cited through `*` has readers who never wrote its component's name. Someone moving it has
/// to find them, and the generic citation has to lead to the files it speaks about.
#[test]
fn show_connects_a_path_of_every_component_with_each_copy() {
    let sandbox = with_rules("show-every-path");
    sandbox.write("docs/notes.md", "# Notes\n\nSee `path@*@README.md`.\n");
    sandbox.stage();
    let copy = sandbox.show("path@dirhome@README.md");
    assert!(copy.contains("docs/notes.md:3"), "{copy}");
    let every = sandbox.show("path@*@README.md");
    assert!(every.contains("path@dirhome@README.md"), "{every}");
    assert!(every.contains("docs/notes.md:3"), "{every}");
    // The check refuses a path no component has, and so does the lookup.
    let none = sandbox.show_nothing("path@*@nowhere.md");
    assert!(none.contains("resolves in no component"), "{none}");
}

/// Git prints a path from the root. No passage can cite a file by a form that the check refuses, so
/// `show` would print the file and say that nothing refers to it.
#[test]
fn show_gives_the_citation_of_a_file_named_by_a_refused_path() {
    let sandbox = Sandbox::new("show-refused-path", "minimal");
    sandbox.write("docs/notes.md", "# Notes\n\nSee `path@notes@a.md`.\n");
    sandbox.write("notes/drafts/c.md", "# C draft\n\nNothing yet.\n");
    sandbox.stage();
    for (longer, closest) in [
        ("notes/a.md", "path@notes@a.md"),
        ("notes/drafts/", "path@notes@drafts/"),
        ("notes/drafts", "path@notes@drafts/"),
        ("docs/goals.md", "register@goal"),
        ("docs/design/README.md", "register@minimal@design"),
    ] {
        let out = sandbox.show_nothing(&format!("path@minimal@{longer}"));
        assert!(out.contains(&format!("write `{closest}`")), "{out}");
    }
    let cited = sandbox.show("path@notes@a.md");
    assert!(cited.contains("docs/notes.md:3"), "{cited}");
    // The directory of the component has no path under its own name.
    sandbox.show("path@minimal@notes/");
}

/// Someone checking what the project says about a file of another one has to find the passages. The
/// third path is in this project, where the check refuses the citation.
#[test]
fn show_lists_who_cites_a_path_elsewhere() {
    let sandbox = Sandbox::new("show-elsewhere", "minimal");
    sandbox.write(
        "docs/notes.md",
        "# Notes\n\nSee `path@elsewhere@other/a.rs`.\n",
    );
    sandbox.stage();
    let cited = sandbox.show("path@elsewhere@other/a.rs");
    assert!(cited.contains("docs/notes.md:3"), "{cited}");
    for (path, answer) in [
        (
            "other/b.rs",
            "no reference found in the files that were read",
        ),
        ("code/lib.rs", "write `path@minimal@code/lib.rs`"),
    ] {
        let out = sandbox.show_nothing(&format!("path@elsewhere@{path}"));
        assert!(out.contains(answer), "{out}");
    }
}

/// Nothing reports a comment of a script that went stale, so whoever changes the entry has to be
/// told of it. A longer identifier is another entry. Old material would drown the places that
/// somebody has to update.
#[test]
fn show_lists_the_citations_in_files_that_no_check_reads() {
    let sandbox = Sandbox::new("show-unread", "dirhome");
    sandbox.write(
        "tools/ci.sh",
        "# Why, per `design@dirhome@dir-anchor`.\n\
         # Another is `design@dirhome@dir-anchor-two`.\n\
         run # see design@dirhome@dir-anchor.\n\
         # As `path@elsewhere@other/ci.sh` does.\n\
         # Reads every `register@*@design`.\n",
    );
    sandbox.write(
        "docs/work/a-spec/material/run.txt",
        "`design@dirhome@dir-anchor`\n",
    );
    sandbox.stage();
    let out = sandbox.show("design@dirhome@dir-anchor");
    // The uses of the principle and the assumption inside it follow.
    let out = out.split("\nIt defines ").next().expect("a first part");
    assert!(
        out.ends_with(
            "\n\nIn places that no check reads:\n  \
             tools/ci.sh:1\n  tools/ci.sh:3\n"
        ),
        "{out}"
    );
    let out = sandbox.show("path@elsewhere@other/ci.sh");
    assert!(out.contains("tools/ci.sh:4"), "{out}");
    assert!(
        !out.contains("no reference found in the files that were read"),
        "{out}"
    );
    let out = sandbox.show("register@dirhome@design");
    assert!(out.contains("tools/ci.sh:5"), "{out}");
}

/// A comment of a workflow or of a manifest is prose, so its citation stands among the others. A
/// string is a value for some program, and nobody reads a citation there.
#[test]
fn show_lists_the_strings_of_toml_and_yaml_apart_from_their_comments() {
    let sandbox = Sandbox::new("show-config", "dirhome");
    sandbox.write(
        ".github/workflows/ci.yml",
        "# Why, per `design@dirhome@dir-anchor`.\n\
         run: |\n  # See `design@dirhome@dir-anchor`.\n  true\n",
    );
    sandbox.write(
        "tools/a.toml",
        "b = 1 # `design@dirhome@dir-anchor`\nc = \"design@dirhome@dir-anchor\" # why\n",
    );
    sandbox.stage();
    let out = sandbox.show("design@dirhome@dir-anchor");
    let out = out.split("\nIt defines ").next().expect("a first part");
    let (read, unread) = out.split_once("In places that no check reads:").unwrap();
    assert!(read.contains("  .github/workflows/ci.yml:1\n"), "{out}");
    assert!(read.contains("  tools/a.toml:1\n"), "{out}");
    assert_eq!(
        unread.trim_end(),
        "\n  .github/workflows/ci.yml:3\n  tools/a.toml:2",
        "{out}"
    );
}

/// Whoever changes a subject can change the principle inside it, and those who rely on that cite the
/// principle alone. A lookup of the principle itself says nothing about the subject.
#[test]
fn show_of_a_subject_lists_the_uses_of_what_it_defines() {
    let sandbox = Sandbox::new("uses-inside", "dirhome");
    let map = "# Map\n\n- `design-area@dirhome@one-subject`\n- `design-area@dirhome@rules`\n";
    sandbox.write("docs/design/README.md", map);
    sandbox.write(
        "docs/design/rules.md",
        "# Rules\n\n## Host `subject:the-host`\n\n### A rule `principle:a-rule`\n\nIt.\n\n\
         ### A premise `assumption:a-premise`\n\nIt.\n\n\
         ## User `subject:the-user`\n\n### Why\n\n- `relies-on` `principle@a-rule`\n",
    );
    sandbox.stage();
    let use_of_rule =
        "**Declared applications**\n\n- User `design@dirhome@the-user`\n  docs/design/rules.md:17";
    for view in [ShowView::Whole, ShowView::References] {
        let host = sandbox.shown("design@dirhome@the-host", view).text;
        let expected = format!(
            "\nno reference found in the files that were read\n\nIt defines principle@a-rule. What cites that:\n\n{use_of_rule}\n\n\
             It defines assumption@a-premise. What cites that:\n\nno reference found in the files that were read\n"
        );
        assert!(host.ends_with(&expected), "{host}");
    }
    let rule = sandbox.show("principle@a-rule");
    assert!(rule.contains(use_of_rule), "{rule}");
    assert!(!rule.contains("It defines"), "{rule}");
}

/// Whoever asks what cites a file or an entry needs the places, and a long text before them can push
/// them out of what a harness shows. The references have to be those of the whole answer.
#[test]
fn show_leaves_out_the_text_when_only_the_references_are_asked() {
    let sandbox = with_rules("show-references");
    sandbox.write(
        "docs/notes.md",
        "# Notes\n\nSee `path@dirhome@README.md`, `design@dirhome@dir-anchor` and \
         `register@dirhome@design`.\n",
    );
    sandbox.stage();
    for (reference, place) in [
        ("path@dirhome@README.md", "README.md"),
        ("design@dirhome@dir-anchor", "docs/design/"),
        ("register@dirhome@design", "the design register"),
    ] {
        let whole = sandbox.show(reference);
        let short = sandbox.shown(reference, ShowView::References);
        assert!(short.found, "{}", short.text);
        let (first, rest) = short.text.split_once('\n').expect("two parts");
        assert!(
            first.starts_with(&format!("{reference}  {place}")),
            "{first}"
        );
        assert!(rest.contains("docs/notes.md:3"), "{rest}");
        assert!(
            whole.ends_with(rest) && whole.len() > short.text.len(),
            "{whole}"
        );
    }
    // The reading of a principle does not open with its citation.
    let entities = sandbox.show("principles");
    let principle = entities
        .split('`')
        .find(|span| span.starts_with("principle@"))
        .expect("the project holds a principle");
    let short = sandbox.shown(principle, ShowView::References).text;
    assert!(
        short.starts_with(&format!("{principle}  docs/design/")),
        "{short}"
    );
    let missing = sandbox.shown("design@dirhome@not-there", ShowView::References);
    assert!(!missing.found, "{}", missing.text);
    let all = ["principles".to_string()];
    let refused = query::show(&sandbox.manifest(), &all, ShowView::References, &[]);
    assert!(refused.unwrap_err().contains("principle@<id>"));
}

/// `show --without-supplement` stops at `## Supplement` and says how much it left out and what that
/// part cites, since such a citation may be why the issue came up in a search. See
/// `design@query@show-prints-whole-unless-asked-without-supplement`.
#[test]
fn show_without_supplement_cuts_an_issue_at_its_supplement_and_names_what_it_omits() {
    let sandbox = Sandbox::new("show-supplement", "minimal");
    let without = |reference: &str| sandbox.shown(reference, ShowView::WithoutSupplement).text;
    sandbox.write(
        "docs/open-issues/a-long-thing.md",
        "---\nkind: task\n---\n# A long thing\n\nIt is long.\n\n## Progress\n\nThe material moved.\n\n## Supplement\n\n\
         Five words of the runs, then `design@minimal@mock-anchor`.\n",
    );
    let whole = sandbox.show("issue@minimal@a-long-thing");
    assert!(whole.contains("Five words of the runs"), "{whole}");

    let cut = without("issue@minimal@a-long-thing");
    assert!(
        cut.contains(
            "The material moved.\n\n(`## Supplement` omitted: 7 words, citing \
         `design@minimal@mock-anchor`; `klarch show issue@minimal@a-long-thing` prints the entry \
         whole)\n\nno reference found in the files that were read"
        ),
        "{cut}"
    );
    assert!(!cut.contains("Five words of the runs"), "{cut}");

    // An issue whose supplement holds two references, then one whose supplement is empty.
    sandbox.write(
        "docs/open-issues/two-references.md",
        "---\nkind: task\n---\n# Two references\n\nC.\n\n\
         ## Supplement\n\n`design@minimal@mock-anchor` then `issue@minimal@the-mock-has-one-issue`.\n",
    );
    sandbox.write(
        "docs/open-issues/an-empty-supplement.md",
        "---\nkind: task\n---\n# An empty supplement\n\nC.\n\n\
         ## Supplement\n",
    );
    let two = without("issue@minimal@two-references");
    assert!(
        two.contains(
            "(`## Supplement` omitted: 3 words, citing `design@minimal@mock-anchor`, \
             `issue@minimal@the-mock-has-one-issue`; `klarch show issue@minimal@two-references` \
             prints the entry whole)"
        ),
        "{two}"
    );
    let empty = without("issue@minimal@an-empty-supplement");
    assert!(
        empty.contains(
            "C.\n\n(`## Supplement` omitted: 0 words; `klarch show \
             issue@minimal@an-empty-supplement` prints the entry whole)"
        ),
        "{empty}"
    );

    let plain = without("issue@minimal@the-mock-has-one-issue");
    let whole = sandbox.show("issue@minimal@the-mock-has-one-issue");
    assert_eq!(plain, whole);
}

/// `show` on a register reference prints the home that the tree holds, with
/// every place that cites it, per `design@model@register-home-reference`. For a reference that
/// the check refuses it prints the check's finding.
#[test]
fn show_of_a_register_reference_prints_the_home_the_tree_holds() {
    let sandbox = with_rules("show-register");
    sandbox.write(
        "docs/notes.md",
        "# Notes\n\nNone yet; the rules sit in `register@dirhome@rule`.\n\n\
         Every component's sit in `register@*@rule`.\n",
    );

    let file = sandbox.show("register@dirhome@rule");
    assert!(file.contains("dirhome: docs/rules.md"), "{file}");
    assert!(file.contains("docs/notes.md:3"), "{file}");
    // A citation through `*` includes this component's home.
    assert!(file.contains("docs/notes.md:5"), "{file}");
    // Only the home at the named anchor. Under `*` there is one line per component and none for a
    // working document.
    assert!(!file.contains("a-spec:"), "{file}");
    let every = sandbox.show("register@*@design");
    assert!(
        every.contains("dirhome: docs/design/  (1 entry)"),
        "{every}"
    );
    assert!(!every.contains("design@dirhome@dir-anchor"), "{every}");
    assert!(!every.contains("a-spec:"), "{every}");

    let dir = sandbox.show("register@dirhome@design");
    assert!(dir.contains("dirhome: docs/design/"), "{dir}");
    assert!(dir.contains("design@dirhome@dir-anchor"), "{dir}");
    assert!(
        dir.contains("A decision recorded in a subdocument"),
        "{dir}"
    );

    let work = sandbox.show("register@work");
    assert!(work.contains("(2 entries)"), "{work}");
    assert!(work.contains("work@a-spec"), "{work}");
    assert!(work.contains("work@a-milestone"), "{work}");
    assert!(
        dir.contains("no reference found in the files that were read"),
        "{dir}"
    );

    let refused = sandbox.show_nothing("register@a-spec@rule");
    assert!(refused.contains("resolves to nothing"), "{refused}");
    assert!(
        refused.contains("`a-spec`, which carries no register"),
        "{refused}"
    );
    // What is wrong comes first, and the repair follows the arrow. They are two texts that could be
    // swapped.
    assert!(
        refused.contains("resolves to nothing: `register@a-spec@rule` names"),
        "{refused}"
    );
    assert!(
        refused.contains("→ cite it whole as `work@a-spec`"),
        "{refused}"
    );
}

/// `show` on a planned path says whether the target exists now and lists the working documents that
/// cite it, which are the places to edit once it does. See `design@model@planned-path-form`.
#[test]
fn show_of_a_planned_path_lists_its_citations_and_says_whether_it_exists() {
    let sandbox = Sandbox::new("show-planned", "minimal");
    sandbox.write(
        "docs/work/README.md",
        "# Plan documents\n\nThe mock's plans directory: each plan a directory directly \
         under it.\n\nIt creates `planned@minimal@code/new.rs` beside \
         `planned@minimal@code/lib.rs`.\n\nThe same target, slashed: `planned@minimal@code/new.rs/`.\n",
    );
    let absent = sandbox.show("planned@minimal@code/new.rs");
    assert!(absent.contains("does not hold the target"), "{absent}");
    assert!(absent.contains("docs/work/README.md:5"), "{absent}");
    // The slash says that the target is a directory. It is still the same target.
    assert!(absent.contains("docs/work/README.md:7"), "{absent}");

    // The path that a planned reference will turn into lists the planned citations, since those are
    // to be edited.
    let path = sandbox.show("path@minimal@code/lib.rs");
    assert!(
        path.starts_with("path@minimal@code/lib.rs  code/lib.rs\n"),
        "{path}"
    );
    assert!(path.contains("docs/work/README.md:5"), "{path}");

    let refused = sandbox.show_nothing("planned@minimal@../x.rs");
    assert!(
        refused.contains("resolves to nothing: `planned@minimal@../x.rs` is refused"),
        "{refused}"
    );
    assert!(refused.contains("→ anchor at the anchor"), "{refused}");

    let present = sandbox.show("planned@minimal@code/lib.rs");
    assert!(present.contains("now exists"), "{present}");
    assert!(
        !present.contains("A doc comment pointing"),
        "no body is printed: {present}"
    );
    assert!(present.contains("docs/work/README.md:5"), "{present}");
}

/// A reference can be pasted with its backticks. The citations of a register are listed by file and
/// then by line, those through `*` among them. A path under an unknown anchor exits 1 and names the
/// anchors that exist.
#[test]
fn show_takes_backticks_answers_no_anchor_with_one_and_orders_its_citations() {
    let sandbox = with_rules("show-forms");
    sandbox.write(
        "docs/notes.md",
        "# Notes\n\nEvery component's rules sit in `register@*@rule`.\n\n\
         This one's sit in `register@dirhome@rule`.\n",
    );
    // README.md sorts first and is cited on a later line, so an order by line alone would show.
    let readme = std::fs::read_to_string(sandbox.path("README.md")).expect("the README");
    assert_eq!(readme.lines().count(), 4, "{readme}");
    sandbox.write(
        "README.md",
        &format!("{readme}\nIts rules sit in `register@dirhome@rule`.\n"),
    );
    sandbox.stage();
    let out = sandbox.show("`register@dirhome@rule`");
    let first = out.find("README.md:6").expect("the README's citation");
    let star = out
        .find("docs/notes.md:3")
        .expect("the citation through `*`");
    let named = out.find("docs/notes.md:5").expect("the named citation");
    assert!(first < star && star < named, "{out}");

    let out = sandbox.show_nothing("path@no-such-anchor@README.md");
    assert!(
        out.contains("which is no anchor of this project\n  → anchor at one of dirhome"),
        "{out}"
    );
}

/// Without the marks, a missing title or value could pass for the author's choice.
#[test]
fn show_register_marks_what_an_entry_lacks() {
    let manifest = GAME_MANIFEST.replace(
        "[walk]",
        r#"
[registers.note]
scope = "component"
shape = "file"
dir = "notes"
[registers.note.metadata.status]
values = ["open", "closed"]
[registers.note.metadata.priority]
values = ["high", "low"]
[walk]"#,
    );
    let sandbox = Sandbox::seeded(
        "inventory",
        "core",
        &[
            ("knowledge-architect.toml", &manifest),
            (
                "docs/notes/first-note.md",
                "---\nstatus: open\npriority: high\n---\n# First observation\n",
            ),
            (
                "docs/notes/drafts/second-note.md",
                "---\npriority: low\n---\nUnfinished\n",
            ),
            (
                "docs/goals.md",
                "# Goals\n\n### Second idea `##second-idea`\n\n### Third idea `##third-idea`\n",
            ),
        ],
    );
    let rows = sandbox.show("register@core-mock@note");
    for expected in [
        "First observation",
        "priority=\"high\"",
        "status=\"open\"",
        "group \"drafts\"",
        "priority=\"low\"",
        "status=[missing]",
        "[missing title]",
        "docs/notes/drafts/second-note.md",
    ] {
        assert!(rows.contains(expected), "{expected} in {rows}");
    }
    let headings = sandbox.show("register@goal");
    assert!(
        headings.contains("Second idea — goal@second-idea"),
        "{headings}"
    );
    // The line above has the path of the same file.
    assert!(
        headings.contains("Third idea — goal@third-idea :5\n"),
        "{headings}"
    );
}

/// An `opt-in` subject register can sit at a location's own path. Its areas and subjects are cited
/// under that one anchor, and an area is no anchor of its own.
#[test]
fn a_subject_register_at_a_location_s_path_keeps_its_areas_under_one_anchor() {
    let sandbox = game_sandbox("subject-register");
    let listing = sandbox.show("register@gdd@game-design");
    assert!(listing.contains("(3 entries)"), "{listing}");
    for row in [
        "Combat — `game-design-area@gdd@close-combat`",
        "A sword swing takes 400 ms — `game-design@gdd@sword-swing`",
    ] {
        assert!(listing.contains(row), "no row `{row}`:\n{listing}");
    }
    let map = query::components(&sandbox.manifest(), &[])
        .expect("the map")
        .found;
    let gdd = map.anchors.iter().find(|a| a.name == "gdd").expect("gdd");
    assert_eq!(gdd.path, "game-design");
    let [held] = &gdd.registers[..] else {
        panic!("{gdd:?}")
    };
    assert_eq!((held.register.as_str(), held.entries), ("game-design", 3));
    assert_eq!(held.home.as_deref(), Some("game-design/"));
    assert!(
        !map.anchors.iter().any(|a| a.name.contains("close-combat")),
        "an area is no location: {map:?}"
    );

    let out = sandbox.show("game-design@gdd@stamina-is-a-currency");
    assert!(out.contains("game-design/close-combat/melee.md:7"), "{out}");
    let out = sandbox.show("game-design-area@gdd@close-combat");
    assert!(
        out.contains("game-design/close-combat/ranged.md:7"),
        "{out}"
    );
}

/// The same register attached to a component sits in the component's docs/, with no location. See
/// `design@model@a-component-carries-what-a-project-attaches`.
#[test]
fn a_component_carries_the_register_a_project_attaches_to_it() {
    let sandbox = attached_game_sandbox("component-attached");
    assert_eq!(
        home(&sandbox, "game-design", "core-mock"),
        "docs/game-design/"
    );
    let out = sandbox.show("game-design-area@core-mock@close-combat");
    assert!(
        out.contains("docs/game-design/close-combat/ranged.md:7"),
        "{out}"
    );
}

/// When one register has two homes, `show` lists for each only its own subjects. A component-scoped
/// subject register has its home in the root's docs/.
#[test]
fn each_home_of_a_subject_register_lists_its_own_subjects() {
    let sandbox = two_homes_sandbox("subject-two-homes");
    let here = sandbox.show("register@gdd@game-design");
    assert!(
        here.contains("(3 entries)") && !here.contains("high-magic"),
        "{here}"
    );
    let there = sandbox.show("register@zz@game-design");
    assert!(
        there.contains("(1 entry)")
            && there.contains("Magic — `game-design-area@zz@high-magic`")
            && there.contains("A fireball costs mana — `game-design@zz@fireball-cost`"),
        "{there}"
    );

    let sandbox = component_subject_sandbox("subject-component-scope");
    assert_eq!(home(&sandbox, "region", "core-mock"), "docs/regions/");
}

/// Over an incomplete model `id` must refuse, since the id may be defined where the model does not show
/// it.
#[test]
fn id_answers_free_defined_and_malformed_ids_and_refuses_an_incomplete_model() {
    let (sandbox, _) = worklist_project("id-lookup");
    // The root has a design subject `first-head`, and `widget` gets an issue with the same id.
    sandbox.write(
        "widget/docs/open-issues/first-head.md",
        &worklist_issue("nothing"),
    );
    sandbox.stage();
    let taken = ["design@core-mock@first-head", "issue@widget@first-head"];
    assert_eq!(
        id(&sandbox, &["no-such-thing", "first-head", "two"]),
        [
            IdState::Free,
            IdState::Taken(taken.map(str::to_string).to_vec()),
            IdState::Invalid,
        ]
    );

    // A design home that still holds an area loses its map, which is a finding of phase 3.
    std::fs::remove_file(sandbox.path("widget/docs/design/README.md")).expect("a map removed");
    sandbox.stage();
    let why = sandbox.refusal(&["id", "no-such-thing"]);
    assert!(why.contains("the model is incomplete: phase 3"), "{why}");
}

/// Only the root has goals, so a goal is cited without an anchor. `show` and `id` use that form,
/// and `show` refuses the forms with an anchor.
#[test]
fn show_and_id_answer_a_goal_in_the_form_with_no_anchor() {
    let sandbox = core_with_a_part(
        "goal-forms-show",
        &[
            (
                "docs/goals.md",
                "# Goals — core-mock\n\n### A goal of the root `##core-goal`\n\nIt.\n",
            ),
            (
                "part/docs/design/README.md",
                "# part — design\n\nIt serves `goal@core-goal`, in `register@goal`.\n",
            ),
        ],
    );
    let out = sandbox.show("goal@core-goal");
    assert!(out.contains("part/docs/design/README.md:3"), "{out}");
    let out = sandbox.show("register@goal");
    assert!(out.contains("docs/goals.md"), "{out}");
    for refused in [
        "goal@core-mock@core-goal",
        "register@core-mock@goal",
        "register@*@goal",
    ] {
        let why = sandbox.refusal(&["show", refused]);
        assert!(why.contains("is malformed"), "{refused}: {why}");
    }
    let taken = IdState::Taken(vec!["goal@core-goal".to_string()]);
    assert_eq!(id(&sandbox, &["core-goal"]), [taken]);
}
