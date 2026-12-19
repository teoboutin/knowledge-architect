//! The tests of the register list, `path@model@src/manifest/registers.rs`: the compiled-in
//! registers and the declarations of `[registers.<name>]` resolved into them.

use super::*;

#[test]
fn a_refused_register_is_no_register_and_a_location_naming_it_says_so() {
    let m = declaring_full(
        "",
        "[registers.path]\nscope = \"opt-in\"\nshape = \"file\"\n\n\
         [registers.Notes]\nscope = \"opt-in\"\nshape = \"file\"\n\n\
         [locations.papers]\npath = \"papers\"\nregisters = [\"path\", \"issue\"]\n\n",
        "[]",
        "[]",
        "[]",
        "[]",
    );
    let kinds = kinds(&m);
    for expected in [
        ManifestFinding::ReservedKindRegister {
            name: "path".to_string(),
        },
        ManifestFinding::UnspellableRegisterName {
            name: "Notes".to_string(),
        },
    ] {
        assert!(kinds.contains(&expected), "{expected:?}: {kinds:#?}");
    }
    assert!(
        kinds.iter().any(|k| matches!(
            k,
            ManifestFinding::LocationUnknownRegister { location, register, .. }
                if location == "papers" && register == "path"
        )),
        "{kinds:#?}"
    );
    assert!(m.registers().by_name("path").is_none());
    assert!(m.registers().by_name("Notes").is_none());
    assert_eq!(m.locations()["papers"].registers, vec!["issue".to_string()]);
}

#[test]
fn a_register_named_planned_is_refused_as_a_reserved_kind() {
    // The claim, per `design@model@planned-path-form`: `planned` is a kind of the tree, so a
    // register of that name would never be reached by a reference.
    let m = declaring_full(
        "",
        "[registers.planned]\nscope = \"opt-in\"\nshape = \"file\"\n\n",
        "[]",
        "[]",
        "[]",
        "[]",
    );
    assert_eq!(
        kinds(&m),
        [ManifestFinding::ReservedKindRegister {
            name: "planned".to_string()
        }]
    );
    assert!(m.registers().by_name("planned").is_none());
}

#[test]
fn a_register_named_register_is_refused_as_a_reserved_kind() {
    // The claim, per `design@model@registers-are-declared`: `register` is the kind naming a
    // register's home, so a register of that name would never be reached by a reference.
    // Mutation checked: `REGISTER_KIND` removed from the refusal, which declares it.
    let m = declaring_full(
        "",
        "[registers.register]\nscope = \"opt-in\"\nshape = \"file\"\n\n",
        "[]",
        "[]",
        "[]",
        "[]",
    );
    assert_eq!(
        kinds(&m),
        [ManifestFinding::ReservedKindRegister {
            name: "register".to_string()
        }]
    );
    assert!(m.registers().by_name("register").is_none());
}

/// A declaration naming no component, under `[project] legacy-records = true`.
fn declaring_legacy() -> Manifest {
    let text = "[project]\nchecker-version = \"fixture\"\nname = \"a-project\"\n\
         legacy-records = true\ncomponents = []\n\n\
         [walk]\nskip-dirs = []\nskip-files = []\n";
    Manifest::parse(Path::new("/nowhere"), text).expect("a declaration")
}

#[test]
fn the_built_in_registers_exist_before_anything_is_declared() {
    let names = |m: &Manifest| -> Vec<String> {
        m.registers().all().iter().map(|r| r.name.clone()).collect()
    };
    let m = declaring("");
    assert_eq!(
        names(&m),
        vec![
            "design",
            "goal",
            "principle",
            "assumption",
            "issue",
            "plan",
            "item"
        ]
    );
    // The retiring tripwire and rejected registers exist under `legacy-records` alone, in
    // their places among the heading registers.
    let legacy = declaring_legacy();
    assert_eq!(
        names(&legacy),
        vec![
            "design",
            "goal",
            "principle",
            "assumption",
            "tripwire",
            "rejected",
            "issue",
            "plan",
            "item"
        ]
    );
    assert!(kinds(&legacy).is_empty(), "{:?}", kinds(&legacy));
    let item = m.registers().by_name("item").unwrap();
    assert_eq!(
        (item.shape, item.scope, item.level),
        (Shape::Section, Scope::OptIn, None)
    );
    let plan = m.registers().by_name("plan").unwrap();
    assert_eq!((plan.shape, plan.scope), (Shape::Plan, Scope::OptIn));
    assert_eq!(plan.carries, ["item"]);
    assert!(m.plans());
    let issue = m.registers().by_name("issue").expect("the issue register");
    assert_eq!(issue.shape, Shape::File);
    assert_eq!(issue.dir, "open-issues");
    assert!(issue.sections.is_empty());
    assert_eq!(issue.kinds, ISSUE_KINDS);
    assert!(m.registers().by_name("tripwire").is_none());
    assert_eq!(
        legacy
            .registers()
            .by_name("tripwire")
            .expect("the tripwire register")
            .shape,
        Shape::Heading
    );
    assert!(kinds(&m).is_empty());
}

