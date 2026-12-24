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
        .find(|dir| dir.join(MANIFEST_NAME).is_file())
        .expect("the checkout contains the project manifest")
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
        "[project]\nhandbook = 'v1'\nchecker-version = \"fixture\"\nname = \"a-project\"\ncomponents = [{components}]\n\n\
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
    assert!(with_project(
        "base = \"origin/main\"",
        "[commits]\nrefuse-branch-shas = true\n"
    )
    .refuses_branch_shas());
    let text = "[project]\nhandbook = 'v1'\nchecker-version = \"fixture\"\nname = \"p\"\ncomponents = []\n\n[commits]\nno-such-key = true\n\n\
                [walk]\nskip-dirs = []\nskip-files = []\n";
    assert!(Manifest::parse(Path::new("/nowhere"), text).is_err());
}

/// The claim: `[history]` is a built-in table, which
/// holds no key and refuses every key; a manifest holding it passes phase 1
/// with no extension claiming it; and an extension that registers a table of that name is told it
/// is missing. Mutation checked, in `Declared`: `#[serde(skip)]` put before
/// `history: Option<HistoryDecl>,`, which reads the table into `tables`; caught.
#[test]
fn the_history_table_is_built_in_and_holds_no_key() {
    use crate::contribution::{contribute, Contribution};
    let mut declared = with_agents("[history]\n");
    let claims = |tables| Contribution {
        tables,
        complaints: Vec::new(),
        paths: Vec::new(),
        generated: Vec::new(),
    };
    contribute(&mut declared, claims(Vec::new()));
    assert!(declared.complaints().is_empty(), "{:?}", kinds(&declared));
    let mut claimed = with_agents("[history]\n");
    contribute(&mut claimed, claims(vec!["history"]));
    assert_eq!(
        kinds(&claimed),
        [ManifestFinding::MissingExtensionTable {
            key: "history".to_string()
        }]
    );
    let text = "[project]\nhandbook = 'v1'\nchecker-version = \"fixture\"\nname = \"p\"\ncomponents = []\n\n\
                [history]\nno-such-key = \"main\"\n\n\
                [walk]\nskip-dirs = []\nskip-files = []\n";
    assert!(Manifest::parse(Path::new("/nowhere"), text).is_err());
}

// A project that has just moved its pin from 0.12 has to be able to print the changelog.
#[test]
fn the_keys_that_0_12_read_are_complaints_and_the_manifest_is_read() {
    let declared = with_agents(
        "[history]\nbase = \"origin/main\"\n\n[registers.trial]\nscope = \"component\"\n\
         shape = \"file\"\ndir = \"trials\"\nsearch-whole-for = [\"a\"]\n",
    );
    let register = "trial".to_string();
    let found = kinds(&declared);
    assert!(
        found.contains(&ManifestFinding::RetiredHistoryBase),
        "{found:?}"
    );
    assert!(
        found.contains(&ManifestFinding::RetiredSearchWholeFor { register }),
        "{found:?}"
    );
    assert_eq!(declared.base(), None);
}

/// A manifest whose `[project]` table holds `extra` beside its required keys.
fn with_project(extra: &str, tables: &str) -> Manifest {
    let text = format!(
        "[project]\nhandbook = 'v1'\nchecker-version = \"fixture\"\nname = \"p\"\ncomponents = []\n{extra}\n\
         {tables}\n[walk]\nskip-dirs = []\nskip-files = []\n"
    );
    Manifest::parse(Path::new("/nowhere"), &text).expect("a declaration")
}

