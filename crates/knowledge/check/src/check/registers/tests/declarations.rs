//! The tests of the manifest's declarations as this check reports them: the locations, the
//! declared paths, the anchors' names, and an anchor inside or at another's register home.

use super::*;

#[test]
fn a_location_carries_the_registers_it_declares_and_no_others() {
    let manifest = declaring_full(
        "",
        "[locations.agent-config]\npath = \".claude\"\nregisters = [\"issue\"]\n\n",
        "[]",
        "[]",
        "[]",
        "[]",
    );
    let mut present = all_of("");
    present.push(".claude".to_string());
    present.push(".claude/open-issues".to_string());
    present.push(".claude/open-issues/README.md".to_string());
    // A location owes no README of its own, no CLAUDE.md and no design home.
    assert!(
        findings(&manifest, &present).is_empty(),
        "{:#?}",
        findings(&manifest, &present)
    );
    // The last issue can take the whole location with it. A heading
    // register still needs its authored home and hence its carrier.
    assert!(tree_findings(&manifest, &all_of("")).is_empty());
    let with_notes = declaring_full(
        "",
        "[locations.agent-config]\npath = \".claude\"\nregisters = [\"issue\", \"note\"]\n\n\
             [registers.note]\nscope = \"opt-in\"\nshape = \"heading\"\nlevel = 3\ndir = \"notes\"\n",
        "[]",
        "[]",
        "[]",
        "[]",
    );
    let found = tree_findings(&with_notes, &all_of(""));
    assert_eq!(
        found,
        [(
            ".claude".to_string(),
            TreeFinding::AnchorMissing {
                path: PathBuf::from(".claude"),
            }
        )]
    );
}

#[test]
fn a_location_naming_no_such_register_and_a_component_inside_one_are_each_reported() {
    let manifest = declaring_full(
        "\"notes/a-part\"",
        "[locations.notes]\npath = \"notes\"\nregisters = [\"nonesuch\"]\n\n",
        "[]",
        "[]",
        "[]",
        "[]",
    );
    let found = findings(&manifest, &["notes"]);
    assert!(
        found
            .iter()
            .any(|f| f.contains("`nonesuch`, which is no register")),
        "{found:#?}"
    );
    assert!(
        found
            .iter()
            .any(|f| f.contains("sits inside the location `notes`")),
        "{found:#?}"
    );
    // The refused component is no anchor: nothing asserts its documents.
    assert!(
        !found.iter().any(|f| f.contains("`a-part` carries no")),
        "{found:#?}"
    );
}

#[test]
fn a_register_declaration_the_manifest_refused_is_reported_here() {
    // The manifest holds the complaint rather than refusing to load, because a manifest
    // that will not load reports nothing at all, and nothing at all reads as conformance.
    let manifest = declaring_full(
        "",
        "[registers.issue]\ndir = \"issues\"\n\n",
        "[]",
        "[]",
        "[]",
        "[]",
    );
    let found = findings(&manifest, &all_of(""));
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(
        found[0].starts_with(MANIFEST_NAME) && found[0].contains("built-in register"),
        "{found:#?}"
    );
}

#[test]
fn a_declared_path_the_manifest_refused_is_reported_here_and_acted_on_by_nothing() {
    // A `..` row in `exclude` would otherwise be reported absent and, read as one more
    // segment, could pass or fail the nesting check for a place it does not name. The
    // complaint is the one finding: the row is gone, so nothing reports it absent, and a
    // dot-spelled location is judged at the path it means.
    let manifest = declaring_full(
        "",
        "[locations.papers]\npath = \"./docs/papers\"\nregisters = [\"issue\"]\n\n",
        "[\"/build\"]",
        "[]",
        "[\"vendor/../vendor\"]",
        "[]",
    );
    let mut present = all_of("");
    present.push("docs/papers".to_string());
    present.push("docs/papers/open-issues".to_string());
    present.push("docs/papers/open-issues/README.md".to_string());
    let found = findings(&manifest, &present);
    // Every complaint, not the first: two refused rows are two findings.
    assert_eq!(found.len(), 2, "{found:#?}");
    assert!(
        found[0].starts_with(MANIFEST_NAME)
            && found[0].contains("`/build` in [walk] skip-dirs is not project-relative"),
        "{found:#?}"
    );
    assert!(
        found[1].starts_with(MANIFEST_NAME)
            && found[1].contains("`vendor/../vendor` in [walk] exclude spells a `..` segment"),
        "{found:#?}"
    );
}

