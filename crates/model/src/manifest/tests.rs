//! The tests of the manifest's parse and resolve, the register list's included, each over a
//! manifest stated as text.

use super::finding::list_homes;
use super::*;

/// The manifest of the checkout these tests were compiled from.
///
/// `CARGO_MANIFEST_DIR` is legitimate here and nowhere else: it is baked in at compile
/// time, which is wrong for a binary and exactly right for a test that only ever runs
/// against the tree it was built from.
pub(crate) fn this_project() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("this crate sits two levels below the project root")
        .to_path_buf()
}

/// A declaration with the components named, parsed from text.
///
/// Written out rather than taken from a checkout: what is under test is what the file
/// says, and the paths below need not exist for that.
fn declaring(components: &str) -> Manifest {
    declaring_full(components, "", "[]", "[]", "[]", "[]")
}

/// The anchor a `[locations.<name>]` table declares at `path`.
fn location(name: &str, path: &str) -> Anchor {
    Anchor {
        name: name.to_string(),
        path: PathBuf::from(path),
        declared: Declaration::Location,
    }
}

/// The anchor a row of `[project] components` declares, written as `row` and spelling `path`.
fn component_row(row: &str, path: &str) -> Anchor {
    let path = PathBuf::from(path);
    Anchor {
        name: path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default(),
        path,
        declared: Declaration::ComponentRow {
            written: row.to_string(),
        },
    }
}

/// The two texts of a finding, as a run over the working tree prints them, for a test whose claim
/// is the wording a kind's texts build from its bricks: a repair, or how a declaration is shown.
fn texts(f: &ModelFinding) -> (String, String) {
    f.texts(&crate::finding::RenderContext::default())
}

/// The kind of each complaint, in order.
fn kinds(m: &Manifest) -> Vec<ManifestFinding> {
    m.complaints().iter().map(kind).collect()
}

/// The kind of a finding of the family `manifest`, which every complaint the resolution holds is.
pub(crate) fn kind(f: &ModelFinding) -> ManifestFinding {
    match f {
        ModelFinding::Manifest(found) => {
            assert_eq!(
                found.source,
                Some(crate::finding::Source::file(
                    PathBuf::from(MANIFEST_NAME),
                    None
                )),
                "a complaint of the resolution is on the manifest as a whole"
            );
            found.kind.clone()
        }
        other => panic!("not a finding of the manifest's resolution: {other:?}"),
    }
}

#[test]
fn the_homes_a_complaint_lists_read_as_prose_at_every_count() {
    assert_eq!(list_homes(&["design"]), "design home");
    assert_eq!(list_homes(&["design", "goal"]), "design and goal homes");
    assert_eq!(
        list_homes(&["design", "goal", "issue"]),
        "design, goal and issue homes"
    );
}

/// The same, with every path list the manifest can declare spelled out, and `extra`
/// holding whole tables.
fn declaring_full(
    components: &str,
    extra: &str,
    skip_dirs: &str,
    skip_files: &str,
    exclude: &str,
    ext_files: &str,
) -> Manifest {
    let text = format!(
        "[project]\nchecker-version = \"fixture\"\nname = \"a-project\"\ncomponents = [{components}]\n\n\
         {extra}\
         [walk]\nskip-dirs = {skip_dirs}\nskip-files = {skip_files}\n\
         exclude = {exclude}\n\n\
         [ext]\nfiles = {ext_files}\n"
    );
    Manifest::parse(Path::new("/nowhere"), &text).expect("a declaration")
}

/// A declaration with one table added after the project and before the walk.
fn with_agents(extra: &str) -> Manifest {
    let text = format!(
        "[project]\nchecker-version = \"fixture\"\nname = \"p\"\ncomponents = []\n\n{extra}\n\
         [walk]\nskip-dirs = []\nskip-files = []\n"
    );
    Manifest::parse(Path::new("/nowhere"), &text).expect("a declaration")
}

/// The claim: an assembled changelog in the installer's namespace is a complaint where the
/// project serves the harness, and none where it serves none, since nothing is installed.
/// Mutation checked: in `Manifest::parse`, `assembled.filter(|p| manifest.owned(p))` made
/// `assembled.filter(|_| false)`; caught.
#[test]
fn an_assembled_changelog_in_the_installer_s_namespace_is_refused() {
    let table =
        "[changelog]\ncategories = [\"A\"]\nassembled = \".claude/knowledge-architect/ALL.md\"\n";
    let served = with_agents(table);
    assert_eq!(
        kinds(&served),
        [ManifestFinding::AssembledInNamespace {
            path: PathBuf::from(".claude/knowledge-architect/ALL.md")
        }]
    );
    let unserved = with_agents(&format!("[agents]\nharness = []\n\n{table}"));
    assert!(
        unserved.complaints().is_empty(),
        "{:?}",
        unserved.complaints()
    );
}

/// The claim: `commits` refuses branch SHAs only where `[commits] refuse-branch-shas` is
/// true, and an unknown key of the table is refused with the manifest. Mutation: defaulting
/// the flag to true fails the absent case.
#[test]
fn branch_shas_are_refused_only_where_the_manifest_turns_it_on() {
    assert!(!with_agents("").refuses_branch_shas());
    assert!(!with_agents("[commits]\n").refuses_branch_shas());
    assert!(!with_agents("[commits]\nrefuse-branch-shas = false\n").refuses_branch_shas());
    assert!(with_agents("[commits]\nrefuse-branch-shas = true\n").refuses_branch_shas());
    let text = "[project]\nchecker-version = \"fixture\"\nname = \"p\"\ncomponents = []\n\n[commits]\nno-such-key = true\n\n\
                [walk]\nskip-dirs = []\nskip-files = []\n";
    assert!(Manifest::parse(Path::new("/nowhere"), text).is_err());
}