/// The claim: `[project] base` is what `Manifest::base` answers, absent where the key is;
/// `[commits] refuse-branch-shas = true` with no base is the complaint `BranchShasWithoutBase`,
/// which a base, or the option off, removes, and which turns the option off in the configuration;
/// and a base that is empty, opens with `-` or holds whitespace is the complaint `UnusableBase`,
/// which removes it, per `design@check@branch-shas-are-refused` and
/// `design@model@a-wrong-declaration-is-a-finding`. Mutations checked, in `resolve_base`:
/// `if refuses && declared.project.base.is_none()` made `if refuses`; caught. The push of
/// `BranchShasWithoutBase` removed; caught. `commits.refuse_branch_shas = false;` removed; caught.
/// `|| base.starts_with('-')` removed; caught. `declared.project.base = None;` removed; caught.
#[test]
fn the_base_is_a_project_key_and_the_branch_sha_option_needs_it() {
    assert_eq!(with_project("", "").base(), None);
    let based = with_project("base = \"origin/main\"", "");
    assert_eq!(based.base(), Some("origin/main"));
    assert!(based.complaints().is_empty(), "{:?}", kinds(&based));
    let on = "[commits]\nrefuse-branch-shas = true\n";
    assert_eq!(
        kinds(&with_project("", on)),
        [ManifestFinding::BranchShasWithoutBase]
    );
    let both = with_project("base = \"origin/main\"", on);
    assert!(both.complaints().is_empty(), "{:?}", kinds(&both));
    let off = with_project("", "[commits]\nrefuse-branch-shas = false\n");
    assert!(off.complaints().is_empty(), "{:?}", kinds(&off));
    assert!(
        !with_project("", on).refuses_branch_shas(),
        "a refused option is off"
    );
    for bad in ["\"\"", "\"-x\"", "\" origin/main\"", "\"origin main\""] {
        let unusable = with_project(&format!("base = {bad}"), on);
        assert_eq!(unusable.base(), None, "{bad}");
        assert_eq!(
            kinds(&unusable),
            [
                ManifestFinding::UnusableBase {
                    base: bad.trim_matches('"').to_string()
                },
                ManifestFinding::BranchShasWithoutBase
            ],
            "{bad}"
        );
    }
}

/// The claim: without an `[agents]` table the project serves `claude`, whose installed files are
/// then ours; `harness = []` drops both. Mutation: ignoring the harness in `installed_suite` fails
/// the empty case.
#[test]
fn an_installation_is_read_only_under_the_claude_harness() {
    let default = with_agents("");
    assert!(default.serves_claude());
    assert!(default.owned(Path::new(".claude/agents/knowledge-architect-a.md")));
    let none = with_agents("[agents]\nharness = []\n");
    assert!(!none.serves_claude());
    assert!(!none.owned(Path::new(".claude/agents/knowledge-architect-a.md")));
}

/// A worker is enabled by membership. Only Claude is implicit, and only
/// its selection carries the installed namespace.
/// Mutation probe makes an absent table enable Codex.
#[test]
fn worker_selection_is_independent_of_claude_files() {
    assert!(!with_agents("").harnesses().contains(&"codex"));
    for (list, claude, codex) in [
        ("[]", false, false),
        (r#"["claude"]"#, true, false),
        (r#"["codex"]"#, false, true),
        (r#"["claude", "codex"]"#, true, true),
        (r#"["codex", "claude"]"#, true, true),
    ] {
        let m = with_agents(&format!("[agents]\nharness = {list}\n"));
        assert!(kinds(&m).is_empty(), "{list}");
        assert_eq!(
            (m.serves_claude(), m.harnesses().contains(&"codex")),
            (claude, codex),
            "{list}"
        );
        assert_eq!(
            m.owned(Path::new(".claude/agents/knowledge-architect-a.md")),
            claude,
            "{list}"
        );
    }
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
            "[project]\nhandbook = 'v1'\nchecker-version = \"fixture\"\nname = \"p\"\ncomponents = []\ncommand = {bad}\n\n\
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
    let text = "[project]\nhandbook = 'v1'\nchecker-version = \"fixture\"\nname = \"p\"\ncomponents = []\ncommand = \"cargo klarch\"\n\n\
                [walk]\nskip-dirs = []\nskip-files = []\n";
    let m = Manifest::parse(Path::new("/nowhere"), text).expect("a declaration");
    assert_eq!(m.command(), "cargo klarch");
}

/// A manifest whose `[project]` holds the given `checker-version` line, or none.
fn with_pin(line: &str) -> Result<Manifest, String> {
    let text = format!(
        "[project]\nhandbook = 'v1'\n{line}\nname = \"p\"\ncomponents = []\n\n\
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

/// A register declaration, folded into the built-in registers.
fn with_registers(body: &str) -> Manifest {
    let text = format!(
        "[project]\nhandbook = 'v1'\nchecker-version = \"fixture\"\nname = \"a-project\"\ncomponents = []\n\n\
         {body}\n\
         [walk]\nskip-dirs = []\nskip-files = []\n\n\
         "
    );
    Manifest::parse(Path::new("/nowhere"), &text).expect("a declaration")
}

#[test]
fn the_walk_up_finds_the_root_from_below_it() {
    let root = this_project();
    let deep = root.join("crates/knowledge/check/src");
    assert_eq!(Manifest::find(&deep).expect("a manifest").root(), root);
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

// The tests of the anchors and of the register list are child modules, each judged against its
// own part of the manifest's code and each read whole in one pass, per
// `design@methodology@module-split-guidelines`; a child keeps every item's reach.
mod anchors;
mod registers;
