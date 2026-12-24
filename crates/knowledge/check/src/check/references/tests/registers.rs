use super::*;

// --- the register kind ------------------------------------------------------------

/// The manifest of the register tests: the root, one component, a location carrying
/// `issue` and a register of its own, and two working documents.
fn register_project() -> (Manifest, Anchors) {
    register_project_with(false, &[])
}

/// The same project with two heading registers of its own when `declaring`, its anchors read over
/// the working documents and `homes`.
fn register_project_with(declaring: bool, homes: &[&str]) -> (Manifest, Anchors) {
    let flag = if declaring {
        "[registers.alarm]\nscope = \"component\"\nshape = \"heading\"\ndir = \"alarms\"\nlevel = 2\n\n\
         [registers.refusal]\nscope = \"component\"\nshape = \"heading\"\ndir = \"refusals\"\nlevel = 3\n\n"
    } else {
        ""
    };
    let text = format!(
        "[project]\nhandbook = 'v1'\nchecker-version = \"fixture\"\nname = \"a-project\"\ncomponents = [\"parts/a-part\"]\n\n{flag}\
             [locations.notes]\npath = \"notes\"\nregisters = [\"issue\", \"reading\"]\n\n\
             [registers.reading]\nscope = \"opt-in\"\nshape = \"file\"\n\n\
             [walk]\nskip-dirs = []\nskip-files = []\n"
    );
    let m = Manifest::parse(std::path::Path::new("/nowhere"), &text).expect("a declaration");
    let mut paths = vec![
        PathBuf::from("docs/work/m-one/README.md"),
        PathBuf::from("docs/work/a-plan/README.md"),
    ];
    paths.extend(homes.iter().map(PathBuf::from));
    let anchors = Anchors::of(&m, &paths);
    (m, anchors)
}

/// The findings over one document at `prose/p.md`, in the register project.
fn register_checked(text: &str) -> Vec<String> {
    let (_, anchors) = register_project();
    checked_under(vec![("prose/p.md", text)], &[], &anchors).0
}

/// The same, in the project with heading registers of its own.
fn declaring_register_checked(homes: &[&str], text: &str) -> Vec<String> {
    let (_, anchors) = register_project_with(true, homes);
    checked_under(vec![("prose/p.md", text)], &[], &anchors).0
}

/// The claim: a `register` reference resolves for every anchor that carries the register with a
/// home of its own, the root, a component, a location and `*`, whether or not the home
/// exists in either shape. Mutation checked, and caught: the `is_register` branch of `judge_part`
/// disabled, so the kind reaches `table`. Under `*` it resolves by its scope, with no home observed.
#[test]
fn a_register_reference_resolves_at_every_anchor_that_carries_the_register() {
    let found = declaring_register_checked(
        &[],
        "`register@a-project@design`, `register@goal`, `register@notes@issue`, \
             `register@work`, `register@*@alarm`, \
             `register@*@issue`.\n",
    );
    assert_eq!(found, Vec::<String>::new(), "{found:#?}");
}