#[test]
fn a_declared_path_that_does_not_exist_is_reported_wherever_it_is_declared() {
    let manifest = declaring_full("", "", "[\"gone\"]", "[]", "[]", "[]");
    let found = tree_findings(&manifest, &all_of(""));
    assert_eq!(
        found,
        [(
            MANIFEST_NAME.to_string(),
            TreeFinding::DeclaredPathMissing {
                list: "[walk] skip-dirs".to_string(),
                path: PathBuf::from("gone"),
            }
        )]
    );
}

#[test]
fn a_component_directory_that_does_not_exist_is_one_finding() {
    let manifest = declaring("\"parts/gone\"");
    let found = tree_findings(&manifest, &all_of(""));
    assert_eq!(
        found,
        [(
            "parts/gone".to_string(),
            TreeFinding::AnchorMissing {
                path: PathBuf::from("parts/gone"),
            }
        )]
    );
}

#[test]
fn an_anchor_name_that_is_ambiguous_or_reserved_is_reported_at_the_manifest() {
    let manifest = declaring("\"a/widget\", \"b/widget\"");
    let found = findings(&manifest, &["a/widget", "b/widget"]);
    assert!(
        found.iter().any(|f| f.contains("names 2 anchors")),
        "{found:#?}"
    );
    let manifest = declaring_full(
        "",
        "[locations.elsewhere]\npath = \"x\"\nregisters = []\n\n",
        "[]",
        "[]",
        "[]",
        "[]",
    );
    let found = findings(&manifest, &["x"]);
    assert!(
        found
            .iter()
            .any(|f| f.contains("the reserved name `elsewhere`")),
        "{found:#?}"
    );
}

/// The claim: a location that names a file is reported with its table's key as TOML writes
/// it, so `"a.b"` is not printed `[locations.a.b]`, a nested table. Mutation checked: in the
/// texts of the model's tree finding, `keyed_table("locations", name),` made
/// `format!("[locations.{name}]"),`; caught.
#[test]
fn a_location_naming_a_file_prints_its_key_as_toml_writes_it() {
    let manifest = declaring_full(
        "",
        "[locations.\"a.b\"]\npath = \"README.md\"\nregisters = []\n\n",
        "[]",
        "[]",
        "[]",
        "[]",
    );
    let kind = TreeFinding::LocationIsFile {
        name: "a.b".to_string(),
        path: PathBuf::from("README.md"),
    };
    let found = tree_findings(&manifest, &all_of(""));
    assert_eq!(found, [(MANIFEST_NAME.to_string(), kind.clone())]);
    let (what, _) = kind.texts(&RenderContext::default());
    assert_eq!(
        what,
        "[locations.\"a.b\"] names `README.md`, which is a file"
    );
}

#[test]
fn a_location_that_names_the_root_or_a_file_is_reported() {
    // The root is a component, carrying what is attached to it; a file satisfies a
    // presence test and every home under it then reads as absent.
    let manifest = declaring_full(
        "",
        "[locations.here]\npath = \"\"\nregisters = []\n\n",
        "[]",
        "[]",
        "[]",
        "[]",
    );
    let found = findings(&manifest, &all_of(""));
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(found[0].contains("names the project root"), "{found:#?}");
    // Spelled `.`, the same declaration: one finding, and not a second one saying the
    // directory `.` does not exist.
    let manifest = declaring_full(
        "",
        "[locations.here]\npath = \".\"\nregisters = []\n\n",
        "[]",
        "[]",
        "[]",
        "[]",
    );
    let found = findings(&manifest, &all_of(""));
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(found[0].contains("names the project root"), "{found:#?}");
    let manifest = declaring_full(
        "",
        "[locations.here]\npath = \"README.md\"\nregisters = []\n\n",
        "[]",
        "[]",
        "[]",
        "[]",
    );
    let found = tree_findings(&manifest, &all_of(""));
    assert_eq!(
        found,
        [(
            MANIFEST_NAME.to_string(),
            TreeFinding::LocationIsFile {
                name: "here".to_string(),
                path: PathBuf::from("README.md"),
            }
        )]
    );
}

