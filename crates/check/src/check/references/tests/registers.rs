use super::*;

// --- the register kind ------------------------------------------------------------

/// The manifest of the register tests: the root, one component, a location carrying
/// `issue`, and the plans anchor with one milestone.
fn register_project() -> (Manifest, Anchors) {
    let text = "[project]\nchecker-version = \"fixture\"\nname = \"a-project\"\ncomponents = [\"parts/a-part\"]\n\n\
             [locations.notes]\npath = \"notes\"\nregisters = [\"issue\"]\n\n\
             [walk]\nskip-dirs = []\nskip-files = []\n";
    let m = Manifest::parse(std::path::Path::new("/nowhere"), text).expect("a declaration");
    let anchors = Anchors::of(
        &m,
        &[
            PathBuf::from("docs/plans/milestones/m-one/README.md"),
            PathBuf::from("docs/plans/specs/a-spec/README.md"),
        ],
    );
    (m, anchors)
}

/// The findings over one document at `prose/p.md`, in the register project.
fn register_checked(text: &str) -> Vec<String> {
    let (_, anchors) = register_project();
    checked_under(vec![("prose/p.md", text)], &[], &anchors).0
}

/// The claim: a `register` reference resolves for every anchor that carries the register with a
/// home of its own, the root, a component, a location, `plans` and `*`, whether or not the home
/// exists in either shape. Mutation checked, and caught: the `is_register` branch of `judge_part`
/// disabled, so the kind reaches `table`.
#[test]
fn a_register_reference_resolves_at_every_anchor_that_carries_the_register() {
    let found = register_checked(
        "`register@a-project@design`, `register@goal`, `register@notes@issue`, \
             `register@plans@spec`, `register@plans@milestone`, `register@*@tripwire`, \
             `register@*@issue`.\n",
    );
    assert_eq!(found, Vec::<String>::new(), "{found:#?}");
}