/// The claim: each way a `register` reference resolves to nothing is reported with the form
/// that resolves. Mutations checked, each alone and each caught: the `scope` test under
/// `*` disabled; the arm of a working document disabled.
#[test]
fn a_register_reference_that_resolves_to_nothing_names_the_form_that_does() {
    let one = |span: &str| {
        let found = register_checked(&format!("See `{span}`.\n"));
        assert_eq!(found.len(), 1, "{span}: {found:#?}");
        found.into_iter().next().unwrap()
    };
    let f = one("register@a-part@nothing");
    assert!(f.contains("no register of this project"), "{f}");
    let homed: Vec<&str> = f
        .split("name one of ")
        .nth(1)
        .unwrap_or_default()
        .split(", ")
        .collect();
    // The other registers are no answer for one that has retired.
    for span in ["register@a-part@rejected", "register@*@tripwire"] {
        let f = one(span);
        assert!(f.contains("which has retired"), "{f}");
        assert!(!f.contains("name one of"), "{f}");
    }
    assert!(
        homed.contains(&"design") && !homed.contains(&"work heading"),
        "{f}"
    );
    // The anchor-lacking-the-register and the unknown-anchor findings, each told by the text
    // its variant renders from its bricks, the anchor and the register it names.
    let f = one("register@a-part@reading");
    assert!(
        f.contains("names `a-part`, which carries no reading register"),
        "{f}"
    );
    assert!(f.contains("notes"), "{f}");
    let f = one("register@nowhere@design");
    assert!(
        f.contains("names `nowhere`, which is no anchor of this project"),
        "{f}"
    );
    let f = one("register@*@reading");
    assert!(f.contains("not every component carries"), "{f}");
    let f = one("register@elsewhere@design");
    assert!(f.contains("serves the path kind alone"), "{f}");
    // The working documents are the root's alone, so their register is named without an anchor.
    let f = one("register@a-part@work");
    assert!(f.contains("no anchor"), "{f}");
    let f = one("register@m-one@issue");
    assert!(f.contains("`work@m-one`"), "{f}");
    let f = one("register@a-plan@design");
    assert!(f.contains("`work@a-plan`"), "{f}");
    // The anchors a repair offers are the ones that resolve: no working document, and `*` only
    // for a register every component carries.
    let f = one("register@nowhere@reading");
    assert!(f.ends_with("anchor at one of notes"), "{f}");
    let f = one("register@elsewhere@reading");
    assert!(f.ends_with("anchor at one of notes"), "{f}");
    let f = one("register@nowhere@design");
    assert!(f.contains("or at `*`"), "{f}");
    // An empty id names a register's name as the repair.
    let f = one("register@a-part@");
    assert!(f.contains("the register's name"), "{f}");
}

/// The claim: a register's name stays out of the entity table's ids, so a register name
/// backticked alone is no finding of the bare-id lint. A regression guard: the kind resolves
/// outside the table by construction.
#[test]
fn a_register_name_is_no_entity_id() {
    let found = register_checked("See `design` and `issue`.\n");
    assert_eq!(found, Vec::<String>::new(), "{found:#?}");
}

// --- the finding on a home target -----------------------------------------------------

/// The claim: a `path` reference to a register's home is a finding whose repair is the
/// `register` form at the anchor that keeps the home, for each home target: a heading
/// register's file and README, a subject register's directory and map, a file register's directory, from the anchor written
/// or from an anchor above it, existing or not, with any
/// trailing slash.
#[test]
fn a_path_to_a_register_home_names_the_register_form() {
    let cases = [
        (
            "path@a-part@docs/design/README.md",
            "register@a-part@design",
        ),
        ("path@a-part@docs/design/", "register@a-part@design"),
        ("path@a-part@docs/design", "register@a-part@design"),
        (
            "path@a-part@docs/refusals/README.md",
            "register@a-part@refusal",
        ),
        ("path@a-project@docs/goals/README.md", "register@goal"),
        ("path@a-part@docs/open-issues/", "register@a-part@issue"),
        ("path@a-project@docs/alarms.md/", "register@a-project@alarm"),
        ("path@notes@open-issues/", "register@notes@issue"),
        (
            "path@a-project@parts/a-part/docs/design/",
            "register@a-part@design",
        ),
    ];
    let homes = ["parts/a-part/docs/refusals/README.md", "docs/alarms.md"];
    for (span, form) in cases {
        let found = declaring_register_checked(&homes, &format!("See `{span}`.\n"));
        assert_eq!(found.len(), 1, "{span}: {found:#?}");
        assert!(found[0].contains("by its path"), "{span}: {found:#?}");
        assert!(
            found[0].contains(&format!("`{form}`")),
            "{span}: {found:#?}"
        );
        assert!(!found[0].contains("line number"), "{span}: {found:#?}");
    }
}

