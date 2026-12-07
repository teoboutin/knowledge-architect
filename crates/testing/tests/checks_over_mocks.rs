//! `check` driven through its public API over whole projects, not over strings.
//!
//! A mock project under `path@testing@tests/projects/` is a complete project: it carries its
//! own `knowledge-architect.toml` and its own documents, and it declares no table but the built-in ones.
//! That is what makes these tests worth more than the in-memory ones: a fixture written as a
//! string cannot exercise the walk, the exclusions, or a layout different from this repository's.
//!
//! **A test states what the tree holds, in a copy.** A run reads its committed generated files
//! from the tree, and no caller assembles what it reads, per `design@check@inputs-are-gathered`, so a
//! test about a generated file that is absent, current or edited makes that state in a copy of
//! the mock, a git repository of its own, and runs over it.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{LazyLock, OnceLock};

use knowledge_architect_check::commands::Gathered;
use knowledge_architect_check::{Finding, Manifest, Model, RenderContext};
use knowledge_architect_model as km;
use knowledge_architect_testing::{foundation, run_with, CHECKS};

fn source(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/projects")
        .join(name)
}

fn git(dir: &Path, args: &[&str]) {
    // The variables that would point it elsewhere are removed: a suite run from a commit hook inherits them.
    let out = Command::new("git")
        .args(args)
        .env_remove("GIT_DIR")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_WORK_TREE")
        .current_dir(dir)
        .output()
        .expect("git runs");
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

fn copy_tree(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("the copy's directory");
    for entry in std::fs::read_dir(from).expect("a readable mock") {
        let entry = entry.expect("a directory entry");
        let target = to.join(entry.file_name());
        if entry.file_type().expect("a file type").is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), &target).expect("a copied file");
        }
    }
}

/// A copy of a mock whose generated files `state` writes before git lists them, with its manifest.
/// The copy is removed when its guard is dropped.
///
/// It sits in the target directory under a random name, so two runs over one target directory do
/// not meet.
fn copy(tag: &str, name: &str, state: impl FnOnce(&Path)) -> (tempfile::TempDir, Manifest) {
    // Cargo makes this directory when it builds the test, and not again once it is removed.
    let target_tmp = Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::create_dir_all(target_tmp).expect("the target's directory for tests");
    let scratch =
        tempfile::TempDir::with_prefix_in(format!("klarch-checks-over-mocks-{tag}-"), target_tmp)
            .expect("a scratch directory");
    let dir = scratch.path();
    copy_tree(&source(name), dir);
    git(dir, &["init", "-q"]);
    git(dir, &["-c", "core.excludesFile=/dev/null", "add", "-A"]);
    state(dir);
    git(dir, &["-c", "core.excludesFile=/dev/null", "add", "-A"]);
    let manifest = Manifest::load(dir).expect("the copy's manifest");
    (scratch, manifest)
}

fn findings(manifest: &Manifest) -> Vec<Finding> {
    let model = Model::build(manifest, &[]).expect("a model");
    let gathered = Gathered::over(manifest, &model).expect("what a run reads");
    run_with(&model, manifest, &gathered.inputs(), &[]).findings
}

/// A project that carries what it declares reports nothing, over every built-in check.
#[test]
fn the_conformant_mocks_report_nothing_over_every_built_in_check() {
    for name in ["minimal", "dirhome", "core"] {
        // In place, so a committed index that has gone stale fails here.
        let manifest = Manifest::load(&source(name)).expect("the mock's manifest");
        let model = Model::build(&manifest, &[]).expect("a model");
        let gathered = Gathered::over(&manifest, &model).expect("what a run reads");
        let inputs = gathered.inputs();
        assert!(
            foundation(&model, &manifest, &inputs).is_ok(),
            "{name}: phases 1 to 3"
        );
        let found = run_with(&model, &manifest, &inputs, &[]).findings;
        assert!(found.is_empty(), "{name}: {found:#?}");
    }
}

mod planted {
    use super::*;

    use km::changelog::{Class, Heading, NoPlace, Version};
    use km::resolve::Cause;
    use knowledge_architect_check::{
        ChangelogFinding, CitationFreeRepair, EntriesRefusal, Fix, Found, GeneratedFinding,
        GeneratedRepair, IdForm, Label, LevelRefusal, LevelRepair, ListsFinding, Members,
        NavigationFile, OwedLevel, Position, Preamble, ReferencesFinding, Region, RegistersFinding,
        Source,
    };

    /// The generated files this project would have if they were current: the file-register
    /// indexes and the assembled changelog.
    fn current_indexes(manifest: &Manifest) -> HashMap<PathBuf, String> {
        let model = Model::build(manifest, &[]).expect("a model");
        let survey = km::listing::survey(manifest, &model).expect("a survey of the mock");
        km::generated::file_register_indexes(&model, manifest, &survey.present, &survey.directories)
            .into_iter()
            .chain(km::changelog::assembled_file(manifest, &model))
            .collect()
    }

    /// Writes each file of a generated set into a copy.
    fn write_all(dir: &Path, files: &HashMap<PathBuf, String>) {
        for (rel, text) in files {
            let path = dir.join(rel);
            std::fs::create_dir_all(path.parent().expect("a parent")).expect("a parent directory");
            std::fs::write(path, text).expect("a generated file");
        }
    }

    /// A copy with every generated file current but `ABSENT`, whose absence is the registers check's
    /// planted defect.
    fn current() -> (tempfile::TempDir, Manifest) {
        copy("current", "planted", |dir| {
            let mut want = current_indexes(&Manifest::load(dir).expect("the manifest"));
            want.remove(Path::new(ABSENT));
            write_all(dir, &want);
        })
    }

    /// The findings over a copy with every generated file current but for what `edit` does to the set.
    fn edited(tag: &str, edit: impl FnOnce(&mut HashMap<PathBuf, String>)) -> Vec<Finding> {
        let (_scratch, manifest) = copy(tag, "planted", |dir| {
            let mut want = current_indexes(&Manifest::load(dir).expect("the manifest"));
            edit(&mut want);
            write_all(dir, &want);
        });
        super::findings(&manifest)
    }

    /// The findings over a copy whose tree holds no generated file, computed once per run.
    fn none() -> Vec<Finding> {
        static FOUND: OnceLock<Vec<Finding>> = OnceLock::new();
        FOUND
            .get_or_init(|| {
                let (_scratch, manifest) = copy("none", "planted", |dir| {
                    let manifest = Manifest::load(dir).expect("the manifest");
                    for rel in current_indexes(&manifest).keys() {
                        let _ = std::fs::remove_file(dir.join(rel));
                    }
                });
                super::findings(&manifest)
            })
            .clone()
    }

    /// The findings over the copy `current` makes, computed once per run.
    fn findings() -> Vec<Finding> {
        static FOUND: OnceLock<Vec<Finding>> = OnceLock::new();
        FOUND
            .get_or_init(|| {
                let (_scratch, manifest) = current();
                super::findings(&manifest)
            })
            .clone()
    }

    /// The findings of the copy `current` makes at line `line` of `rel`.
    fn at_line(rel: &str, line: u32) -> Vec<Finding> {
        findings()
            .into_iter()
            .filter(|f| f.path() == Some(Path::new(rel)) && f.line() == Some(line))
            .map(comparable)
            .collect()
    }

    /// The findings of the copy `current` makes in `rel`, in the order the run gives them.
    fn in_file(rel: &str) -> Vec<Finding> {
        findings()
            .into_iter()
            .filter(|f| f.path() == Some(Path::new(rel)))
            .map(comparable)
            .collect()
    }

    /// The finding with the one brick a test cannot build set to `None`: the `link` of
    /// `Cause::AtMilestone`, a `PlanLink`, whose fields are private and which no public function
    /// builds. Every other brick is compared as the run raises it.
    fn comparable(mut f: Finding) -> Finding {
        if let Finding::References(Found {
            kind:
                ReferencesFinding::Unresolved {
                    cause: Cause::AtMilestone { link, .. },
                    ..
                },
            ..
        }) = &mut f
        {
            *link = None;
        }
        f
    }

    /// A one-line region of a file of the tree the run judged.
    fn line(path: &str, line: u32) -> Option<Source> {
        let at = Position { line, column: None };
        Some(Source::File {
            commit: None,
            path: PathBuf::from(path),
            region: Some(Region { start: at, end: at }),
        })
    }

    /// A file of the tree the run judged, as a whole.
    fn whole(path: &str) -> Option<Source> {
        Some(Source::File {
            commit: None,
            path: PathBuf::from(path),
            region: None,
        })
    }

    fn found<K>(kind: K, source: Option<Source>) -> Found<K> {
        Found {
            kind,
            source,
            fix: None,
        }
    }

    fn s(text: &str) -> String {
        text.to_string()
    }

    fn strings(texts: &[&str]) -> Vec<String> {
        texts.iter().map(|t| t.to_string()).collect()
    }

    fn lists(kind: ListsFinding, path: &str, at: u32) -> Finding {
        Finding::Lists(found(kind, line(path, at)))
    }