/// A declaration with one Component, `widget`, and `body` beside it.
fn with_widget(body: &str) -> Manifest {
    let text = format!(
        "[project]\nchecker-version = \"fixture\"\nname = \"a-project\"\ncomponents = [\"widget\"]\n\n\
         {body}\n\
         [walk]\nskip-dirs = []\nskip-files = []\n\n\
         "
    );
    Manifest::parse(Path::new("/nowhere"), &text).expect("a declaration")
}

/// The claim: the root alone carries `goal`, and its directory is taken in every Component: a
/// location naming `goal` is refused that register; a register declared `scope = "component"`
/// at `dir = "goals"` is refused; and an `opt-in` register at `dir = "goals"` is refused by
/// each Component it names, the root and another alike. Mutations checked, each caught: in
/// `resolve_anchors`, `if known.scope == Scope::Root {` made `if false {`; in
/// `resolve_registers`, `if register.scope == Scope::OptIn {` made
/// `if register.scope != Scope::Component {`; and in `resolve_components`, the root-scoped
/// filter made `r.scope == Scope::Root && false`.
#[test]
fn the_root_alone_carries_goal_and_its_directory_is_taken_in_every_component() {
    let m = with_widget("[locations.notes]\npath = \"notes\"\nregisters = [\"goal\"]\n");
    assert!(
        kinds(&m).contains(&ManifestFinding::LocationRootRegister {
            location: "notes".to_string(),
            register: "goal".to_string()
        }),
        "{:?}",
        kinds(&m)
    );
    let m = with_widget(
        "[registers.aim]\nscope = \"component\"\nshape = \"heading\"\ndir = \"goals\"\nlevel = 2\n",
    );
    assert!(
        kinds(&m).contains(&ManifestFinding::RegistersShareDir {
            register: "aim".to_string(),
            other: "goal".to_string(),
            dir: "goals".to_string()
        }),
        "{:?}",
        kinds(&m)
    );
    for component in ["widget", "a-project"] {
        let m = with_widget(&format!(
            "[registers.aim]\nscope = \"opt-in\"\nshape = \"heading\"\ndir = \"goals\"\n\
             level = 2\ncomponents = [\"{component}\"]\n"
        ));
        assert!(
            kinds(&m).contains(&ManifestFinding::ComponentRefused {
                register: "aim".to_string(),
                component: component.to_string(),
                why: ComponentRefusal::DirTaken {
                    other: "goal".to_string(),
                    dir: "goals".to_string()
                }
            }),
            "{component}: {:?}",
            kinds(&m)
        );
    }
}

/// The claim: a project that declared a register of its own named `principle` meets the
/// refusal of a declaration that sets the storage of a built-in register, which names each key it
/// sets and tells it to declare a register stored otherwise under a name of its own, and the
/// compiled register stands. Mutation checked: in `Registers::built_in` of
/// `path@model@src/manifest/registers.rs`, the principle's entry removed, which accepts the
/// declaration as a register of the project's; caught.
#[test]
fn a_declared_register_named_principle_is_refused_as_a_built_in() {
    let m = with_registers(
        "[registers.principle]\nscope = \"component\"\nshape = \"heading\"\ndir = \"rules\"\n\
         level = 2\n",
    );
    // The repair, which tells the project to declare a register stored otherwise under a name
    // of its own, is the kind's.
    assert_eq!(
        kinds(&m),
        [ManifestFinding::BuiltInSets {
            register: "principle".to_string(),
            keys: vec!["scope", "shape", "dir", "level"]
        }]
    );
    let principle = m.registers().by_name("principle").expect("the register");
    assert_eq!(
        (principle.scope, principle.dir.as_str(), principle.level),
        (Scope::Root, "principles", Some(3))
    );
}