/// The claim (C11 of the history milestone's first slice): `[history]` is a built-in table. Its
/// `base` is what `history_base` answers, absent where the table or the key is; a manifest holding
/// it passes phase 1 with no extension claiming it; an extension that registers a table of that
/// name is told it is missing; and an unknown key of the table is refused with the manifest.
/// Mutation checked, in `Declared`: `#[serde(skip)]` put before `history: Option<HistoryDecl>,`,
/// which reads the table into `tables`; caught.
#[test]
fn the_history_table_is_built_in_and_answers_its_base() {
    use crate::contribution::{contribute, Contribution};
    assert_eq!(with_agents("").history_base(), None);
    assert_eq!(with_agents("[history]\n").history_base(), None);
    let mut declared = with_agents("[history]\nbase = \"origin/main\"\n");
    assert_eq!(declared.history_base(), Some("origin/main"));
    let claims = |tables| Contribution {
        tables,
        complaints: Vec::new(),
        paths: Vec::new(),
        generated: Vec::new(),
    };
    contribute(&mut declared, claims(Vec::new()));
    assert!(declared.complaints().is_empty(), "{:?}", kinds(&declared));
    let mut claimed = with_agents("[history]\nbase = \"origin/main\"\n");
    contribute(&mut claimed, claims(vec!["history"]));
    assert_eq!(
        kinds(&claimed),
        [ManifestFinding::MissingExtensionTable {
            key: "history".to_string()
        }]
    );
    let text = "[project]\nchecker-version = \"fixture\"\nname = \"p\"\ncomponents = []\n\n\
                [history]\nbase = \"main\"\nno-such-key = true\n\n\
                [walk]\nskip-dirs = []\nskip-files = []\n";
    assert!(Manifest::parse(Path::new("/nowhere"), text).is_err());
}

/// The claim: without an `[agents]` table the project serves `claude` and every component
/// owes a CLAUDE.md; `harness = []` drops that document and nothing else. Mutation: ignoring
/// the harness in `required_documents` fails the empty case.
#[test]
fn the_agent_document_is_required_only_under_the_claude_harness() {
    let default = with_agents("");
    assert!(default.serves_claude());
    assert!(default.required_documents().contains(&AGENT_DOCUMENT));
    let none = with_agents("[agents]\nharness = []\n");
    assert!(!none.serves_claude());
    assert_eq!(none.required_documents(), vec!["README.md"]);
    assert!(!none.owned(Path::new(".claude/agents/knowledge-architect-a.md")));
}

/// The claim: a harness the tool does not know is a phase-1 complaint naming it, and leaves
/// the list. Mutation: keeping an unknown value loses the complaint.
#[test]
fn an_unknown_harness_is_refused_and_named() {
    let m = with_agents("[agents]\nharness = [\"claude\", \"gemini\"]\n");
    assert_eq!(
        kinds(&m),
        [ManifestFinding::UnknownHarness {
            harness: "gemini".to_string()
        }]
    );
    assert!(m.serves_claude());
}

/// The claim: the namespace is the prefixed skill directories, agent files and workflow files, and the
/// installer's own directory; a project's own skill and anything else are outside it.
#[test]
fn the_owned_namespace_is_named_by_its_prefix() {
    for owned in [
        ".claude/skills/knowledge-architect-planning/SKILL.md",
        ".claude/skills/knowledge-architect-planning/notes/a.md",
        ".claude/agents/knowledge-architect-routing-reviewer.md",
        ".claude/workflows/knowledge-architect-agentic-workflow-audit.js",
        ".claude/knowledge-architect/PRIMER.md",
    ] {
        assert!(owned_path(Path::new(owned)), "{owned}");
    }
    for other in [
        ".claude/skills/thaum-developing/SKILL.md",
        ".claude/agents/thaum-rules-reviewer.md",
        ".claude/knowledge-architect",
        ".claude/skills/knowledge-architect-planning",
        ".claude/skills/project-knowledge-architect-x/SKILL.md",
        ".claude/agents/project-knowledge-architect-x.md",
        ".claude/agents/knowledge-architect-dir/nested.md",
        ".claude/workflows/project-audit.js",
        ".claude/workflows/knowledge-architect-dir/nested.js",
        "docs/knowledge-architect-x.md",
        "CLAUDE.md",
    ] {
        assert!(!owned_path(Path::new(other)), "{other}");
    }
    // A name that is not UTF-8, which Windows refuses, per
    // `design@knowledge-architect@platform-skips`; what the git library does of one that a listing
    // gives there is `issue@git@paths-are-decoded-outside-the-listings`.
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        let bytes = b"x\xff/.claude/agents/knowledge-architect-x.md";
        let odd = Path::new(std::ffi::OsStr::from_bytes(bytes));
        assert!(
            !owned_path(odd),
            "a component that is not UTF-8 owns nothing"
        );
    }
}

/// The claim: a command that cannot be printed on one line in a code span is refused in
/// phase 1, and the default takes its place.
#[test]
fn an_unprintable_command_is_refused() {
    for bad in ["\"\"", "\"a\\nb\"", "\"a`b\""] {
        let text = format!(
            "[project]\nchecker-version = \"fixture\"\nname = \"p\"\ncomponents = []\ncommand = {bad}\n\n\
             [walk]\nskip-dirs = []\nskip-files = []\n"
        );
        let m = Manifest::parse(Path::new("/nowhere"), &text).expect("a declaration");
        assert!(
            matches!(
                kinds(&m).as_slice(),
                [ManifestFinding::UnprintableCommand { .. }]
            ),
            "{bad}"
        );
        assert_eq!(m.command(), "klarch", "{bad}");
    }
}

/// The claim: the command is the declared one, and `klarch` when none is declared.
#[test]
fn the_command_is_declared_or_the_binary_name() {
    assert_eq!(with_agents("").command(), "klarch");
    let text = "[project]\nchecker-version = \"fixture\"\nname = \"p\"\ncomponents = []\ncommand = \"cargo klarch\"\n\n\
                [walk]\nskip-dirs = []\nskip-files = []\n";
    let m = Manifest::parse(Path::new("/nowhere"), text).expect("a declaration");
    assert_eq!(m.command(), "cargo klarch");
}

