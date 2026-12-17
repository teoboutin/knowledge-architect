use super::*;

// --- the planned kind, per `design@model@planned-path-form` ----------------------------

/// A spec's README.md in the plans directory, where a planned path is legal.
const IN_PLANS: &str = "docs/plans/specs/a-spec/README.md";

#[test]
fn a_planned_path_whose_target_is_absent_is_silent() {
    let m = manifest();
    let (found, counts) = checked_in(
        &m,
        IN_PLANS,
        "It writes `planned@a-part@notes/new.md` and `planned@a-part@notes/fresh/`.\n",
        &tree(),
    );
    assert_eq!(counts.references, 2);
    assert_eq!(found, Vec::<String>::new(), "{found:#?}");
}

#[test]
fn a_planned_path_whose_target_exists_names_the_path_form_and_nothing_else() {
    // The premortem's cause: a file created by unrelated work. The repair asks for the
    // conversion alone; whether the plan still holds is the creating session's to say. That
    // the repair names nothing else is a claim that it holds nothing of a kind, the "nothing
    // else" of `design@model@planned-path-form`, so it is compared whole, as
    // `design@knowledge-architect@cause-text-by-fragment-unless-absence` says of such a claim.
    let m = manifest();
    let (found, _) = checked_in(
        &m,
        IN_PLANS,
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

/// The claim: a planned path outside the plans directory, whose target does not exist, is
/// refused, and its repair asks for the plan that creates the target, not the path form
/// that a target which exists is given. The repair is told by a fragment only it holds, per
/// `design@knowledge-architect@cause-text-by-fragment-unless-absence`. Mutation checked: in `planned` of
/// `path@model@src/resolver.rs`, `_ => Cause::PlannedOutsidePlans { form: None },` made
/// `_ => Cause::PlannedOutsidePlans { form: Some(path.to_string()) },`.
#[test]
fn a_planned_path_outside_the_plans_directory_is_refused() {
    let m = manifest();
    let (found, _) = checked(&m, "It writes `planned@a-part@notes/new.md`.\n", &tree());
    assert_eq!(found.len(), 1, "{found:#?}");
    let action = found[0].split_once("\n    → ").map_or("", |(_, a)| a);
    assert!(action.contains("name the plan that creates it"), "{action}");
}

#[test]
fn a_planned_path_takes_a_named_anchor_under_the_rules_of_a_path() {
    let m = manifest();
    let text = "Escape `planned@elsewhere@x.md`, generic `planned@*@x.md`, unknown \
                    `planned@nowhere@x.md`, upward `planned@a-part@../x.md`, and reaching inside \
                    `planned@a-project@parts/a-part/x.md`.\n";
    let (found, _) = checked_in(&m, IN_PLANS, text, &tree());
    assert_eq!(found.len(), 5, "{found:#?}");
    for (i, expected) in [
        "the anchor `elsewhere`",
        "the anchor `*`",
        // The unknown anchor, told by the text its variant renders from its bricks.
        "names `nowhere`, which is no anchor of this project",
        "is refused: an upward segment",
        "reaches inside the anchor `a-part`",
    ]
    .iter()
    .enumerate()
    {
        assert!(found[i].contains(expected), "{expected}: {found:#?}");
    }
    // The repairs of the three anchor findings name only what a planned path accepts: that
    // they offer no anchor a planned path refuses, `*` and `elsewhere` per
    // `design@model@planned-path-form`, is a claim that a text holds nothing of a kind, so
    // each is compared whole, as `design@knowledge-architect@cause-text-by-fragment-unless-absence` says of such a claim.
    let action = |f: &String| f.split_once("\n    → ").map(|(_, a)| a.to_string());
    let reserved = "anchor at the anchor that will hold the target; a planned path sits at \
                        one anchor, never `*` or `elsewhere`";
    assert_eq!(action(&found[0]).as_deref(), Some(reserved));
    assert_eq!(action(&found[1]).as_deref(), Some(reserved));
    assert_eq!(
        action(&found[2]).as_deref(),
        Some("anchor at the one of a-project, a-part, plans that will hold the target")
    );
}

#[test]
fn an_existing_planned_target_s_repair_carries_the_target_s_kind() {
    // Applying the repair must raise no slash finding: a directory gets the slash whatever
    // the planned reference claimed, and a file loses it.
    let m = manifest();
    let text = "Directory `planned@a-part@notes/real`, file `planned@a-part@notes/real/a.md/`.\n";
    let (found, _) = checked_in(&m, IN_PLANS, text, &tree());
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
        IN_PLANS,
        "It writes `planned@a-part@notes/a@b.md`.\n",
        &tree(),
    );
    assert_eq!(counts.references, 1);
    assert_eq!(found, Vec::<String>::new(), "{found:#?}");
    // Under the default harness the four harness kinds follow `planned`.
    assert!(Anchors::of(&m, &[] as &[std::path::PathBuf])
        .kinds_listed()
        .contains("path, planned"));
}

#[test]
fn a_planned_path_s_unknown_anchor_repair_lists_no_plan_anchor() {
    let m = manifest();
    let spec = PathBuf::from(IN_PLANS);
    let anchors = Anchors::of(&m, [&spec]);
    assert!(anchors.by_name("a-spec").is_some_and(|a| a.is_plan()));
    let (found, _) = checked_ignoring_under(
        vec![(IN_PLANS, "It writes `planned@nowhere@x.md`.\n")],
        &tree(),
        &[],
        &anchors,
    );
    assert_eq!(found.len(), 1, "{found:#?}");
    // The listed set is a value of the text, read between its two fragments, and the plan
    // anchor `a-spec` is a value it must not carry, per `design@knowledge-architect@cause-text-by-fragment-unless-absence`.
    // Mutation checked: in `anchored_target` of `path@model@src/resolver.rs`,
    // `.filter(|a| !a.is_plan())` made `.filter(|_| true)`.
    let action = found[0].split_once("\n    → ").map_or("", |(_, a)| a);
    assert!(
        action.contains("the one of a-project, a-part, plans that will hold the target"),
        "{action}"
    );
    assert!(!action.contains("a-spec"), "{action}");
}

// The claim: the repair of a path at an unknown anchor lists the declared anchors and no plan
// anchor, and names the form of a file of another project, per
// `design@model@foreign-file-names-its-project`: a writer who puts that project's name in the
// anchor slot meets this finding. The listed set is a value of the text, read between its two
// fragments, the plan anchor `a-spec` a value it must not carry, and the foreign form a
// fragment, per `design@knowledge-architect@cause-text-by-fragment-unless-absence`. Mutations checked: in `anchored_target` of
// `path@model@src/resolver.rs`, `.filter(|a| !a.is_plan())` made `.filter(|_| true)`; and in
// `Cause::texts`, the sentence on a file of another project dropped from the
// `PathUnknownAnchor` repair.
#[test]
fn a_path_s_unknown_anchor_repair_lists_no_plan_anchor() {
    let m = manifest();
    let spec = PathBuf::from(IN_PLANS);
    let anchors = Anchors::of(&m, [&spec]);
    let (found, _) = checked_ignoring_under(
        vec![("notes/prose.md", "See `path@nowhere@x.md`.\n")],
        &tree(),
        &[],
        &anchors,
    );
    assert_eq!(found.len(), 1, "{found:#?}");
    // The unknown anchor, told by the text its variant renders from its bricks.
    assert!(
        found[0].contains("names `nowhere`, which is no anchor of this project"),
        "{found:#?}"
    );
    let action = found[0].split_once("\n    → ").map_or("", |(_, a)| a);
    assert!(
        action.starts_with("anchor at one of a-project, a-part, plans, at `elsewhere`"),
        "{action}"
    );
    assert!(!action.contains("a-spec"), "{action}");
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
    let (found, _) = checked_in(&m, IN_PLANS, text, &tree());
    assert_eq!(found.len(), 2, "{found:#?}");
    for f in &found {
        assert!(
            f.contains("points into `notes/real/a.md`, which exists"),
            "{f}"
        );
    }
}

#[test]
fn an_existing_path_in_a_plan_document_is_not_offered_the_planned_form() {
    let m = manifest();
    let (found, _) = checked_in(&m, IN_PLANS, "It edits `notes/real/a.md:3`.\n", &tree());
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(!found[0].contains("planned@"), "{found:#?}");
}

/// The claim: an unanchored path that reaches an existing file through a `..` or from a
/// leading `/` is not offered the planned form, its target followed as `names_this_tree`
/// follows it. Mutation checked: `.filter_map(|base| followed(base, file))` in the unanchored
/// arm of `judge_part` replaced by `.map(|base| base.join(file))`, the join that read both
/// spellings as absent, caught.
#[test]
fn a_path_reaching_an_existing_file_through_a_climb_or_from_the_root_is_not_planned() {
    let m = manifest();
    for span in [
        "../../../../parts/a-part/notes/real/a.md",
        "/parts/a-part/notes/real/a.md",
    ] {
        let text = format!("It edits `{span}`.\n");
        let (found, _) = checked_in(&m, IN_PLANS, &text, &tree());
        assert_eq!(found.len(), 1, "{found:#?}");
        assert!(!found[0].contains("planned@"), "{span}: {found:#?}");
    }
}

#[test]
fn an_unanchored_path_in_a_plan_document_is_offered_the_planned_form() {
    let m = manifest();
    let (found, _) = checked_in(&m, IN_PLANS, "It writes `notes/real/b.md`.\n", &tree());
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
                 `planned@<anchor>@<path>` for a path the plan's work will create"
        )
    );
}

