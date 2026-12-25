use super::cause::DROP_THE_SUFFIX;
use super::*;
use crate::manifest::Manifest;
use std::collections::HashSet;

fn manifest() -> Manifest {
    let text = "[project]\nchecker-version = \"fixture\"\nname = \"a-project\"\n\
                components = [\"crates/one\"]\n\n[walk]\nskip-dirs = []\nskip-files = []\n\
                exclude = []\n";
    Manifest::parse(Path::new("/nowhere"), text).expect("a declaration")
}

/// A root design holding the one subject `a-decision`.
fn decided() -> Model {
    Model::from_documents(vec![
        (
            PathBuf::from("docs/design/README.md"),
            "# Design\n\n- `design-area@a-project@general`\n".to_string(),
        ),
        (
            PathBuf::from("docs/design/general.md"),
            "# General\n\n## A decision `subject:a-decision`\n### Details\n".to_string(),
        ),
    ])
}

/// Resolves a `path` reference over a listing and the ignore answers given.
fn path_over(
    anchor: &str,
    id: &str,
    files: &[&str],
    directories: &[&str],
    ignored: &[String],
) -> Outcome {
    let m = manifest();
    let anchors = Anchors::of(&m, &[] as &[PathBuf]);
    let present: HashSet<PathBuf> = files.iter().chain(directories).map(PathBuf::from).collect();
    let directories: HashSet<PathBuf> = directories.iter().map(PathBuf::from).collect();
    let ignored: HashSet<String> = ignored.iter().cloned().collect();
    let tree = TreeInputs {
        present: &present,
        directories: &directories,
        outside: &[],
        ignored: &ignored,
        tracked_and_ignored: &[],
        refused: &[],
        links: &[],
    };
    path(Path::new("README.md"), anchor, id, &anchors, &tree)
}

#[test]
fn a_path_under_a_named_anchor_resolves_to_its_target_or_says_why_not() {
    let target = PathBuf::from("crates/one/src/a.rs");
    assert_eq!(
        path_over("one", "src/a.rs", &["crates/one/src/a.rs"], &[], &[]),
        Ok(Target::Path(target.clone()))
    );
    assert_eq!(
        path_over("one", "src/a.rs", &[], &[], &[]),
        Err(Cause::Missing {
            target: target.clone()
        })
    );
    // The verdict must not differ between a fresh clone and a built tree.
    let query = crate::git::ignore_query(&target, false);
    assert_eq!(
        path_over("one", "src/a.rs", &[], &[], &[query]),
        Ok(Target::Path(target))
    );
}

#[test]
fn the_escape_resolves_to_nothing_here_and_the_generic_form_to_each_copy() {
    assert_eq!(
        path_over("elsewhere", "other/a.rs", &[], &[], &[]),
        Ok(Target::Elsewhere)
    );
    assert_eq!(
        path_over("*", "Cargo.toml", &["crates/one/Cargo.toml"], &[], &[]),
        Ok(Target::Carried(vec![PathBuf::from(
            "crates/one/Cargo.toml"
        )]))
    );
    assert_eq!(
        path_over("*", "README.md", &[], &[], &[]),
        Ok(Target::Required)
    );
}

/// The walk of each of these ends on a directory the listing holds, so without the count of
/// names a repair would name a directory nobody wrote. A path naming a directory through a
/// climb is still refused.
#[test]
fn an_escape_path_naming_nothing_resolves_to_nothing_here() {
    let files = ["README.md", "crates/one/src/a.rs"];
    let directories = ["crates", "crates/one", "crates/one/src", "d"];
    for spelling in [":12", "#x", "/", "//", ".", "d/.."] {
        assert_eq!(
            path_over("elsewhere", spelling, &files, &directories, &[]),
            Ok(Target::Elsewhere),
            "{spelling}"
        );
    }
    assert!(path_over(
        "elsewhere",
        "crates/one/src/a.rs",
        &files,
        &directories,
        &[]
    )
    .is_err());
    assert!(path_over("elsewhere", "crates/one/src/..", &files, &directories, &[]).is_err());
}

