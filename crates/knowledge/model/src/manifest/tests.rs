//! The tests of the manifest's parse and resolution, most of them over a manifest given as text.

use super::finding::list_homes;
use super::*;

/// The root of the checkout these tests were compiled from.
///
/// `CARGO_MANIFEST_DIR` is baked in at compile time. That suits a test, which runs against the tree
/// it was built from. A binary would find the wrong project with it.
pub(crate) fn this_project() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .find(|dir| dir.join(MANIFEST_NAME).is_file())
        .expect("the checkout contains the project manifest")
        .to_path_buf()
}

/// A declaration naming these components. The paths need not exist, since only the text is under
/// test.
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

/// The two texts of a finding, as a run over the working tree prints them.
fn texts(f: &ModelFinding) -> (String, String) {
    f.texts(&crate::finding::RenderContext::default())
}

/// The kind of each complaint, in order.
fn kinds(m: &Manifest) -> Vec<ManifestFinding> {
    m.complaints().iter().map(kind).collect()
}

/// The kind of a complaint of the resolution, which is always on the manifest as a whole.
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

/// Like [`declaring`], with every path list the manifest can declare. `extra` holds whole tables.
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

/// A declaration with `extra` added as tables.
fn with_agents(extra: &str) -> Manifest {
    let text = format!(
        "[project]\nhandbook = \"v1\"\nchecker-version = \"fixture\"\nname = \"p\"\ncomponents = []\n\n{extra}\n\
         [walk]\nskip-dirs = []\nskip-files = []\n"
    );
    Manifest::parse(Path::new("/nowhere"), &text).expect("a declaration")
}

// A project that upgrades from 0.16 has to be able to print the changelog, so the manifest is read
// whatever the table holds. See `design@knowledge-architect@adopter-upgrades`. Someone who deletes
// the key alone is told of the header too, since the table has no other key.
#[test]
fn the_commits_table_is_one_complaint_and_the_manifest_is_read() {
    for table in [
        "[commits]\nrefuse-branch-shas = true\n",
        "[commits]\nrefuse-branch-shas = false\n",
        "[commits]\nrefuse-branch-shas = \"yes\"\nno-such-key = 1\n",
        "[commits]\n",
    ] {
        let declared = with_project("base = \"origin/main\"", table);
        assert_eq!(
            kinds(&declared),
            [ManifestFinding::RetiredCommitsTable {
                without_base: false
            }],
            "{table}"
        );
        assert_eq!(declared.base(), Some("origin/main"), "{table}");
    }
    // `check` passes once the table is gone. So a project without a base has to be told here that
    // the check it asked for needs one.
    let repair = |base: &str| {
        let declared = with_project(base, "[commits]\nrefuse-branch-shas = true\n");
        let [complaint] = declared.complaints() else {
            panic!("one complaint: {:?}", kinds(&declared));
        };
        complaint.texts(&Default::default()).1
    };
    assert!(repair("").contains("declare the branch that your work merges into"));
    assert!(!repair("base = \"origin/main\"").contains("declare"));
    assert!(with_project("base = \"origin/main\"", "")
        .complaints()
        .is_empty());
}