/// The claim: under `*`, a component register's home is the same finding, before the
/// required set or any kind claim is judged. Mutation checked, and caught: the
/// `generic_home_target` test removed from the `*` arm.
#[test]
fn a_generic_path_to_a_register_home_names_the_generic_register_form() {
    for (span, form) in [
        ("path@*@docs/design/", "register@*@design"),
        ("path@*@docs/design/README.md", "register@*@design"),
        ("path@*@docs/alarms.md/", "register@*@alarm"),
        ("path@*@docs/alarms/README.md", "register@*@alarm"),
        ("path@*@docs/open-issues/", "register@*@issue"),
    ] {
        let found = declaring_register_checked(&[], &format!("See `{span}`.\n"));
        assert_eq!(found.len(), 1, "{span}: {found:#?}");
        assert!(
            found[0].contains(&format!("`{form}`")),
            "{span}: {found:#?}"
        );
        assert!(
            found[0].contains("every component's home"),
            "{span}: {found:#?}"
        );
    }
}

/// The claim, per `design@model@path-to-a-home-is-reported`: the README of a heading register's
/// directory is its home's head, and the README and index of a file register's directory or of
/// docs/work/ are files inside the home, which stay `path` references; so are a subdocument
/// and an entry. Mutation checked, and caught: the `readme` comparison of `home_target` applied to
/// every shape.
#[test]
fn a_readme_is_a_home_target_by_its_register_shape() {
    let present: Vec<String> = [
        "parts/a-part/docs/open-issues/README.md",
        "parts/a-part/docs/open-issues/index.md",
        "parts/a-part/docs/open-issues/an-entry.md",
        "parts/a-part/docs/design/part.md",
        "parts/a-part/docs/open-issues",
        "parts/a-part/docs/design",
        "parts/a-part/docs",
        "parts/a-part",
        "parts",
        "docs/work/README.md",
        "docs/work",
        "docs",
    ]
    .iter()
    .map(|p| p.to_string())
    .collect();
    let (_, anchors) = register_project();
    let inside = "`path@a-part@docs/open-issues/README.md`, `path@a-part@docs/open-issues/index.md`, \
                      `path@a-part@docs/open-issues/an-entry.md`, `path@a-part@docs/design/part.md`, \
                      `path@a-project@docs/work/README.md`, `path@*@docs/open-issues/README.md`.\n";
    let (found, _) = checked_under(vec![("prose/p.md", inside)], &present, &anchors);
    assert_eq!(found, Vec::<String>::new(), "{found:#?}");
    let head = "`path@a-part@docs/design/README.md`.\n";
    let (found, _) = checked_under(vec![("prose/p.md", head)], &present, &anchors);
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(found[0].contains("`register@a-part@design`"), "{found:#?}");
}

/// The claim: a home target written with a line number or a fragment gets the same finding,
/// whose repair also says to drop the suffix; a suffix on another path keeps its own finding.
/// Mutation checked, and caught: `without_suffix` returning the path unchanged.
#[test]
fn a_suffixed_home_target_is_named_and_told_to_drop_the_suffix() {
    for span in [
        "path@a-part@docs/design/README.md:12",
        "path@a-project@docs/goals.md#a-heading",
        "path@a-project@docs/goals.md#1-intro",
        "path@a-project@docs/goals.md:3#a",
        "path@*@docs/refusals.md:3-9",
    ] {
        let found = declaring_register_checked(&[], &format!("See `{span}`.\n"));
        assert_eq!(found.len(), 1, "{span}: {found:#?}");
        assert!(found[0].contains("register@"), "{span}: {found:#?}");
        assert!(
            found[0].contains("drop the line number"),
            "{span}: {found:#?}"
        );
    }
    let found = register_checked("See `path@a-part@notes/a.md:12`.\n");
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(!found[0].contains("register@"), "{found:#?}");
    // An open range or an empty suffix is no suffix: the path keeps it, and names no home.
    for span in [
        "path@a-project@docs/goals.md:3-",
        "path@a-project@docs/goals.md#",
    ] {
        let found = register_checked(&format!("See `{span}`.\n"));
        assert_eq!(found.len(), 1, "{span}: {found:#?}");
        assert!(!found[0].contains("register@"), "{span}: {found:#?}");
    }
}