/// An anchor may carry some registers only. A repair naming every anchor would lead to a second
/// refusal.
#[test]
fn an_anchor_carrying_no_such_register_is_reported_with_the_anchors_that_do() {
    let m = manifest();
    let base = Anchors::of(&m, &[] as &[PathBuf]);
    let root = base.by_name("a-project").expect("the root").clone();
    let bare =
        crate::entity::Anchor::location("bare", Path::new("bare"), vec!["tripwire".to_string()]);
    let anchors = Anchors::from_list(vec![root, bare], base.registers().clone());
    let model = Model::from_documents(vec![(
        PathBuf::from("docs/design.md"),
        "# Design\n\n### A decision `##a-decision`\n".to_string(),
    )]);
    let entities = Entities::build(&model, &anchors);
    let cause = table(
        &Kind::new("design"),
        "bare",
        "a-decision",
        Path::new("notes/a.md"),
        &anchors,
        &entities,
    )
    .expect_err("the anchor carries no design register");
    let (what, action) = cause.texts("design@bare@a-decision");
    assert!(
        what.contains("names `bare`, which carries no design register"),
        "{what}"
    );
    assert!(
        action.contains("the anchors that carry one: a-project"),
        "{action}"
    );
}

/// A path to a file of a working document is answered with the document's citation, wherever
/// the file lies and even once it is deleted. The `README.md` and `index.md` of docs/work/
/// belong to no document.
#[test]
fn a_path_into_a_working_document_is_told_its_form() {
    for (target, form) in [
        ("docs/work/p-one", Some("work@p-one")),
        ("docs/work/p-one/README.md", Some("work@p-one")),
        ("docs/work/p-one/a-slice/README.md", Some("work@p-one")),
        ("docs/work/p-one/notes/deep/x.md", Some("work@p-one")),
        ("docs/work/p-one/material/survey.md", Some("work@p-one")),
        (
            "docs/work/p-one/material/previous/raw.txt",
            Some("work@p-one"),
        ),
        ("docs/work/gone-plan/README.md", Some("work@gone-plan")),
        ("docs/work/one-file.md", Some("work@one-file")),
        ("docs/work/README.md", None),
        ("docs/work/index.md", None),
        ("docs/other.md", None),
    ] {
        assert_eq!(
            document_form(Path::new(target)).as_deref(),
            form,
            "{target}"
        );
    }
}

/// `material/` holds evidence, so a heading there defines nothing, and the repair asks for one
/// in the document's own files.
#[test]
fn a_working_document_and_its_headings_resolve_and_material_defines_nothing() {
    let m = manifest();
    let readme = PathBuf::from("docs/work/worker-execution/README.md");
    let anchors = Anchors::of(&m, std::slice::from_ref(&readme));
    let model = Model::from_documents(vec![
        (
            readme.clone(),
            "# Worker execution\n\n## Delivery order `##delivery-order`\n".to_string(),
        ),
        (
            PathBuf::from("docs/work/worker-execution/slices/first.md"),
            "# First\n\n### A nested step `##nested-step`\n".to_string(),
        ),
        (
            PathBuf::from("docs/work/worker-execution/material/survey.md"),
            "# Survey\n\n## Old heading `##old-heading`\n".to_string(),
        ),
    ]);
    let entities = Entities::build(&model, &anchors);
    let notes = Path::new("docs/work/worker-execution/README.md");
    let heading = Kind::new(WORK_HEADING);
    let resolve =
        |kind: &Kind, anchor: &str, id: &str| table(kind, anchor, id, notes, &anchors, &entities);
    assert_eq!(
        resolve(&Kind::new(WORK_REGISTER), "a-project", "worker-execution"),
        Ok(Target::Entity)
    );
    assert_eq!(
        resolve(&heading, "worker-execution", "delivery-order"),
        Ok(Target::Entity)
    );
    assert_eq!(
        resolve(&heading, "worker-execution", "nested-step"),
        Ok(Target::Entity)
    );
    let undefined = resolve(&heading, "worker-execution", "old-heading");
    assert_eq!(
        undefined,
        Err(Cause::UndefinedHeading {
            document: "worker-execution".to_string(),
            slug: "old-heading".to_string(),
        })
    );
    let (_, action) = undefined
        .expect_err("undefined")
        .texts("work@worker-execution@old-heading");
    assert!(action.contains("`##old-heading`"), "{action}");
    assert_eq!(
        resolve(&heading, "a-project", "delivery-order"),
        Err(Cause::NoWorkingDocument {
            document: "a-project".to_string(),
        })
    );
}

/// A consumer without findings tells these apart by the target alone.
#[test]
fn a_kind_outside_the_path_kinds_resolves_to_what_it_names() {
    let m = manifest();
    let anchors = Anchors::of(&m, &[] as &[PathBuf]);
    let model = decided();
    let entities = Entities::build(&model, &anchors);
    assert_eq!(
        table(
            &Kind::new("design"),
            "a-project",
            "a-decision",
            Path::new("r.md"),
            &anchors,
            &entities,
        ),
        Ok(Target::Entity)
    );
    assert_eq!(register("a-project", "issue", &anchors), Ok(Target::Home));
    assert_eq!(register("*", "issue", &anchors), Ok(Target::Home));
}

