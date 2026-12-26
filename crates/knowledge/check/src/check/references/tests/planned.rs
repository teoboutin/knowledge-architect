use super::*;

// The `planned` kind, per `design@model@planned-path-form`.

/// A working document's README.md, where a planned path is legal.
const IN_WORK: &str = "docs/work/a-plan/README.md";

#[test]
fn a_planned_path_whose_target_is_absent_is_silent() {
    let m = manifest();
    let (found, counts) = checked_in(
        &m,
        IN_WORK,
        "It writes `planned@a-part@notes/new.md` and `planned@a-part@notes/fresh/`.\n",
        &tree(),
    );
    assert_eq!(counts.references, 2);
    assert_eq!(found, Vec::<String>::new(), "{found:#?}");
}

#[test]
fn a_planned_path_whose_target_exists_names_the_path_form_and_nothing_else() {
    // Unrelated work may have created the file. The finding asks for the other form and must not
    // judge whether the plan still holds, so its repair is compared whole.
    let m = manifest();
    let (found, _) = checked_in(
        &m,
        IN_WORK,
        "It writes `planned@a-part@notes/real/a.md`.\n",
        &tree(),
    );
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(
        found[0].contains("now exists, at `parts/a-part/notes/real/a.md`"),
        "{found:#?}"
    );
    let action = found[0].split_once("\n    → ").map(|(_, a)| a);
    assert_eq!(
        action,
        Some(
            "write `path@a-part@notes/real/a.md`; the planned form names a path that does \
                 not exist yet"
        )
    );
}

/// The target does not exist, so offering the `path` form would lead to the next finding.
#[test]
fn a_planned_path_outside_docs_work_is_refused() {
    let m = manifest();
    let (found, _) = checked(&m, "It writes `planned@a-part@notes/new.md`.\n", &tree());
    assert_eq!(found.len(), 1, "{found:#?}");
    let action = found[0].split_once("\n    → ").map_or("", |(_, a)| a);
    assert!(
        action.contains("cite the one whose work creates it"),
        "{action}"
    );
}

#[test]
fn a_planned_path_takes_a_named_anchor_under_the_rules_of_a_path() {
    let m = manifest();
    let text = "Escape `planned@elsewhere@x.md`, generic `planned@*@x.md`, unknown \
                    `planned@nowhere@x.md`, upward `planned@a-part@../x.md`, and reaching inside \
                    `planned@a-project@parts/a-part/x.md`.\n";
    let (found, _) = checked_in(&m, IN_WORK, text, &tree());
    assert_eq!(found.len(), 5, "{found:#?}");
    for (i, expected) in [
        "the anchor `elsewhere`",
        "the anchor `*`",
        "names `nowhere`, which is no anchor of this project",
        "is refused: an upward segment",
        "reaches inside the anchor `a-part`",
    ]
    .iter()
    .enumerate()
    {
        assert!(found[i].contains(expected), "{expected}: {found:#?}");
    }
    // A repair must not offer an anchor that a planned path refuses, so each is compared whole.
    let action = |f: &String| f.split_once("\n    → ").map(|(_, a)| a.to_string());
    let reserved = "anchor at the anchor that will hold the target; a planned path sits at \
                        one anchor, never `*` or `elsewhere`";
    assert_eq!(action(&found[0]).as_deref(), Some(reserved));
    assert_eq!(action(&found[1]).as_deref(), Some(reserved));
    assert_eq!(
        action(&found[2]).as_deref(),
        Some("anchor at the one of a-project, a-part that will hold the target")
    );
}

#[test]
fn a_planned_path_into_a_component_is_told_its_form_at_that_component() {
    let m = manifest();
    for rest in ["x.md", "new/"] {
        let text = format!("Reaching inside `planned@a-project@parts/a-part/{rest}`.\n");
        let (found, _) = checked_in(&m, IN_WORK, &text, &tree());
        let form = format!("write `planned@a-part@{rest}`");
        assert!(found[0].contains(&form), "{found:#?}");
    }
}

#[test]
fn an_existing_planned_target_s_repair_carries_the_target_s_kind() {
    // The repair must not lead to a finding about the slash, so its slash follows what is on disk.
    let m = manifest();
    let text = "Directory `planned@a-part@notes/real`, file `planned@a-part@notes/real/a.md/`.\n";
    let (found, _) = checked_in(&m, IN_WORK, text, &tree());
    assert_eq!(found.len(), 2, "{found:#?}");
    assert!(
        found[0].contains("write `path@a-part@notes/real/`;"),
        "{found:#?}"
    );
    assert!(
        found[1].contains("write `path@a-part@notes/real/a.md`;"),
        "{found:#?}"
    );
}

