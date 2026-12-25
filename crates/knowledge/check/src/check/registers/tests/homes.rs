//! Tests of the home of a register: its shape, its introduction, its documents, its groups and its
//! options file.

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
    let what = |kind: &TreeFinding| kind.texts(&RenderContext::default()).0;
    let no_heading_home = |register: &str, dir: &str| TreeFinding::NoHeadingHome {
        anchor: "a-project".to_string(),
        register: register.to_string(),
        file: PathBuf::from(format!("{dir}.md")),
        dir: PathBuf::from(dir),
    };
    // Closing the last issue removes the directory from a fresh checkout.
    let mut present = all_of("");
    present.retain(|p| !p.starts_with("docs/open-issues"));
    let found = tree_findings(&manifest, &present);
    assert!(found.is_empty(), "{found:#?}");
    // The root alone owes a goals home.
    let mut present = all_of("");
    present.retain(|p| p != "docs/goals.md");
    let found = tree_findings(&manifest, &present);
    let kind = no_heading_home("goal", "docs/goals");
    assert_eq!(found, [("docs/goals.md".to_string(), kind.clone())]);
    assert_eq!(what(&kind), "the anchor `a-project` carries no goal home");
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
}

#[test]
fn the_retired_file_shape_of_a_file_register_is_named_as_what_it_was() {
    // An old tracker in one file, left beside the directory that replaced it, would be read by
    // nothing.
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
    let (what, _) = kind.texts(&RenderContext::default());
    assert!(
        what.contains("is the retired file shape of the issue register"),
        "{what}"
    );
}