#[test]
fn a_planned_path_resolves_to_the_path_it_will_create() {
    let m = manifest();
    let anchors = Anchors::of(&m, &[] as &[PathBuf]);
    let target = PathBuf::from("crates/one/src/new.rs");
    let (present, directories) = (HashSet::new(), HashSet::new());
    for ignored in [
        HashSet::new(),
        HashSet::from([crate::git::ignore_query(&target, false)]),
    ] {
        let tree = TreeInputs {
            present: &present,
            directories: &directories,
            outside: &[],
            ignored: &ignored,
            tracked_and_ignored: &[],
            refused: &[],
            links: &[],
        };
        assert_eq!(
            planned(
                Path::new("docs/work/README.md"),
                "one",
                "src/new.rs",
                &anchors,
                &tree
            ),
            Ok(Target::Planned(target.clone()))
        );
    }
}

/// One Component may hold a directory where another holds a file.
#[test]
fn the_generic_form_holds_only_the_copies_of_the_claimed_kind() {
    let two = "[project]\nhandbook = 'v1'\nchecker-version = \"fixture\"\nname = \"a-project\"\n\
               components = [\"crates/one\", \"crates/two\"]\n\n[walk]\nskip-dirs = []\n\
               skip-files = []\nexclude = []\n";
    let m = Manifest::parse(Path::new("/nowhere"), two).expect("a declaration");
    let anchors = Anchors::of(&m, &[] as &[PathBuf]);
    let (one, other) = (
        PathBuf::from("crates/one/src"),
        PathBuf::from("crates/two/src"),
    );
    let present: HashSet<PathBuf> = [one.clone(), other.clone()].into_iter().collect();
    let directories: HashSet<PathBuf> = [one.clone()].into_iter().collect();
    let ignored = HashSet::new();
    let tree = TreeInputs {
        present: &present,
        directories: &directories,
        outside: &[],
        ignored: &ignored,
        tracked_and_ignored: &[],
        refused: &[],
        links: &[],
    };
    let rel = Path::new("README.md");
    assert_eq!(
        path(rel, "*", "src/", &anchors, &tree),
        Ok(Target::Carried(vec![one]))
    );
    assert_eq!(
        path(rel, "*", "src", &anchors, &tree),
        Ok(Target::Carried(vec![other]))
    );
}

/// The inputs of a tree with these files, directories and ignored spellings.
fn tree_of<'a>(
    present: &'a HashSet<PathBuf>,
    directories: &'a HashSet<PathBuf>,
    ignored: &'a HashSet<String>,
) -> TreeInputs<'a> {
    TreeInputs {
        present,
        directories,
        outside: &[],
        ignored,
        tracked_and_ignored: &[],
        refused: &[],
        links: &[],
    }
}

fn located(form: &str) -> Outcome {
    Err(Cause::Located {
        form: form.to_string(),
    })
}

fn suffixed(cause: Cause) -> Outcome {
    Err(Cause::Suffixed(Box::new(cause)))
}

/// Otherwise the repair would ask to define an entry whose id holds a line number. Where the
/// rest does not resolve either, the cause names an id that can be defined.
#[test]
fn a_suffixed_table_reference_is_told_to_drop_its_suffix() {
    let m = manifest();
    let anchors = Anchors::of(&m, &[] as &[PathBuf]);
    let model = decided();
    let entities = Entities::build(&model, &anchors);
    let (present, directories, ignored) = (HashSet::new(), HashSet::new(), HashSet::new());
    let tree = tree_of(&present, &directories, &ignored);
    let resolve = |kind: &str, id: &str| {
        reference(
            &Kind::new(kind),
            "a-project",
            id,
            Path::new("r.md"),
            &anchors,
            &entities,
            &tree,
        )
    };
    for id in [
        "a-decision#top",
        "a-decision:12",
        "a-decision:3-9",
        "a-decision:3#a",
    ] {
        assert_eq!(
            resolve("design", id),
            located("design@a-project@a-decision"),
            "{id}"
        );
    }
    assert_eq!(
        resolve("design", "no-decision#top"),
        suffixed(Cause::Undefined {
            anchor: "a-project".to_string(),
            kind: "design".to_string(),
            id: "no-decision".to_string(),
            home: "design home".to_string(),
        })
    );
    assert_eq!(
        resolve("register", "issue#x"),
        located("register@a-project@issue")
    );
    assert!(matches!(
        resolve("design", "no-decision"),
        Err(Cause::Undefined { .. })
    ));
}