#[test]
fn a_planned_id_may_hold_an_at_sign_and_the_kind_is_listed() {
    let m = manifest();
    let (found, counts) = checked_in(
        &m,
        IN_WORK,
        "It writes `planned@a-part@notes/a@b.md`.\n",
        &tree(),
    );
    assert_eq!(counts.references, 1);
    assert_eq!(found, Vec::<String>::new(), "{found:#?}");
    assert!(Anchors::of(&m, &[] as &[std::path::PathBuf])
        .kinds_listed()
        .contains("path, planned"));
}

#[test]
fn a_planned_path_s_unknown_anchor_repair_lists_no_working_document() {
    let m = manifest();
    let plan = PathBuf::from(IN_WORK);
    let anchors = Anchors::of(&m, [&plan]);
    assert!(anchors
        .by_name("a-plan")
        .is_some_and(|a| a.is_working_document));
    let (found, _) = checked_ignoring_under(
        vec![(IN_WORK, "It writes `planned@nowhere@x.md`.\n")],
        &tree(),
        &[],
        &anchors,
    );
    assert_eq!(found.len(), 1, "{found:#?}");
    // A working document is an anchor too, and no planned path can use it.
    let action = found[0].split_once("\n    → ").map_or("", |(_, a)| a);
    assert!(
        action.contains("the one of a-project, a-part that will hold the target"),
        "{action}"
    );
    assert!(!action.contains("a-plan"), "{action}");
}

// A working document takes no `path`, so the repair must not offer one. Someone who writes the name
// of another project in place of the anchor meets this finding, so it also names the form for that,
// per `design@model@escape-anchor-elsewhere`.
#[test]
fn a_path_s_unknown_anchor_repair_lists_no_working_document() {
    let m = manifest();
    let plan = PathBuf::from(IN_WORK);
    let anchors = Anchors::of(&m, [&plan]);
    let (found, _) = checked_ignoring_under(
        vec![("notes/prose.md", "See `path@nowhere@x.md`.\n")],
        &tree(),
        &[],
        &anchors,
    );
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(
        found[0].contains("names `nowhere`, which is no anchor of this project"),
        "{found:#?}"
    );
    let action = found[0].split_once("\n    → ").map_or("", |(_, a)| a);
    assert!(
        action.starts_with("anchor at one of a-project, a-part, at `elsewhere`"),
        "{action}"
    );
    assert!(!action.contains("a-plan"), "{action}");
    assert!(
        action.contains("as `path@elsewhere@<project>/<path>`"),
        "{action}"
    );
}

#[test]
fn a_planned_path_into_an_existing_file_is_refused() {
    let m = manifest();
    let text = "Line `planned@a-part@notes/real/a.md:12`, fragment \
                    `planned@a-part@notes/real/a.md#a-head`.\n";
    let (found, _) = checked_in(&m, IN_WORK, text, &tree());
    assert_eq!(found.len(), 2, "{found:#?}");
    for f in &found {
        assert!(
            f.contains("points into `notes/real/a.md`, which exists"),
            "{f}"
        );
    }
}

#[test]
fn an_existing_path_in_a_working_document_is_not_offered_the_planned_form() {
    let m = manifest();
    let (found, _) = checked_in(&m, IN_WORK, "It edits `notes/real/a.md:3`.\n", &tree());
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(!found[0].contains("planned@"), "{found:#?}");
}

/// If the `..` or the leading `/` were not followed, both files would read as absent and be offered
/// the planned form.
#[test]
fn a_path_reaching_an_existing_file_through_a_climb_or_from_the_root_is_not_planned() {
    let m = manifest();
    for span in [
        "../../../parts/a-part/notes/real/a.md",
        "/parts/a-part/notes/real/a.md",
    ] {
        let text = format!("It edits `{span}`.\n");
        let (found, _) = checked_in(&m, IN_WORK, &text, &tree());
        assert_eq!(found.len(), 1, "{found:#?}");
        assert!(!found[0].contains("planned@"), "{span}: {found:#?}");
    }
}