#[test]
fn a_declared_register_carries_its_scope_shape_dir_sections_and_metadata() {
    let m = with_registers(
        "[registers.interpretation]\nscope = \"opt-in\"\nshape = \"file\"\n\
         dir = \"interpretations\"\nsections = [\"Rules\", \"Reading\"]\n\n\
         [registers.interpretation.metadata.status]\nvalues = [\"settled\", \"ambiguous\"]\n",
    );
    let r = m
        .registers()
        .by_name("interpretation")
        .expect("the declared register");
    assert_eq!((r.scope, r.shape), (Scope::OptIn, Shape::File));
    assert_eq!(r.dir, "interpretations");
    assert_eq!(r.sections, vec!["Rules", "Reading"]);
    assert_eq!(
        r.metadata,
        vec![(
            "status".to_string(),
            vec!["settled".to_string(), "ambiguous".to_string()]
        )]
    );
    assert!(!r.built_in);
    assert!(kinds(&m).is_empty(), "{:#?}", kinds(&m));
}

#[test]
fn a_declared_register_with_no_scope_or_no_shape_is_a_complaint() {
    let m = with_registers("[registers.reading]\nshape = \"file\"\n");
    assert_eq!(
        kinds(&m),
        [ManifestFinding::BadScope {
            register: "reading".to_string(),
            scope: None
        }]
    );
    let m = with_registers("[registers.reading]\nscope = \"opt-in\"\n");
    assert_eq!(
        kinds(&m)[0],
        ManifestFinding::BadShape {
            register: "reading".to_string(),
            shape: None
        }
    );
}

#[test]
fn a_built_in_register_accepts_kinds_on_issue_and_nothing_anywhere_else() {
    // The one extensible thing about a built-in, and the refusals beside it.
    let m = with_registers("[registers.issue]\nkinds = [\"defect\", \"todo\"]\n");
    assert!(kinds(&m).is_empty(), "{:?}", kinds(&m));
    assert_eq!(
        m.registers().by_name("issue").expect("issue").kinds,
        vec!["defect", "todo"]
    );
    // Each of the five in turn: a declaration the tool then discards is configuration
    // that looks applied and is not, so each owes its own complaint.
    for (row, key) in [
        ("scope = \"opt-in\"", "scope"),
        ("shape = \"heading\"", "shape"),
        ("dir = \"issues\"", "dir"),
        ("sections = [\"One\"]", "sections"),
        (
            "[registers.issue.metadata.theme]\nvalues = [\"a\"]",
            "metadata",
        ),
    ] {
        let m = with_registers(&format!("[registers.issue]\n{row}\n"));
        assert_eq!(
            kinds(&m),
            [ManifestFinding::BuiltInSets {
                register: "issue".to_string(),
                keys: vec![key]
            }],
            "{key}"
        );
    }
    let m = with_registers("[registers.issue]\ndir = \"issues\"\n");
    // The compiled storage stands whatever the declaration said.
    assert_eq!(
        m.registers().by_name("issue").expect("issue").dir,
        "open-issues"
    );
    assert_eq!(
        m.registers().by_name("issue").expect("issue").shape,
        Shape::File
    );
    let m = with_registers("[registers.design]\nkinds = [\"a\"]\n");
    assert_eq!(
        kinds(&m),
        [ManifestFinding::KindsOutsideIssue {
            register: "design".to_string()
        }]
    );
}

#[test]
fn the_built_in_heading_registers_carry_their_entry_level_and_issue_none() {
    // The retiring tripwire and rejected registers exist under `legacy-records` alone.
    let m = declaring_legacy();
    let level = |name: &str| m.registers().by_name(name).expect("a register").level;
    assert_eq!(level("design"), Some(3));
    assert_eq!(level("goal"), Some(3));
    assert_eq!(level("tripwire"), Some(2));
    assert_eq!(level("rejected"), Some(3));
    assert_eq!(level("issue"), None);
}