/// The same for the three repairs of `harness`: a section of a skill, a whole skill and a
/// section of the root instructions.
#[test]
fn a_suffixed_harness_reference_is_told_to_drop_its_suffix() {
    let m = manifest();
    let anchors = Anchors::of(&m, &[] as &[PathBuf]);
    assert!(anchors.serves_harness());
    let model = Model::from_documents(vec![
        (
            PathBuf::from(".claude/skills/demo-x/SKILL.md"),
            "---\nname: demo-x\ndescription: A demo.\n---\n\n# Demo\n\n## A part `##a-part`\n"
                .to_string(),
        ),
        (
            PathBuf::from("CLAUDE.md"),
            "# Rules\n\n## Some rules `##some-rules`\n".to_string(),
        ),
    ]);
    let entities = Entities::build(&model, &anchors);
    let skill = Kind::new("skill");
    let instructions = Kind::new("instructions");
    assert_eq!(
        harness(&skill, "demo-x", "a-part:3", &entities),
        located("skill@demo-x@a-part")
    );
    assert_eq!(
        harness(&skill, "", "demo-x#top", &entities),
        located("skill@demo-x")
    );
    assert_eq!(
        harness(&instructions, "", "some-rules:3-4", &entities),
        located("instructions@some-rules")
    );
    assert_eq!(
        harness(&skill, "demo-x", "no-part#x", &entities),
        suffixed(Cause::NoOwnerSection {
            kind: "skill".to_string(),
            owner: "demo-x".to_string(),
            id: "no-part".to_string(),
        })
    );
    assert_eq!(
        harness(&skill, "", "no-skill:3", &entities),
        suffixed(Cause::NoNamed {
            kind: "skill".to_string(),
            id: "no-skill".to_string(),
        })
    );
    assert_eq!(
        harness(&instructions, "", "no-rules#x", &entities),
        suffixed(Cause::NoSection {
            document: "the root CLAUDE.md",
            id: "no-rules".to_string(),
        })
    );
}

/// The form without the suffix keeps the slash of a directory. A suffix alone must be refused,
/// or it would be read as a file of that name. A file whose name really ends like a suffix
/// resolves as written.
#[test]
fn a_suffixed_path_is_told_to_drop_its_suffix() {
    let files = [
        "crates/one/src/a.rs",
        "crates/one/Cargo.toml",
        "crates/one/b.md#x",
    ];
    let directories = ["crates", "crates/one", "crates/one/src"];
    for (anchor, id, outcome) in [
        ("one", "src/a.rs:12", located("path@one@src/a.rs")),
        ("one", "src/a.rs#a-head", located("path@one@src/a.rs")),
        ("one", "src/:3", located("path@one@src/")),
        ("*", "Cargo.toml:3", located("path@*@Cargo.toml")),
        ("*", "README.md:3", located("path@*@README.md")),
        (
            "one",
            "src/z.rs:12",
            suffixed(Cause::Missing {
                target: PathBuf::from("crates/one/src/z.rs"),
            }),
        ),
        ("*", "z.rs:3", suffixed(Cause::InNoComponent)),
        (
            "one",
            ":12",
            Err(Cause::Refused {
                why: "a line number or a fragment alone names no path",
            }),
        ),
        (
            "one",
            "b.md#x",
            Ok(Target::Path(PathBuf::from("crates/one/b.md#x"))),
        ),
        ("elsewhere", "other/a.rs:12", Ok(Target::Elsewhere)),
    ] {
        assert_eq!(
            path_over(anchor, id, &files, &directories, &[]),
            outcome,
            "{anchor} {id}"
        );
    }
}

