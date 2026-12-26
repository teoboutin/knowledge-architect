//! The lookups refuse a record that nobody could read in full, wherever the damage is. If they can read
//! it and a citation names nothing, they answer with a warning. See
//! `principle@validate-before-exploration`.
mod support;

use support::{core_with_a_part, Sandbox};

const PART_MAP: &str = "part/docs/design/README.md";
const CHOICE: &str = "# Choice\n\n## A choice `subject:part-choice`\n\n### Why\n\nIt.\n";
const ISSUE: &str =
    "---\nkind: task\n---\n# An issue\n\nIt cites `design@core-mock@one-decision`.\n";

/// Two components with a subject each, and one that is cited from two files.
fn sound(tag: &str) -> Sandbox {
    core_with_a_part(
        tag,
        &[
            (PART_MAP, "# Part\n\n- `design-area@part@choice`\n"),
            ("part/docs/design/choice.md", CHOICE),
            ("docs/open-issues/an-issue.md", ISSUE),
            (
                "notes.md",
                "# Notes\n\nSee `design@core-mock@one-decision`.\n",
            ),
        ],
    )
}

/// Every command that answers from the record, most of them about something the damage below does
/// not touch.
const LOOKUPS: [&[&str]; 16] = [
    &["show", "design@core-mock@one-decision"],
    &["show", "path@core-mock@README.md"],
    &["show", "path@core-mock@notes.md"],
    &["show", "path@*@README.md"],
    &["show", "register@core-mock@design"],
    &["show", "register@*@issue"],
    &["show", "principles"],
    &["show", "register@core-mock@design", "--tag", "warning"],
    &["list", "issue"],
    &["list", "issue", "--kind", "task"],
    &["list"],
    &["search", "choice"],
    &["search", "--phrase", "a choice"],
    &["id", "a-free-name"],
    &["partition", "design", "--anchor", "core-mock"],
    &["partition", "goal"],
];

/// A file and what replaces it, or `None` to remove it.
type Damage<'a> = (&'a str, Option<&'a [u8]>);

/// An answer over such a record can look complete. A list of citations lacks the file that could not
/// be read, and somebody then removes a subject that is still in use.
#[test]
fn every_lookup_refuses_a_record_that_could_not_be_read_whole() {
    let unreadable = b"See `design@core-mock@one-decision`. \xff\n";
    let rule = "# Choice\n\n## A choice `subject:part-choice`\n\n### A rule `principle:a-rule`\n";
    let damages: [(&str, &[Damage]); 7] = [
        (
            "an unreadable file that cites",
            &[("notes.md", Some(unreadable))],
        ),
        (
            "an unreadable issue",
            &[("docs/open-issues/an-issue.md", Some(unreadable))],
        ),
        (
            "an issue whose name is no identifier",
            &[("docs/open-issues/nameless.md", Some(ISSUE.as_bytes()))],
        ),
        (
            "a goal without a slug",
            &[("docs/goals.md", Some(b"# Goals\n\n### A goal\n"))],
        ),
        (
            "a principle declared in two components",
            &[
                ("part/docs/design/choice.md", Some(rule.as_bytes())),
                (
                    "docs/design/choices.md",
                    Some(
                        b"# Choices\n\n## One decision `subject:one-decision`\n\n\
                          ### Again `principle:a-rule`\n",
                    ),
                ),
            ],
        ),
        ("a design home without its map", &[(PART_MAP, None)]),
        (
            "a component without a design home",
            &[(PART_MAP, None), ("part/docs/design/choice.md", None)],
        ),
    ];
    for (nth, (damage, files)) in damages.into_iter().enumerate() {
        let sandbox = sound("broken-record");
        for (file, content) in files {
            match content {
                Some(bytes) => std::fs::write(sandbox.path(file), bytes).expect("a damaged file"),
                None => std::fs::remove_file(sandbox.path(file)).expect("a file of the record"),
            }
        }
        sandbox.stage();
        // The commands share one refusal, so for most damages one of them is enough. Each meets the
        // first, a file that nobody could read, and the fifth, two definitions of one name, since
        // these come from different phases. All pairs took up to 41 seconds on Windows, and each
        // still starts git.
        let lookups = if nth == 0 || nth == 4 {
            &LOOKUPS[..]
        } else {
            &LOOKUPS[nth..=nth]
        };
        for lookup in lookups {
            let why = sandbox.refusal(lookup);
            assert!(
                why.contains("`klarch check` reports them"),
                "{damage}, {lookup:?}: {why}"
            );
        }
    }
}