/// The claim: each way a `register` reference resolves to nothing is reported with the form
/// that resolves. Mutations checked, each alone and each caught: the `Section` refusal of
/// `register` disabled; the `scope` test under `*` disabled; the plan-anchor arm disabled.
#[test]
fn a_register_reference_that_resolves_to_nothing_names_the_form_that_does() {
    let one = |span: &str| {
        let found = register_checked(&format!("See `{span}`.\n"));
        assert_eq!(found.len(), 1, "{span}: {found:#?}");
        found.into_iter().next().unwrap()
    };
    let f = one("register@a-part@nothing");
    assert!(f.contains("no register of this project"), "{f}");
    assert!(f.contains("design") && !f.contains("thread"), "{f}");
    // The anchor-lacking-the-register and the unknown-anchor findings, each told by the text
    // its variant renders from its bricks, the anchor and the register it names.
    let f = one("register@a-part@spec");
    assert!(
        f.contains("names `a-part`, which carries no spec register"),
        "{f}"
    );
    assert!(f.contains("plans"), "{f}");
    let f = one("register@nowhere@design");
    assert!(
        f.contains("names `nowhere`, which is no anchor of this project"),
        "{f}"
    );
    let f = one("register@*@spec");
    assert!(f.contains("not every component carries"), "{f}");
    let f = one("register@elsewhere@design");
    assert!(f.contains("serves the path kind alone"), "{f}");
    let f = one("register@a-part@thread");
    assert!(f.contains("a plan's own documents"), "{f}");
    let f = one("register@m-one@spec");
    assert!(f.contains("`milestone@plans@m-one`"), "{f}");
    let f = one("register@a-spec@design");
    assert!(f.contains("`spec@plans@a-spec`"), "{f}");
    // The anchors a repair offers are the ones that resolve: no plan anchor, and `*` only
    // for a register every component carries.
    let f = one("register@nowhere@spec");
    assert!(f.ends_with("anchor at one of plans"), "{f}");
    let f = one("register@elsewhere@spec");
    assert!(f.ends_with("anchor at one of plans"), "{f}");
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
/// register's file, directory and README, a file register's directory, the plans anchor's two
/// registers, from the anchor written or from an anchor above it, existing or not, with any
/// trailing slash. Mutations checked, each alone and each caught: the `readme` comparison removed
/// from `home_target`; the finding naming the anchor as written instead of the one that keeps
/// the home.
#[test]
fn a_path_to_a_register_home_names_the_register_form() {
    let cases = [
        ("path@a-part@docs/design.md", "register@a-part@design"),
        ("path@a-part@docs/design/", "register@a-part@design"),
        ("path@a-part@docs/design", "register@a-part@design"),
        (
            "path@a-part@docs/rejected/README.md",
            "register@a-part@rejected",
        ),
        ("path@a-project@docs/goals/README.md", "register@goal"),
        ("path@a-part@docs/open-issues/", "register@a-part@issue"),
        (
            "path@a-project@docs/tripwires.md/",
            "register@a-project@tripwire",
        ),
        ("path@notes@open-issues/", "register@notes@issue"),
        ("path@plans@specs/", "register@plans@spec"),
        ("path@plans@milestones/", "register@plans@milestone"),
        (
            "path@a-project@parts/a-part/docs/design.md",
            "register@a-part@design",
        ),
    ];
    for (span, form) in cases {
        let found = register_checked(&format!("See `{span}`.\n"));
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
        ("path@*@docs/design.md", "register@*@design"),
        ("path@*@docs/design/", "register@*@design"),
        ("path@*@docs/design.md/", "register@*@design"),
        ("path@*@docs/tripwires/README.md", "register@*@tripwire"),
        ("path@*@docs/open-issues/", "register@*@issue"),
    ] {
        let found = register_checked(&format!("See `{span}`.\n"));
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
/// directory is its home's head, and the README and index of a file or directory register's
/// directory are files inside the home, which stay `path` references; so are a subdocument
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
        "docs/plans/specs/README.md",
        "docs/plans/specs",
        "docs/plans",
        "docs",
    ]
    .iter()
    .map(|p| p.to_string())
    .collect();
    let (_, anchors) = register_project();
    let inside = "`path@a-part@docs/open-issues/README.md`, `path@a-part@docs/open-issues/index.md`, \
                      `path@a-part@docs/open-issues/an-entry.md`, `path@a-part@docs/design/part.md`, \
                      `path@plans@specs/README.md`, `path@*@docs/open-issues/README.md`.\n";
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
        "path@a-part@docs/design.md:12",
        "path@a-part@docs/design.md#a-heading",
        "path@a-part@docs/design.md#1-intro",
        "path@a-part@docs/design.md:3#a",
        "path@*@docs/rejected.md:3-9",
    ] {
        let found = register_checked(&format!("See `{span}`.\n"));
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
        "path@a-part@docs/design.md:3-",
        "path@a-part@docs/design.md#",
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
            "docs/plans/specs/t/README.md",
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
    let (_, anchors) = register_project();
    let present: Vec<String> = ["parts/a-part/docs/rejected.md", "docs/design.md"]
        .iter()
        .map(|p| p.to_string())
        .collect();
    for (at, text, form) in [
        (
            "docs/plans/specs/t/README.md",
            "Creates `planned@a-part@docs/rejected.md`.\n",
            "`register@a-part@rejected`",
        ),
        (
            "docs/plans/specs/t/README.md",
            "Edits `planned@a-part@docs/rejected.md:4`.\n",
            "`register@a-part@rejected`",
        ),
        (
            "prose/p.md",
            "See `path@elsewhere@docs/design.md`.\n",
            "`register@a-project@design`",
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

/// The claim: a `planned` path is not judged as a home target, and a plan document cited by
/// its path keeps the plan-document finding, which runs first. Mutation checked, and caught: the
/// `!planned` condition made always true.
#[test]
fn a_planned_path_and_a_plan_document_keep_their_own_findings() {
    let (_, anchors) = register_project();
    let (found, _) = checked_under(
        vec![(
            "docs/plans/specs/a-spec/README.md",
            "Creates `planned@a-part@docs/rejected.md`.\n",
        )],
        &[],
        &anchors,
    );
    assert!(found.iter().all(|f| !f.contains("register@")), "{found:#?}");
    let found = register_checked("See `path@plans@milestones/m-one/`.\n");
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(found[0].contains("`milestone@plans@m-one`"), "{found:#?}");
}