/// A manifest whose `[project]` holds the given `checker-version` line, or none.
fn with_pin(line: &str) -> Result<Manifest, String> {
    let text = format!(
        "[project]\n{line}\nname = \"p\"\ncomponents = []\n\n\
         [walk]\nskip-dirs = []\nskip-files = []\n"
    );
    Manifest::parse(Path::new("/nowhere"), &text)
}

/// The claim: `[project] checker-version` reads a version and the two sentinels, and refuses
/// an absent key and a string of none of the three forms as a complaint on the key, which
/// `pin_complaint` finds, per `design@check@installed-binary-version-check`.
#[test]
fn the_checker_version_reads_three_forms_and_refuses_the_rest() {
    let read = |line: &str| with_pin(line).expect("a declaration");
    assert_eq!(
        read("checker-version = \"0.2.0\"").pin(),
        Some(&Pin::Version("0.2.0".to_string()))
    );
    assert_eq!(
        read("checker-version = \"10.0.1\"").pin(),
        Some(&Pin::Version("10.0.1".to_string()))
    );
    assert_eq!(
        read("checker-version = \"fixture\"").pin(),
        Some(&Pin::Fixture)
    );
    assert_eq!(
        read("checker-version = \"self\"").pin(),
        Some(&Pin::OwnBuild)
    );
    for good in ["\"fixture\"", "\"self\"", "\"0.0.0\""] {
        let m = read(&format!("checker-version = {good}"));
        assert!(m.complaints().is_empty(), "{good}: {:?}", m.complaints());
        assert!(m.pin_complaint().is_none(), "{good}");
    }
    let absent = read("");
    assert_eq!(absent.pin(), None);
    let complaint = absent.pin_complaint().expect("the key's complaint");
    assert_eq!(kind(complaint), ManifestFinding::PinAbsent);
    for bad in [
        "01.2.3",
        "0.2",
        "0.2.0-rc.1",
        "0.2.0+b",
        "v0.2.0",
        "latest",
        "",
        "1.2.3.4",
        "99999999999999999999.0.0",
    ] {
        let m = read(&format!("checker-version = \"{bad}\""));
        assert_eq!(m.pin(), None, "{bad}");
        let complaint = m.pin_complaint().expect("the key's complaint");
        assert_eq!(
            kind(complaint),
            ManifestFinding::PinNotAVersion {
                value: bad.to_string()
            },
            "{bad}"
        );
    }
}

/// The claim: a value of the key that is not a string fails the parse, as any mistyped key
/// does.
#[test]
fn a_checker_version_that_is_not_a_string_fails_the_parse() {
    for bad in [
        "checker-version = 1",
        "checker-version = true",
        "checker-version = [\"0.2.0\"]",
    ] {
        assert!(with_pin(bad).is_err(), "{bad}");
    }
}

#[test]
fn this_repository_declares_a_readable_manifest() {
    let m = Manifest::load(&this_project()).expect("the manifest");
    assert!(m.registers().by_name("design").is_some());
}

#[test]
fn the_component_at_the_root_exists_whether_or_not_anything_is_declared() {
    let m = declaring("");
    let components = m.components();
    assert_eq!(components.all().len(), 1);
    let root = &components.all()[0];
    assert!(root.is_root());
    // Named by the project, because it has no basename to be named by.
    assert_eq!(root.name, "a-project");
}

#[test]
fn a_dot_segment_is_dropped_from_every_declared_path() {
    // A dot-spelled `docs` and a plain one are one declaration: git lists neither a `.`
    // segment nor a trailing separator, and a row spelled with one matched nothing.
    let m = declaring_full(
        "\"./crates/./an-engine/\"",
        "[locations.papers]\npath = \"./docs/papers\"\nregisters = [\"issue\"]\n\n\
         [locations.here]\npath = \".\"\nregisters = [\"issue\"]\n\n",
        "[\"./build\"]",
        "[\"docs/./index.md\"]",
        "[\"./vendor/\"]",
        "[\"./notes/x.md\"]",
    );
    // `.` is the root, spelled the way the root component spells it, and the root is a
    // component already: the one complaint, and the location is no anchor.
    assert_eq!(
        kinds(&m),
        [ManifestFinding::AnchorAtRoot {
            anchor: location("here", "")
        }]
    );
    let components = m.components();
    assert_eq!(components.all()[1].path, PathBuf::from("crates/an-engine"));
    assert_eq!(components.all()[1].name, "an-engine");
    assert_eq!(m.locations()["papers"].path, PathBuf::from("docs/papers"));
    assert!(!m.locations().contains_key("here"));
    assert_eq!(m.walk().skip_dirs, vec![PathBuf::from("build")]);
    assert_eq!(m.walk().skip_files, vec![PathBuf::from("docs/index.md")]);
    assert_eq!(m.walk().exclude, vec![PathBuf::from("vendor")]);
}

#[test]
fn the_refused_anchor_is_the_deeper_one_whatever_the_declaration_order() {
    // `a` is declared first and sits inside `b`'s issue directory. Judged in declaration
    // order `a` would be accepted and `b` refused for holding `a`'s home; judged
    // shallowest first, `b` stands and `a` is the one refused.
    let m = declaring_full(
        "",
        "[locations.a]\npath = \"notes/open-issues/x\"\nregisters = [\"issue\"]\n\n\
         [locations.b]\npath = \"notes\"\nregisters = [\"issue\"]\n\n",
        "[]",
        "[]",
        "[]",
        "[]",
    );
    assert_eq!(
        kinds(&m),
        [ManifestFinding::AnchorInHome {
            inner: location("a", "notes/open-issues/x"),
            register: "issue".to_string(),
            home: PathBuf::from("notes/open-issues"),
            outer: "b".to_string(),
        }]
    );
    assert!(m.locations().contains_key("b"));
    assert!(!m.locations().contains_key("a"));
}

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