/// `ignore_queries` has to ask about the spelling without the suffix too, or the ignored file
/// reads as missing. Where a rule also covers the written spelling, as below an ignored
/// directory, that one resolves.
#[test]
fn a_suffixed_path_to_an_ignored_file_is_judged_without_its_suffix_where_it_fails() {
    let m = manifest();
    let anchors = Anchors::of(&m, &[] as &[PathBuf]);
    let model = Model::from_documents(vec![(
        PathBuf::from("notes.md"),
        "# Notes\n\nSee `path@one@target/gen.rs:3`.\n".to_string(),
    )]);
    let query = crate::git::ignore_query(Path::new("crates/one/target/gen.rs"), false);
    assert!(ignore_queries(&model, &anchors).contains(&query));
    assert_eq!(
        path_over(
            "one",
            "target/gen.rs:3",
            &[],
            &[],
            std::slice::from_ref(&query)
        ),
        located("path@one@target/gen.rs")
    );
    let written = crate::git::ignore_query(Path::new("crates/one/target/gen.rs:3"), false);
    assert_eq!(
        path_over("one", "target/gen.rs:3", &[], &[], &[query, written]),
        Ok(Target::Path(PathBuf::from("crates/one/target/gen.rs:3")))
    );
}

/// `entity::candidate` has to recognise the register before its suffix. Tested as written, the
/// span would be a malformed reference of two segments.
#[test]
fn a_suffixed_root_register_home_is_told_to_drop_its_suffix() {
    let m = manifest();
    let anchors = Anchors::of(&m, &[] as &[PathBuf]);
    for (span, outcome) in [
        ("register@goal:3", located("register@goal")),
        ("register@goal#x", located("register@goal")),
        ("register@goal", Ok(Target::Home)),
    ] {
        let Candidate::Reference { kind, anchor, id } = entity::candidate(span, &anchors) else {
            panic!("{span} is no reference");
        };
        assert!(kind.is_register(), "{span}");
        assert_eq!(register(anchor, id, &anchors), outcome, "{span}");
    }
}

/// `..#a` is no upward segment and `..` is. Asking about the second would leave the repository,
/// and Git would fail the whole batch.
#[test]
fn a_suffixed_upward_segment_asks_git_nothing_without_its_suffix() {
    let m = manifest();
    let anchors = Anchors::of(&m, &[] as &[PathBuf]);
    let model = Model::from_documents(vec![(
        PathBuf::from("docs/work/README.md"),
        "# Plans\n\n`path@a-project@..#a`, `path@*@..:3`, `planned@a-project@..#x`.\n".to_string(),
    )]);
    let queries = ignore_queries(&model, &anchors);
    assert!(!queries.is_empty());
    for query in &queries {
        assert!(
            !query.split('/').any(|segment| segment == ".."),
            "{queries:?}"
        );
    }
}

/// A line of a file that exists is not planned, so the repair names the file, or the directory
/// with its slash. A path where nothing exists is kept with its suffix, which may be part of
/// its name.
#[test]
fn a_suffixed_planned_path_names_the_form_without_its_suffix() {
    let m = manifest();
    let anchors = Anchors::of(&m, &[] as &[PathBuf]);
    let present: HashSet<PathBuf> = [
        "crates/one/src/a.rs",
        "crates/one/src",
        "crates/one/src/b.rs:3",
    ]
    .iter()
    .map(PathBuf::from)
    .collect();
    let directories: HashSet<PathBuf> = [PathBuf::from("crates/one/src")].into();
    let ignored = HashSet::new();
    let tree = tree_of(&present, &directories, &ignored);
    let plans = Path::new("docs/work/README.md");
    for (anchor, id, outcome) in [
        (
            "one",
            "src/new.rs:3",
            Ok(Target::Planned(PathBuf::from("crates/one/src/new.rs:3"))),
        ),
        (
            "one",
            "src/b.rs:3",
            Err(Cause::NowExists {
                target: PathBuf::from("crates/one/src/b.rs:3"),
                form: "path@one@src/b.rs:3".to_string(),
            }),
        ),
        (
            "a-project",
            "crates/one/:3",
            located("planned@a-project@crates/one/"),
        ),
        (
            "one",
            "src/a.rs#a-head",
            Err(Cause::PointsIntoExisting {
                file: "src/a.rs".to_string(),
                form: "path@one@src/a.rs".to_string(),
            }),
        ),
        (
            "one",
            "src:3",
            Err(Cause::PointsIntoExisting {
                file: "src".to_string(),
                form: "path@one@src/".to_string(),
            }),
        ),
        (
            "one",
            ":12",
            Err(Cause::Refused {
                why: "a line number or a fragment alone names no path",
            }),
        ),
        (
            "a-project",
            "docs/work/p-one/a-slice/README.md:3",
            suffixed(Cause::DocumentByPath {
                form: "work@p-one".to_string(),
                link: None,
            }),
        ),
    ] {
        assert_eq!(
            planned(plans, anchor, id, &anchors, &tree),
            outcome,
            "{anchor} {id}"
        );
    }
}