#[test]
fn a_heading_register_declares_its_level_and_a_file_register_does_not() {
    let heading = "[registers.note]\nscope = \"opt-in\"\nshape = \"heading\"\n";
    let note = || "note".to_string();
    let m = with_registers(&format!("{heading}level = 4\n"));
    assert!(kinds(&m).is_empty(), "{:?}", kinds(&m));
    assert_eq!(m.registers().by_name("note").expect("note").level, Some(4));
    // Missing: the check could not tell an entry from section text.
    let m = with_registers(heading);
    assert_eq!(kinds(&m), [ManifestFinding::NoLevel { register: note() }]);
    // Out of range. Level one is the document's title, and markdown has six levels.
    for bad in [0, 1, 7] {
        let m = with_registers(&format!("{heading}level = {bad}\n"));
        assert_eq!(
            kinds(&m),
            [ManifestFinding::LevelOutOfRange {
                register: note(),
                level: bad
            }],
            "{bad}"
        );
    }
    for good in [2, 6] {
        let m = with_registers(&format!("{heading}level = {good}\n"));
        assert!(kinds(&m).is_empty(), "{good}: {:?}", kinds(&m));
    }
    // Not an integer: refused when the manifest is read, naming the key.
    let text = format!(
        "[project]\nchecker-version = \"fixture\"\nname = \"a-project\"\ncomponents = []\n\n\
         {heading}level = \"3\"\n\n\
         [walk]\nskip-dirs = []\nskip-files = []\n\n\
         "
    );
    let e = Manifest::parse(Path::new("/nowhere"), &text).expect_err("a string level");
    assert!(e.contains("level"), "{e}");
    // On a file register: its entries are files, so a level would be read by nothing.
    let m =
        with_registers("[registers.reading]\nscope = \"opt-in\"\nshape = \"file\"\nlevel = 2\n");
    assert_eq!(
        kinds(&m),
        [ManifestFinding::LevelOnFile {
            register: "reading".to_string()
        }]
    );
    assert_eq!(
        m.registers().by_name("reading").expect("reading").level,
        None
    );
    // On a built-in register, whose level is compiled in.
    let m = with_registers("[registers.design]\nlevel = 2\n");
    assert_eq!(
        kinds(&m),
        [ManifestFinding::BuiltInSets {
            register: "design".to_string(),
            keys: vec!["level"]
        }]
    );
    assert_eq!(
        m.registers().by_name("design").expect("design").level,
        Some(3)
    );
}

#[test]
fn a_declared_register_defaults_its_directory_to_its_own_name() {
    let m = with_registers("[registers.reading]\nscope = \"opt-in\"\nshape = \"file\"\n");
    assert_eq!(
        m.registers().by_name("reading").expect("reading").dir,
        "reading"
    );
}