/// The claim: every kind name is refused as the name of a Component, a location or the
/// project, and a harness kind's name as a register's, per
/// `design@model@kind-names-refused-as-anchors`. Mutation checked: deleting the anchor
/// refusal accepts the component `parts/design`.
#[test]
fn a_kind_name_is_refused_for_every_anchor_and_a_harness_kind_for_a_register() {
    let m = declaring_full(
        "\"parts/design\", \"parts/skill\"",
        "[registers.agent]\nscope = \"opt-in\"\nshape = \"file\"\n\n\
         [registers.note]\nscope = \"opt-in\"\nshape = \"file\"\n\n\
         [locations.primer]\npath = \"papers\"\nregisters = [\"issue\"]\n\n\
         [locations.note]\npath = \"notes\"\nregisters = [\"issue\"]\n\n",
        "[]",
        "[]",
        "[]",
        "[]",
    );
    let kinds = kinds(&m);
    for anchor in [
        component_row("parts/design", "parts/design"),
        component_row("parts/skill", "parts/skill"),
        location("primer", "papers"),
        location("note", "notes"),
    ] {
        let name = anchor.name.clone();
        assert!(
            kinds.contains(&ManifestFinding::KindAnchorName { anchor }),
            "{name}: {kinds:#?}"
        );
    }
    assert!(
        kinds.contains(&ManifestFinding::HarnessKindRegister {
            name: "agent".to_string()
        }),
        "{kinds:#?}"
    );
    assert!(m.registers().by_name("agent").is_none());
    assert!(m.registers().by_name("note").is_some());
}

