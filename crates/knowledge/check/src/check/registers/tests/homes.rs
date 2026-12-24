//! The tests of the register homes: the shape each register's home takes, its optional
//! introduction and its retired index, its subdocuments, its groups and its options file.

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
    // An empty file register's directory may be absent until its first entry, which a fresh
    // checkout shows once its last issue is closed: no finding is owed.
    let mut present = all_of("");
    present.retain(|p| !p.starts_with("docs/open-issues"));
    let found = tree_findings(&manifest, &present);
    assert!(found.is_empty(), "{found:#?}");
    // The goals home is required of the root, which carries the register `goal` alone. This
    // finding's text and the next one's, which each variant renders from its bricks, are
    // internal, and are compared whole here as a unit of the renderer.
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

/// The findings of this family alone over a listing, its documents and its options, each as its
/// location and its kind, under `manifest`: the earlier phases are not run, so a test of the
/// reserved paths does not depend on what phase 2 asks of the same tree.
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

/// The claim: a file register's introduction is optional, so a home holding an entry and no
/// README is judged by its entries alone. Mutation: `reserved` reporting a README that is not
/// there, caught.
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

/// The claims: a directory standing where a file, directory or `work` register's introduction
/// would be is one finding naming its removal and no second finding reading it
/// as a group; and the statement names the path. Mutations: `reserved`'s README test given
/// `if false {`, and `directory_contents`'s skip `if *path == home.readme || *path ==
/// home.index {` given `if *path == home.index {`, each caught.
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

/// The claims: an index at the root of a file or `work` register is refused and the refusal names the
/// migration; a directory at that path is refused with its removal as the repair.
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

/// The tree holding `docs`, with the root component's own documents.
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

/// An old home is one finding, as a file or a directory, at a component and at a location that no
/// longer names the register. It is known by an entry, under any title, or by its title once the
/// entries are gone. None of its entries is a finding, since that would stop the run before the
/// rest of the record is judged.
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

/// The names `rejected` and `tripwires` are free for anything that does not read as an old home,
/// and a register the project declares there keeps its entries.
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

/// The claim: a former index is never read as an entry, so it raises no
/// finding of an entry's shape. Mutation: `is_entry`'s `&& *rel != home.index` dropped, caught by
/// the title and introduction owed by an issue.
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

/// The claim: the refusal of a retired index names the migration's preview and application with
/// the project's command, and under `check --staged`, which judges what git would commit, the
/// staging of the removal the working-tree migration leaves unstaged.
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
    // Both shapes at once: the entries have two candidate places to land.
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
    // The directory shape alone, headed by its README: nothing is owed.
    let mut present = all_of("");
    present.retain(|p| p != "docs/goals.md");
    present.push("docs/goals".to_string());
    present.push("docs/goals/README.md".to_string());
    assert!(findings(&manifest, &present).is_empty());
}

#[test]
fn a_register_options_file_beside_a_heading_register_is_reported() {
    // A heading register has no per-instance option, so a file declaring one took effect
    // nowhere. Silent, it reads as configuration that did.
    let manifest = declaring("");
    let mut present = all_of("");
    present.retain(|p| p != "docs/goals.md");
    present.push("docs/goals".to_string());
    present.push("docs/goals/README.md".to_string());
    present.push("docs/goals/register.toml".to_string());
    let found = kinds_over(
        &manifest,
        &present,
        Model::from_documents(vec![(
            PathBuf::from("docs/goals/README.md"),
            "# Goals\n".to_string(),
        )]),
        &[("docs/goals/register.toml", "groups = []\n")],
    );
    assert_eq!(
        found,
        [(
            "docs/goals/register.toml".to_string(),
            RegistersFinding::ConfigBesideHeadingRegister {
                config: PathBuf::from("docs/goals/register.toml"),
                register: "goal".to_string(),
            }
        )]
    );
}

/// The claim: a subdocument a directory home's README does not link is one finding at the
/// README, naming the subdocument and the register. Mutation: `RegistersFinding::texts`'
/// `is not linked from its {register} README` given `is not linked from its README`, caught.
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