/// The claim: a declared Directory register names what its entries carry, an `opt-in`
/// register of the heading or file shape, and every other name is a complaint that leaves the
/// list, per `design@model@declarable-directory-register`; the built-in `milestone` carries the
/// slice specs and the four item registers.
#[test]
fn a_directory_register_carries_only_what_a_location_could_carry() {
    let carried = "[registers.note]\nscope = \"opt-in\"\nshape = \"heading\"\nlevel = 3\n\n\
                   [registers.card]\nscope = \"opt-in\"\nshape = \"file\"\n\n\
                   [registers.shared]\nscope = \"component\"\nshape = \"file\"\n\n\
                   [registers.other]\nscope = \"opt-in\"\nshape = \"directory\"\n\
                   carries = [\"note\"]\n\n";
    let m = with_registers(&format!(
        "{carried}[registers.subject]\nscope = \"opt-in\"\nshape = \"directory\"\n\
         carries = [\"note\", \"card\"]\n"
    ));
    // A second register would share the entry's directory with the first, so it leaves.
    let subject_name = || "subject".to_string();
    assert_eq!(
        kinds(&m),
        [ManifestFinding::CarriesTwo {
            register: subject_name(),
            first: "note".to_string(),
            extra: "card".to_string()
        }]
    );
    let subject = m.registers().by_name("subject").expect("subject");
    assert_eq!(subject.shape, Shape::Directory);
    assert_eq!(subject.carries, ["note"]);

    let m = with_registers(&format!(
        "{carried}[registers.subject]\nscope = \"opt-in\"\nshape = \"directory\"\n\
         carries = [\"note\", \"nothing\", \"design\", \"shared\", \"plan\", \"other\"]\n"
    ));
    let refused = |carried: &str, why| ManifestFinding::CarriedRefused {
        register: subject_name(),
        carried: carried.to_string(),
        why,
    };
    assert_eq!(
        kinds(&m),
        [
            refused("nothing", CarriedRefusal::NoRegister),
            refused("design", CarriedRefusal::BuiltIn),
            refused("shared", CarriedRefusal::ComponentScoped),
            refused("plan", CarriedRefusal::BuiltIn),
            refused("other", CarriedRefusal::Directory),
        ]
    );
    assert_eq!(
        m.registers().by_name("subject").expect("subject").carries,
        ["note"]
    );

    for (body, complaint) in [
        (
            "shape = \"directory\"\n",
            ManifestFinding::NoCarries {
                register: subject_name(),
            },
        ),
        (
            "shape = \"directory\"\ncarries = []\n",
            ManifestFinding::NoCarries {
                register: subject_name(),
            },
        ),
        (
            "shape = \"heading\"\nlevel = 3\ncarries = [\"note\"]\n",
            ManifestFinding::CarriesOnLeaf {
                register: subject_name(),
                shape: Shape::Heading,
            },
        ),
        (
            "shape = \"directory\"\ncarries = [\"note\"]\nlevel = 3\n",
            ManifestFinding::LevelOnDirectory {
                register: subject_name(),
            },
        ),
        (
            "shape = \"directory\"\ncarries = [\"note\"]\nsections = [\"A\"]\n",
            ManifestFinding::SectionsOnDirectory {
                register: subject_name(),
            },
        ),
        (
            "shape = \"directory\"\ncarries = [\"note\"]\n\n\
             [registers.subject.metadata.status]\nvalues = [\"open\"]\n",
            ManifestFinding::SectionsOnDirectory {
                register: subject_name(),
            },
        ),
    ] {
        let m = with_registers(&format!(
            "{carried}[registers.subject]\nscope = \"opt-in\"\n{body}"
        ));
        let w = kinds(&m);
        assert!(w.contains(&complaint), "{complaint:?}: {w:?}");
    }
    let m = with_registers("[registers.plan]\ncarries = [\"design\"]\n");
    assert!(
        kinds(&m).contains(&ManifestFinding::PlanRegisterDeclared {
            register: "plan".to_string()
        }),
        "{:?}",
        kinds(&m)
    );
    let m = with_registers("[registers.design]\ncarries = [\"goal\"]\n");
    assert!(
        kinds(&m).contains(&ManifestFinding::BuiltInSets {
            register: "design".to_string(),
            keys: vec!["carries"]
        }),
        "{:?}",
        kinds(&m)
    );
    assert_eq!(
        m.registers().by_name(PLAN_REGISTER).unwrap().carries,
        [ITEM_REGISTER]
    );
}

/// The claim: a register declared at its carrier's own path, `dir = "."`, is opt-in, and a
/// location carrying one carries nothing else, so no other home sits inside it, per
/// `design@model@home-at-the-carrier-path`: AC2 of the discussion that made the shape
/// declarable.
#[test]
fn a_register_at_its_carrier_s_path_is_opt_in_and_alone_at_its_location() {
    let body = "[locations.gdd]\npath = \"game-design\"\nregisters = [\"subject\", \"issue\"]\n\n\
                [registers.subject]\nscope = \"opt-in\"\nshape = \"heading\"\nlevel = 3\n\
                dir = \".\"\n";
    let m = with_registers(body);
    assert_eq!(
        kinds(&m),
        [ManifestFinding::LocationRegisterBesideCarrier {
            location: "gdd".to_string(),
            carrier: "subject".to_string(),
            register: "issue".to_string()
        }]
    );
    assert_eq!(m.locations()["gdd"].registers, ["subject"]);
    let subject = m.registers().by_name("subject").expect("subject");
    assert_eq!(
        subject.home_in(Path::new("game-design")),
        PathBuf::from("game-design")
    );

    let m = with_registers(
        "[registers.subject]\nscope = \"component\"\nshape = \"heading\"\nlevel = 3\n\
         dir = \".\"\n",
    );
    let w = kinds(&m);
    assert!(
        w.contains(&ManifestFinding::ComponentRegisterAtCarrier {
            name: "subject".to_string()
        }),
        "{w:?}"
    );
    assert!(m.registers().by_name("subject").is_none());

    // One repair fits every directory outside the grammar, a `/` or a `..` and an upper-case
    // letter alike, so the action names no cause.
    for bad in ["./x", "..", "a/b", "Notes"] {
        let m = with_registers(&format!(
            "[registers.subject]\nscope = \"opt-in\"\nshape = \"file\"\ndir = \"{bad}\"\n"
        ));
        let found: Vec<&ModelFinding> = m
            .complaints()
            .iter()
            .filter(|f| matches!(kind(f), ManifestFinding::UnspellableRegisterDir { .. }))
            .collect();
        assert_eq!(found.len(), 1, "{bad}: {:?}", kinds(&m));
        assert_eq!(
            kind(found[0]),
            ManifestFinding::UnspellableRegisterDir {
                name: "subject".to_string(),
                dir: bad.to_string()
            }
        );
        assert_eq!(
            texts(found[0]).1,
            "rename it in lower-case letters and digits, as words joined by hyphens",
            "{bad}"
        );
    }
}