/// The findings of this check alone. The earlier phases do not run, since they may find something
/// in the same tree.
fn shapes_over<S: AsRef<str>>(
    manifest: &Manifest,
    present: &[S],
    model: Model,
) -> Vec<(String, RegistersFinding)> {
    let present: HashSet<PathBuf> = present.iter().map(|p| PathBuf::from(p.as_ref())).collect();
    let directories = crate::check::testing::implied_directories(&present);
    let inputs = Inputs {
        committed: &HashMap::new(),
        configs: &HashMap::new(),
        configs_not_text: &HashSet::new(),
        generated_unreadable: &HashSet::new(),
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
    registers_of(&check(&model, manifest, &inputs).0)
}

/// The introduction is optional, so a missing README.md must not be reported.
#[test]
fn a_file_register_without_an_introduction_owes_none() {
    let manifest = declaring("");
    let mut present = all_of("");
    present.retain(|p| p != "docs/open-issues/README.md");
    present.push("docs/open-issues/an-issue.md".to_string());
    let model = Model::from_documents(vec![(
        PathBuf::from("docs/open-issues/an-issue.md"),
        "---\nkind: defect\n---\n# An issue\n\nWhy it matters.\n".to_string(),
    )]);
    let found = shapes_over(&manifest, &present, model);
    assert!(found.is_empty(), "{found:#?}");
}

/// The directory gets one repair, its removal. Read as a group as well, it would also have to be
/// declared.
#[test]
fn a_directory_at_the_introduction_s_path_is_refused() {
    for (readme, register) in [
        ("docs/open-issues/README.md", "issue"),
        ("docs/work/README.md", "work"),
    ] {
        {
            let manifest = &declaring("");
            let mut present = all_of("");
            present.push(format!("{readme}/a.md"));
            let found = shapes_over(manifest, &present, Model::from_documents(Vec::new()));
            let kind = RegistersFinding::ReadmeIsDirectory {
                register: register.to_string(),
                readme: PathBuf::from(readme),
            };
            assert_eq!(found, [(readme.to_string(), kind.clone())], "{readme}");
            let (what, action) = texts(&kind);
            assert_eq!(
                what,
                format!("`{readme}` is a directory where the {register} register's introduction would be")
            );
            assert!(
                action.starts_with("move out what the directory holds, then remove it"),
                "{action}"
            );
        }
    }
}

/// A migration removes a file at this path. A directory has to be removed by hand, so its repair
/// differs.
#[test]
fn a_retired_index_is_refused() {
    for (index, register) in [
        ("docs/open-issues/index.md", "issue"),
        ("docs/work/index.md", "work"),
    ] {
        let retired = |directory| RegistersFinding::RetiredIndex {
            register: register.to_string(),
            index: PathBuf::from(index),
            directory,
        };
        let mut file = all_of("");
        file.push(index.to_string());
        let found = shapes_over(&declaring(""), &file, Model::from_documents(Vec::new()));
        assert_eq!(found, [(index.to_string(), retired(false))], "{index}");

        let mut directory = all_of("");
        directory.push(index.to_string());
        directory.push(format!("{index}/a.md"));
        let found = shapes_over(
            &declaring(""),
            &directory,
            Model::from_documents(Vec::new()),
        );
        assert_eq!(found, [(index.to_string(), retired(true))], "{index}");
        assert_eq!(
            texts(&retired(false)).0,
            format!(
                "`{index}` sits at the reserved path of the {register} register's retired index"
            )
        );
        assert!(
            texts(&retired(true))
                .1
                .starts_with("move out what the directory holds, then remove it"),
            "{index}"
        );
    }
}

/// The findings about retired homes in a tree that holds `docs` beside a complete root component.
fn retired_over(manifest: &Manifest, docs: &[(&str, &str)]) -> Vec<(String, RegistersFinding)> {
    let mut present = all_of("");
    for (path, _) in docs {
        present.extend(Path::new(path).ancestors().map(|p| p.display().to_string()));
    }
    present.retain(|p| !p.is_empty());
    let docs = docs.iter().map(|(p, t)| (p.into(), t.to_string()));
    let found = kinds_over(
        manifest,
        &present,
        Model::from_documents(docs.collect()),
        &[],
    );
    found
        .into_iter()
        .filter(|(_, kind)| matches!(kind, RegistersFinding::RetiredHome { .. }))
        .collect()
}

/// A manifest whose location `papers` carries `registers`, with the tables of `declared` before it.
fn papers(registers: &str, declared: &str) -> Manifest {
    let extra =
        format!("{declared}[locations.papers]\npath = \"papers\"\nregisters = [{registers}]\n\n");
    declaring_full("", &extra, "[]", "[]", "[]", "[]")
}

/// An old home is reported once, whether it is a file or a directory, at a component or at a
/// location that no longer names the register. An entry gives it away under any title. Once the
/// entries are gone, its title does.
///
/// None of its entries may be a finding, since that would stop the run before the rest of the
/// record is judged.
#[test]
fn the_home_of_a_retired_register_is_reported_once_and_hides_nothing() {
    let retired = |register, home: &str| {
        let home = PathBuf::from(home);
        (
            home.display().to_string(),
            RegistersFinding::RetiredHome { register, home },
        )
    };
    let manifest = papers("\"issue\"", "");
    for (rejected, tripwires) in [
        (
            "# What we set aside\n\n### A way `##another-way`\n\nToo slow.\n\n### Without an id\n",
            (
                "papers/tripwires/one.md",
                "# One\n\n## It fires `##it-fires`\n",
            ),
        ),
        (
            "# a-project — rejected designs\n\nToo slow.\n",
            ("papers/tripwires/README.md", "# Tripwires\n"),
        ),
    ] {
        assert_eq!(
            retired_over(&manifest, &[("docs/rejected.md", rejected), tripwires]),
            [
                retired("rejected", "docs/rejected.md"),
                retired("tripwire", "papers/tripwires"),
            ]
        );
    }
    let action = |register| texts(&retired(register, "docs/x.md").1).1;
    for (register, own) in [
        ("rejected", "why it was set aside"),
        ("tripwire", "what would show it"),
    ] {
        let action = action(register);
        assert!(
            action.starts_with("read what it holds before you delete it"),
            "{action}"
        );
        assert!(action.contains(own), "{register}: {action}");
        assert!(action.contains("give it another name"), "{action}");
    }
}

/// A project may use the names `rejected` and `tripwires` for something else, or declare a register
/// there whose entries still count.
#[test]
fn a_live_file_is_never_taken_for_the_home_of_a_retired_register() {
    assert_eq!(
        retired_over(
            &papers("\"issue\"", ""),
            &[
                (
                    "papers/rejected/README.md",
                    "# Submissions we turned down\n"
                ),
                ("papers/rejected/2025.md", "# Rejected designs of 2025\n"),
                ("docs/tripwires.md", "# Wiring of the alarm\n\n## Sensors\n"),
            ],
        ),
        []
    );
    let verdict = "[registers.verdict]\nscope = \"opt-in\"\nshape = \"file\"\n\
                   dir = \"rejected\"\n\n";
    assert_eq!(
        retired_over(
            &papers("\"verdict\"", verdict),
            &[("papers/rejected/README.md", "# Rejected designs\n")],
        ),
        []
    );
    let alarm = "[registers.alarm]\nscope = \"component\"\nshape = \"heading\"\nlevel = 3\n\
                 dir = \"tripwires\"\n\n";
    let manifest = declaring_full("", alarm, "[]", "[]", "[]", "[]");
    let docs = [(
        "docs/tripwires.md",
        "# Tripwires\n\n### The door `##door-opened`\n",
    )];
    assert_eq!(retired_over(&manifest, &docs), []);
    let model = Model::from_documents(docs.map(|(p, t)| (p.into(), t.to_string())).to_vec());
    let entities = Entities::build(&model, &Anchors::of(&manifest, model.listing()));
    let sites = entities.of_kind(&crate::model::table::Kind::new("alarm"));
    assert_eq!(sites.len(), 1, "{sites:?}");
}

/// Read as an entry, a former index would also be reported for its missing title and introduction.
#[test]
fn a_former_index_is_never_read_as_an_entry() {
    let index = "docs/open-issues/index.md";
    let mut present = all_of("");
    present.push(index.to_string());
    let model = || {
        Model::from_documents(vec![(
            PathBuf::from(index),
            "<!-- generated -->\n\n- [An issue](an-issue.md)\n".to_string(),
        )])
    };
    let found = shapes_over(&declaring(""), &present, model());
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(
        matches!(found[0].1, RegistersFinding::RetiredIndex { .. }),
        "{found:#?}"
    );
}

/// The migration changes the working tree and leaves the removal unstaged. `check --staged` judges
/// what Git would commit, so there the repair also asks to stage it.
#[test]
fn the_retired_index_repair_names_the_migration() {
    use crate::check::Judged;
    let kind = RegistersFinding::RetiredIndex {
        register: "issue".to_string(),
        index: PathBuf::from("docs/open-issues/index.md"),
        directory: false,
    };
    for (judged, staged) in [
        (Judged::WorkingTree, false),
        (Judged::Index, true),
        (Judged::Commit, false),
    ] {
        let context = RenderContext {
            command: "cargo klarch".to_string(),
            judged,
        };
        let (_, action) = kind.texts(&context);
        assert!(
            action.starts_with(
                "preview with `cargo klarch migration registers`, then run `cargo klarch \
                 migration registers --apply`"
            ),
            "{judged:?}: {action}"
        );
        assert_eq!(
            action.contains("then stage the removal"),
            staged,
            "{judged:?}: {action}"
        );
    }
}

#[test]
fn a_heading_register_carries_exactly_one_home_shape() {
    let manifest = declaring("");
    // With both shapes, a new goal could land in either.
    let mut present = all_of("");
    present.push("docs/goals".to_string());
    present.push("docs/goals/README.md".to_string());
    let found = tree_findings(&manifest, &present);
    assert_eq!(
        found,
        [(
            "docs/goals".to_string(),
            TreeFinding::TwoHeadingHomes {
                anchor: "a-project".to_string(),
                file: PathBuf::from("docs/goals.md"),
                dir: PathBuf::from("docs/goals"),
            }
        )]
    );
    let mut present = all_of("");
    present.retain(|p| p != "docs/goals.md");
    present.push("docs/goals".to_string());
    present.push("docs/goals/README.md".to_string());
    assert!(findings(&manifest, &present).is_empty());
}

/// Nothing reads such a file, and it would look like configuration that took effect.
#[test]
fn a_register_options_file_beside_a_register_that_reads_none_is_reported() {
    let manifest = declaring("");
    for (dir, register) in [("docs/goals", "goal"), ("docs/design", "design")] {
        let mut present = all_of("");
        if register == "goal" {
            present.retain(|p| p != "docs/goals.md");
            present.push("docs/goals".to_string());
            present.push("docs/goals/README.md".to_string());
        }
        let config = format!("{dir}/register.toml");
        present.push(config.clone());
        let found = kinds_over(
            &manifest,
            &present,
            Model::from_documents(Vec::new()),
            &[(&config, "groups = []\n")],
        );
        assert_eq!(
            found,
            [(
                config.clone(),
                RegistersFinding::UnreadConfig {
                    config: PathBuf::from(&config),
                    register: register.to_string(),
                }
            )]
        );
    }
}

/// The finding sits at the README.md that owes the link, so its text has to name the document and
/// the register.
#[test]
fn a_directory_home_readme_must_link_every_subdocument_of_any_heading_register() {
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
    assert_eq!(
        texts(&kind).0,
        "`docs/goals/goal-one.md` is not linked from its goal README"
    );
}

#[test]
fn a_subdocument_is_a_markdown_file_this_anchor_owns_and_nothing_else() {
    // The model also holds the Rust files of a home, and the README.md owes them no link.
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

/// When the options cannot be read, nobody knows whether `a-group` is declared, so it must not be
/// reported. The file has one valid shape, so the three causes share a repair.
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
        assert_eq!(
            texts(&kind).0,
            format!("the issue register's options do not parse: {error}")
        );
        assert_eq!(
            found,
            [("docs/open-issues/register.toml".to_string(), kind.clone())],
            "{text:?}"
        );
        assert!(
            texts(&kind)
                .1
                .starts_with("rewrite it as the one key `groups = [\"<group>\", ...]`"),
            "{text:?}: {found:#?}"
        );
    }
}

