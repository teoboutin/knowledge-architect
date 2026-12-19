//! The tests of the register homes: the shape each register's home takes, its README and its
//! index, its subdocuments, its groups and its options file, and the generated files beside it.

use super::*;

#[test]
fn a_component_carrying_every_home_reports_nothing() {
    let manifest = declaring("");
    let present = all_of("");
    let found = findings(&manifest, &present);
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn each_missing_home_is_reported_at_the_path_it_belongs_at() {
    let manifest = declaring("");
    // Every home but the issue directory, so exactly one finding is owed.
    let what = |kind: &TreeFinding| kind.texts(&RenderContext::default()).0;
    let no_heading_home = |register: &str, dir: &str| TreeFinding::NoHeadingHome {
        anchor: "a-project".to_string(),
        register: register.to_string(),
        file: PathBuf::from(format!("{dir}.md")),
        dir: PathBuf::from(dir),
    };
    let mut present = all_of("");
    present.retain(|p| !p.starts_with("docs/open-issues"));
    let found = tree_findings(&manifest, &present);
    let kind = TreeFinding::NoFileHome {
        anchor: "a-project".to_string(),
        register: "issue".to_string(),
    };
    assert_eq!(found, [("docs/open-issues".to_string(), kind.clone())]);
    // This finding's text and the next ones', which each variant renders from its bricks,
    // are internal, and are compared whole here as a unit of the renderer.
    assert_eq!(
        what(&kind),
        "the anchor `a-project` carries no issue directory"
    );
    // The goals home is required of the root, which carries the register `goal` alone.
    let mut present = all_of("");
    present.retain(|p| p != "docs/goals.md");
    let found = tree_findings(&manifest, &present);
    let kind = no_heading_home("goal", "docs/goals");
    assert_eq!(found, [("docs/goals.md".to_string(), kind.clone())]);
    assert_eq!(what(&kind), "the anchor `a-project` carries no goal home");
    // A required document of a Component.
    let mut present = all_of("");
    present.retain(|p| p != "README.md");
    let found = tree_findings(&manifest, &present);
    let kind = TreeFinding::ComponentDocumentMissing {
        component: "a-project".to_string(),
        document: "README.md".to_string(),
        root: true,
    };
    assert_eq!(found, [("README.md".to_string(), kind.clone())]);
    assert_eq!(
        what(&kind),
        "the component `a-project` carries no README.md"
    );
    // A legacy home is owed by neither mode: an anchor carries a legacy register only where
    // the record migration window is open and the tree holds its home, so a missing one is
    // no finding.
    let legacy = declaring_full("", "legacy-records = true\n", "[]", "[]", "[]", "[]");
    let mut present = all_of("");
    present.retain(|p| p != "docs/rejected.md");
    for manifest in [&manifest, &legacy] {
        let found = tree_findings(manifest, &present);
        assert!(found.is_empty(), "{found:#?}");
    }
}

#[test]
fn the_retired_file_shape_of_a_file_register_is_named_as_what_it_was() {
    // The one migration a project meets: a tracker that was a document becomes a
    // directory of entries, and the old file left beside it is read by nothing.
    let manifest = declaring("");
    let mut present = all_of("");
    present.push("docs/open-issues.md".to_string());
    let found = tree_findings(&manifest, &present);
    let kind = TreeFinding::RetiredFileHome {
        file: PathBuf::from("docs/open-issues.md"),
        register: "issue".to_string(),
        dir: PathBuf::from("docs/open-issues"),
    };
    assert_eq!(found, [("docs/open-issues.md".to_string(), kind.clone())]);
    // The text the variant renders from its bricks names the file as the retired shape of
    // its register.
    let (what, _) = kind.texts(&RenderContext::default());
    assert!(
        what.contains("is the retired file shape of the issue register"),
        "{what}"
    );
}

#[test]
fn a_file_register_owes_a_readme_and_an_index_and_neither_stands_in_for_the_other() {
    let manifest = declaring("");
    for (missing, file) in [
        ("docs/open-issues/README.md", NavigationFile::Readme),
        ("docs/open-issues/index.md", NavigationFile::Index),
    ] {
        let mut present = all_of("");
        present.retain(|p| p != missing);
        let found = kinds_over(&manifest, &present, Model::from_documents(Vec::new()), &[]);
        let kind = RegistersFinding::NoNavigationFile {
            register: "issue".to_string(),
            dir: PathBuf::from("docs/open-issues"),
            file,
            directory_in_place: false,
        };
        assert_eq!(found, [(missing.to_string(), kind.clone())]);
        // The text the variant renders from its bricks names the file missing, compared whole
        // as a unit of the renderer.
        let name = missing.rsplit('/').next().unwrap_or_default();
        assert_eq!(
            texts(&kind).0,
            format!("the issue directory `docs/open-issues` has no {name}")
        );
    }
}

#[test]
fn a_heading_register_carries_exactly_one_home_shape() {
    let manifest = declaring("");
    // Both shapes at once: the entries have two candidate places to land.
    let mut present = all_of("");
    present.push("docs/design".to_string());
    present.push("docs/design/README.md".to_string());
    let found = tree_findings(&manifest, &present);
    assert_eq!(
        found,
        [(
            "docs/design".to_string(),
            TreeFinding::TwoHeadingHomes {
                anchor: "a-project".to_string(),
                file: PathBuf::from("docs/design.md"),
                dir: PathBuf::from("docs/design"),
            }
        )]
    );
    // The directory shape alone, headed by its README: nothing is owed.
    let mut present = all_of("");
    present.retain(|p| p != "docs/tripwires.md");
    present.push("docs/tripwires".to_string());
    present.push("docs/tripwires/README.md".to_string());
    assert!(findings(&manifest, &present).is_empty());
}

#[test]
fn a_register_options_file_beside_a_heading_register_is_reported() {
    // A heading register has no per-instance option, so a file declaring one took effect
    // nowhere. Silent, it reads as configuration that did.
    let manifest = declaring("");
    let mut present = all_of("");
    present.retain(|p| p != "docs/design.md");
    present.push("docs/design".to_string());
    present.push("docs/design/README.md".to_string());
    present.push("docs/design/register.toml".to_string());
    let found = kinds_over(
        &manifest,
        &present,
        Model::from_documents(vec![(
            PathBuf::from("docs/design/README.md"),
            "# Design\n".to_string(),
        )]),
        &[("docs/design/register.toml", "groups = []\n")],
    );
    assert_eq!(
        found,
        [(
            "docs/design/register.toml".to_string(),
            RegistersFinding::ConfigBesideHeadingRegister {
                config: PathBuf::from("docs/design/register.toml"),
                register: "design".to_string(),
            }
        )]
    );
}

/// The claim: a subdocument a directory home's README does not link is one finding at the
/// README, naming the subdocument and the register. Mutation: `RegistersFinding::texts`'
/// `is not linked from its {register} README` given `is not linked from its README`, caught.
#[test]
fn a_directory_home_readme_must_link_every_subdocument_of_any_heading_register() {
    // Generalised from design: the assertion is the register's, not one register's.
    let manifest = declaring("");
    let mut present = all_of("");
    present.retain(|p| p != "docs/goals.md");
    present.push("docs/goals".to_string());
    present.push("docs/goals/README.md".to_string());
    present.push("docs/goals/goal-one.md".to_string());
    let model = Model::from_documents(vec![
        (
            PathBuf::from("docs/goals/README.md"),
            "# Goals\n\n- [Another](other.md)\n".to_string(),
        ),
        (
            PathBuf::from("docs/goals/goal-one.md"),
            "### A goal `##goal-one`\n".to_string(),
        ),
    ]);
    let found = kinds_over(&manifest, &present, model, &[]);
    let kind = RegistersFinding::UnlinkedSubdocument {
        subdocument: PathBuf::from("docs/goals/goal-one.md"),
        register: "goal".to_string(),
    };
    assert_eq!(found, [("docs/goals/README.md".to_string(), kind.clone())]);
    // The statement names the subdocument and the register whose README owes the link.
    assert_eq!(
        texts(&kind).0,
        "`docs/goals/goal-one.md` is not linked from its goal README"
    );
}

#[test]
fn a_subdocument_is_a_markdown_file_this_anchor_owns_and_nothing_else() {
    // A Rust source under the home is held by the model like any other document and is
    // no subdocument, so the README is not asked to link it. An anchor nested under the
    // home is refused at resolution and is no anchor, so no second exclusion is needed.
    let manifest = declaring("");
    let mut present = all_of("");
    present.retain(|p| p != "docs/goals.md");
    present.push("docs/goals".to_string());
    present.push("docs/goals/README.md".to_string());
    present.push("docs/goals/goal-one.md".to_string());
    present.push("docs/goals/gen.rs".to_string());
    let model = Model::from_documents(vec![
        (
            PathBuf::from("docs/goals/README.md"),
            "# Goals\n\n- [One](goal-one.md)\n".to_string(),
        ),
        (
            PathBuf::from("docs/goals/goal-one.md"),
            "### A goal `##goal-one`\n".to_string(),
        ),
        (
            PathBuf::from("docs/goals/gen.rs"),
            "// a generator that lives beside the home\n".to_string(),
        ),
    ]);
    let found = findings_over(&manifest, &present, model, &[]);
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn a_group_is_declared_in_the_instance_and_asserted_in_both_directions() {
    let manifest = declaring("");
    let mut present = all_of("");
    present.push("docs/open-issues/register.toml".to_string());
    present.push("docs/open-issues/a-group".to_string());
    present.push("docs/open-issues/a-group/an-entry.md".to_string());
    // Declared and present: silent.
    let found = kinds_over(
        &manifest,
        &present,
        Model::from_documents(Vec::new()),
        &[("docs/open-issues/register.toml", "groups = [\"a-group\"]\n")],
    );
    assert!(found.is_empty(), "{found:#?}");
    // Present and undeclared.
    let found = kinds_over(
        &manifest,
        &present,
        Model::from_documents(Vec::new()),
        &[("docs/open-issues/register.toml", "groups = []\n")],
    );
    let undeclared = RegistersFinding::UndeclaredGroup {
        name: "a-group".to_string(),
        register: "issue".to_string(),
        members: Members::Entries,
    };
    assert_eq!(
        found,
        [("docs/open-issues/a-group".to_string(), undeclared.clone())]
    );
    // This finding's text and the next one's, which each variant renders from its bricks, are
    // compared whole as a unit of the renderer.
    assert_eq!(
        texts(&undeclared).0,
        "`a-group` is a subdirectory of the issue register and is no declared group"
    );
    // Declared and absent.
    let found = kinds_over(
        &manifest,
        &present,
        Model::from_documents(Vec::new()),
        &[(
            "docs/open-issues/register.toml",
            "groups = [\"a-group\", \"gone\"]\n",
        )],
    );
    let absent = RegistersFinding::AbsentGroup {
        group: "gone".to_string(),
        dir: PathBuf::from("docs/open-issues/gone"),
        register: "issue".to_string(),
        members: Members::Entries,
    };
    assert_eq!(
        found,
        [("docs/open-issues/gone".to_string(), absent.clone())]
    );
    assert_eq!(
        texts(&absent).0,
        "the issue register declares the group `gone` and there is no directory"
    );
}

#[test]
fn a_group_inside_a_group_and_a_file_of_another_suffix_are_each_reported() {
    let manifest = declaring("");
    let mut present = all_of("");
    present.push("docs/open-issues/register.toml".to_string());
    present.push("docs/open-issues/a-group".to_string());
    present.push("docs/open-issues/a-group/deeper".to_string());
    present.push("docs/open-issues/a-group/deeper/an-entry.md".to_string());
    present.push("docs/open-issues/notes.txt".to_string());
    let found = kinds_over(
        &manifest,
        &present,
        Model::from_documents(Vec::new()),
        &[("docs/open-issues/register.toml", "groups = [\"a-group\"]\n")],
    );
    assert_eq!(
        found,
        [
            (
                "docs/open-issues/a-group/deeper".to_string(),
                RegistersFinding::NestedGroup {
                    path: PathBuf::from("docs/open-issues/a-group/deeper"),
                }
            ),
            (
                "docs/open-issues/notes.txt".to_string(),
                RegistersFinding::NotAnEntry {
                    path: PathBuf::from("docs/open-issues/notes.txt"),
                    register: "issue".to_string(),
                }
            ),
        ]
    );
}

/// The claims: a register.toml that does not parse is one finding, whose statement carries the
/// parser's cause and whose action names the file's one valid shape, whatever the cause; and a
/// group directory beside it gets no finding of its own, since whether it is declared is
/// unknown. Mutation: `RegistersFinding::texts`' `do not parse: {error}` given `do not parse`,
/// caught.
#[test]
fn a_register_options_file_that_does_not_parse_is_reported_rather_than_ignored() {
    let manifest = declaring("");
    let mut present = all_of("");
    present.push("docs/open-issues/register.toml".to_string());
    present.push("docs/open-issues/a-group".to_string());
    present.push("docs/open-issues/a-group/an-entry.md".to_string());
    for text in ["theme = [\"x\"]\n", "groups = 3\n", "\n"] {
        let found = kinds_over(
            &manifest,
            &present,
            Model::from_documents(Vec::new()),
            &[("docs/open-issues/register.toml", text)],
        );
        let error = toml::from_str::<RegisterConfig>(text)
            .expect_err("a text that does not parse")
            .to_string();
        let kind = RegistersFinding::ConfigUnparsed {
            register: "issue".to_string(),
            error: error.clone(),
        };
        // The statement carries the parser's cause.
        assert_eq!(
            texts(&kind).0,
            format!("the issue register's options do not parse: {error}")
        );
        assert_eq!(
            found,
            [("docs/open-issues/register.toml".to_string(), kind.clone())],
            "{text:?}"
        );
        // One repair whatever the cause.
        assert!(
            texts(&kind)
                .1
                .starts_with("rewrite it as the one key `groups = [\"<group>\", ...]`"),
            "{text:?}: {found:#?}"
        );
    }
}

/// The findings of the shapes and of the generated files together, as a run over the working
/// tree raises them, over the issue instance with `drop` left out of the listing and `add`
/// put in.
fn shapes_and_generated(drop: &str, add: &[&str]) -> Vec<Finding> {
    let manifest = declaring("");
    let mut present: HashSet<PathBuf> = all_of("")
        .iter()
        .filter(|p| *p != drop)
        .map(PathBuf::from)
        .collect();
    present.extend(add.iter().map(PathBuf::from));
    let directories = crate::check::testing::implied_directories(&present);
    // Every generated index read as current but the one dropped, so the generated family
    // speaks of that one alone.
    let model = Model::from_documents(Vec::new());
    let generated =
        crate::model::generated::file_register_indexes(&model, &manifest, &present, &directories);
    let committed: HashMap<PathBuf, String> = generated
        .into_iter()
        .filter(|(rel, _)| rel != Path::new(drop))
        .collect();
    let configs = HashMap::new();
    let inputs = Inputs {
        committed: &committed,
        configs: &configs,
        configs_not_text: &std::collections::HashSet::new(),
        generated_unreadable: &std::collections::HashSet::new(),
        present: &present,
        directories: &directories,
        outside: &[],
        ignored: &HashSet::new(),
        tracked_and_ignored: &[],
        refused: &[],
        links: &[],
        worktrees_ignored: true,
        local_document_ignored: None,
        local_document_committed: false,
        compare_entry: true,
    };
    let mut found = check(&model, &manifest, &inputs).0;
    found.extend(crate::check::generated::check(
        &model,
        &manifest,
        &inputs,
        &[],
    ));
    found
}

/// The claim: a missing index, and a directory standing at its path, each raise a finding of
/// the shapes and one of the generated files, and the two name one repair: the regeneration,
/// after the directory's removal where one stands there. A missing README names a hand-written
/// file, after the same removal, and no finding reads either directory as a group. Mutations:
/// the shapes' finding naming a repair of its own for the index, or the directory's removal
/// dropped from it, each fail a case; and `directory_contents`'s skip
/// `if *path == home.readme || *path == home.index {` given `if *path == home.index {`,
/// which reads the README's directory as an undeclared group, is caught by the README's
/// count; and `navigation`'s `true` for a directory at the file's path given `false`, caught.
#[test]
fn a_missing_index_raises_two_findings_that_name_one_repair() {
    let index = "docs/open-issues/index.md";
    let cases = [
        (vec![], "run `klarch index`"),
        (
            vec![index, "docs/open-issues/index.md/a.md"],
            "move out what the directory holds, then remove it, then run `klarch index`",
        ),
    ];
    let missing = |file, directory_in_place| RegistersFinding::NoNavigationFile {
        register: "issue".to_string(),
        dir: PathBuf::from("docs/open-issues"),
        file,
        directory_in_place,
    };
    let repair = |f: &Finding| f.texts(&RenderContext::default()).1;
    for (add, action) in cases {
        let found = shapes_and_generated(index, &add);
        let on: Vec<&Finding> = found
            .iter()
            .filter(|f| f.path().expect("a path") == Path::new(index))
            .collect();
        // The shapes' finding and the generated file's, and no third reading the directory
        // as a group.
        assert_eq!(on.len(), 2, "{add:?}: {found:#?}");
        assert_eq!(
            registers_of(&found),
            [(
                index.to_string(),
                missing(NavigationFile::Index, !add.is_empty())
            )],
            "{add:?}"
        );
        assert!(on.iter().all(|f| repair(f) == action), "{add:?}: {on:#?}");
    }
    let readme = "docs/open-issues/README.md";
    let found = shapes_and_generated(readme, &[]);
    assert_eq!(found.len(), 1, "{found:#?}");
    let kind = missing(NavigationFile::Readme, false);
    assert_eq!(registers_of(&found), [(readme.to_string(), kind.clone())]);
    assert!(texts(&kind).1.starts_with("write it by hand"), "{kind:?}");
    let found = shapes_and_generated(readme, &[readme, "docs/open-issues/README.md/a.md"]);
    // The shapes' finding alone, and no second one reading the directory as a group.
    let kind = missing(NavigationFile::Readme, true);
    assert_eq!(registers_of(&found), [(readme.to_string(), kind.clone())]);
    assert!(
        found
            .iter()
            .filter(|f| f.path().expect("a path") == Path::new(readme))
            .count()
            == 1,
        "{found:#?}"
    );
    assert!(
        texts(&kind).1.starts_with(
            "move out what the directory holds, then remove it, then write it by hand"
        ),
        "{kind:?}"
    );
}

/// The claim: the repair both families name for a missing index, and for a directory at its
/// path, is the command that writes the tree the run judges: `index --staged` under
/// `check --staged`, and `index` over the working tree and under `commits`, where a history
/// edit runs it. The shapes' finding renders its repair from the run's render context, the
/// generated family's from the same context, through the one `index_repair`.
#[test]
fn the_index_repair_names_the_command_that_writes_the_tree_judged() {
    use crate::check::Judged;
    let index = "docs/open-issues/index.md";
    for (judged, command) in [
        (Judged::WorkingTree, "run `klarch index`"),
        (Judged::Index, "run `klarch index --staged`"),
        (Judged::Commit, "run `klarch index`"),
    ] {
        for (add, action) in [
            (vec![], command.to_string()),
            (
                vec![index, "docs/open-issues/index.md/a.md"],
                format!("move out what the directory holds, then remove it, then {command}"),
            ),
        ] {
            let found = shapes_and_generated(index, &add);
            let context = RenderContext {
                command: "klarch".to_string(),
                judged,
            };
            let on: Vec<&Finding> = found
                .iter()
                .filter(|f| f.path().expect("a path") == Path::new(index))
                .collect();
            assert_eq!(on.len(), 2, "{judged:?} {add:?}: {found:#?}");
            assert_eq!(
                registers_of(&found).len(),
                1,
                "{judged:?} {add:?}: {found:#?}"
            );
            assert!(
                on.iter().all(|f| f.texts(&context).1 == action),
                "{judged:?} {add:?}: {on:#?}"
            );
        }
    }
}

/// The claim: a register's options whose bytes are not UTF-8 are one finding, naming their
/// re-encoding, and the groups they would declare are unknown, so no subdirectory of the
/// instance is reported as an undeclared group. Mutations,
/// each caught: `config`'s test `if inputs.configs_not_text.contains(&home.config) {` given
/// `if false {`, which reads the options as absent and reports the subdirectory; and its
/// `return None;` given `return Some(BTreeSet::new());`, which reports it too.
#[test]
fn options_that_are_not_utf8_are_one_finding_and_declare_no_group_read() {
    let manifest = declaring("");
    let config = "docs/open-issues/register.toml";
    let mut present: HashSet<PathBuf> = all_of("").iter().map(PathBuf::from).collect();
    present.extend(
        [
            config,
            "docs/open-issues/a-group",
            "docs/open-issues/a-group/an-entry.md",
        ]
        .iter()
        .map(PathBuf::from),
    );
    let directories = crate::check::testing::implied_directories(&present);
    let not_text: HashSet<PathBuf> = [PathBuf::from(config)].into();
    let inputs = Inputs {
        committed: &HashMap::new(),
        configs: &HashMap::new(),
        configs_not_text: &not_text,
        generated_unreadable: &std::collections::HashSet::new(),
        present: &present,
        directories: &directories,
        outside: &[],
        ignored: &HashSet::new(),
        tracked_and_ignored: &[],
        refused: &[],
        links: &[],
        worktrees_ignored: true,
        local_document_ignored: None,
        local_document_committed: false,
        compare_entry: true,
    };
    let found = check(&Model::from_documents(Vec::new()), &manifest, &inputs).0;
    let under: Vec<&Finding> = found
        .iter()
        .filter(|f| f.path().expect("a path").starts_with("docs/open-issues"))
        .collect();
    assert_eq!(under.len(), 1, "{found:#?}");
    assert_eq!(
        registers_of(&found),
        [(
            config.to_string(),
            RegistersFinding::ConfigNotText {
                register: "issue".to_string()
            }
        )]
    );
}

/// The claim: a file of another suffix in an instance names the rename of an entry beside
/// the move of anything else, and a declared group with no directory names its first entry,
/// since git lists no empty directory. Mutations: either action without its case fails.
#[test]
fn a_stray_file_and_an_absent_group_name_the_repair_git_can_record() {
    let manifest = declaring("");
    let mut present = all_of("");
    present.push("docs/open-issues/register.toml".to_string());
    present.push("docs/open-issues/an-entry.markdown".to_string());
    let found = kinds_over(
        &manifest,
        &present,
        Model::from_documents(Vec::new()),
        &[("docs/open-issues/register.toml", "groups = [\"gone\"]\n")],
    );
    let stray = RegistersFinding::NotAnEntry {
        path: PathBuf::from("docs/open-issues/an-entry.markdown"),
        register: "issue".to_string(),
    };
    let absent = RegistersFinding::AbsentGroup {
        group: "gone".to_string(),
        dir: PathBuf::from("docs/open-issues/gone"),
        register: "issue".to_string(),
        members: Members::Entries,
    };
    assert_eq!(
        found,
        [
            (
                "docs/open-issues/an-entry.markdown".to_string(),
                stray.clone()
            ),
            ("docs/open-issues/gone".to_string(), absent.clone()),
        ]
    );
    assert!(
        texts(&stray)
            .1
            .starts_with("if it is an entry, rename it to end in `.md`; otherwise move it out"),
        "{stray:?}"
    );
    assert!(
        texts(&absent)
            .1
            .starts_with("move or write the group's first entry under `docs/open-issues/gone/`"),
        "{absent:?}"
    );
}

#[test]
fn a_register_home_the_walk_does_not_read_is_reported_at_the_row_that_takes_it() {
    // One `[walk]` row would otherwise take a whole register out of the regime: the home
    // is there, its entries are there, and no document under it is in the model, so
    // every entry-shape assertion judges nothing and the run is green.
    for (row, list) in [
        (WalkList::SkipDirs, "skip_dirs"),
        (WalkList::Exclude, "exclude"),
    ] {
        let (dirs, exclude) = if list == "skip_dirs" {
            ("[\"docs/open-issues\"]", "[]")
        } else {
            ("[]", "[\"docs/open-issues\"]")
        };
        let manifest = declaring_full("", "", dirs, "[]", exclude, "[]");
        let found = tree_findings(&manifest, &all_of(""));
        assert_eq!(
            found,
            [(
                MANIFEST_NAME.to_string(),
                TreeFinding::HomeOutsideWalk {
                    list: row,
                    path: PathBuf::from("docs/open-issues"),
                    register: "issue".to_string(),
                    anchor: "a-project".to_string(),
                }
            )]
        );
    }
}

#[test]
fn two_registers_of_one_anchor_may_not_share_a_home() {
    // The first register asked answers for every entry in the shared home, and every
    // reference of the other kind resolves to nothing for ever with nothing said.
    let manifest = declaring_full(
            "",
            "[registers.note]\nscope = \"component\"\nshape = \"heading\"\nlevel = 3\ndir = \"design\"\n\n",
            "[]",
            "[]",
            "[]",
            "[]",
        );
    let found = findings(&manifest, &all_of(""));
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(found[0].contains("share the home"), "{found:#?}");
}

#[test]
fn a_register_directory_that_is_not_one_plain_segment_is_reported() {
    // `..` puts the home outside the anchor and the real one is then read by nothing.
    for dir in ["", "..", "a/b", "Design"] {
        let manifest = declaring_full(
            "",
            &format!("[registers.note]\nscope = \"opt-in\"\nshape = \"file\"\ndir = \"{dir}\"\n\n"),
            "[]",
            "[]",
            "[]",
            "[]",
        );
        let found = findings(&manifest, &all_of(""));
        assert_eq!(found.len(), 1, "{dir:?}: {found:#?}");
        assert!(
            found[0].contains("not one plain segment"),
            "{dir:?}: {found:#?}"
        );
    }
}

#[test]
fn a_directory_wearing_a_component_document_s_name_is_reported() {
    // A presence test is satisfied and the walk never reads a directory as a document,
    // so every claim that should live in it is outside every check.
    let manifest = declaring("");
    let mut present = all_of("");
    present.push("README.md/inside.md".to_string());
    let found = tree_findings(&manifest, &present);
    assert_eq!(
        found,
        [(
            "README.md".to_string(),
            TreeFinding::DocumentIsDirectory {
                path: PathBuf::from("README.md"),
            }
        )]
    );
}

#[test]
fn a_directory_wearing_a_home_s_or_a_head_s_name_is_neither() {
    // A directory named like the file home is no file home, and one named like the
    // README is no head: the survey records each path's kind, and both impostors land
    // in the no-home and no-head arms by fact.
    let manifest = declaring("");
    let mut present = all_of("");
    present.retain(|p| p != "docs/design.md");
    present.push("docs/design.md".to_string());
    present.push("docs/design.md/inside.md".to_string());
    let found = tree_findings(&manifest, &present);
    assert_eq!(
        found,
        [(
            "docs/design.md".to_string(),
            TreeFinding::NoHeadingHome {
                anchor: "a-project".to_string(),
                register: "design".to_string(),
                file: PathBuf::from("docs/design.md"),
                dir: PathBuf::from("docs/design"),
            }
        )]
    );

    let mut present = all_of("");
    present.retain(|p| p != "docs/goals.md");
    present.push("docs/goals".to_string());
    present.push("docs/goals/README.md".to_string());
    present.push("docs/goals/README.md/inside.md".to_string());
    let found = tree_findings(&manifest, &present);
    assert_eq!(
        found,
        [(
            "docs/goals/README.md".to_string(),
            TreeFinding::HeadingReadmeIsDirectory {
                register: "goal".to_string(),
                dir: PathBuf::from("docs/goals"),
                readme: PathBuf::from("docs/goals/README.md"),
            }
        )]
    );
}

#[test]
fn a_skip_files_row_over_a_file_shaped_home_takes_the_register_out_of_the_walk() {
    let manifest = declaring_full("", "", "[]", "[\"docs/design.md\"]", "[]", "[]");
    let found = tree_findings(&manifest, &all_of(""));
    assert_eq!(
        found,
        [(
            MANIFEST_NAME.to_string(),
            TreeFinding::HomeOutsideWalk {
                list: WalkList::SkipFiles,
                path: PathBuf::from("docs/design.md"),
                register: "design".to_string(),
                anchor: "a-project".to_string(),
            }
        )]
    );
}