/// The claim: a declared register's complaint is the kind of its own cause, and names the repair
/// that cause needs, never one shared by every complaint, per
/// `design@check@finding-names-the-repair`.
#[test]
fn each_register_complaint_names_its_own_repair() {
    let scope = "[registers.note]\nscope = \"opt-in\"\n";
    let note = || "note".to_string();
    for (body, complaint, repair) in [
        (
            "[registers.issue]\nscope = \"opt-in\"\ndir = \"issues\"\n".to_string(),
            ManifestFinding::BuiltInSets {
                register: "issue".to_string(),
                keys: vec!["scope", "dir"],
            },
            "remove scope, dir from the table; a built-in register's storage is fixed, and \
             a register stored otherwise is declared under a name of its own",
        ),
        (
            "[registers.design]\nkinds = [\"a\"]\n".to_string(),
            ManifestFinding::KindsOutsideIssue {
                register: "design".to_string(),
            },
            "remove kinds from the table",
        ),
        (
            format!("{scope}shape = \"file\"\nkinds = [\"a\"]\n"),
            ManifestFinding::KindsOutsideIssue { register: note() },
            "remove kinds from the table",
        ),
        (
            "[registers.note]\nshape = \"file\"\n".to_string(),
            ManifestFinding::BadScope {
                register: note(),
                scope: None,
            },
            "set scope to `component`, carried by every component, or to `opt-in`, carried \
             by the components it names and the locations that name it",
        ),
        (
            format!("{scope}shape = \"list\"\n"),
            ManifestFinding::BadShape {
                register: note(),
                shape: Some("list".to_string()),
            },
            "set shape to `heading`, `file` or `directory`",
        ),
        (
            format!("{scope}shape = \"heading\"\nlevel = 3\nsections = [\"A\"]\n"),
            ManifestFinding::SectionsOnHeading { register: note() },
            "remove sections and metadata, or set shape to `file`, whose entries take them",
        ),
        (
            format!("{scope}shape = \"directory\"\ncarries = [\"issue\"]\nsections = [\"A\"]\n"),
            ManifestFinding::SectionsOnDirectory { register: note() },
            "remove sections and metadata, or set shape to `file`, whose entries take them",
        ),
        (
            format!("{scope}shape = \"directory\"\n"),
            ManifestFinding::NoCarries { register: note() },
            "set carries to the registers each entry carries",
        ),
        (
            format!("{scope}shape = \"file\"\ncarries = [\"issue\"]\n"),
            ManifestFinding::CarriesOnLeaf {
                register: note(),
                shape: Shape::File,
            },
            "remove carries, or set shape to `directory`",
        ),
        (
            "[registers.note]\nscope = \"component\"\nshape = \"file\"\n\
             components = [\"a-project\"]\n"
                .to_string(),
            ManifestFinding::ComponentsOnComponentScope { register: note() },
            "remove components, or set scope to `opt-in` to have only the components it \
             names carry it",
        ),
        (
            format!("{scope}shape = \"heading\"\nlevel = 7\n"),
            ManifestFinding::LevelOutOfRange {
                register: note(),
                level: 7,
            },
            "set level to the heading level of the entries, from 2 to 6",
        ),
        (
            format!("{scope}shape = \"heading\"\n"),
            ManifestFinding::NoLevel { register: note() },
            "set level to the heading level of the entries, from 2 to 6",
        ),
        (
            format!("{scope}shape = \"directory\"\ncarries = [\"issue\"]\nlevel = 3\n"),
            ManifestFinding::LevelOnDirectory { register: note() },
            "remove level, or set shape to `heading`",
        ),
        (
            format!("{scope}shape = \"file\"\nlevel = 3\n"),
            ManifestFinding::LevelOnFile { register: note() },
            "remove level, or set shape to `heading`",
        ),
    ] {
        let m = with_registers(&body);
        let found: Vec<&ModelFinding> = m
            .complaints()
            .iter()
            .filter(|f| kind(f) == complaint)
            .collect();
        assert_eq!(found.len(), 1, "{complaint:?}: {:?}", kinds(&m));
        assert_eq!(texts(found[0]).1, repair, "{complaint:?}");
    }
}