/// The advice about the suffix must not hide that the file belongs to a working document.
#[test]
fn a_suffixed_path_into_a_plan_is_cited_as_the_plan() {
    assert_eq!(
        path_over(
            "a-project",
            "docs/work/p-one/a-slice/README.md:3",
            &[],
            &[],
            &[]
        ),
        suffixed(Cause::DocumentByPath {
            form: "work@p-one".to_string(),
            link: Some(DocumentLink {
                target: PathBuf::from("docs/work/p-one/a-slice/README.md"),
                claims_dir: false,
            }),
        })
    );
}

/// Once the file exists, sending the writer to the document whose work creates it would be
/// wrong.
#[test]
fn a_planned_path_outside_the_plans_names_the_path_form_of_what_exists() {
    let m = manifest();
    let anchors = Anchors::of(&m, &[] as &[PathBuf]);
    let present: HashSet<PathBuf> = [PathBuf::from("crates/one/src/a.rs")].into();
    let (directories, ignored) = (HashSet::new(), HashSet::new());
    let tree = tree_of(&present, &directories, &ignored);
    let notes = Path::new("notes.md");
    let form = Some("path@one@src/a.rs".to_string());
    assert_eq!(
        planned(notes, "one", "src/a.rs", &anchors, &tree),
        Err(Cause::PlannedOutsideWork { form: form.clone() })
    );
    assert_eq!(
        planned(notes, "one", "src/a.rs:3", &anchors, &tree),
        suffixed(Cause::PlannedOutsideWork { form })
    );
    assert_eq!(
        planned(notes, "one", "src/new.rs", &anchors, &tree),
        Err(Cause::PlannedOutsideWork { form: None })
    );
    let (_, action) = Cause::PlannedOutsideWork {
        form: Some("path@one@src/a.rs".to_string()),
    }
    .texts("planned@one@src/a.rs");
    assert!(action.starts_with("write `path@one@src/a.rs`"), "{action}");
}

/// The repair names no cause, per `design@check@finding-names-the-repair`. A test on a fragment
/// would still pass if one were added, so the repair is compared whole, per
/// `design@knowledge-architect@cause-text-by-fragment-unless-absence`. A suffixed cause keeps
/// the statement of the cause it wraps.
#[test]
fn the_texts_of_a_missing_target_and_a_suffixed_cause() {
    let missing = Cause::Missing {
        target: PathBuf::from("crates/one/z.rs"),
    };
    let (what, action) = missing.texts("x");
    assert!(what.starts_with("`x` "), "{what}");
    assert!(what.contains("`crates/one/z.rs`"), "{what}");
    assert_eq!(action, "repair the pointer, or delete it");
    let (suffixed_what, suffixed_action) = Cause::Suffixed(Box::new(missing)).texts("x");
    assert_eq!(suffixed_what, what);
    assert_eq!(suffixed_action, format!("{action}. {DROP_THE_SUFFIX}"));
}

/// Each order needs one of the two strips of a fragment in `without_suffix`.
#[test]
fn a_suffix_and_a_fragment_in_either_order_are_both_stripped() {
    for (written, bare) in [
        ("docs/design.md#x:12", "docs/design.md"),
        ("docs/design.md:12#x", "docs/design.md"),
        ("docs/design.md#x", "docs/design.md"),
        ("docs/design.md", "docs/design.md"),
    ] {
        assert_eq!(
            without_suffix(written),
            (bare, written != bare),
            "{written}"
        );
    }
}

/// A fragment may open on a digit, as a heading's does, or hold the underscore of a Rust item.
/// Anything else after a `#` stays part of the path.
#[test]
fn a_fragment_of_letters_digits_hyphens_and_underscores_is_stripped() {
    for (written, bare) in [
        ("src/lib.rs#a_b", "src/lib.rs"),
        ("docs/design.md#1-intro", "docs/design.md"),
        ("docs/design.md#a.b", "docs/design.md#a.b"),
        ("docs/design.md#", "docs/design.md#"),
    ] {
        assert_eq!(
            without_suffix(written),
            (bare, written != bare),
            "{written}"
        );
    }
}