/// Taken for absent, the options would declare no group, and the directory would be reported as
/// undeclared.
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

/// An entry with another extension needs a new name, where any other file has to move. Git lists no
/// empty directory, so writing the first entry is what creates a missing group.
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
    // The register would leave the check without a sign. Its files exist, none of them is in the
    // model, and every check of an entry passes over nothing.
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
    // One of the two would answer for every entry of the shared home, and no citation of the other
    // would ever resolve.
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
    // With `..` the home would lie outside the anchor, and nothing would read the real one.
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
    // The directory passes a test of presence, but the walk never reads it as a document, so
    // nothing in it is checked.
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
    // A directory with the name of the file home is no home, and one named README.md introduces
    // nothing.
    let manifest = declaring("");
    let mut present = all_of("");
    present.retain(|p| p != "docs/goals.md");
    present.push("docs/goals.md".to_string());
    present.push("docs/goals.md/inside.md".to_string());
    let found = tree_findings(&manifest, &present);
    assert_eq!(
        found,
        [(
            "docs/goals.md".to_string(),
            TreeFinding::NoHeadingHome {
                anchor: "a-project".to_string(),
                register: "goal".to_string(),
                file: PathBuf::from("docs/goals.md"),
                dir: PathBuf::from("docs/goals"),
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
    let manifest = declaring_full("", "", "[]", "[\"docs/goals.md\"]", "[]", "[]");
    let found = tree_findings(&manifest, &all_of(""));
    assert_eq!(
        found,
        [(
            MANIFEST_NAME.to_string(),
            TreeFinding::HomeOutsideWalk {
                list: WalkList::SkipFiles,
                path: PathBuf::from("docs/goals.md"),
                register: "goal".to_string(),
                anchor: "a-project".to_string(),
            }
        )]
    );
}