#[test]
fn an_ignored_planned_target_is_exempt_through_the_collector() {
    // The batch is exactly what the collector gathered: drop the planned kind from it and
    // the ignored target that exists reads as "now exists".
    let m = manifest();
    let text = "It writes `planned@a-part@notes/real/a.md`.\n";
    let anchors = Anchors::of(&m, &[] as &[std::path::PathBuf]);
    let model = Model::from_documents(vec![(PathBuf::from(IN_PLANS), text.to_string())]);
    let queries = crate::model::resolve::ignore_queries(&model, &anchors);
    let borrowed: Vec<&str> = queries.iter().map(String::as_str).collect();
    let (found, _) = checked_ignoring_under(vec![(IN_PLANS, text)], &tree(), &borrowed, &anchors);
    assert_eq!(found, Vec::<String>::new(), "{found:#?}");
}

#[test]
fn a_path_shape_whose_first_segment_names_nothing_here_is_silent() {
    // A media type, a unit, a git ref, a notation: none names a file or a directory of
    // this tree from any place it could be read from, so none is a pointer here.
    let m = manifest();
    let text = "See `application/json`, `km/h`, `origin/main`, `a/b`, `**/*.rs` and \
                    `/usr/bin/env`.\n";
    let (found, _) = checked(&m, text, &tree());
    assert_eq!(found, Vec::<String>::new(), "{found:#?}");
}