/// The claim: an `opt-in` register names the Components that carry it, each at its own
/// `docs/<dir>/`, and a name that is no Component, or a home that would give a directory of a
/// Component two meanings, is a complaint that leaves that Component out, per
/// `design@model@a-component-carries-what-a-project-attaches`.
#[test]
fn an_opt_in_register_is_carried_by_the_components_it_names() {
    let declaring = |registers: &str| {
        Manifest::parse(
            Path::new("/nowhere"),
            &format!(
                "[project]\nchecker-version = \"fixture\"\nname = \"game\"\n\
                 components = [\"crates/engine\"]\n\n{registers}\n\
                 [walk]\nskip-dirs = []\nskip-files = []\n"
            ),
        )
        .expect("a declaration")
    };
    let m = declaring(
        "[registers.lore]\nscope = \"opt-in\"\nshape = \"heading\"\nlevel = 3\n\
         components = [\"game\", \"engine\"]\n",
    );
    assert!(kinds(&m).is_empty(), "{:?}", kinds(&m));
    let lore = m.registers().by_name("lore").expect("lore");
    assert_eq!(lore.components, ["game", "engine"]);
    let carried: Vec<&str> = m
        .registers()
        .carried_by_component("engine", false)
        .map(|r| r.name.as_str())
        .collect();
    assert!(
        carried.contains(&"lore") && carried.contains(&"design"),
        "{carried:?}"
    );

    // Each cause carries its own repair: an unknown name is fixed in the name, the other
    // three in the register's directory, so no action names a repair its cause does not need.
    for (body, complaint, repair, left) in [
        (
            "components = [\"game\", \"nowhere\"]\n",
            (
                "nowhere",
                ComponentRefusal::NoComponent {
                    root: "game".to_string(),
                },
            ),
            "name a component as a reference does, `game` or the last segment of a row of \
             [project] components, or remove the name",
            vec!["game"],
        ),
        (
            "dir = \".\"\ncomponents = [\"engine\"]\n",
            ("engine", ComponentRefusal::AtCarrierDir),
            "give the register a directory of its own, or remove the name and carry the \
             register by a location, which keeps it at the location's own path",
            vec![],
        ),
        (
            "dir = \"plans\"\ncomponents = [\"game\", \"engine\"]\n",
            ("game", ComponentRefusal::AtPlansDir),
            "give the register another directory; the tool constructs the anchor `plans` at \
             that one",
            vec!["engine"],
        ),
        (
            "dir = \"design\"\ncomponents = [\"engine\"]\n",
            (
                "engine",
                ComponentRefusal::DirTaken {
                    other: "design".to_string(),
                    dir: "design".to_string(),
                },
            ),
            "give the lore register another directory; one directory answers for one register",
            vec![],
        ),
    ] {
        let m = declaring(&format!(
            "[registers.lore]\nscope = \"opt-in\"\nshape = \"heading\"\nlevel = 3\n{body}"
        ));
        let (component, why) = complaint;
        let complaint = ManifestFinding::ComponentRefused {
            register: "lore".to_string(),
            component: component.to_string(),
            why,
        };
        let found = m
            .complaints()
            .iter()
            .find(|f| kind(f) == complaint)
            .unwrap_or_else(|| panic!("{complaint:?}: {:?}", kinds(&m)));
        assert_eq!(texts(found).1, repair, "{complaint:?}");
        assert_eq!(
            m.registers().by_name("lore").expect("lore").components,
            left
        );
    }
    // A location inside the home a Component keeps for an attached register is refused, as
    // inside any register home.
    let m = declaring(
        "[locations.inner]\npath = \"crates/engine/docs/lore/sub\"\nregisters = [\"issue\"]\n\n\
         [registers.lore]\nscope = \"opt-in\"\nshape = \"heading\"\nlevel = 3\n\
         components = [\"engine\"]\n",
    );
    assert!(
        kinds(&m).contains(&ManifestFinding::AnchorInHome {
            inner: location("inner", "crates/engine/docs/lore/sub"),
            register: "lore".to_string(),
            home: PathBuf::from("crates/engine/docs/lore"),
            outer: "engine".to_string(),
        }),
        "{:?}",
        kinds(&m)
    );
    // Two opt-in registers at one directory of one Component: the later in name order leaves.
    let m = declaring(
        "[registers.lore]\nscope = \"opt-in\"\nshape = \"heading\"\nlevel = 3\n\
         dir = \"world\"\ncomponents = [\"engine\"]\n\n\
         [registers.maps]\nscope = \"opt-in\"\nshape = \"file\"\ndir = \"world\"\n\
         components = [\"engine\"]\n",
    );
    assert!(
        kinds(&m).contains(&ManifestFinding::ComponentRefused {
            register: "maps".to_string(),
            component: "engine".to_string(),
            why: ComponentRefusal::DirTaken {
                other: "lore".to_string(),
                dir: "world".to_string(),
            },
        }),
        "{:?}",
        kinds(&m)
    );
    for (table, complaint) in [
        (
            "[registers.lore]\nscope = \"component\"\nshape = \"file\"\ncomponents = [\"game\"]\n",
            ManifestFinding::ComponentsOnComponentScope {
                register: "lore".to_string(),
            },
        ),
        (
            "[registers.design]\ncomponents = [\"game\"]\n",
            ManifestFinding::BuiltInSets {
                register: "design".to_string(),
                keys: vec!["components"],
            },
        ),
    ] {
        let w = kinds(&declaring(table));
        assert!(w.contains(&complaint), "{complaint:?}: {w:?}");
    }
}