#[test]
fn an_unanchored_path_in_a_working_document_is_offered_the_planned_form() {
    let m = manifest();
    let (found, _) = checked_in(&m, IN_WORK, "It writes `notes/real/b.md`.\n", &tree());
    assert_eq!(found.len(), 1, "{found:#?}");
    let action = found[0].split_once("\n    → ").map(|(_, a)| a);
    assert_eq!(
        action,
        Some(
            "write `path@<anchor>@<path>`, a path of this project its ignore rules cover \
                 included, a directory with its trailing slash, which resolves whether or not it \
                 exists, `register@<anchor>@<register>` for a \
                 register's home, `path@elsewhere@<path>` for any other path this tree does not \
                 hold, with the \
                 project's name as its first segment for a file of another project, as \
                 `path@elsewhere@<project>/<path>`, or `path@*@<path>` for every component's \
                 own copy, or \
                 `planned@<anchor>@<path>` for a path the work will create"
        )
    );
}

#[test]
fn an_ignored_planned_target_is_exempt_through_the_collector() {
    // Answers exactly what `ignore_queries` collects. If that left the kind out, the ignored target
    // would be reported as existing.
    let m = manifest();
    let text = "It writes `planned@a-part@notes/real/a.md`.\n";
    let anchors = Anchors::of(&m, &[] as &[std::path::PathBuf]);
    let model = Model::from_documents(vec![(PathBuf::from(IN_WORK), text.to_string())]);
    let queries = crate::model::resolve::ignore_queries(&model, &anchors);
    let borrowed: Vec<&str> = queries.iter().map(String::as_str).collect();
    let (found, _) = checked_ignoring_under(vec![(IN_WORK, text)], &tree(), &borrowed, &anchors);
    assert_eq!(found, Vec::<String>::new(), "{found:#?}");
}

#[test]
fn a_path_shape_whose_first_segment_names_nothing_here_is_silent() {
    // A media type, a unit, a Git ref, a glob. Their first segment names nothing in this tree, so
    // nobody meant a path of this project.
    let m = manifest();
    let text = "See `application/json`, `km/h`, `origin/main`, `a/b`, `**/*.rs` and \
                    `/usr/bin/env`.\n";
    let (found, _) = checked(&m, text, &tree());
    assert_eq!(found, Vec::<String>::new(), "{found:#?}");
}

#[test]
fn a_path_shape_is_read_from_the_root_from_every_anchor_and_beside_its_file() {
    // One span for each place a path may be read from: the root, a component, the document's own
    // directory and, through a `..`, above it. A line number is no part of the path.
    let m = manifest();
    let mut present = tree();
    for p in ["src", "src/main.rs", "notes", "notes/sub", "notes/sub/x.md"] {
        present.push(p.to_string());
    }
    for span in [
        "src/main.rs",
        "notes/real/a.md",
        "sub/x.md",
        "../parts/a-part",
        "./sub/x.md",
        "src/main.rs:12",
        "/src/main.rs",
    ] {
        let (found, _) = checked(&m, &format!("See `{span}`.\n"), &present);
        assert_eq!(found.len(), 1, "{span}: {found:#?}");
        assert!(found[0].contains("names no anchor"), "{span}: {found:#?}");
    }
    // A `..` above the root leads nowhere, and a leading `/` starts at the root alone.
    for span in ["../../../src/main.rs", "/sub/x.md"] {
        let (found, _) = checked(&m, &format!("See `{span}`.\n"), &present);
        assert_eq!(found, Vec::<String>::new(), "{span}: {found:#?}");
    }
}

/// A working document takes no `path`, so a finding about its files would suggest a form that is
/// refused.
#[test]
fn a_plan_directory_is_no_place_a_first_segment_is_read_from() {
    let m = manifest();
    let mut present = tree();
    for p in [
        "docs",
        "docs/work",
        "docs/work/a-plan",
        "docs/work/a-plan/README.md",
        "docs/work/a-plan/material",
        "docs/work/a-plan/material/discussion-1.txt",
        "docs/work/a-plan/steps",
        "docs/work/a-plan/steps/ordering.md",
        "docs/work/a-plan/steps/runs",
        "docs/work/a-plan/steps/runs/1.txt",
        "docs/work/b-plan",
        "docs/work/b-plan/README.md",
    ] {
        present.push(p.to_string());
    }
    let paths: Vec<PathBuf> = present.iter().map(PathBuf::from).collect();
    let anchors = Anchors::of(&m, &paths);
    let text = "It commits `material/discussion-1.txt`, `runs/1.txt` and `steps/ordering.md`.\n";
    for at in [
        "notes/prose.md",
        "docs/work/a-plan/README.md",
        "docs/work/a-plan/steps/ordering.md",
        "docs/work/b-plan/README.md",
    ] {
        let (found, _) = checked_under(vec![(at, text)], &present, &anchors);
        assert_eq!(found, Vec::<String>::new(), "{at}: {found:#?}");
    }
    // A component's directory still counts.
    let (found, _) = checked_under(
        vec![(IN_WORK, "See `notes/real/a.md`.\n")],
        &present,
        &anchors,
    );
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(found[0].contains("names no anchor"), "{found:#?}");
}