#[test]
fn a_register_name_no_reference_can_spell_and_the_reserved_kind_are_each_reported() {
    for (body, needle) in [
        (
            "[registers.\"odd name\"]\nscope = \"opt-in\"\nshape = \"file\"\ndir = \"odd\"\n\n",
            "kind segment",
        ),
        (
            "[registers.path]\nscope = \"opt-in\"\nshape = \"file\"\ndir = \"paths\"\n\n",
            "reserved kind",
        ),
    ] {
        let manifest = declaring_full("", body, "[]", "[]", "[]", "[]");
        let found = findings(&manifest, &all_of(""));
        assert_eq!(found.len(), 1, "{body:?}: {found:#?}");
        assert!(found[0].contains(needle), "{body:?}: {found:#?}");
    }
}

#[test]
fn an_anchor_name_no_reference_can_spell_is_reported_at_the_manifest() {
    // The name a reference spells comes from the path's basename, so a space in the path
    // makes an anchor nothing can point at.
    let manifest = declaring("\"parts/my thing\"");
    let found = findings(&manifest, &all_of(""));
    assert!(
        found
            .iter()
            .any(|f| f.contains("cannot be spelled in a reference")),
        "{found:#?}"
    );
}

#[test]
fn a_declaration_the_tool_then_discards_is_complained_about() {
    // Each of these is stored and read by nobody, so without the complaint it is
    // configuration that looks applied and is not.
    for (body, needle) in [
            (
                "[registers.issue]\n[registers.issue.metadata.theme]\nvalues = [\"a\"]\n\n",
                "sets metadata on a built-in register",
            ),
            (
                "[registers.note]\nscope = \"component\"\nshape = \"heading\"\nlevel = 3\ndir = \"notes\"\n\
                 sections = [\"One\"]\n\n",
                "on a heading register",
            ),
            (
                "[registers.note]\nscope = \"opt-in\"\nshape = \"file\"\ndir = \"notes\"\n\
                 kinds = [\"a\"]\n\n",
                "which only [registers.issue] takes",
            ),
        ] {
            let manifest = declaring_full("", body, "[]", "[]", "[]", "[]");
            let found = findings(&manifest, &all_of(""));
            assert!(
                found.iter().any(|f| f.contains(needle)),
                "{body:?}: {found:#?}"
            );
        }
}

#[test]
fn an_anchor_inside_another_anchor_s_register_home_is_reported() {
    // The reachable shape: a location declared inside a component's issue directory.
    // Every file under it would be read as an entry of the OUTER register, and the
    // findings would name that register and its anchor rather than the declaration.
    let manifest = declaring_full(
        "",
        "[locations.nested]\npath = \"docs/open-issues/nested\"\nregisters = [\"issue\"]\n\n",
        "[]",
        "[]",
        "[]",
        "[]",
    );
    let mut present = all_of("");
    present.push("docs/open-issues/nested".to_string());
    present.push("docs/open-issues/nested/open-issues".to_string());
    present.push("docs/open-issues/nested/open-issues/README.md".to_string());
    present.push("docs/open-issues/nested/scratch.txt".to_string());
    // The refused location is no anchor. The complaint comes first, nothing is asserted
    // against `nested` as an anchor, and what its directory then is — a stray
    // subdirectory of the outer issue register — is reported as that, which is true of
    // the tree. The phase gate is what keeps those later findings off the report.
    let model = Model::from_documents(vec![(
        PathBuf::from("docs/open-issues/nested/open-issues/README.md"),
        "# Nested issues\n".to_string(),
    )]);
    let all = found_over(&manifest, &present, model, &[]);
    let found = rendered(&all);
    assert!(
        found[0].contains("the location `nested` sits inside the issue register's directory")
            && found[0].contains("`docs/open-issues` of `a-project`"),
        "{found:#?}"
    );
    assert!(
        !found
            .iter()
            .any(|f| f.contains("of `nested`") || f.contains("anchor `nested`")),
        "{found:#?}"
    );
    assert!(
        registers_of(&all).contains(&(
            "docs/open-issues/nested".to_string(),
            RegistersFinding::UndeclaredGroup {
                name: "nested".to_string(),
                register: "issue".to_string(),
                members: Members::Entries,
            }
        )),
        "{found:#?}"
    );
}