    fn registers(kind: RegistersFinding, path: &str) -> Finding {
        Finding::Registers(found(kind, whole(path)))
    }

    fn references(kind: ReferencesFinding, path: &str, at: u32) -> Finding {
        Finding::References(found(kind, line(path, at)))
    }

    fn changelog(kind: ChangelogFinding, source: Option<Source>) -> Finding {
        Finding::Changelog(found(kind, source))
    }

    /// The repair a file's level of `[walk.citation-free]` gives a finding, with no advice to
    /// rename.
    fn level(repair: CitationFreeRepair) -> LevelRepair {
        LevelRepair {
            repair,
            rename: false,
        }
    }

    /// The level's repair of an id written as a plain word, with the advice to rename.
    fn renamed(repair: CitationFreeRepair) -> LevelRepair {
        LevelRepair {
            repair,
            rename: true,
        }
    }

    /// A span the resolver refuses, in a file that is no goals home, at `path` and `at`.
    fn unresolved(span: &str, cause: Cause, path: &str, at: u32, repair: LevelRepair) -> Finding {
        references(
            ReferencesFinding::Unresolved {
                span: s(span),
                cause,
                file: PathBuf::from(path),
                goals_home: false,
                level: repair,
            },
            path,
            at,
        )
    }

    fn undefined(kind: &str, id: &str, home: &str) -> Cause {
        Cause::Undefined {
            anchor: s("planted"),
            kind: s(kind),
            id: s(id),
            home: s(home),
        }
    }

    fn malformed(
        span: &str,
        why: &'static str,
        path: &str,
        at: u32,
        repair: LevelRepair,
    ) -> Finding {
        references(
            ReferencesFinding::Malformed {
                span: s(span),
                why,
                repair: "write `<kind>@<anchor>@<id>`, and for a path `path@<anchor>@<path>`",
                goals_home: false,
                level: repair,
            },
            path,
            at,
        )
    }

    /// Every kind's name, as a finding of an anchor in the kind's position lists them.
    const KINDS: &str = "design, goal, principle, tripwire, rejected, issue, spec, milestone, \
                         thread, argument, criterion, acceptance, path, planned, register";

    fn anchor_in_kind(span: &str, head: &str, path: &str, at: u32, repair: LevelRepair) -> Finding {
        references(
            ReferencesFinding::AnchorInKindPosition {
                span: s(span),
                head: s(head),
                kinds: s(KINDS),
                goals_home: false,
                level: repair,
            },
            path,
            at,
        )
    }

    fn unanchored(span: &str, path: &str, at: u32, repair: LevelRepair) -> Finding {
        references(
            ReferencesFinding::UnanchoredPath {
                span: s(span),
                planned: false,
                goals_home: false,
                level: repair,
            },
            path,
            at,
        )
    }

    fn link(target: &str, path: &str, at: u32, repair: LevelRepair) -> Finding {
        references(
            ReferencesFinding::LinkOutsideNavigation {
                target: s(target),
                goals_home: false,
                level: repair,
            },
            path,
            at,
        )
    }

    fn wrapped(span: &str, path: &str, at: u32, repair: LevelRepair) -> Finding {
        references(
            ReferencesFinding::WrappedSpan {
                span: s(span),
                level: repair,
            },
            path,
            at,
        )
    }

    fn unquoted(token: &str, path: &str, at: u32, repair: LevelRepair) -> Finding {
        references(
            ReferencesFinding::UnquotedReference {
                token: s(token),
                goals_home: false,
                level: repair,
            },
            path,
            at,
        )
    }

    /// `planted-goal` written outside its reference form, `how`.
    fn goal_id(how: IdForm, path: &str, at: u32, repair: LevelRepair) -> Finding {
        references(
            ReferencesFinding::IdOutsideForm {
                id: s("planted-goal"),
                how,
                forms: strings(&["goal@planted-goal"]),
                level: repair,
            },
            path,
            at,
        )
    }

    fn refused(span: &str, refusal: LevelRefusal, path: &str, at: u32) -> Finding {
        references(
            ReferencesFinding::RefusedByLevel {
                span: s(span),
                refusal,
            },
            path,
            at,
        )
    }

    /// The index of a home, missing.
    fn no_index(register: &str, dir: &str) -> Finding {
        registers(
            RegistersFinding::NoNavigationFile {
                register: s(register),
                dir: PathBuf::from(dir),
                file: NavigationFile::Index,
                directory_in_place: false,
            },
            &format!("{dir}/index.md"),
        )
    }

    /// A generated file missing, which `index` writes with the bytes `generated` holds for it.
    fn missing(path: &str, generated: &HashMap<PathBuf, String>) -> Finding {
        Finding::Generated(Found {
            kind: GeneratedFinding::Missing {
                repair: GeneratedRepair::Index,
            },
            source: whole(path),
            fix: Some(Fix::Write {
                path: PathBuf::from(path),
                text: generated[Path::new(path)].clone(),
            }),
        })
    }

    fn version(major: u64, minor: u64, patch: u64) -> Version {
        Version {
            major,
            minor,
            patch,
        }
    }

    /// Every planted defect this project carries, by the check that reports it: the check's name,
    /// as `CHECKS` gives it, and each finding it raises over the copy `none` makes, whole: its
    /// variant with its bricks, its source and its fix, so the row's count is its list's length.
    ///
    /// A finding names its family, as the variant of `Finding` that wraps it, so the row a
    /// finding sits in is checked: `every_check_has_a_row_and_the_run_is_their_sum` asserts that
    /// each finding of a row is of that row's family, that the run raises each finding of the
    /// table once and nothing else, and that each check `CHECKS` reads has a row but `agents`. The
    /// project declares `harness = []`, as every mock but `unsound` does, so `agents` judges no
    /// installed set here and finds nothing; its defects are built by its unit tests and by the
    /// binary tests in a copy that serves the harness, since a mock that served it would hold every
    /// file of the shipped set, which changes with every version of the skills.
    ///
    /// The definition-site findings are not here: whether a home EXISTS is phase 2, and a slug
    /// or an entry id where none may sit is phase 3, and both are `unsound`'s.
    static PLANTED: LazyLock<[(&str, Vec<Finding>); 5]> = LazyLock::new(|| {
        planted(&Manifest::load(&source("planted")).expect("the mock's manifest"))
    });