#[test]
fn a_path_shape_is_read_from_the_root_from_every_anchor_and_beside_its_file() {
    // One span per place a first segment may sit: the root, a component's directory, the
    // document's own directory, and above it through an upward segment. A suffix is no
    // part of the path.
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
    // An upward segment past the root names nothing, from the deepest place either, and
    // an absolute path is read from the root alone.
    for span in ["../../../src/main.rs", "/sub/x.md"] {
        let (found, _) = checked(&m, &format!("See `{span}`.\n"), &present);
        assert_eq!(found, Vec::<String>::new(), "{span}: {found:#?}");
    }
}

/// The claim: a plan document's directory, and every directory under it, is no place a first
/// segment is read from, from a document outside the plan or inside it, where a component's
/// directory still is one. Mutation checked: the plan filter dropped from `names_this_tree`.
#[test]
fn a_plan_directory_is_no_place_a_first_segment_is_read_from() {
    let m = manifest();
    let mut present = tree();
    for p in [
        "docs",
        "docs/plans",
        "docs/plans/milestones",
        "docs/plans/milestones/a-milestone",
        "docs/plans/milestones/a-milestone/README.md",
        "docs/plans/milestones/a-milestone/search",
        "docs/plans/milestones/a-milestone/search/discussion-1.txt",
        "docs/plans/milestones/a-milestone/a-slice",
        "docs/plans/milestones/a-milestone/a-slice/README.md",
        "docs/plans/specs",
        "docs/plans/specs/a-spec",
        "docs/plans/specs/a-spec/README.md",
        "docs/plans/specs/a-spec/transcripts",
        "docs/plans/specs/a-spec/transcripts/1.txt",
    ] {
        present.push(p.to_string());
    }
    let paths: Vec<PathBuf> = present.iter().map(PathBuf::from).collect();
    let anchors = Anchors::of(&m, &paths);
    let text =
        "It commits `search/discussion-1.txt`, `transcripts/1.txt` and `a-slice/README.md`.\n";
    for at in [
        "notes/prose.md",
        "docs/plans/milestones/a-milestone/README.md",
        "docs/plans/milestones/a-milestone/a-slice/README.md",
        "docs/plans/specs/a-spec/README.md",
    ] {
        let (found, _) = checked_under(vec![(at, text)], &present, &anchors);
        assert_eq!(found, Vec::<String>::new(), "{at}: {found:#?}");
    }
    // A component's directory stays a place, from a plan document as from any other.
    let (found, _) = checked_under(
        vec![(IN_PLANS, "See `notes/real/a.md`.\n")],
        &present,
        &anchors,
    );
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(found[0].contains("names no anchor"), "{found:#?}");
}