/// Read from an anchor's directory too, `/src/a.rs` would be taken for a file of that
/// Component. Read from nowhere, a path the root holds would pass as foreign.
#[test]
fn an_escaped_path_with_a_leading_slash_is_read_from_the_root_alone() {
    let files = ["crates/one/src/a.rs"];
    let directories = ["crates", "crates/one", "crates/one/src"];
    assert_eq!(
        path_over("elsewhere", "/src/a.rs", &files, &directories, &[]),
        Ok(Target::Elsewhere)
    );
    assert_eq!(
        path_over(
            "elsewhere",
            "/crates/one/src/a.rs",
            &files,
            &directories,
            &[]
        ),
        Err(Cause::ResolvesHere {
            form: "path@one@src/a.rs".to_string()
        })
    );
    assert_eq!(
        path_over("elsewhere", "src/a.rs", &files, &directories, &[]),
        Err(Cause::ResolvesHere {
            form: "path@one@src/a.rs".to_string()
        })
    );
}

/// The escape anchor is judged again without the suffix too, so the advice to drop it comes
/// with the local form.
#[test]
fn a_suffixed_escaped_path_that_resolves_here_is_told_to_drop_its_suffix() {
    let files = ["crates/one/src/a.rs"];
    let directories = ["crates", "crates/one", "crates/one/src"];
    assert_eq!(
        path_over(
            "elsewhere",
            "crates/one/src/a.rs:12",
            &files,
            &directories,
            &[]
        ),
        suffixed(Cause::ResolvesHere {
            form: "path@one@src/a.rs".to_string()
        })
    );
}

/// Two working documents, `p-one` and `p-two`.
fn two_documents(m: &Manifest) -> Anchors {
    Anchors::of(
        m,
        &[
            PathBuf::from("docs/work/p-one/README.md"),
            PathBuf::from("docs/work/p-two/README.md"),
        ],
    )
}

/// A relative link is legal between the authored files of one working document only. The second
/// list holds the places and targets for which none may be offered. There the repair is
/// compared whole, per `design@knowledge-architect@cause-text-by-fragment-unless-absence`,
/// since its claim is that no link was added.
#[test]
fn a_plan_s_documents_are_told_the_relative_link_to_a_file_of_the_plan() {
    let m = manifest();
    let anchors = two_documents(&m);
    let repair = |name: &str, path: &str, planned: bool, site: Option<&str>| {
        let cause = anchored_target(name, path, &anchors, planned).expect_err("refused");
        cause.texts_at("span", site.map(Path::new)).1
    };
    let link = |rel: &str| {
        format!("; from this document, reach the file by a relative link, `[{rel}]({rel})`")
    };
    let readme = Some("docs/work/p-one/README.md");
    let nested = Some("docs/work/p-one/a-slice/design.md");
    for (path, site, rel) in [
        ("notes.md", readme, "notes.md"),
        ("material/", readme, "material/"),
        ("notes.md:3", readme, "notes.md"),
        ("a-slice/design.md", readme, "a-slice/design.md"),
        ("notes.md", nested, "../notes.md"),
        ("a-slice/x.md", nested, "x.md"),
        ("material/survey.md", nested, "../material/survey.md"),
        ("README.md", nested, "../README.md"),
    ] {
        let from_the_root = format!("docs/work/p-one/{path}");
        for (name, path) in [("p-one", path), ("a-project", &from_the_root)] {
            assert!(
                repair(name, path, false, site).contains(&link(rel)),
                "{name} {path} {site:?}"
            );
        }
    }
    assert!(repair("a-project", "docs/work/p-one/", false, nested).contains(&link("../")));
    // `Cause::Suffixed` has to pass the site on to the cause it wraps.
    let suffixed = Cause::Suffixed(Box::new(
        anchored_target("p-one", "notes.md", &anchors, false).expect_err("refused"),
    ));
    assert!(suffixed
        .texts_at("span", readme.map(Path::new))
        .1
        .contains(&link("notes.md")));
    let bracketed = format!("link, `[{r}](<{r}>)`", r = "material/a(b).rs");
    assert!(repair("p-one", "material/a(b).rs", false, readme).contains(&bracketed));
    let whole = |name: &str| {
        format!(
            "cite the document as `work@{name}`, and from a working document a heading that \
             carries a slug as `work@{name}@<slug>`"
        )
    };
    for (name, path, planned, site) in [
        (
            "p-one",
            "notes.md",
            false,
            Some("docs/work/p-one/material/survey.md"),
        ),
        (
            "p-one",
            "notes.md",
            false,
            Some("docs/work/p-two/README.md"),
        ),
        ("p-one", "notes.md", false, Some("docs/work/README.md")),
        ("p-one", "notes.md", false, Some("notes/README.md")),
        ("p-one", "notes.md", true, readme),
        ("p-one", "../x.md", false, readme),
        ("p-one", "README.md", false, readme),
        ("p-one", "a-slice/", false, nested),
        ("p-one", "notes.md", false, None),
    ] {
        let got = repair(name, path, planned, site);
        assert_eq!(got, whole(name), "{name} {path} {planned} {site:?}");
    }
    for (path, planned, site) in [
        ("notes.md", false, Some("docs/work/p-two/README.md")),
        ("notes.md", false, Some("notes/README.md")),
        ("notes.md", true, readme),
        ("README.md", false, readme),
        ("", false, readme),
    ] {
        let path = format!("docs/work/p-one/{path}");
        assert_eq!(
            repair("a-project", &path, planned, site),
            "cite it as `work@p-one`; the document has one name, so `show` finds every citation \
             of it",
            "{path} {planned} {site:?}"
        );
    }
}