#[test]
fn an_anchor_at_exactly_another_s_register_home_is_reported() {
    // At the home, not only inside it: the anchor's directory IS the outer register's
    // directory, and every file it holds would be read twice.
    let manifest = declaring_full(
        "",
        "[locations.at]\npath = \"docs/open-issues\"\nregisters = [\"tripwire\"]\n\n",
        "[]",
        "[]",
        "[]",
        "[]",
    );
    let mut present = all_of("");
    present.push("docs/open-issues/tripwires.md".to_string());
    let found = findings(&manifest, &present);
    assert!(
        found.iter().any(|f| f.contains(
            "the location `at` sits inside the issue register's directory `docs/open-issues`"
        )),
        "{found:#?}"
    );
}

#[test]
fn a_component_inside_a_location_s_home_is_one_finding_and_not_two() {
    // The pair is refused as a component inside a location, and not judged again for the
    // home it also sits in: one declaration, one finding.
    let manifest = declaring_full(
        "\"notes/open-issues/part\"",
        "[locations.notes]\npath = \"notes\"\nregisters = [\"issue\"]\n\n",
        "[]",
        "[]",
        "[]",
        "[]",
    );
    let mut present = all_of("");
    present.push("notes".to_string());
    present.push("notes/open-issues".to_string());
    present.push("notes/open-issues/README.md".to_string());
    present.push("notes/open-issues/part".to_string());
    present.extend(all_of("notes/open-issues/part"));
    let all = found_over(&manifest, &present, Model::from_documents(Vec::new()), &[]);
    let found = rendered(&all);
    let complaints: Vec<&String> = found
        .iter()
        .filter(|f| f.starts_with(MANIFEST_NAME) && f.contains("`part`"))
        .collect();
    assert_eq!(complaints.len(), 1, "{found:#?}");
    assert!(
        complaints[0].contains("the component `part` sits inside the location `notes`"),
        "{found:#?}"
    );
    // What the refused component's directory then is: a stray subdirectory of the
    // location's issue register, which is true of the tree.
    assert!(
        registers_of(&all).contains(&(
            "notes/open-issues/part".to_string(),
            RegistersFinding::UndeclaredGroup {
                name: "part".to_string(),
                register: "issue".to_string(),
                members: Members::Entries,
            }
        )),
        "{found:#?}"
    );
}

#[test]
fn an_anchor_whose_directory_holds_another_s_register_home_is_reported() {
    // A location at a component's `docs/` is deeper than the component, so it would own
    // every document in the component's homes, and each slug defined there would be
    // reported as misplaced against a location that carries no such register. The record
    // migration window is open, so the legacy homes the tree holds are homes too.
    let manifest = declaring_full(
        "",
        "legacy-records = true\n\n\
             [locations.papers]\npath = \"docs\"\nregisters = [\"issue\"]\n\n",
        "[]",
        "[]",
        "[]",
        "[]",
    );
    let found = findings(&manifest, &all_of(""));
    let holding: Vec<&String> = found
        .iter()
        .filter(|f| f.contains("`papers`") && f.contains("holds the"))
        .collect();
    // One finding for the pair, naming every home held rather than one per home: four
    // findings from one declaration would bury the declaration.
    assert_eq!(holding.len(), 1, "{found:#?}");
    let (_, homes) = holding[0]
        .split_once("the location `papers` at `docs` holds the ")
        .expect("the location and its path");
    let (homes, _) = homes
        .split_once(" homes of `a-project`")
        .expect("the component whose homes it holds");
    for register in [
        "design",
        "grounding",
        "goal",
        "tripwire",
        "rejected",
        "issue",
    ] {
        assert!(homes.contains(register), "{register}: {homes}");
    }
}