#[test]
fn an_ignored_first_segment_is_silent_and_asks_git_nothing() {
    // An ignored directory is in no listing. Asking the ignore rules would cost a spelling
    // per span and place, and fails outright on a spelling through a symlink, so the lint
    // answers from the listing alone.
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

/// The claim: a path reference whose path `refused` refuses asks the ignore rules nothing, at
/// a named anchor and at `*`, while one it accepts is asked. git fails the whole batch over a
/// path outside the repository, and the resolver reports the shape without an ignore answer.
/// Mutation checked: removing the test of `refused` from the span arm of `ignore_queries`
/// puts the three refused spellings in the batch.
#[test]
fn a_refused_path_shape_asks_the_ignore_rules_nothing() {
    let m = manifest();
    let anchors = Anchors::of(&m, &[] as &[std::path::PathBuf]);
    let text = "See `path@a-project@/etc/passwd`, `path@*@../x.md`, `path@a-project@a/./b.md` \
                    and `path@a-project@kept.md`.\n";
    let model = Model::from_documents(vec![(PathBuf::from("notes/prose.md"), text.into())]);
    assert_eq!(
        crate::model::resolve::ignore_queries(&model, &anchors),
        vec!["kept.md".to_string()]
    );
}

#[test]
fn a_spec_anchor_is_no_place_a_path_is_read_from() {
    // A spec's directory is an anchor, and a document outside it reads a path from its own
    // directory: the spec's anchor changes nothing of a span written elsewhere, so a span
    // is no finding that depends on some spec being open.
    let m = manifest();
    let mut present = tree();
    for p in [
        "docs",
        "docs/plans",
        "docs/plans/specs",
        "docs/plans/specs/a-spec/README.md",
        "docs/plans/specs/README.md",
    ] {
        present.push(p.to_string());
    }
    let set: HashSet<PathBuf> = present.iter().map(PathBuf::from).collect();
    let anchors = Anchors::of(&m, &set);
    assert!(
        anchors
            .all()
            .iter()
            .any(|a| a.path == Path::new("docs/plans/specs/a-spec")),
        "the spec is an anchor: {}",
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
    // Whether it would resolve is not asked: the span is reported for its shape, and
    // the repair puts it on one line, where this check reads it.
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