/// The claim: a declared register's `search-whole-for` keeps each name of a Component, the root's
/// included, and refuses an empty list, a name that is no Component, and the key on a built-in
/// register, each a complaint on the manifest. Mutations checked, each caught: in
/// `build_registers`, `Some(named) if named.is_empty() => {` made
/// `Some(named) if named.is_empty() && false => {`; `if decl.search_whole_for.is_some() {` made
/// `if false {`; and in `resolve_search_whole_for`, `if names.contains(component) {` made
/// `if true {`.
#[test]
fn search_whole_for_names_components_of_a_declared_register() {
    let declared =
        "[registers.rules]\nscope = \"component\"\nshape = \"heading\"\ndir = \"rules\"\n\
                    level = 2\nsearch-whole-for = [\"widget\", \"a-project\", \"nowhere\"]\n";
    let m = with_widget(declared);
    assert_eq!(
        kinds(&m),
        [ManifestFinding::SearchWholeForUnknown {
            register: "rules".to_string(),
            component: "nowhere".to_string(),
            root: "a-project".to_string()
        }]
    );
    assert_eq!(
        m.registers()
            .by_name("rules")
            .expect("rules")
            .search_whole_for,
        ["widget", "a-project"]
    );
    let m = with_widget(
        "[registers.rules]\nscope = \"component\"\nshape = \"heading\"\ndir = \"rules\"\n\
         level = 2\nsearch-whole-for = []\n",
    );
    assert_eq!(
        kinds(&m),
        [ManifestFinding::EmptySearchWholeFor {
            register: "rules".to_string()
        }]
    );
    let m = with_widget("[registers.design]\nsearch-whole-for = [\"widget\"]\n");
    assert_eq!(
        kinds(&m),
        [ManifestFinding::BuiltInSets {
            register: "design".to_string(),
            keys: vec!["search-whole-for"]
        }]
    );
    assert!(m
        .registers()
        .by_name("design")
        .expect("design")
        .search_whole_for
        .is_empty());
}