    /// The table `PLANTED` holds, built over `manifest`, the project's, whose generated files and
    /// `[changelog]` table the bricks and the fixes of its findings carry.
    fn planted(manifest: &Manifest) -> [(&'static str, Vec<Finding>); 5] {
        let generated = current_indexes(manifest);
        let table = manifest.changelog().expect("a `[changelog]` table").clone();
        let kept = level(CitationFreeRepair::None);
        let all = level(CitationFreeRepair::All);
        let entries = level(CitationFreeRepair::Entries);
        [
            (
                "lists",
                vec![
                    // In docs/principles.md, one principle per defect of a `**Constrains:**` list:
                    // none, one with no item, and an item naming no Component beside an admitted
                    // `*`.
                    lists(
                        ListsFinding::NoConstrains {
                            id: s("rule-with-no-list"),
                        },
                        "docs/principles.md",
                        3,
                    ),
                    lists(
                        ListsFinding::EmptyConstrains {
                            id: s("rule-with-an-empty-list"),
                        },
                        "docs/principles.md",
                        9,
                    ),
                    lists(
                        ListsFinding::NoComponent {
                            id: s("rule-naming-no-component"),
                            item: s("`nowhere`"),
                            components: strings(&["planted", "widget", "gizmo"]),
                        },
                        "docs/principles.md",
                        17,
                    ),
                    // In docs/design.md, a `**Relies on:**` list naming a goal and a head its body
                    // does not cite, and one that is not its head's last block; in
                    // docs/rejected.md, a list on an entry that is no head and no principle. The
                    // principle listing a head in docs/principles.md is admitted.
                    lists(
                        ListsFinding::NeitherHeadNorPrinciple {
                            entry: s("design@planted@names-what-it-stands-on"),
                            named: s("goal@planted-goal"),
                        },
                        "docs/design.md",
                        18,
                    ),
                    lists(
                        ListsFinding::Uncited {
                            entry: s("design@planted@names-what-it-stands-on"),
                            named: s("design@planted@list-not-last"),
                        },
                        "docs/design.md",
                        19,
                    ),
                    lists(
                        ListsFinding::NotLast {
                            entry: s("design@planted@list-not-last"),
                            next: 29,
                        },
                        "docs/design.md",
                        25,
                    ),
                    lists(
                        ListsFinding::Elsewhere {
                            entry: s("rejected@planted@uncited-design"),
                            label: Label::ReliesOn,
                        },
                        "docs/rejected.md",
                        7,
                    ),
                    // Then a list holding an item that is no reference, its own entry and a
                    // repeated item; a list with no item; a near spelling of the label; and, in
                    // notes/lists.md, a list outside every entry.
                    lists(
                        ListsFinding::NotAReference {
                            entry: s("design@planted@malformed-list"),
                            item: s("the decision above"),
                        },
                        "docs/design.md",
                        37,
                    ),
                    lists(
                        ListsFinding::NamesItself {
                            entry: s("design@planted@malformed-list"),
                        },
                        "docs/design.md",
                        38,
                    ),
                    lists(
                        ListsFinding::NamedTwice {
                            entry: s("design@planted@malformed-list"),
                            named: s("design@planted@twice-defined"),
                        },
                        "docs/design.md",
                        40,
                    ),
                    lists(
                        ListsFinding::EmptyReliesOn {
                            entry: s("design@planted@empty-list"),
                        },
                        "docs/design.md",
                        46,
                    ),
                    lists(
                        ListsFinding::NearLabel {
                            label: Label::ReliesOn,
                            text: s("**Relies on**:"),
                        },
                        "docs/design.md",
                        52,
                    ),
                    lists(
                        ListsFinding::Outside {
                            label: Label::Constrains,
                        },
                        "notes/lists.md",
                        5,
                    ),
                ],
            ),
            (
                "references",
                vec![
                    // In notes/structure.md, one reference of each shape the resolver tells
                    // apart: dangling, unknown anchor, two and four segments, an anchor and a
                    // reserved anchor in kind position.
                    unresolved(
                        "design@planted@dangling-anchor",
                        undefined("design", "dangling-anchor", "design home"),
                        "notes/structure.md",
                        5,
                        kept,
                    ),
                    unresolved(
                        "design@nowhere@twice-defined",
                        Cause::TableUnknownAnchor {
                            anchor: s("nowhere"),
                            listed: s("planted, widget, gizmo, agent-config, plans, m-one, a-spec"),
                        },
                        "notes/structure.md",
                        7,
                        kept,
                    ),
                    malformed(
                        "design@planted",
                        "two segments; a reference has three",
                        "notes/structure.md",
                        9,
                        kept,
                    ),
                    malformed(
                        "design@planted@twice@defined",
                        "four or more segments; a reference has three",
                        "notes/structure.md",
                        11,
                        kept,
                    ),
                    anchor_in_kind(
                        "planted@notes/p.md",
                        "planted",
                        "notes/structure.md",
                        13,
                        kept,
                    ),
                    anchor_in_kind("*@notes/p.md", "*", "notes/structure.md", 15, kept),
                    // Then the path shapes: a dangling one, the unanchored bare form, a wrong kind
                    // claim, an escape that resolves here, a root pointer reaching inside the
                    // component, a generic pointer nothing carries; a dangling tripwire
                    // reference, a link outside a navigation home, and the retired `@` escape
                    // with its empty head.
                    unresolved(
                        "path@planted@notes/missing.md",
                        Cause::Missing {
                            target: PathBuf::from("notes/missing.md"),
                        },
                        "notes/structure.md",
                        25,
                        kept,
                    ),
                    unanchored("notes/missing.md", "notes/structure.md", 27, kept),
                    unresolved(
                        "path@planted@notes",
                        Cause::ClaimsFile,
                        "notes/structure.md",
                        29,
                        kept,
                    ),
                    unresolved(
                        "path@elsewhere@notes/p.md",
                        Cause::ResolvesHere {
                            form: s("path@planted@notes/p.md"),
                        },
                        "notes/structure.md",
                        31,
                        kept,
                    ),
                    unresolved(
                        "path@planted@parts/widget/README.md",
                        Cause::InsideDeeperAnchor { owner: s("widget") },
                        "notes/structure.md",
                        33,
                        kept,
                    ),
                    unresolved(
                        "path@*@notes/void.md",
                        Cause::InNoComponent,
                        "notes/structure.md",
                        35,
                        kept,
                    ),
                    unresolved(
                        "tripwire@planted@nothing",
                        undefined("tripwire", "nothing", "tripwires home"),
                        "notes/structure.md",
                        37,
                        kept,
                    ),
                    link("p.md", "notes/structure.md", 39, kept),
                    malformed(
                        "@notes/p.md",
                        "the kind segment is empty",
                        "notes/structure.md",
                        43,
                        kept,
                    ),
                    // In notes/plans.md, the five refusals of the plans layout: a spec, a
                    // milestone directory, a slice spec cited by path, a milestone named as a
                    // path's anchor, and a pointer from the root reaching inside `plans`.
                    unresolved(
                        "path@plans@specs/a-spec/README.md",
                        Cause::PlanDocumentByPath {
                            form: s("spec@plans@a-spec"),
                        },
                        "notes/plans.md",
                        6,
                        kept,
                    ),
                    unresolved(
                        "path@planted@docs/plans/milestones/m-one/",
                        Cause::PlanDocumentByPath {
                            form: s("milestone@plans@m-one"),
                        },
                        "notes/plans.md",
                        7,
                        kept,
                    ),
                    unresolved(
                        "path@plans@milestones/m-one/a-step/README.md",
                        Cause::PlanDocumentByPath {
                            form: s("spec@m-one@a-step"),
                        },
                        "notes/plans.md",
                        8,
                        kept,
                    ),
                    unresolved(
                        "path@m-one@a-step/README.md",
                        Cause::AtMilestone {
                            name: s("m-one"),
                            link: None,
                        },
                        "notes/plans.md",
                        9,
                        kept,
                    ),
                    unresolved(
                        "path@planted@docs/plans/README.md",
                        Cause::InsideDeeperAnchor { owner: s("plans") },
                        "notes/plans.md",
                        10,
                        kept,
                    ),
                    // And an item of a plan cited from outside it, which the scoped resolution
                    // refuses, and a harvested slice and an item it defines cited from outside its
                    // milestone.
                    unresolved(
                        "thread@m-one@planted-thread",
                        Cause::OutsidePlan {
                            plan: s("m-one"),
                            form: s("milestone@plans@m-one"),
                            id: s("planted-thread"),
                        },
                        "notes/plans.md",
                        12,
                        kept,
                    ),
                    unresolved(
                        "spec@m-one@a-landed-step",
                        Cause::Harvested {
                            milestone: s("m-one"),
                            form: s("milestone@plans@m-one"),
                            id: Some(s("a-landed-step")),
                        },
                        "notes/plans.md",
                        14,
                        kept,
                    ),
                    unresolved(
                        "thread@m-one@landed-thread",
                        Cause::OutsidePlan {
                            plan: s("m-one"),
                            form: s("milestone@plans@m-one"),
                            id: s("landed-thread"),
                        },
                        "notes/plans.md",
                        15,
                        kept,
                    ),
                    // A `rejected` entry no design entry cites, which the orphan check reports.
                    references(
                        ReferencesFinding::OrphanRejected {
                            id: s("uncited-design"),
                            anchor: s("planted"),
                        },
                        "docs/rejected.md",
                        3,
                    ),
                    // In notes/ids.md, a defined id written outside its reference form, once per
                    // lint.
                    unquoted("goal@planted-goal", "notes/ids.md", 5, kept),
                    goal_id(IdForm::Bare, "notes/ids.md", 7, kept),
                    goal_id(IdForm::Plain, "notes/ids.md", 9, kept),
                    // In docs/goals.md, a design head cited from a goals home, which resolves and
                    // is refused there, per `design@check@goals-home-cites-only-goals-and-root-homes`.
                    references(
                        ReferencesFinding::GoalsHomeCitation {
                            span: s("design@planted@twice-defined"),
                            owner: s("planted"),
                            level: kept,
                        },
                        "docs/goals.md",
                        7,
                    ),
                    // Under free/, the files `[walk.citation-free]` matches, one case each. At the
                    // level `all`: a reference that resolves and one that dangles, each the
                    // level's finding; an id lint, the unanchored path, a malformed span, an
                    // anchor in the kind's position, a link and a wrapped span, each named a
                    // rewrite in words.
                    refused(
                        "design@planted@twice-defined",
                        LevelRefusal::All,
                        "free/all-resolves.md",
                        3,
                    ),
                    refused(
                        "design@planted@no-such-decision",
                        LevelRefusal::All,
                        "free/all-dangles.md",
                        3,
                    ),
                    unquoted("goal@planted-goal", "free/all-ids.md", 3, all),
                    goal_id(IdForm::Bare, "free/all-ids.md", 5, all),
                    goal_id(
                        IdForm::Plain,
                        "free/all-ids.md",
                        7,
                        renamed(CitationFreeRepair::All),
                    ),
                    unanchored("notes/p.md", "free/all-path.md", 3, all),
                    malformed(
                        "design@planted",
                        "two segments; a reference has three",
                        "free/all-forms.md",
                        3,
                        all,
                    ),
                    anchor_in_kind("planted@notes/p.md", "planted", "free/all-forms.md", 5, all),
                    link(
                        "../notes/p.md",
                        "free/all-forms.md",
                        7,
                        level(CitationFreeRepair::AllLink),
                    ),
                    wrapped("design@planted@twice-defined", "free/all-forms.md", 9, all),
                    // At the level `entries`: what names an entry or an anchor of the project, and
                    // an admitted span that dangles; the id lints and the other lints, as in any
                    // file.
                    refused(
                        "design@planted@twice-defined",
                        LevelRefusal::Entries(EntriesRefusal::ProjectEntry),
                        "free/entries-refused.md",
                        3,
                    ),
                    refused(
                        "issue@planted@a-well-formed-one",
                        LevelRefusal::Entries(EntriesRefusal::ProjectEntry),
                        "free/entries-refused.md",
                        5,
                    ),
                    refused(
                        "planned@planted@free/later.md",
                        LevelRefusal::Entries(EntriesRefusal::Planned),
                        "free/entries-refused.md",
                        7,
                    ),
                    refused(
                        "path@planted@notes/p.md",
                        LevelRefusal::Entries(EntriesRefusal::ProjectAnchor),
                        "free/entries-refused.md",
                        9,
                    ),
                    refused(
                        "register@planted@design",
                        LevelRefusal::Entries(EntriesRefusal::ProjectAnchor),
                        "free/entries-refused.md",
                        11,
                    ),
                    unresolved(
                        "path@*@nowhere.md",
                        Cause::InNoComponent,
                        "free/entries-admitted.md",
                        15,
                        entries,
                    ),
                    goal_id(IdForm::Bare, "free/entries-ids.md", 3, entries),
                    goal_id(
                        IdForm::Plain,
                        "free/entries-ids.md",
                        5,
                        renamed(CitationFreeRepair::Entries),
                    ),
                    unanchored("notes/p.md", "free/entries-forms.md", 3, entries),
                    anchor_in_kind(
                        "planted@notes/p.md",
                        "planted",
                        "free/entries-forms.md",
                        5,
                        entries,
                    ),
                    link(
                        "../notes/p.md",
                        "free/entries-forms.md",
                        7,
                        level(CitationFreeRepair::EntriesLink),
                    ),
                    malformed(
                        "design@planted",
                        "two segments; a reference has three",
                        "free/entries-forms.md",
                        9,
                        entries,
                    ),
                    unquoted("goal@planted-goal", "free/entries-forms.md", 11, entries),
                    wrapped(
                        "design@planted@twice-defined",
                        "free/entries-forms.md",
                        13,
                        entries,
                    ),
                    // An admitted span, wrapped or outside backticks, keeps its own repair.
                    wrapped(
                        "path@elsewhere@another-project/README.md",
                        "free/entries-forms.md",
                        16,
                        kept,
                    ),
                    unquoted(
                        "path@elsewhere@another-project/README.md",
                        "free/entries-forms.md",
                        19,
                        kept,
                    ),
                    // And the dangling span of the file no glob matches.
                    unresolved(
                        "design@planted@no-such-decision",
                        undefined("design", "no-such-decision", "design home"),
                        "free/unmatched.md",
                        5,
                        kept,
                    ),
                    // And, in this copy that holds no generated file, the three READMEs' links to
                    // an index that is not there.
                    unresolved(
                        "index.md",
                        Cause::Missing {
                            target: PathBuf::from("docs/plans/milestones/index.md"),
                        },
                        "docs/plans/milestones/README.md",
                        3,
                        kept,
                    ),
                    unresolved(
                        "index.md",
                        Cause::Missing {
                            target: PathBuf::from("docs/plans/milestones/m-one/index.md"),
                        },
                        "docs/plans/milestones/m-one/README.md",
                        3,
                        kept,
                    ),
                    unresolved(
                        "index.md",
                        Cause::Missing {
                            target: PathBuf::from("docs/plans/specs/index.md"),
                        },
                        "docs/plans/specs/README.md",
                        3,
                        kept,
                    ),
                ],
            ),
            (
                "registers",
                vec![
                    // One defect per shape assertion over what is there: an undeclared kind, a
                    // missing owed subsection, an undeclared group, a file of another suffix, and
                    // frontmatter that does not parse.
                    registers(
                        RegistersFinding::UnacceptedValue {
                            key: s("kind"),
                            value: s("nonesuch"),
                            register: s("issue"),
                            accepted: strings(&[
                                "defect",
                                "observation",
                                "question",
                                "todo",
                                "deferred",
                                "design",
                            ]),
                        },
                        "docs/open-issues/a-wrong-kind.md",
                    ),
                    registers(
                        RegistersFinding::HeadingMissing {
                            register: s("issue"),
                            level: OwedLevel::Subsection,
                            name: s("What would close it"),
                            owed: strings(&["What", "Why it matters", "What would close it"]),
                            under: Some(s("Details")),
                        },
                        "docs/open-issues/a-missing-subsection.md",
                    ),
                    registers(
                        RegistersFinding::UndeclaredGroup {
                            name: s("an-undeclared-group"),
                            register: s("issue"),
                            members: Members::Entries,
                        },
                        "docs/open-issues/an-undeclared-group",
                    ),
                    registers(
                        RegistersFinding::NotAnEntry {
                            path: PathBuf::from("docs/open-issues/nonsense.txt"),
                            register: s("issue"),
                        },
                        "docs/open-issues/nonsense.txt",
                    ),
                    registers(
                        RegistersFinding::FrontmatterUnparsed {
                            register: s("issue"),
                            why: s("line 3 declares `kind` a second time"),
                            keys_declared: true,
                            built_in: true,
                        },
                        "docs/open-issues/two-kinds.md",
                    ),
                    // And, in this copy that holds no generated file, a missing index for each of
                    // the seven homes.
                    no_index("issue", "docs/open-issues"),
                    no_index("issue", "parts/widget/docs/open-issues"),
                    no_index("issue", "parts/gizmo/docs/open-issues"),
                    no_index("issue", "agent-config/open-issues"),
                    no_index("spec", "docs/plans/specs"),
                    no_index("milestone", "docs/plans/milestones"),
                    no_index("spec", "docs/plans/milestones/m-one"),
                ],
            ),
            (
                "generated",
                vec![
                    // Seven register indexes, four issue homes, the two plans homes and the one
                    // milestone, and the assembled changelog. This copy holds none of them, so
                    // each is reported missing, and its fix writes what the generator writes.
                    missing("docs/open-issues/index.md", &generated),
                    missing("parts/widget/docs/open-issues/index.md", &generated),
                    missing("parts/gizmo/docs/open-issues/index.md", &generated),
                    missing("notes/CHANGELOG.md", &generated),
                    missing("agent-config/open-issues/index.md", &generated),
                    missing("docs/plans/specs/index.md", &generated),
                    missing("docs/plans/milestones/index.md", &generated),
                    missing("docs/plans/milestones/m-one/index.md", &generated),
                ],
            ),
            (
                "changelog",
                vec![
                    // Each shown to discriminate by a mutation of `path@check@src/check/changelog/`,
                    // run over `every_check_has_a_row_and_the_run_is_their_sum`, each caught: in
                    // `grammar`, the order's `=> v < p,` made `=> true,`; each of the tests of an
                    // empty section, a class that is none and the preamble made `false`; the cause
                    // of an entry with no place, `no_place(table, &crate_.component,
                    // section.heading, entry)`, made `None::<crate::model::changelog::NoPlace>`;
                    // the `unclassed` test made `false && ...`; in `bump.rs`,
                    // `if !admitted.contains(version) {` made `if admitted.contains(version) {`;
                    // and in `include.rs`, the arm `(Some(Ok(false)), _) =>` made
                    // `(Some(Ok(true)), _) =>`. In `model`'s `path@model@src/changelogs/render.rs`,
                    // fn `place`, named in prose per
                    // `issue@model@a-rust-item-named-in-prose-has-no-checked-form`, each caught
                    // too: `if !table.categories().contains(&tag.category) {` made `if false {`,
                    // and `if !table.admits(&tag.category, component) {` made `if false {`.
                    //
                    // In parts/widget/CHANGELOG.md, one defect per rule of the grammar: an
                    // undeclared category, a category the Component is not admitted to, a class
                    // that is none, a section out of order, an entry with no tag in a classed
                    // version, and a section with no entry.
                    changelog(
                        ChangelogFinding::NoPlace {
                            cause: NoPlace::Undeclared {
                                category: s("Nonesuch"),
                                declared: strings(&["Migration", "New features", "Workflow"]),
                            },
                        },
                        line("parts/widget/CHANGELOG.md", 12),
                    ),
                    changelog(
                        ChangelogFinding::NoPlace {
                            cause: NoPlace::Restricted {
                                category: s("Workflow"),
                                admitted: strings(&["gizmo"]),
                                component: s("widget"),
                            },
                        },
                        line("parts/widget/CHANGELOG.md", 13),
                    ),
                    changelog(
                        ChangelogFinding::NoClass { word: s("mjor") },
                        line("parts/widget/CHANGELOG.md", 14),
                    ),
                    changelog(
                        ChangelogFinding::OutOfOrder {
                            section: Heading::Version(version(0, 2, 0)),
                        },
                        line("parts/widget/CHANGELOG.md", 20),
                    ),
                    changelog(
                        ChangelogFinding::NoPlace {
                            cause: NoPlace::Untagged {
                                section: Heading::Version(version(0, 2, 0)),
                            },
                        },
                        line("parts/widget/CHANGELOG.md", 23),
                    ),
                    changelog(
                        ChangelogFinding::EmptySection {
                            section: Heading::Version(version(0, 1, 5)),
                        },
                        line("parts/widget/CHANGELOG.md", 25),
                    ),
                    // In parts/gizmo/CHANGELOG.md, a preamble that does not name the assembled
                    // file, and a minor release after 0.2.1 numbered 0.4.0; in its Cargo.toml, an
                    // `include` that packages no changelog.
                    changelog(
                        ChangelogFinding::PreambleDiffers {
                            expected: Preamble {
                                table,
                                package: s("planted-gizmo"),
                                assembled: Some(PathBuf::from("notes/CHANGELOG.md")),
                            },
                        },
                        line("parts/gizmo/CHANGELOG.md", 1),
                    ),
                    changelog(
                        ChangelogFinding::Bump {
                            version: version(0, 4, 0),
                            previous: version(0, 2, 1),
                            class: Class::Minor,
                            carrier: Some(s("gizmo")),
                            admitted: vec![version(0, 3, 0)],
                        },
                        line("parts/gizmo/CHANGELOG.md", 13),
                    ),
                    changelog(
                        ChangelogFinding::IncludeLeavesOut {
                            package: s("planted-gizmo"),
                        },
                        whole("parts/gizmo/Cargo.toml"),
                    ),
                ],
            ),
        ]
    }

    #[test]
    fn every_check_has_a_row_and_the_run_is_their_sum() {
        let table = &*PLANTED;
        // Read off `CHECKS` rather than off the table, so a check added to the library with no
        // planted defect fails here instead of being absent from both.
        for name in CHECKS {
            // Every mock but `unsound` declares no harness, so `agents` finds nothing here: its
            // defects are built by its unit tests and by the binary tests in a copy, since a binary
            // run over a mock that served the harness would list every file of the shipped set.
            if name == "agents" {
                continue;
            }
            assert!(
                table.iter().any(|(n, _)| *n == name),
                "{name} has no row: every check owes a planted defect"
            );
        }
        // A finding names its family, so the row it sits in is checked, not this table's word.
        for (name, planted) in table {
            for finding in planted {
                assert_eq!(
                    finding.check(),
                    *name,
                    "{finding:#?} sits in the row {name}"
                );
            }
        }
        // And nothing is invented by running them together: each planted finding is raised once
        // and each raised finding is planted once, so the whole run is the rows' findings and
        // nothing else.
        let whole: Vec<Finding> = none().into_iter().map(comparable).collect();
        for (name, planted) in table {
            for finding in planted {
                let hits = whole.iter().filter(|f| *f == finding).count();
                assert_eq!(
                    hits, 1,
                    "{name}: {finding:#?} is raised {hits} times, in {whole:#?}"
                );
            }
        }
        for finding in &whole {
            let matched: Vec<&str> = table
                .iter()
                .flat_map(|(name, planted)| planted.iter().map(move |f| (*name, f)))
                .filter(|(_, f)| *f == finding)
                .map(|(name, _)| name)
                .collect();
            assert_eq!(matched.len(), 1, "{finding:#?} is planted in {matched:?}");
        }
    }

    /// The committed indexes of this project that are meant to be current: each is what the
    /// generator writes. The project's generated files are written by hand, so this list is
    /// the one place that tells a planted stale file from a drifted one. The other two
    /// register indexes are `ABSENT`, the registers check's planted missing index, and
    /// `STALE`, which lists no entry, beside the entry whose title says it was never
    /// regenerated.
    const CURRENT: [&str; 6] = [
        "agent-config/open-issues/index.md",
        "notes/CHANGELOG.md",
        "parts/gizmo/docs/open-issues/index.md",
        "docs/plans/milestones/index.md",
        "docs/plans/milestones/m-one/index.md",
        "docs/plans/specs/index.md",
    ];

    /// The register index whose absence is planted, and the one whose staleness is.
    const ABSENT: &str = "docs/open-issues/index.md";
    const STALE: &str = "parts/widget/docs/open-issues/index.md";

    /// Every register index of the project is current, absent or stale as the lists above
    /// say, so a planted defect that drifts to current, or an index dropped from `CURRENT`,
    /// fails here.
    #[test]
    fn every_committed_index_meant_to_be_current_is_what_the_generator_writes() {
        let manifest = Manifest::load(&source("planted")).expect("the mock's manifest");
        let want = current_indexes(&manifest);
        let mut listed: Vec<PathBuf> = CURRENT.iter().map(PathBuf::from).collect();
        listed.push(PathBuf::from(ABSENT));
        listed.push(PathBuf::from(STALE));
        listed.sort();
        let mut generated: Vec<PathBuf> = want.keys().cloned().collect();
        generated.sort();
        assert_eq!(listed, generated);
        for rel in CURRENT {
            let have =
                std::fs::read_to_string(manifest.root().join(rel)).expect("a committed index");
            assert_eq!(Some(&have), want.get(&PathBuf::from(rel)), "{rel}");
        }
        assert!(!manifest.root().join(ABSENT).exists(), "{ABSENT}");
        let stale = std::fs::read_to_string(manifest.root().join(STALE)).expect("committed");
        assert_ne!(Some(&stale), want.get(&PathBuf::from(STALE)), "{STALE}");
    }

    /// The findings of `found` that say a generated file is out of date.
    fn out_of_date(found: &[Finding]) -> Vec<&Finding> {
        found
            .iter()
            .filter(|f| {
                matches!(
                    f,
                    Finding::Generated(Found {
                        kind: GeneratedFinding::OutOfDate { .. },
                        ..
                    })
                )
            })
            .collect()
    }

    /// The finding that `path`, a file-register index or the assembled changelog, is out of date
    /// from `at`, with the fix that writes what the generator writes.
    fn stale_at(path: &str, at: u32) -> Finding {
        let manifest = Manifest::load(&source("planted")).expect("the mock's manifest");
        Finding::Generated(Found {
            kind: GeneratedFinding::OutOfDate {
                repair: GeneratedRepair::Index,
            },
            source: line(path, at),
            fix: Some(Fix::Write {
                path: PathBuf::from(path),
                text: current_indexes(&manifest)[Path::new(path)].clone(),
            }),
        })
    }

    /// The comparison is exact to the byte: an index that differs from its regeneration by
    /// one trailing line break alone is out of date, from the line after its last.
    #[test]
    fn an_index_that_differs_by_a_trailing_line_break_is_out_of_date() {
        let path = PathBuf::from(CURRENT[0]);
        let edited = edited("trailing-break", |c| {
            let text = format!("{}\n", c[&path]);
            c.insert(path.clone(), text);
        });
        assert_eq!(
            out_of_date(&edited),
            [&stale_at(CURRENT[0], 5)],
            "{edited:#?}"
        );
    }

    /// An edit that keeps the file's length is out of date too: the comparison reads the bytes.
    #[test]
    fn an_index_edited_to_the_same_length_is_out_of_date() {
        let path = PathBuf::from(CURRENT[0]);
        let edited = edited("same-length", |c| {
            let text = c[&path].replacen("index", "indeX", 1);
            assert_ne!(text, c[&path], "the edit changes a byte");
            c.insert(path.clone(), text);
        });
        assert!(
            out_of_date(&edited).contains(&&stale_at(CURRENT[0], 1)),
            "{edited:#?}"
        );
    }

    #[test]
    fn a_generated_file_that_is_absent_is_reported_as_missing() {
        let gone = none();
        let missing = gone
            .iter()
            .filter(|f| {
                matches!(
                    f,
                    Finding::Generated(Found {
                        kind: GeneratedFinding::Missing { .. },
                        ..
                    })
                )
            })
            .count();
        assert_eq!(
            missing, 8,
            "the seven register indexes and the assembled changelog: {gone:#?}"
        );
    }

    /// `design@model@plan-document-kinds`: a plan document is cited by its kind, so each `path`
    /// citation of one is refused with the kind form that resolves, from any anchor; and a
    /// pointer from the root at a file of `plans` that is no plan document reaches inside it.
    /// The form is the cause's brick, which its repair names.
    #[test]
    fn a_plan_document_cited_by_its_path_is_refused_with_the_form_that_resolves() {
        let want: Vec<Finding> = PLANTED
            .iter()
            .flat_map(|(_, planted)| planted)
            .filter(|f| f.path() == Some(Path::new("notes/plans.md")))
            .cloned()
            .collect();
        // Each refusal of the plans layout, and an item of a plan, a harvested slice and an item
        // it defines, cited from outside: each repair cites the plan whole.
        assert_eq!(want.len(), 8, "{want:#?}");
        assert_eq!(in_file("notes/plans.md"), want);
        // A milestone named as a path's anchor carries the file it names inside the plan, which a
        // `README.md` of the plan would reach by a relative link.
        let milestone = findings()
            .into_iter()
            .find(|f| f.path() == Some(Path::new("notes/plans.md")) && f.line() == Some(9));
        assert!(
            matches!(
                &milestone,
                Some(Finding::References(Found {
                    kind: ReferencesFinding::Unresolved {
                        cause: Cause::AtMilestone { link: Some(_), .. },
                        ..
                    },
                    ..
                }))
            ),
            "{milestone:#?}"
        );
    }

    /// A file-register index is judged the same way, and by its own bytes.
    ///
    /// The hand edit is in the rows rather than in the banner, because the banner is the one
    /// line a generator that produced nothing at all would still get right.
    #[test]
    fn a_hand_edited_file_register_index_is_reported_at_the_line_that_was_edited() {
        let rel = "parts/widget/docs/open-issues/index.md";
        let path = PathBuf::from(rel);
        let edited = edited("hand-edited", |c| {
            let text = c[&path].replace("| todo |", "| defect |");
            c.insert(path.clone(), text);
        });
        // The banner, the blank line, the count, the blank line, the header, the rule, the
        // row: the edit is in the row and the finding names it.
        assert_eq!(out_of_date(&edited), [&stale_at(rel, 7)], "{edited:#?}");
    }

    #[test]
    fn a_reference_whose_id_the_anchor_does_not_define_is_reported() {
        assert_eq!(
            at_line("notes/structure.md", 5),
            [unresolved(
                "design@planted@dangling-anchor",
                undefined("design", "dangling-anchor", "design home"),
                "notes/structure.md",
                5,
                level(CitationFreeRepair::None),
            )]
        );
    }

    #[test]
    fn a_reference_naming_an_anchor_that_is_not_declared_is_reported() {
        // A different repair from the one above, and the finding says which: the id exists,
        // and the anchor segment is what nothing resolves.
        assert_eq!(
            at_line("notes/structure.md", 7),
            [unresolved(
                "design@nowhere@twice-defined",
                Cause::TableUnknownAnchor {
                    anchor: s("nowhere"),
                    listed: s("planted, widget, gizmo, agent-config, plans, m-one, a-spec"),
                },
                "notes/structure.md",
                7,
                level(CitationFreeRepair::None),
            )]
        );
    }

    #[test]
    fn a_malformed_reference_is_reported_naming_the_segment_count() {
        let kept = level(CitationFreeRepair::None);
        assert_eq!(
            at_line("notes/structure.md", 9),
            [malformed(
                "design@planted",
                "two segments; a reference has three",
                "notes/structure.md",
                9,
                kept,
            )]
        );
        assert_eq!(
            at_line("notes/structure.md", 11),
            [malformed(
                "design@planted@twice@defined",
                "four or more segments; a reference has three",
                "notes/structure.md",
                11,
                kept,
            )]
        );
    }

    #[test]
    fn an_anchor_in_kind_position_is_reported_for_a_component_and_a_reserved_word() {
        let kept = level(CitationFreeRepair::None);
        assert_eq!(
            at_line("notes/structure.md", 13),
            [anchor_in_kind(
                "planted@notes/p.md",
                "planted",
                "notes/structure.md",
                13,
                kept
            )]
        );
        assert_eq!(
            at_line("notes/structure.md", 15),
            [anchor_in_kind(
                "*@notes/p.md",
                "*",
                "notes/structure.md",
                15,
                kept
            )]
        );
    }

    /// The claim: a backticked `#<id>` naming an entry, qualified or not, and a bare entry
    /// number, are read by no check. Observed failing before the lint was removed: lines 17
    /// and 19 were each reported as the retired slug reference form.
    #[test]
    fn a_hash_slug_span_and_a_bare_entry_number_are_read_by_no_check() {
        for line in [17, 19, 21] {
            assert_eq!(at_line("notes/structure.md", line), [], "{line}");
        }
    }

    /// The claim: each lint on a defined id reports its planted defect, a reference-shaped
    /// token outside backticks, an id in backticks alone and an id as a plain word, each naming
    /// the reference it is written for.
    #[test]
    fn each_lint_on_a_defined_id_reports_its_planted_defect() {
        let kept = level(CitationFreeRepair::None);
        assert_eq!(
            at_line("notes/ids.md", 5),
            [unquoted("goal@planted-goal", "notes/ids.md", 5, kept)]
        );
        assert_eq!(
            at_line("notes/ids.md", 7),
            [goal_id(IdForm::Bare, "notes/ids.md", 7, kept)]
        );
        assert_eq!(
            at_line("notes/ids.md", 9),
            [goal_id(IdForm::Plain, "notes/ids.md", 9, kept)]
        );
    }

    #[test]
    fn a_reference_across_a_component_boundary_resolves() {
        // Line 23 of that document points at the decision the component below the root
        // records. Neither the pointer nor the decision is the site of a finding, and the whole
        // comparison of `every_check_has_a_row_and_the_run_is_their_sum` asserts that every
        // finding is planted.
        assert_eq!(
            at_line("notes/structure.md", 23),
            [],
            "a qualified reference that resolves must be silent"
        );
        assert_eq!(in_file("parts/widget/docs/design.md"), []);
    }

    #[test]
    fn an_empty_head_in_front_of_a_path_shape_is_malformed_rather_than_silent() {
        assert_eq!(
            at_line("notes/structure.md", 43),
            [malformed(
                "@notes/p.md",
                "the kind segment is empty",
                "notes/structure.md",
                43,
                level(CitationFreeRepair::None),
            )]
        );
    }

    #[test]
    fn a_path_that_does_not_resolve_is_reported() {
        // Named by its cause rather than by a kind of finding: a declared tracker that is not
        // there is refused as well, and a test of the kind alone would pass while checking
        // neither.
        assert_eq!(
            at_line("notes/structure.md", 25),
            [unresolved(
                "path@planted@notes/missing.md",
                Cause::Missing {
                    target: PathBuf::from("notes/missing.md"),
                },
                "notes/structure.md",
                25,
                level(CitationFreeRepair::None),
            )]
        );
    }

    #[test]
    fn each_shape_of_the_path_kind_is_enforced_over_a_real_walk() {
        // One planted defect per path check, end to end; the unit tests carry the shapes,
        // and this asserts the walk delivers each to its check.
        let kept = level(CitationFreeRepair::None);
        let structure = "notes/structure.md";
        assert_eq!(
            at_line(structure, 27),
            [unanchored("notes/missing.md", structure, 27, kept)]
        );
        assert_eq!(
            at_line(structure, 29),
            [unresolved(
                "path@planted@notes",
                Cause::ClaimsFile,
                structure,
                29,
                kept
            )]
        );
        assert_eq!(
            at_line(structure, 31),
            [unresolved(
                "path@elsewhere@notes/p.md",
                Cause::ResolvesHere {
                    form: s("path@planted@notes/p.md"),
                },
                structure,
                31,
                kept,
            )]
        );
        assert_eq!(
            at_line(structure, 33),
            [unresolved(
                "path@planted@parts/widget/README.md",
                Cause::InsideDeeperAnchor { owner: s("widget") },
                structure,
                33,
                kept,
            )]
        );
        assert_eq!(
            at_line(structure, 35),
            [unresolved(
                "path@*@notes/void.md",
                Cause::InNoComponent,
                structure,
                35,
                kept
            )]
        );
        assert_eq!(at_line(structure, 39), [link("p.md", structure, 39, kept)]);
    }

    #[test]
    fn a_reference_to_another_register_is_resolved_in_that_register() {
        assert_eq!(
            at_line("notes/structure.md", 37),
            [unresolved(
                "tripwire@planted@nothing",
                undefined("tripwire", "nothing", "tripwires home"),
                "notes/structure.md",
                37,
                level(CitationFreeRepair::None),
            )]
        );
    }

    #[test]
    fn every_shape_a_file_register_asserts_has_a_planted_defect() {
        // One per shape assertion, over a real walk: the missing index, a kind the closed
        // list does not hold, a missing owed subsection, a subdirectory that is no declared
        // group, and a file of another suffix inside the instance. The retired file shape
        // and an id no reference can spell are `unsound`'s.
        let (name, planted) = &PLANTED[2];
        assert_eq!(*name, "registers");
        // In this copy every generated file is current but `ABSENT`, so of the missing indexes
        // its alone is reported.
        let want: Vec<Finding> = planted
            .iter()
            .filter(|f| {
                !matches!(
                    f,
                    Finding::Registers(Found {
                        kind: RegistersFinding::NoNavigationFile { .. },
                        ..
                    })
                ) || f.path() == Some(Path::new(ABSENT))
            })
            .cloned()
            .collect();
        assert_eq!(want.len(), 6, "{want:#?}");
        let have: Vec<Finding> = findings()
            .into_iter()
            .filter(|f| matches!(f, Finding::Registers(_)))
            .collect();
        for finding in &want {
            assert_eq!(
                have.iter().filter(|f| *f == finding).count(),
                1,
                "{finding:#?} in {have:#?}"
            );
        }
    }

    /// The claim is the wording: each fragment that the failure table of
    /// `agent@knowledge-architect-routing-reviewer` or of
    /// `agent@knowledge-architect-standing-state-reviewer` quotes, which an agent tells a finding
    /// by and which `design@knowledge-architect@printed-output-internal-unless-named` names, is in
    /// the statement of the planted finding that table row reads, its pieces in order. The
    /// routing reviewer's rows read findings of `references`, and the standing-state reviewer's
    /// findings of `registers`.
    #[test]
    fn each_fragment_a_reviewer_s_failure_table_quotes_is_in_the_finding_it_reads() {
        let all = findings();
        let statement = |rel: &str, line: Option<u32>| -> String {
            let family = if line.is_some() {
                "references"
            } else {
                "registers"
            };
            let hits: Vec<&Finding> = all
                .iter()
                .filter(|f| {
                    f.check() == family && f.path() == Some(Path::new(rel)) && f.line() == line
                })
                .collect();
            assert_eq!(hits.len(), 1, "{rel}:{line:?} in {all:#?}");
            hits[0].texts(&RenderContext::default()).0
        };
        let rows: [(&str, Option<u32>, &[&str]); 17] = [
            // The routing reviewer's.
            (
                "notes/structure.md",
                Some(5),
                &["is referenced and", "defines no"],
            ),
            (
                "notes/structure.md",
                Some(7),
                &["names", "which is no anchor of this project"],
            ),
            (
                "notes/structure.md",
                Some(13),
                &["opens with", "an anchor, where the kind goes"],
            ),
            (
                "notes/structure.md",
                Some(15),
                &["opens with", "an anchor, where the kind goes"],
            ),
            (
                "docs/rejected.md",
                Some(3),
                &["is cited by no design entry and no principle"],
            ),
            (
                "notes/structure.md",
                Some(27),
                &["is shaped like a path and names no anchor"],
            ),
            (
                "notes/structure.md",
                Some(25),
                &["`path@planted@notes/missing.md` does not exist, at `notes/missing.md`"],
            ),
            (
                "notes/structure.md",
                Some(29),
                &["claims a file and names a directory"],
            ),
            (
                "notes/structure.md",
                Some(33),
                &["reaches inside the anchor"],
            ),
            (
                "notes/structure.md",
                Some(39),
                &["is linked from a file that is not a navigation home"],
            ),
            (
                "notes/ids.md",
                Some(5),
                &["is a reference written without backticks"],
            ),
            (
                "notes/ids.md",
                Some(7),
                &["is written in backticks without its kind"],
            ),
            ("notes/ids.md", Some(9), &["is written as a plain word"]),
            // The standing-state reviewer's.
            ("docs/open-issues/index.md", None, &["has no index.md"]),
            (
                "docs/open-issues/a-missing-subsection.md",
                None,
                &["this", "entry carries no", "after the ones before it"],
            ),
            (
                "docs/open-issues/a-wrong-kind.md",
                None,
                &["is no accepted value"],
            ),
            (
                "docs/open-issues/an-undeclared-group",
                None,
                &[
                    "is a subdirectory of the",
                    "register and is no declared group",
                ],
            ),
        ];
        for (rel, line, pieces) in rows {
            let what = statement(rel, line);
            let mut rest = what.as_str();
            for piece in pieces {
                let at = rest
                    .find(piece)
                    .unwrap_or_else(|| panic!("{rel}:{line:?}: {piece:?} in order in {what:?}"));
                rest = &rest[at + piece.len()..];
            }
        }
    }

    /// Every finding over a copy of the project whose file is under free/, whole.
    fn free_findings() -> Vec<Finding> {
        let (_scratch, manifest) = current();
        super::findings(&manifest)
            .into_iter()
            .filter(|f| f.path().expect("a path").starts_with("free"))
            .collect()
    }

    /// The findings of `free` at the file `rel`.
    fn at(free: &[Finding], rel: &str) -> Vec<Finding> {
        free.iter()
            .filter(|f| f.path().expect("a path") == Path::new(rel))
            .cloned()
            .collect()
    }

    /// The repair's text of the one finding of `free` at `rel` and `line`, for a claim on its
    /// wording.
    fn repair(free: &[Finding], rel: &str, line: u32) -> String {
        let hits: Vec<&Finding> = free
            .iter()
            .filter(|f| f.path().expect("a path") == Path::new(rel) && f.line() == Some(line))
            .collect();
        assert_eq!(hits.len(), 1, "{rel}:{line} in {free:#?}");
        hits[0].texts(&RenderContext::default()).1
    }

    /// The claim: a reference in a file at the level `all` is the level's
    /// finding whether or not it resolves, and the same two spans in a file no glob matches are
    /// nothing and a dangling reference. Mutation checked, caught: in `judge_part`, a reference
    /// resolved before the level is asked, its cause reported and the span left.
    #[test]
    fn a_reference_in_an_all_file_is_a_finding_whether_or_not_it_resolves() {
        let free = free_findings();
        assert_eq!(
            at(&free, "free/all-resolves.md"),
            [refused(
                "design@planted@twice-defined",
                LevelRefusal::All,
                "free/all-resolves.md",
                3
            )]
        );
        assert_eq!(
            at(&free, "free/all-dangles.md"),
            [refused(
                "design@planted@no-such-decision",
                LevelRefusal::All,
                "free/all-dangles.md",
                3
            )]
        );
        assert_eq!(
            at(&free, "free/unmatched.md"),
            [unresolved(
                "design@planted@no-such-decision",
                undefined("design", "no-such-decision", "design home"),
                "free/unmatched.md",
                5,
                level(CitationFreeRepair::None),
            )]
        );
    }

    /// The claim: a placeholder, a span holding an angle bracket, passes at both levels.
    /// Mutation checked, caught: the angle brackets dropped from the second class of `AT_SPAN` in
    /// `path@model@src/scan.rs`, so the placeholder is read as a reference.
    #[test]
    fn a_placeholder_passes_at_both_levels() {
        let free = free_findings();
        assert_eq!(at(&free, "free/all-placeholder.md"), []);
        assert_eq!(at(&free, "free/entries-placeholder.md"), []);
    }

    /// The claim, its cases of no harness kind: at the level `entries`, a reference to a
    /// design entry or to an issue, a `planned` reference, and a `path` or a `register` reference
    /// naming a declared Component are findings; a `path` under `elsewhere`, `*` or `plans`, a
    /// `register` reference under `*` or `plans` and `register@goal` are not, and each admitted
    /// span is still resolved, so the one that dangles is reported as dangling. Mutations checked,
    /// each caught, in `refused_at_entries` of `path@check@src/check/citation_free.rs`: an entry
    /// reference admitted; every anchor admitted under a `path` or `register` kind; the arm of a
    /// `planned` reference removed; and the root's register home refused. And in `judge_part`, an
    /// admitted span at the level `entries` left unresolved.
    #[test]
    fn the_level_entries_gives_each_kind_its_verdict() {
        let free = free_findings();
        let file = "free/entries-refused.md";
        let entry = LevelRefusal::Entries(EntriesRefusal::ProjectEntry);
        let anchor = LevelRefusal::Entries(EntriesRefusal::ProjectAnchor);
        assert_eq!(
            at(&free, file),
            [
                refused("design@planted@twice-defined", entry, file, 3),
                refused("issue@planted@a-well-formed-one", entry, file, 5),
                refused(
                    "planned@planted@free/later.md",
                    LevelRefusal::Entries(EntriesRefusal::Planned),
                    file,
                    7
                ),
                refused("path@planted@notes/p.md", anchor, file, 9),
                refused("register@planted@design", anchor, file, 11),
            ]
        );
        assert_eq!(
            at(&free, "free/entries-admitted.md"),
            [unresolved(
                "path@*@nowhere.md",
                Cause::InNoComponent,
                "free/entries-admitted.md",
                15,
                level(CitationFreeRepair::Entries),
            )]
        );
    }

    /// The claim: the id lints read a citation-free file, a backticked span and a plain word that
    /// are a defined id reported at both levels, each given its level's repair and a plain word
    /// the advice to rename; and at both levels the repair is a rewrite in words, which names no
    /// reference to the entry: at the level `entries` that reference is what the file refuses too.
    /// The repair a finding is given is its brick; that the repair names no reference is a claim
    /// on its wording, read in its text, as
    /// `design@knowledge-architect@cause-text-by-fragment-unless-absence` asks of a claim of
    /// absence. Mutations checked, each caught, in `citation_free::repairs_at`: its arm of the
    /// level `entries` made to leave every repair, `(Level::Entries, _) => return,`; its arm of
    /// the level `all` the same, `(Level::All, _) => return,`; and the advice to rename dropped
    /// from a plain word's repair.
    #[test]
    fn the_id_lints_read_a_citation_free_file_and_name_a_rewrite_at_both_levels() {
        let free = free_findings();
        let entries = level(CitationFreeRepair::Entries);
        let all = level(CitationFreeRepair::All);
        assert_eq!(
            at(&free, "free/entries-ids.md"),
            [
                goal_id(IdForm::Bare, "free/entries-ids.md", 3, entries),
                goal_id(
                    IdForm::Plain,
                    "free/entries-ids.md",
                    5,
                    renamed(CitationFreeRepair::Entries)
                ),
            ]
        );
        assert_eq!(
            at(&free, "free/all-ids.md"),
            [
                unquoted("goal@planted-goal", "free/all-ids.md", 3, all),
                goal_id(IdForm::Bare, "free/all-ids.md", 5, all),
                goal_id(
                    IdForm::Plain,
                    "free/all-ids.md",
                    7,
                    renamed(CitationFreeRepair::All)
                ),
            ]
        );
        for line in [3, 5] {
            let action = repair(&free, "free/entries-ids.md", line);
            assert!(
                action.starts_with("rewrite the sentence in words"),
                "{line}: {action}"
            );
            assert!(!action.contains("goal@planted-goal"), "{line}: {action}");
        }
        assert!(repair(&free, "free/entries-ids.md", 5).contains("rename what it names"));
        for line in [3, 5, 7] {
            let action = repair(&free, "free/all-ids.md", line);
            assert!(
                action.starts_with("rewrite the sentence in words"),
                "{line}: {action}"
            );
            assert!(!action.contains("goal@planted-goal"), "{line}: {action}");
        }
        assert!(repair(&free, "free/all-ids.md", 7).contains("rename what it names"));
    }

    /// The claim: the unanchored-path lint reads a citation-free file, and at the level `all` its
    /// repair is the level's, a rewrite in words, not the `path` form. The repair a finding is
    /// given is its brick; that the repair does not name the `path` form is a claim on its
    /// wording, read in its text. Mutation checked, caught: in `citation_free::repairs_at`, the
    /// arm of the level `all` made to leave an unanchored path's repair,
    /// `(Level::All, Observation::UnanchoredPath(_)) => return,` before the arm of every other
    /// finding, so it names the `path` form.
    #[test]
    fn the_unanchored_path_lint_names_a_rewrite_in_an_all_file() {
        let free = free_findings();
        assert_eq!(
            at(&free, "free/all-path.md"),
            [unanchored(
                "notes/p.md",
                "free/all-path.md",
                3,
                level(CitationFreeRepair::All)
            )]
        );
        let action = repair(&free, "free/all-path.md", 3);
        assert!(
            action.starts_with("rewrite the sentence in words"),
            "{action}"
        );
        assert!(!action.contains("path@<anchor>"), "{action}");
    }

    /// The claim is the wording: no repair a finding under free/ names is the span with its
    /// backticks removed, and in a file at the level `all` each names a rewrite in words, a
    /// malformed span's, an anchor in the kind's position's, a link's and a wrapped span's
    /// included, a link's being the rewrite of the link. A claim of absence over a repair's text,
    /// so it reads the text, as `design@knowledge-architect@cause-text-by-fragment-unless-absence`
    /// asks. Mutations checked, each caught, in `citation_free::repairs_at`: a wrapped span's
    /// findings left as they are at the level `all`,
    /// `(Level::All, Observation::WrappedSpan(_)) => return,` before the arm of every other
    /// finding; and a link's findings named `ALL_REPAIR`, the arm of a link at the level `all`
    /// removed.
    #[test]
    fn no_repair_of_a_citation_free_file_is_the_span_without_its_backticks() {
        let free = free_findings();
        assert!(!free.is_empty());
        for f in &free {
            // The span with its backticks removed is the span in the repair's text outside
            // backticks: a reference the repair names in backticks keeps them.
            let (what, action) = f.texts(&RenderContext::default());
            let span = what.split('`').nth(1).expect("a finding names its span");
            let plain: String = action.split('`').step_by(2).collect();
            assert!(!plain.contains(span), "{f}");
            let rel = f.path().expect("a path").to_string_lossy();
            if rel.starts_with("free/all-") {
                assert!(action.starts_with("rewrite the "), "{f}");
                assert!(!action.contains("path@<anchor>"), "{f}");
            }
        }
        for line in [3, 5, 9] {
            let action = repair(&free, "free/all-forms.md", line);
            assert!(
                action.starts_with("rewrite the sentence in words"),
                "{line}: {action}"
            );
        }
        assert!(repair(&free, "free/all-forms.md", 7).starts_with("rewrite the link in words"));
    }

    /// The claim: at the level `entries` no repair names a form the level refuses, a reference to
    /// an entry or to an anchor of the project, so following a repair never raises the level's own
    /// finding. The unanchored path, an anchor in the kind's position, a malformed span, a
    /// reference outside backticks or wrapped that the level refuses, and an admitted `path` span
    /// that dangles are given the level's repair, a rewrite in words, and a link the rewrite of
    /// the link; a wrapped span and a reference outside backticks that the level admits keep
    /// their own repair, which names the span itself. The repair each is given is its brick; that
    /// a repair names no refused form is a claim on its wording, read in its text, as
    /// `design@knowledge-architect@cause-text-by-fragment-unless-absence` asks of a claim of
    /// absence. Mutations checked, each caught, in `citation_free::repairs_at`: the arm of a link
    /// at the level `entries` removed, so a link is named `ENTRIES_REPAIR`; the guard that keeps an
    /// admitted wrapped span's repair made never to hold, `if false`; the same for a reference
    /// outside backticks; and the test of the level in `admitted` made to admit every span,
    /// `refused_at_entries(&candidate, anchors).is_none()` made `true`.
    #[test]
    fn no_repair_at_the_level_entries_names_a_form_it_refuses() {
        let free = free_findings();
        let file = "free/entries-forms.md";
        let entries = level(CitationFreeRepair::Entries);
        let kept = level(CitationFreeRepair::None);
        assert_eq!(
            at(&free, file),
            [
                unanchored("notes/p.md", file, 3, entries),
                anchor_in_kind("planted@notes/p.md", "planted", file, 5, entries),
                link(
                    "../notes/p.md",
                    file,
                    7,
                    level(CitationFreeRepair::EntriesLink)
                ),
                malformed(
                    "design@planted",
                    "two segments; a reference has three",
                    file,
                    9,
                    entries
                ),
                unquoted("goal@planted-goal", file, 11, entries),
                wrapped("design@planted@twice-defined", file, 13, entries),
                wrapped("path@elsewhere@another-project/README.md", file, 16, kept),
                unquoted("path@elsewhere@another-project/README.md", file, 19, kept),
            ]
        );
        let rewritten = [
            ("free/entries-forms.md", 3),
            ("free/entries-forms.md", 5),
            ("free/entries-forms.md", 9),
            ("free/entries-forms.md", 11),
            ("free/entries-forms.md", 13),
            ("free/entries-admitted.md", 15),
        ];
        for (rel, line) in rewritten {
            let action = repair(&free, rel, line);
            assert!(
                action.starts_with("rewrite the sentence in words"),
                "{rel}:{line}: {action}"
            );
            for refused in [
                "`path@<anchor>@",
                "`path@planted@",
                "`goal@planted",
                "`design@planted",
            ] {
                assert!(!action.contains(refused), "{rel}:{line}: {action}");
            }
        }
        assert!(repair(&free, file, 7).starts_with("rewrite the link in words"));
        assert!(repair(&free, file, 16).starts_with("keep the span on one line"));
        assert!(repair(&free, file, 19)
            .starts_with("write it in backticks, as `path@elsewhere@another-project/README.md`"));
    }

    /// The claim: a declaration of `[walk.citation-free]` changes no count of the summary line, a
    /// span the level refuses counting as a reference judged as one it admits does. Measured as
    /// the references counted over the mock with its table and over a copy without it. Mutation
    /// checked, caught: in `judge_part`, the count of a span the level refuses removed.
    #[test]
    fn the_declaration_changes_no_count_of_references() {
        let counted = |tag: &str, strip: bool| {
            let (_scratch, manifest) = copy(tag, "planted", |dir| {
                if strip {
                    let path = dir.join("knowledge-architect.toml");
                    let text = std::fs::read_to_string(&path).expect("the manifest");
                    let kept: Vec<&str> = text
                        .lines()
                        .filter(|l| {
                            !l.starts_with("[walk.citation-free]")
                                && !l.starts_with("all = ")
                                && !l.starts_with("entries = ")
                        })
                        .collect();
                    assert_eq!(text.lines().count() - kept.len(), 3, "{text}");
                    std::fs::write(&path, kept.join("\n")).expect("the manifest rewritten");
                }
            });
            let model = Model::build(&manifest, &[]).expect("a model");
            let gathered = Gathered::over(&manifest, &model).expect("what a run reads");
            let report = run_with(&model, &manifest, &gathered.inputs(), &[]);
            assert_eq!(
                report.phase,
                km::foundation::Phase::Content,
                "{tag}: {:#?}",
                report.findings
            );
            report.structure.references
        };
        assert_eq!(
            counted("count-declared", false),
            counted("count-undeclared", true)
        );
    }

    #[test]
    fn a_well_formed_entry_produces_no_finding() {
        // The negative half. Without it the entry checks could fire on everything and every
        // planted assertion above would still pass.
        assert_eq!(in_file("docs/open-issues/a-well-formed-one.md"), []);
    }
}