/// A link that leaves its working document depends on where the document is kept.
#[test]
fn a_link_climbs_to_the_root_or_to_the_directory_of_its_working_document() {
    let nested = Path::new("docs/work/p-one/a-slice/design.md");
    let readme = Path::new("docs/work/p-one/README.md");
    let part = Path::new("crates/one/README.md");
    for (rel, link, target) in [
        (nested, "../notes.md", Some("docs/work/p-one/notes.md")),
        (nested, "x.md", Some("docs/work/p-one/a-slice/x.md")),
        (nested, "../", Some("docs/work/p-one")),
        (
            readme,
            "material/raw.txt",
            Some("docs/work/p-one/material/raw.txt"),
        ),
        (nested, "../../p-two/README.md", None),
        (readme, "../p-two/README.md", None),
        (readme, "../p-one/notes.md", None),
        (readme, "/docs/work/p-one/x.md", None),
        (readme, "./x.md", None),
        (part, "../two/README.md", Some("crates/two/README.md")),
        (part, "../../README.md", Some("README.md")),
        (part, "../../", Some("")),
        (part, "../../../README.md", None),
        (part, "../../../crates/one/x.md", None),
        // docs/work/README.md belongs to no working document.
        (
            Path::new("docs/work/README.md"),
            "../x.md",
            Some("docs/x.md"),
        ),
    ] {
        assert_eq!(
            link_target(rel, link).ok(),
            target.map(PathBuf::from),
            "{} {link}",
            rel.display()
        );
    }
    assert!(is_navigation(nested));
    assert!(!is_navigation(Path::new("docs/work/p-one/material/a.md")));
    assert!(!is_navigation(Path::new("docs/notes/a.md")));
}

/// The target is asked about as resolved. A link that leaves the document is refused, and
/// asking about it could leave the repository.
#[test]
fn a_link_climbing_within_a_plan_asks_the_ignore_rules_about_its_target() {
    let m = manifest();
    let anchors = two_documents(&m);
    let model = Model::from_documents(vec![(
        PathBuf::from("docs/work/p-one/a-slice/design.md"),
        "# Design\n\n[notes](../notes.md) [out](../../p-two/README.md)\n".to_string(),
    )]);
    let queries = ignore_queries(&model, &anchors);
    assert_eq!(
        queries,
        [false, true].map(|directory| crate::git::ignore_query(
            Path::new("docs/work/p-one/notes.md"),
            directory
        ))
    );
}

/// Each Component may have built its own copy. Asking for the first anchor alone would count
/// the others as real.
#[test]
fn the_generic_form_asks_the_ignore_rules_under_every_anchor() {
    let m = manifest();
    let anchors = Anchors::of(&m, &[] as &[PathBuf]);
    let model = Model::from_documents(vec![(
        PathBuf::from("notes.md"),
        "# Notes\n\nSee `path@*@gen/x.rs`.\n".to_string(),
    )]);
    let queries = ignore_queries(&model, &anchors);
    for a in anchors.all() {
        let query = crate::git::ignore_query(&a.path.join("gen/x.rs"), false);
        assert!(queries.contains(&query), "{}: {queries:?}", a.name);
    }
}

/// Git would fail the whole batch over a path outside the repository. The root itself would be asked
/// about as `/`.
#[test]
fn a_refused_link_asks_the_ignore_rules_nothing() {
    let m = manifest();
    let anchors = Anchors::of(&m, &[] as &[PathBuf]);
    let model = Model::from_documents(vec![(
        PathBuf::from("README.md"),
        "# Readme\n\n[up](../out.md) [root](/abs.md) [here](./x.md) [all](notes/../)\n".to_string(),
    )]);
    assert_eq!(ignore_queries(&model, &anchors), Vec::<String>::new());
}