/// The claim: a path to the root's goals home, under `*` or at the root's anchor, and a
/// planned path that now exists as it, is a finding whose repair names the home with no anchor,
/// `register@goal`. Mutations checked, each caught: in `generic_home_target` of
/// `path@model@src/entity.rs`, `r.scope != Scope::OptIn ||` made `r.scope == Scope::Component ||`,
/// which leaves the span under `*` with no finding; and in `converted` of
/// `path@model@src/resolver.rs`, the `spelled` call made a `format!` with the anchor.
#[test]
fn a_path_to_the_root_s_goals_home_names_it_with_no_anchor() {
    let (_, anchors) = register_project();
    for span in [
        "path@*@docs/goals.md",
        "path@*@docs/goals/",
        "path@a-project@docs/goals.md",
    ] {
        let found = register_checked(&format!("See `{span}`.\n"));
        assert_eq!(found.len(), 1, "{span}: {found:#?}");
        assert!(
            found[0].contains("write `register@goal`"),
            "{span}: {found:#?}"
        );
    }
    let present: Vec<String> = ["docs/goals.md"].iter().map(|p| p.to_string()).collect();
    let (found, _) = checked_under(
        vec![(
            "docs/work/a-plan/README.md",
            "Creates `planned@a-project@docs/goals.md`.\n",
        )],
        &present,
        &anchors,
    );
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(found[0].contains("write `register@goal`"), "{found:#?}");
}

/// The claim: a repair that converts a reference to an existing home names the `register`
/// form, so following it raises no second finding: a planned path that now exists, one that
/// points into an existing home, and the escape on a home this tree holds.
#[test]
fn a_repair_that_lands_on_a_home_names_the_register_form() {
    let listed = ["parts/a-part/docs/refusals.md", "docs/goals.md"];
    let (_, anchors) = register_project_with(true, &listed);
    let present: Vec<String> = listed.iter().map(|p| p.to_string()).collect();
    for (at, text, form) in [
        (
            "docs/work/a-plan/README.md",
            "Creates `planned@a-part@docs/refusals.md`.\n",
            "`register@a-part@refusal`",
        ),
        (
            "docs/work/a-plan/README.md",
            "Edits `planned@a-part@docs/refusals.md:4`.\n",
            "`register@a-part@refusal`",
        ),
        (
            "prose/p.md",
            "See `path@elsewhere@docs/goals.md`.\n",
            "`register@goal`",
        ),
    ] {
        let (found, _) = checked_under(vec![(at, text)], &present, &anchors);
        assert_eq!(found.len(), 1, "{text}: {found:#?}");
        assert!(found[0].contains(form), "{text}: {found:#?}");
    }
}

/// The claim: the kind word is listed among the kinds a repair names.
#[test]
fn the_register_kind_is_listed_among_the_kinds() {
    let (_, anchors) = register_project();
    let listed = anchors.kinds_listed();
    assert!(listed.split(", ").any(|k| k == "register"), "{listed}");
}

/// The claim: a `planned` path is not judged as a home target, and a working document cited by
/// its path keeps its own finding, which runs first. Mutation checked, and caught: the
/// `!planned` condition made always true.
#[test]
fn a_planned_path_and_a_working_document_keep_their_own_findings() {
    let (_, anchors) = register_project();
    let (found, _) = checked_under(
        vec![(
            "docs/work/a-plan/README.md",
            "Creates `planned@a-part@docs/refusals.md`.\n",
        )],
        &[],
        &anchors,
    );
    assert!(found.iter().all(|f| !f.contains("register@")), "{found:#?}");
    let found = register_checked("See `path@a-project@docs/work/m-one/`.\n");
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(found[0].contains("`work@m-one`"), "{found:#?}");
}