/// The same refusals under `harness = []`: the kind names are the tool's words, whatever the
/// harness. Mutation checked: refusing the harness kinds only under `claude` accepts them.
#[test]
fn a_kind_name_is_refused_under_no_harness_too() {
    let m = declaring_full(
        "\"parts/skill\"",
        "[agents]\nharness = []\n\n[registers.agent]\nscope = \"opt-in\"\nshape = \"file\"\n\n",
        "[]",
        "[]",
        "[]",
        "[]",
    );
    let kinds = kinds(&m);
    assert!(
        kinds.contains(&ManifestFinding::KindAnchorName {
            anchor: component_row("parts/skill", "parts/skill")
        }),
        "{kinds:#?}"
    );
    assert!(
        kinds.contains(&ManifestFinding::HarnessKindRegister {
            name: "agent".to_string()
        }),
        "{kinds:#?}"
    );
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

#[test]
fn a_location_named_register_is_refused_as_a_kind_name() {
    // The claim, per `design@model@kind-names-refused-as-anchors`: `register` is a kind's
    // name, so an anchor of that name would be shadowed in a reference's head.
    let m = declaring_full(
        "",
        "[locations.register]\npath = \"notes\"\nregisters = [\"issue\"]\n\n",
        "[]",
        "[]",
        "[]",
        "[]",
    );
    assert_eq!(
        kinds(&m),
        [ManifestFinding::KindAnchorName {
            anchor: location("register", "notes")
        }]
    );
}

#[test]
fn a_location_carrying_two_registers_at_one_directory_keeps_the_first_named() {
    let m = declaring_full(
        "",
        "[registers.note]\nscope = \"opt-in\"\nshape = \"file\"\ndir = \"open-issues\"\n\n\
         [locations.papers]\npath = \"papers\"\nregisters = [\"issue\", \"note\"]\n\n",
        "[]",
        "[]",
        "[]",
        "[]",
    );
    assert_eq!(
        kinds(&m),
        [ManifestFinding::LocationRegistersShareDir {
            location: "papers".to_string(),
            register: "note".to_string(),
            other: "issue".to_string(),
            dir: "open-issues".to_string(),
        }]
    );
    assert_eq!(m.locations()["papers"].registers, vec!["issue".to_string()]);
}

// The refusal is `design@model@anchor-names-unique`.
#[test]
fn two_anchors_sharing_a_name_keep_the_first_declared() {
    let m = declaring("\"a/widget\", \"b/widget\"");
    assert_eq!(
        kinds(&m),
        [ManifestFinding::AnchorNameTaken {
            first: component_row("a/widget", "a/widget"),
            second: component_row("b/widget", "b/widget"),
        }]
    );
    let components = m.components();
    let paths: Vec<&Path> = components.all().iter().map(|c| c.path.as_path()).collect();
    assert_eq!(paths, vec![Path::new(""), Path::new("a/widget")]);
}

/// The claim: an empty segment of a declared path is dropped with no complaint, as a `.` segment
/// is, so `a//b` and `a/b` are one declaration, per `design@model@git-supplies-the-walk`.
/// Mutations checked, each caught: in `normalise_one`, `    *path = out;` made
/// `    if !path.to_string_lossy().contains("//") { *path = out; }`, which keeps the segment; and
/// made `    if path.to_string_lossy().contains("//") { return false; } *path = out;`, which
/// refuses the row with no complaint.
#[test]
fn an_empty_segment_of_a_declared_path_is_dropped_with_no_complaint() {
    let mut complaints = Vec::new();
    let mut path = PathBuf::from("a//b");
    assert!(normalise_one(
        "[walk] skip-dirs",
        &mut path,
        &mut complaints
    ));
    // Compared as text: `Path` equality compares components, which hold no empty segment, so
    // `Path::new("a//b") == Path::new("a/b")` holds whether or not the segment was dropped. The
    // text is spelled with `/`, since the path is built again with the system's separator.
    assert_eq!(crate::finding::slashed(&path), "a/b");
    assert!(complaints.is_empty(), "{complaints:?}");
}

#[test]
fn a_parent_segment_or_an_absolute_path_is_a_complaint_and_the_row_is_dropped() {
    // What such a row names depends on where the manifest sits, not on the tree, and
    // the nesting check would read `..` as one more segment of the path.
    let m = declaring_full(
        "\"crates/../crates/an-engine\", \"tools/a-tool\"",
        "[locations.up]\npath = \"docs/../docs\"\nregisters = [\"issue\"]\n\n",
        "[\"/build\"]",
        "[\"../x.md\"]",
        "[\"/vendor\"]",
        "[\"../y.md\"]",
    );
    // The `[ext] files` row belongs to an extension's table, which is the extension's to
    // normalise; the manifest keeps the table as written.
    let refused = |list: &str, path: &str, why| ManifestFinding::PathRefused {
        list: list.to_string(),
        path: PathBuf::from(path),
        why,
    };
    assert_eq!(
        kinds(&m),
        [
            refused(
                "[project] components",
                "crates/../crates/an-engine",
                PathRefusal::ParentSegment
            ),
            refused(
                "[locations.up] path",
                "docs/../docs",
                PathRefusal::ParentSegment
            ),
            refused(
                "[walk] skip-dirs",
                "/build",
                PathRefusal::NotProjectRelative
            ),
            refused("[walk] skip-files", "../x.md", PathRefusal::ParentSegment),
            refused("[walk] exclude", "/vendor", PathRefusal::NotProjectRelative),
        ]
    );
    let components = m.components();
    let names: Vec<&str> = components.all().iter().map(|c| c.name.as_str()).collect();
    assert_eq!(
        names,
        vec!["a-project", "a-tool"],
        "the refused row is gone"
    );
    assert!(m.locations().is_empty());
    assert!(m.walk().skip_dirs.is_empty());
}

#[test]
fn a_declared_component_is_named_by_the_basename_of_its_path() {
    let m = declaring("\"crates/an-engine\", \"tools/a-tool\"");
    let components = m.components();
    let names: Vec<&str> = components.all().iter().map(|c| c.name.as_str()).collect();
    // The root first, then declaration order.
    assert_eq!(names, vec!["a-project", "an-engine", "a-tool"]);
}

#[test]
fn a_document_belongs_to_the_deepest_component_that_holds_it() {
    // Nested on purpose: first-match would give the outer component the inner one's
    // documents, and every slug defined inside the inner one would then answer to the
    // wrong name.
    let m = declaring("\"crates\", \"crates/an-engine\"");
    let components = m.components();
    let owner = |p: &str| components.owning(Path::new(p)).name.clone();
    assert_eq!(owner("crates/an-engine/docs/design.md"), "an-engine");
    assert_eq!(owner("crates/other/docs/design.md"), "crates");
    // Under no declared component: the root's, which is the fallback rather than a case.
    assert_eq!(owner("docs/design.md"), "a-project");
    assert_eq!(owner("README.md"), "a-project");
}

#[test]
fn a_component_is_found_by_the_name_a_reference_spells() {
    let m = declaring("\"crates/an-engine\"");
    let components = m.components();
    assert_eq!(
        components.by_name("an-engine").map(|c| c.path.clone()),
        Some(PathBuf::from("crates/an-engine"))
    );
    assert!(components.by_name("a-project").is_some_and(|c| c.is_root()));
    assert!(
        components.by_name("crates").is_none(),
        "the path is not the name"
    );
}

#[test]
fn the_built_in_registers_exist_before_anything_is_declared() {
    let m = declaring("");
    let names: Vec<&str> = m
        .registers()
        .all()
        .iter()
        .map(|r| r.name.as_str())
        .collect();
    assert_eq!(
        names,
        vec![
            "design",
            "goal",
            "principle",
            "tripwire",
            "rejected",
            "issue",
            "spec",
            "milestone",
            "thread",
            "argument",
            "criterion",
            "acceptance"
        ]
    );
    // The item registers read the level-three headings of one section each.
    let thread = m
        .registers()
        .by_name("thread")
        .expect("the thread register");
    assert_eq!(
        (thread.shape, thread.scope, thread.level),
        (Shape::Section, Scope::OptIn, Some(3))
    );
    assert_eq!(thread.section.as_deref(), Some("Threads"));
    // The plan registers are carried by the plan anchors alone, so no component owes them.
    let spec = m.registers().by_name("spec").expect("the spec register");
    assert_eq!(
        (spec.shape, spec.scope),
        (Shape::Plan(PlanKind::Spec), Scope::OptIn)
    );
    assert_eq!(spec.dir, "specs");
    let milestone = m
        .registers()
        .by_name("milestone")
        .expect("the milestone register");
    assert_eq!(
        (milestone.shape, milestone.scope),
        (Shape::Plan(PlanKind::Milestone), Scope::OptIn)
    );
    assert_eq!(milestone.dir, "milestones");
    assert!(m.plans());
    let issue = m.registers().by_name("issue").expect("the issue register");
    assert_eq!(issue.shape, Shape::File);
    assert_eq!(issue.dir, "open-issues");
    assert_eq!(issue.sections, vec!["Summary", "Details"]);
    assert_eq!(issue.kinds, ISSUE_KINDS);
    assert_eq!(
        m.registers()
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

/// A register declaration, folded into the built-in registers.
fn with_registers(body: &str) -> Manifest {
    let text = format!(
        "[project]\nchecker-version = \"fixture\"\nname = \"a-project\"\ncomponents = []\n\n\
         {body}\n\
         [walk]\nskip-dirs = []\nskip-files = []\n\n\
         "
    );
    Manifest::parse(Path::new("/nowhere"), &text).expect("a declaration")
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
    let m = declaring("");
    let level = |name: &str| m.registers().by_name(name).expect("a register").level;
    assert_eq!(level("design"), Some(3));
    assert_eq!(level("goal"), Some(2));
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

#[test]
fn a_location_declares_its_path_and_the_registers_it_carries() {
    let m =
        with_registers("[locations.agent-config]\npath = \".claude\"\nregisters = [\"issue\"]\n");
    let l = m.locations().get("agent-config").expect("the location");
    assert_eq!(l.path, PathBuf::from(".claude"));
    assert_eq!(l.registers, vec!["issue"]);
}

#[test]
fn the_walk_up_finds_the_root_from_below_it() {
    let root = this_project();
    let deep = root.join("crates/check/src");
    assert_eq!(Manifest::find(&deep).expect("a manifest").root(), root);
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
         carries = [\"note\", \"nothing\", \"design\", \"shared\", \"spec\", \"other\"]\n"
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
            refused("spec", CarriedRefusal::BuiltIn),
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
    let m = with_registers("[registers.milestone]\ncarries = [\"design\"]\n");
    assert!(
        kinds(&m).contains(&ManifestFinding::PlanRegisterDeclared {
            register: "milestone".to_string()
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
    let milestone = m
        .registers()
        .by_name(MILESTONE_REGISTER)
        .expect("milestone");
    assert_eq!(
        milestone.carries,
        [
            SPEC_REGISTER,
            "thread",
            "argument",
            "criterion",
            "acceptance"
        ]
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
/// `principle@finding-names-the-repair`.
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

/// The claim: an anchor name no reference can spell is repaired where the name comes from:
/// the project's name, a component's directory, a location's table; and a component row that
/// spells the root, `.` or an empty string, is deleted, since its name is empty and no rename
/// of it is possible, the row shown as the manifest writes it, `""` for the empty string.
/// Mutations checked, each caught: in the arm of `UnspellableAnchorName` of
/// `ManifestFinding::texts`, `anchor.is_component() && anchor.name.is_empty()` made `false`, so
/// the row `.` is told to rename its directory; the row shown by its normalised path, so it shows
/// as an empty span.
#[test]
fn an_anchor_name_no_reference_can_spell_is_repaired_where_it_is_declared() {
    let parse = |name: &str, components: &str, extra: &str| {
        Manifest::parse(
            Path::new("/nowhere"),
            &format!(
                "[project]\nchecker-version = \"fixture\"\nname = \"{name}\"\n\
                 components = [{components}]\n\n{extra}\
                 [walk]\nskip-dirs = []\nskip-files = []\n"
            ),
        )
        .expect("a declaration")
    };
    let spelled = |m: &Manifest| -> Vec<(String, String)> {
        m.complaints()
            .iter()
            .filter(|f| matches!(kind(f), ManifestFinding::UnspellableAnchorName { .. }))
            .map(texts)
            .collect()
    };
    for (row, shown) in [("\".\"", "."), ("\"./\"", "./"), ("\"\"", "\"\"")] {
        let found = spelled(&parse("a-project", row, ""));
        assert_eq!(
            found,
            [(
                format!(
                    "[project] components row `{shown}` spells the project's root, so it gives \
                     the anchor no name, which cannot be spelled in a reference"
                ),
                "delete the row; it spells the project's root, which is a component already"
                    .to_string()
            )],
            "{row}"
        );
    }
    let found = spelled(&parse("a-project", "\"crates/my engine\"", ""));
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(
        found[0].1,
        "rename the directory and its row, its last segment in letters, digits, `.`, `-` \
         and `_`"
    );
    let found = spelled(&parse(
        "a-project",
        "",
        "[locations.\"side notes\"]\npath = \"notes\"\nregisters = [\"issue\"]\n\n",
    ));
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(
        found[0].1,
        "rename the table, in letters, digits, `.`, `-` and `_`"
    );
    let found = spelled(&parse("a project", "", ""));
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(
        found[0].1,
        "rename the project in [project] name, in letters, digits, `.`, `-` and `_`"
    );
}

/// The claim: a complaint that names a location's table prints its key as TOML writes it, quoted
/// where the key is no bare key, so `"a b"` is not printed `[locations.a b]`, which TOML does not
/// read, nor `"a.b"` printed `[locations.a.b]`, a nested table; a bare key stays bare. Mutations
/// checked, each caught: in `toml_key`, `let bare = !key.is_empty()` made
/// `let bare = true || !key.is_empty()`; and `.all(|c| c.is_ascii_alphanumeric() || c == '-'`
/// made `.all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-'`.
#[test]
fn a_location_key_is_printed_as_toml_writes_it() {
    let m = declaring_full(
        "",
        "[locations.\"a b\"]\npath = \"one\"\nregisters = [\"nothing\"]\n\n\
         [locations.\"a.b\"]\npath = \"two\"\nregisters = [\"nothing\"]\n\n\
         [locations.plain]\npath = \"three\"\nregisters = [\"nothing\"]\n\n",
        "[]",
        "[]",
        "[]",
        "[]",
    );
    let carries: Vec<String> = m
        .complaints()
        .iter()
        .filter(|f| matches!(kind(f), ManifestFinding::LocationUnknownRegister { .. }))
        .map(|f| texts(f).0)
        .collect();
    assert_eq!(
        carries,
        [
            "[locations.\"a b\"] carries `nothing`, which is no register",
            "[locations.\"a.b\"] carries `nothing`, which is no register",
            "[locations.plain] carries `nothing`, which is no register",
        ]
    );
}

/// The claim: an empty anchor name is stated in words at each declaration site, with why that
/// site gives none, and only a components row is told that it spells the project's root: the
/// project's name `""` is empty, and a location's key `""`, shown as `[locations.""]`, is an empty
/// key: a claim of the text the kind renders from its anchor. Mutations checked, each caught: in
/// the arm of `UnspellableAnchorName` of `ManifestFinding::texts`, the empty name's
/// `let why = if anchor.is_root() {` made `let why = if false {`, and its
/// `} else if anchor.is_component() {` made `} else if true {`; and in `Anchor::declared_at`,
/// `Declaration::Location => keyed_table("locations", &self.name),` made
/// `Declaration::Location => format!("[locations.{}]", self.name),`.
#[test]
fn an_empty_anchor_name_is_stated_in_words_where_it_is_declared() {
    let spelled = |name: &str, extra: &str| -> Vec<String> {
        Manifest::parse(
            Path::new("/nowhere"),
            &format!(
                "[project]\nchecker-version = \"fixture\"\nname = \"{name}\"\n\
                 components = []\n\n{extra}[walk]\nskip-dirs = []\nskip-files = []\n"
            ),
        )
        .expect("a declaration")
        .complaints()
        .iter()
        .filter(|f| matches!(kind(f), ManifestFinding::UnspellableAnchorName { .. }))
        .map(|f| texts(f).0)
        .collect()
    };
    assert_eq!(
        spelled("", ""),
        ["[project] name is empty, so it gives the anchor no name, which cannot be spelled in a \
          reference"]
    );
    assert_eq!(
        spelled(
            "a-project",
            "[locations.\"\"]\npath = \"notes\"\nregisters = [\"issue\"]\n\n"
        ),
        [
            "[locations.\"\"] is an empty key, so it gives the anchor no name, which cannot be \
          spelled in a reference"
        ]
    );
}

/// The claim: every refused `[project] components` row is shown as the manifest writes it, a
/// row normalising changed included, `./issue` and `plans/`, and a row refused before the row
/// that spells the root leaves that row shown as written, since each row carries its own text.
/// Mutation checked: in `Anchor::declared_at`,
/// `format!("[project] components row `{shown}`")` made
/// `format!("[project] components row `{}`", slashed(&self.path))`; caught. The row
/// refused first, `../x`, is a regression guard of the shape: a list of written rows kept beside
/// the directories, filled for the refused rows too, showed `../x` for `.`, a state
/// `ComponentRow` leaves no list to reach.
#[test]
fn every_refused_components_row_is_shown_as_written() {
    let whats = |components: &str| -> Vec<String> {
        Manifest::parse(
            Path::new("/nowhere"),
            &format!(
                "[project]\nchecker-version = \"fixture\"\nname = \"a-project\"\n\
                 components = [{components}]\n\n[walk]\nskip-dirs = []\nskip-files = []\n"
            ),
        )
        .expect("a declaration")
        .complaints()
        .iter()
        .map(|f| texts(f).0)
        .collect()
    };
    assert_eq!(
        whats("\"./issue\", \"plans/\""),
        [
            "[project] components row `./issue` gives the anchor the name `issue`, which is the \
             name of a kind",
            "[project] components row `plans/` gives the anchor the reserved name `plans`",
        ]
    );
    assert_eq!(
        whats("\"../x\", \".\""),
        [
            "`../x` in [project] components spells a `..` segment",
            "[project] components row `.` spells the project's root, so it gives the anchor no \
             name, which cannot be spelled in a reference",
        ]
    );
}

/// The claim: an anchor refused for a reserved word, a kind's name or a name another anchor
/// already wears is renamed where its name is declared, the project's name, a Component's
/// directory and its row, or a location's table, and a shared name names the rename of each
/// of the two anchors.
#[test]
fn a_refused_anchor_name_is_renamed_where_it_is_declared() {
    let actions = |name: &str, components: &str, extra: &str| -> Vec<(String, String)> {
        Manifest::parse(
            Path::new("/nowhere"),
            &format!(
                "[project]\nchecker-version = \"fixture\"\nname = \"{name}\"\n\
                 components = [{components}]\n\n{extra}\
                 [walk]\nskip-dirs = []\nskip-files = []\n"
            ),
        )
        .expect("a declaration")
        .complaints()
        .iter()
        .map(texts)
        .collect()
    };
    let reserved = "this word is reserved by the tool";
    let kind = "a reference's first segment is read as a kind before an anchor, so an anchor \
                of this name could not be told apart from the kind";
    let cases = [
        (
            actions("elsewhere", "", ""),
            format!("rename the project in [project] name; {reserved}"),
        ),
        (
            actions("a-project", "\"parts/elsewhere\"", ""),
            format!(
                "rename the directory `parts/elsewhere` and its row in [project] components; \
                 {reserved}"
            ),
        ),
        (
            actions(
                "a-project",
                "",
                "[locations.elsewhere]\npath = \"notes\"\nregisters = [\"issue\"]\n\n",
            ),
            format!("rename the table [locations.elsewhere]; {reserved}"),
        ),
        (
            actions("design", "", ""),
            format!("rename the project in [project] name; {kind}"),
        ),
        (
            actions("a-project", "\"parts/design\"", ""),
            format!(
                "rename the directory `parts/design` and its row in [project] components; \
                 {kind}"
            ),
        ),
        (
            actions(
                "a-project",
                "",
                "[locations.design]\npath = \"notes\"\nregisters = [\"issue\"]\n\n",
            ),
            format!("rename the table [locations.design]; {kind}"),
        ),
        (
            actions("widget", "\"parts/widget\"", ""),
            "rename the project in [project] name or the directory `parts/widget` and its \
             row in [project] components; a reference names its anchor by that one word, so \
             two of them cannot share it"
                .to_string(),
        ),
        (
            actions(
                "a-project",
                "\"parts/widget\"",
                "[locations.widget]\npath = \"notes\"\nregisters = [\"issue\"]\n\n",
            ),
            "rename the table [locations.widget] or the directory `parts/widget` and its row \
             in [project] components; a reference names its anchor by that one word, so two \
             of them cannot share it"
                .to_string(),
        ),
    ];
    for (found, action) in cases {
        assert_eq!(found.len(), 1, "{found:#?}");
        assert_eq!(found[0].1, action, "{}", found[0].0);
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

#[test]
fn a_directory_outside_any_project_is_an_error_and_says_what_is_missing() {
    let e = Manifest::find(Path::new("/")).expect_err("no project at /");
    assert!(e.contains(MANIFEST_NAME), "{e}");
}

/// The claim: the typed walk tells no manifest from a manifest that cannot be read. With no
/// manifest at or above the start, a directory named like the manifest included, it answers
/// `NotFound`, whose text is the text `find` gives; a manifest that does not parse, a directory
/// whose entries cannot be read, and a link at the manifest's path whose target lies behind such a
/// directory answer `Unreadable`, whose text names the path asked and the reason, and `find` gives
/// the same text. Mutations checked, in `find_typed`: the arm
/// `Err(e) if holds_no_manifest(&path, &e) => {}` made `Err(_) => {}`, which walks past
/// the unreadable directory; `Ok(meta) if meta.is_file()` made `Ok(_)`, which loads the directory;
/// `return Err(FindError::Unreadable(format!("{}: {e}", path.display())));` made
/// `return Err(FindError::Unreadable(format!("{e}")));`, which drops the path; and in
/// `holds_no_manifest`, its arm `std::io::ErrorKind::PermissionDenied => false,` removed, which
/// walks past the link; each caught.
#[test]
fn the_typed_walk_tells_no_manifest_from_one_that_cannot_be_read() {
    let scratch =
        tempfile::TempDir::with_prefix("klarch-manifest-find-typed-").expect("a scratch directory");
    let dir = scratch.path();
    let empty = dir.join("empty");
    std::fs::create_dir_all(empty.join(MANIFEST_NAME)).expect("a directory named like it");
    let found = Manifest::find_typed(&empty).expect_err("no manifest");
    assert_eq!(
        found,
        FindError::NotFound {
            start: empty.clone()
        }
    );
    assert_eq!(
        found.to_string(),
        Manifest::find(&empty).expect_err("no manifest")
    );
    assert!(found.to_string().contains(MANIFEST_NAME), "{found}");

    let broken = dir.join("broken");
    std::fs::create_dir_all(&broken).expect("a directory");
    std::fs::write(broken.join(MANIFEST_NAME), "[walk\n").expect("a manifest");
    let found = Manifest::find_typed(&broken).expect_err("unreadable");
    assert!(matches!(found, FindError::Unreadable(_)), "{found:?}");
    assert_eq!(
        found.to_string(),
        Manifest::find(&broken).expect_err("unreadable")
    );

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let shut = dir.join("shut");
        let below = shut.join("below");
        std::fs::create_dir_all(&below).expect("a directory");
        // A link at the manifest's path whose target lies behind the shut directory.
        let linked = dir.join("linked");
        std::fs::create_dir_all(&linked).expect("a directory");
        std::os::unix::fs::symlink(below.join(MANIFEST_NAME), linked.join(MANIFEST_NAME))
            .expect("a link");
        std::fs::set_permissions(&shut, std::fs::Permissions::from_mode(0o000))
            .expect("the directory shut");
        let found = Manifest::find_typed(&below);
        let through_link = Manifest::find_typed(&linked);
        // A user that every permission admits, as root, reads through the shut directory.
        let denied = std::fs::metadata(shut.join(MANIFEST_NAME))
            .is_err_and(|e| e.kind() == std::io::ErrorKind::PermissionDenied);
        std::fs::set_permissions(&shut, std::fs::Permissions::from_mode(0o755))
            .expect("the directory opened again");
        if denied {
            let Err(FindError::Unreadable(why)) = found else {
                panic!("{found:?}");
            };
            let path = below.join(MANIFEST_NAME).display().to_string();
            assert!(why.starts_with(&format!("{path}: ")), "{why}");
            assert!(
                matches!(through_link, Err(FindError::Unreadable(_))),
                "{through_link:?}"
            );
        }
    }
}

/// The claim: the walk goes past every path that holds no manifest to the manifest above it: a
/// directory named like the manifest, a start that is a file or lies under one, and, where the
/// system has symbolic links, a link at the manifest's path that is dangling or loops on itself;
/// and a relative start walks up from its absolute form, past its own first component. Mutations
/// checked, in `find_typed`: `Ok(_) => {}` made
/// `Ok(_) => return Err(FindError::NotFound { start: start.clone() }),`, which stops at the
/// directory named like the manifest; the arm of `std::io::ErrorKind::NotADirectory` removed from
/// `holds_no_manifest`, which stops at the file; its last arm made `_ => { let _ = path; false }`,
/// which stops at the loop; and `std::path::absolute(start)` made `Ok::<_, std::io::Error>(start.to_path_buf())`,
/// which stops at the relative start's first component; each caught.
#[test]
fn the_walk_goes_past_what_holds_no_manifest_to_the_one_above() {
    let scratch =
        tempfile::TempDir::with_prefix("klarch-manifest-walk-past-").expect("a scratch directory");
    let proj = scratch.path().join("proj");
    std::fs::create_dir_all(&proj).expect("a directory");
    let text = std::fs::read_to_string(
        this_project()
            .join("crates/testing/tests/projects/minimal")
            .join(MANIFEST_NAME),
    )
    .expect("the mock's manifest");
    std::fs::write(proj.join(MANIFEST_NAME), text).expect("a manifest");
    std::fs::write(proj.join("README.md"), "# proj\n").expect("a file");
    std::fs::create_dir_all(proj.join("named").join(MANIFEST_NAME))
        .expect("a directory named like it");
    // Extended below where the system has symbolic links alone.
    #[cfg_attr(not(unix), allow(unused_mut))]
    let mut starts = vec![
        proj.join("named"),
        proj.join("README.md"),
        proj.join("README.md").join("below"),
    ];
    #[cfg(unix)]
    {
        for (dir, target) in [("loop", MANIFEST_NAME), ("dangling", "nowhere")] {
            std::fs::create_dir_all(proj.join(dir).join("deeper")).expect("a directory");
            std::os::unix::fs::symlink(target, proj.join(dir).join(MANIFEST_NAME)).expect("a link");
            starts.push(proj.join(dir).join("deeper"));
        }
    }
    for start in starts {
        match Manifest::find_typed(&start) {
            Ok(found) => assert_eq!(found.root(), proj, "from {}", start.display()),
            Err(e) => panic!("from {}: {e:?}", start.display()),
        }
    }

    // Unit tests run in the crate's directory, two levels below this project's root.
    let canonical = |p: &Path| p.canonicalize().expect("a directory that exists");
    for relative in [".", "src"] {
        let found = Manifest::find_typed(Path::new(relative)).expect("this project");
        assert_eq!(
            canonical(found.root()),
            canonical(&this_project()),
            "{relative}"
        );
    }
}

#[test]
fn an_unknown_key_is_rejected_rather_than_ignored() {
    // A misspelled key that parsed and did nothing would be an exclusion silently not
    // applied, which is the failure mode this whole file exists to make impossible.
    let scratch = tempfile::TempDir::with_prefix("klarch-manifest-unknown-key-")
        .expect("a scratch directory");
    let dir = scratch.path();
    std::fs::write(dir.join(MANIFEST_NAME), "[walk]\nsuffix = []\n").expect("write");
    let e = Manifest::load(dir).expect_err("unknown key");
    assert!(e.contains("suffix"), "{e}");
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