#[test]
fn a_component_inside_another_component_s_register_home_is_reported() {
    // The same collision between two components: a component declared under the outer
    // goal home's directory would be both a subdirectory of that home and an anchor.
    let manifest = declaring("\"docs/goals/nested\"");
    let mut present = all_of("");
    present.retain(|p| p != "docs/goals.md");
    present.push("docs/goals".to_string());
    present.push("docs/goals/README.md".to_string());
    present.push("docs/goals/nested".to_string());
    // The nested component's own design map would be a second document of the goal home.
    present.extend(
        all_of("docs/goals/nested")
            .into_iter()
            .filter(|p| !p.contains("/design")),
    );
    let model = Model::from_documents(vec![(
        PathBuf::from("docs/goals/README.md"),
        "# Goals\n".to_string(),
    )]);
    let found = findings_over(&manifest, &present, model, &[]);
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(
        found[0].contains("the component `nested` sits inside the goal register's directory"),
        "{found:#?}"
    );
}

#[test]
fn two_anchors_at_one_path_are_reported_once() {
    // Two locations at one directory: `Anchors::owning` picks one on a tie, and every
    // document under the path then belongs to whichever it picked. A component and a
    // location at one path is the same fact, and it is reported as this rather than as
    // the component sitting inside the location.
    for (extra, needle) in [
        (
            "[locations.a]\npath = \"notes\"\nregisters = [\"issue\"]\n\n\
                 [locations.b]\npath = \"notes\"\nregisters = [\"tripwire\"]\n\n",
            "`a`, `b`",
        ),
        (
            "[locations.notes]\npath = \"parts\"\nregisters = [\"tripwire\"]\n\n",
            "`parts`, `notes`",
        ),
    ] {
        let components = if extra.contains("parts") {
            "\"parts\""
        } else {
            ""
        };
        let manifest = declaring_full(components, extra, "[]", "[]", "[]", "[]");
        let mut present = all_of("");
        present.push("notes".to_string());
        present.push("notes/open-issues".to_string());
        present.push("notes/open-issues/README.md".to_string());
        present.push("notes/tripwires.md".to_string());
        present.push("parts".to_string());
        present.push("parts/tripwires.md".to_string());
        present.extend(all_of("parts"));
        let found = findings(&manifest, &present);
        let same: Vec<&String> = found
            .iter()
            .filter(|f| f.contains("two anchors sit at"))
            .collect();
        assert_eq!(same.len(), 1, "{extra}: {found:#?}");
        assert!(same[0].contains(needle), "{extra}: {found:#?}");
        assert!(
            !found.iter().any(|f| f.contains("sits inside the location")),
            "{extra}: {found:#?}"
        );
    }
}

#[test]
fn an_anchor_inside_another_s_directory_and_beside_its_homes_is_silent() {
    // The ordinary case, which the deepest-anchor rule exists for: a location inside a
    // component, away from every register home, carrying homes of its own. The record
    // migration window is open, so the location may carry the legacy `tripwire` register,
    // whose home the tree holds.
    let manifest = declaring_full(
        "",
        "legacy-records = true\n\n\
             [locations.papers]\npath = \"docs/papers\"\nregisters = [\"issue\"]\n\n\
             [locations.inner]\npath = \"docs/papers/inner\"\nregisters = [\"tripwire\"]\n\n",
        "[]",
        "[]",
        "[]",
        "[]",
    );
    let mut present = all_of("");
    present.push("docs/papers".to_string());
    present.push("docs/papers/open-issues".to_string());
    present.push("docs/papers/open-issues/README.md".to_string());
    present.push("docs/papers/inner".to_string());
    present.push("docs/papers/inner/tripwires.md".to_string());
    let found = findings(&manifest, &present);
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn a_location_that_is_a_file_is_reported_once() {
    // The second finding would ask to create a directory inside a file.
    let manifest = declaring_full(
        "",
        "[locations.here]\npath = \"README.md\"\nregisters = [\"issue\"]\n\n",
        "[]",
        "[]",
        "[]",
        "[]",
    );
    let found = tree_findings(&manifest, &all_of(""));
    assert_eq!(
        found,
        [(
            MANIFEST_NAME.to_string(),
            TreeFinding::LocationIsFile {
                name: "here".to_string(),
                path: PathBuf::from("README.md"),
            }
        )]
    );
}