#[test]
fn an_ignored_first_segment_is_silent_and_asks_git_nothing() {
    // A path into an ignored directory stays silent. Asking Git about every span at every place
    // would be costly.
    let m = manifest();
    let anchors = Anchors::of(&m, &[] as &[std::path::PathBuf]);
    let text = "It writes `build/out.bin`.\n";
    let model = Model::from_documents(vec![(PathBuf::from("notes/prose.md"), text.into())]);
    assert_eq!(
        crate::model::resolve::ignore_queries(&model, &anchors),
        Vec::<String>::new()
    );
    let (found, _) = checked_ignoring_under(
        vec![("notes/prose.md", text)],
        &tree(),
        &["build/", "build"],
        &anchors,
    );
    assert_eq!(found, Vec::<String>::new(), "{found:#?}");
}

/// Git fails the whole batch over one path outside the repository. The resolver reports the shape
/// of these without asking.
#[test]
fn a_refused_path_shape_asks_the_ignore_rules_nothing() {
    let m = manifest();
    let anchors = Anchors::of(&m, &[] as &[std::path::PathBuf]);
    let text = "See `path@a-project@/etc/passwd`, `path@*@../x.md`, `path@a-project@a/./b.md` \
                    and `path@a-project@kept.md`.\n";
    let model = Model::from_documents(vec![(PathBuf::from("notes/prose.md"), text.into())]);
    assert_eq!(
        crate::model::resolve::ignore_queries(&model, &anchors),
        ["kept.md", "kept.md/"].map(String::from)
    );
}

#[test]
fn a_plan_anchor_is_no_place_a_path_is_read_from() {
    // Whether this span is a finding must not depend on some working document being open.
    let m = manifest();
    let mut present = tree();
    for p in [
        "docs",
        "docs/work",
        "docs/work/a-plan/README.md",
        "docs/work/README.md",
    ] {
        present.push(p.to_string());
    }
    let set: HashSet<PathBuf> = present.iter().map(PathBuf::from).collect();
    let anchors = Anchors::of(&m, &set);
    assert!(
        anchors
            .all()
            .iter()
            .any(|a| a.path == Path::new("docs/work/a-plan")),
        "the plan is an anchor: {}",
        anchors.listed()
    );
    let (found, _) = checked_under(
        vec![("README.md", "The outer repository is in `../README.md`.\n")],
        &present,
        &anchors,
    );
    assert_eq!(found, Vec::<String>::new(), "{found:#?}");
}

#[test]
fn a_located_path_is_told_to_drop_its_suffix() {
    let m = manifest();
    for span in ["notes/real/a.md:12", "notes/real/a.md#a-heading"] {
        let (found, _) = checked(&m, &format!("See `{span}`.\n"), &tree());
        assert_eq!(found.len(), 1, "{found:#?}");
        assert!(
            found[0].contains("names no anchor") && found[0].contains("drop the"),
            "{found:#?}"
        );
    }
}

#[test]
fn a_pointer_span_across_a_line_break_is_a_finding_naming_it_joined() {
    // A citation split over two lines is not read as one, so we report it for its shape and show it
    // joined.
    let m = manifest();
    let text = "The walk in `path@a-part@notes/\nreal/a.md` reads it.\n";
    let (found, counts) = checked(&m, text, &tree());
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(
        found[0].contains("`path@a-part@notes/real/a.md`")
            && found[0].contains("crosses a line break")
            && found[0].contains("one line"),
        "{found:#?}"
    );
    assert_eq!(
        counts.references, 0,
        "a wrapped span is no reference until it is fixed"
    );
}