/// Somebody changes a slug and wants to see what to revisit. The lookups have to go on answering, for
/// the entries that hold the old name. Each says that a list can lack a place, or a forgotten
/// citation would go unseen.
#[test]
fn every_lookup_warns_of_a_citation_that_names_nothing() {
    let sandbox = sound("stale-citation");
    let read = |file: &str| std::fs::read_to_string(sandbox.path(file)).expect("a file");
    let notes = read("notes.md").replace("one-decision", "old-name");
    std::fs::write(sandbox.path("notes.md"), notes).expect("a note");
    // A comment in the code is often the only lead from it to its design.
    std::fs::create_dir_all(sandbox.path("src")).expect("a directory");
    let code = "//! See `design@core-mock@old-name`.\n";
    std::fs::write(sandbox.path("src/stale.rs"), code).expect("a source file");
    sandbox.stage();
    for lookup in LOOKUPS {
        let expected = i32::from(lookup.contains(&"--tag"));
        let (out, err, code) = sandbox.run(lookup);
        assert_eq!(code, expected, "{lookup:?}: {out}{err}");
        assert_ne!(out, "", "{lookup:?}");
        assert!(
            err.starts_with("warning: 2 citations in the record name nothing")
                && err.ends_with(
                    "\n  notes.md:3  `design@core-mock@old-name`\n  \
                     src/stale.rs:1  `design@core-mock@old-name`\n"
                ),
            "{lookup:?}: {err}"
        );
    }
}

/// The reader is sent to `check` for the repair, so `check` has to report whatever a lookup counts. The
/// lists of references lack each of these places.
#[test]
fn a_lookup_counts_what_the_check_reports() {
    let sandbox = sound("each-broken-citation");
    let manifest = sandbox.manifest();
    let count = |text: &str| {
        let notes = format!("# Notes\n\n{text}\n");
        std::fs::write(sandbox.path("notes.md"), notes).expect("a note");
        sandbox.stage();
        let map = knowledge_architect_query::components(&manifest, &[]);
        let broken = map.unwrap_or_else(|why| panic!("{text}: {why}")).broken;
        assert!(broken.iter().all(|b| b.site.line == 3), "{broken:?}");
        broken.len()
    };
    for text in [
        "See `path@core-mock@src/gone.rs`.",
        // The file exists, but its list of references leaves out a path with a line.
        "See `path@core-mock@README.md:1`.",
        // It reaches the right file, but `show register@goal` does not list it.
        "See `path@core-mock@docs/goals.md`.",
        "See `desing@core-mock@one-decision`.",
        "See `design@one-decision`.",
        "See `core-mock@design@one-decision`.",
        "See `design@core-mock@\none-decision`.",
        "See `planned@core-mock@src/later.rs`.",
    ] {
        assert_eq!(count(text), 1, "{text}");
        let (out, err, code) = sandbox.run(&["check"]);
        assert_eq!(code, 1, "{text}: {out}{err}");
        assert!(out.contains("\nnotes.md:3  "), "{text}: {out}");
    }
    assert_eq!(count("See `design@core-mock@one-decision` and `a@b`."), 0);
}

/// The author of a plan creates the files it announced. No answer lacks anything then, since a lookup
/// of the file lists the plan.
#[test]
fn a_planned_path_that_now_exists_brings_no_warning() {
    let sandbox = sound("planned-path-exists");
    let plan = "docs/work/reader-work/README.md";
    std::fs::create_dir_all(sandbox.path("docs/work/reader-work")).expect("a directory");
    let text = "# Reader\n\nIt creates `planned@core-mock@notes.md`.\n";
    std::fs::write(sandbox.path(plan), text).expect("a plan");
    sandbox.stage();
    let (out, _, code) = sandbox.run(&["check"]);
    assert_eq!(code, 1, "{out}");
    let (out, err, code) = sandbox.run(&["show", "path@core-mock@notes.md"]);
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    assert!(out.contains(&format!("{plan}:3")), "{out}");
}

/// Somebody who deletes a file and has not staged that yet will often meet the refusal. It has to
/// name the repair, since "the model is incomplete" suggests something worse.
#[test]
fn the_refusal_names_the_repair_of_a_deletion_that_is_not_staged() {
    let sandbox = sound("unstaged-deletion");
    std::fs::remove_file(sandbox.path("notes.md")).expect("a file of the record");
    let why = sandbox.refusal(&["show", "design@core-mock@one-decision"]);
    assert!(
        why.contains("notes.md") && why.contains("stage the deletion"),
        "{why}"
    );
    sandbox.stage();
    sandbox.show("design@core-mock@one-decision");
}

/// A record can be read although the check has findings, here generated files that are missing or
/// out of date. A component without issues needs no directory for them, and `list` says where
/// the first one goes.
#[test]
fn a_record_that_can_be_read_answers_despite_other_findings() {
    let sandbox = sound("readable-record");
    std::fs::remove_file(sandbox.path("part/docs/open-issues/README.md")).expect("the only file");
    std::fs::write(sandbox.path("AGENTS.md"), "Out of date.\n").expect("a generated file");
    sandbox.stage();
    let (out, err, code) = sandbox.run(&["check"]);
    assert_eq!(code, 1, "{out}{err}");
    for lookup in LOOKUPS {
        // The search by tag finds nothing, and exits 1.
        let expected = i32::from(lookup.contains(&"--tag"));
        let (out, err, code) = sandbox.run(lookup);
        assert_eq!(code, expected, "{lookup:?}: {out}{err}");
    }
    let (out, _, _) = sandbox.run(&["list", "issue", "--in", "part"]);
    assert_eq!(out, "in part/docs/open-issues/\n(no entry)\n");
    let out = sandbox.show("design@core-mock@one-decision");
    assert!(
        out.contains("docs/open-issues/an-issue.md:6") && out.contains("notes.md:3"),
        "{out}"
    );
}