/// An extension that claims a table of this name must be told that it is missing. The table is
/// built in, so the extension would never receive it.
#[test]
fn the_history_table_is_built_in_and_declares_what_a_prune_keeps() {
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
    assert!(declared.history_keep().is_empty());
    let keeping = with_agents("[history]\nkeep = [\"samples/\", \"*.bin\"]\n");
    assert_eq!(keeping.history_keep(), ["samples/", "*.bin"]);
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

// A project that has just moved its pin from 0.12 has to be able to print the changelog, so these
// keys must not stop the manifest from being read.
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

/// A manifest whose `[project]` table holds `extra` beside its required keys, followed by `tables`.
fn with_project(extra: &str, tables: &str) -> Manifest {
    let text = format!(
        "[project]\nhandbook = 'v1'\nchecker-version = \"fixture\"\nname = \"p\"\ncomponents = []\n{extra}\n\
         {tables}\n[walk]\nskip-dirs = []\nskip-files = []\n"
    );
    Manifest::parse(Path::new("/nowhere"), &text).expect("a declaration")
}

/// A refused base has to read as absent, so that no command acts on it, per
/// `design@model@a-wrong-declaration-is-a-finding`.
#[test]
fn the_base_is_a_project_key_and_an_unusable_one_reads_as_absent() {
    assert_eq!(with_project("", "").base(), None);
    let based = with_project("base = \"origin/main\"", "");
    assert_eq!(based.base(), Some("origin/main"));
    assert!(based.complaints().is_empty(), "{:?}", kinds(&based));
    for bad in ["\"\"", "\"-x\"", "\" origin/main\"", "\"origin main\""] {
        let unusable = with_project(&format!("base = {bad}"), "");
        assert_eq!(unusable.base(), None, "{bad}");
        assert_eq!(
            kinds(&unusable),
            [ManifestFinding::UnusableBase {
                base: bad.trim_matches('"').to_string()
            }],
            "{bad}"
        );
    }
}

/// Claude alone is served by default.
#[test]
fn the_manifest_selects_the_harnesses() {
    assert_eq!(with_agents("").harnesses(), ["claude"]);
    for list in [
        vec![],
        vec!["claude"],
        vec!["codex"],
        vec!["codex", "claude"],
    ] {
        let m = with_agents(&format!("[agents]\nharness = {list:?}\n"));
        assert!(kinds(&m).is_empty(), "{list:?}");
        assert_eq!(m.harnesses(), list);
    }
}

/// The unknown harness leaves the list, and the other one is still served.
#[test]
fn an_unknown_harness_is_refused_and_named() {
    let m = with_agents("[agents]\nharness = [\"claude\", \"gemini\"]\n");
    assert_eq!(
        kinds(&m),
        [ManifestFinding::UnknownHarness {
            harness: "gemini".to_string()
        }]
    );
    assert_eq!(m.harnesses(), ["claude"]);
}

/// Messages print the command on one line in a code span. The default replaces one that would break
/// it.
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

/// See `design@check@installed-binary-version-check`. A part too large for a `u64` is refused too,
/// so that two pins can always be compared as numbers.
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

/// A manifest holding the tables of `body`, usually registers or locations.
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

/// A manifest that cannot be read must stop the walk and name its path. If the walk went past it,
/// as it does past a directory without one, it could load the manifest of another project further
/// up. That holds for a manifest that does not parse, one behind a shut directory and a link into
/// such a directory.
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

    // Windows has no Unix mode bits, per `design@knowledge-architect@platform-skips`.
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
        // Root reads through the shut directory, so nothing is denied and nothing can be asserted.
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

/// A relative start has to be made absolute first, or the walk would end at its first component.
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
    let mut starts = vec![
        proj.join("named"),
        proj.join("README.md"),
        proj.join("README.md").join("below"),
    ];
    for (dir, target) in [("loop", MANIFEST_NAME), ("dangling", "nowhere")] {
        std::fs::create_dir_all(proj.join(dir).join("deeper")).expect("a directory");
        let link = proj.join(dir).join(MANIFEST_NAME);
        // The other packages have this in a helper, `link_file`, per
        // `design@knowledge-architect@platform-skips`.
        #[cfg(unix)]
        let made = std::os::unix::fs::symlink(target, link);
        #[cfg(windows)]
        let made = std::os::windows::fs::symlink_file(target, link);
        made.expect("a link");
        starts.push(proj.join(dir).join("deeper"));
    }
    for start in starts {
        match Manifest::find_typed(&start) {
            Ok(found) => assert_eq!(found.root(), proj, "from {}", start.display()),
            Err(e) => panic!("from {}: {e:?}", start.display()),
        }
    }

    // Unit tests run in the crate's directory, which lies below this project's root.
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
    // A misspelled key that was ignored would leave an exclusion silently unapplied.
    let scratch = tempfile::TempDir::with_prefix("klarch-manifest-unknown-key-")
        .expect("a scratch directory");
    let dir = scratch.path();
    std::fs::write(dir.join(MANIFEST_NAME), "[walk]\nsuffix = []\n").expect("write");
    let e = Manifest::load(dir).expect_err("unknown key");
    assert!(e.contains("suffix"), "{e}");
}

mod anchors;
mod registers;
