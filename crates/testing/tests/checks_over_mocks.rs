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
use std::sync::OnceLock;

use knowledge_architect_check::commands::Gathered;
use knowledge_architect_check::{Finding, Manifest, Model};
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
        let found: Vec<String> = run_with(&model, &manifest, &inputs, &[])
            .findings
            .iter()
            .map(|f| f.to_string())
            .collect();
        assert!(found.is_empty(), "{name}: {found:#?}");
    }
}

mod planted {
    use super::*;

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

    /// The findings of `check`'s last phase over a copy of the project.
    fn as_lines(manifest: &Manifest) -> Vec<String> {
        super::findings(manifest)
            .iter()
            .map(|f| format!("{}  {}", f.location(), f.custom().expect("a custom").what))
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
    fn edited(tag: &str, edit: impl FnOnce(&mut HashMap<PathBuf, String>)) -> Vec<String> {
        let (_scratch, manifest) = copy(tag, "planted", |dir| {
            let mut want = current_indexes(&Manifest::load(dir).expect("the manifest"));
            edit(&mut want);
            write_all(dir, &want);
        });
        as_lines(&manifest)
    }

    /// The findings over a copy whose tree holds no generated file, computed once per run.
    fn none() -> Vec<String> {
        static LINES: OnceLock<Vec<String>> = OnceLock::new();
        LINES
            .get_or_init(|| {
                let (_scratch, manifest) = copy("none", "planted", |dir| {
                    let manifest = Manifest::load(dir).expect("the manifest");
                    for rel in current_indexes(&manifest).keys() {
                        let _ = std::fs::remove_file(dir.join(rel));
                    }
                });
                as_lines(&manifest)
            })
            .clone()
    }

    /// The findings over the copy `current` makes, computed once per run.
    fn findings() -> Vec<String> {
        static LINES: OnceLock<Vec<String>> = OnceLock::new();
        LINES
            .get_or_init(|| {
                let (_scratch, manifest) = current();
                as_lines(&manifest)
            })
            .clone()
    }

    /// Every planted defect this project carries, by the check that reports it: the check, and
    /// the start of each finding it produces, its location and then its text, so the row's count
    /// is its list's length. Each fragment starts exactly one finding of the run over `none`, and
    /// each finding exactly one fragment, which `every_check_has_a_row_and_the_run_is_their_sum`
    /// asserts, with a row for each check `CHECKS` reads, so a check with no planted defect fails
    /// there. A fragment starts with its location because a location can hold another: the
    /// index of `widget`'s issue home ends with the root's.
    ///
    /// A finding carries no name of the check that raised it, so what the test holds is the set
    /// of findings, not which check raised each: a fragment written in another check's row
    /// passes, and the row it sits in is this table's word.
    ///
    /// The definition-site findings are not here: whether a home EXISTS is phase 2, and a slug
    /// or an entry id where none may sit is phase 3, and both are `unsound`'s.
    const PLANTED: [(&str, &[&str]); 5] = [
        (
            "lists",
            &[
                // In docs/principles.md, one principle per defect of a `**Constrains:**` list: none,
                // one with no item, and an item naming no Component beside an admitted `*`.
                "docs/principles.md:3  the principle `rule-with-no-list` carries no",
                "docs/principles.md:9  the `**Constrains:**` list of the principle `rule-with-an-empty-list` holds no item",
                "docs/principles.md:17  the `**Constrains:**` list of the principle `rule-naming-no-component` holds an item that names no Component: `nowhere`",
                // In docs/design.md, a `**Relies on:**` list naming a goal and a head its body does
                // not cite, and one that is not its head's last block; in docs/rejected.md, a list
                // on an entry that is no head and no principle. The principle listing a head in
                // docs/principles.md is admitted.
                "docs/design.md:18  the `**Relies on:**` list of `design@planted@names-what-it-stands-on` names `goal@planted-goal`, which is neither",
                "docs/design.md:19  the `**Relies on:**` list of `design@planted@names-what-it-stands-on` names `design@planted@list-not-last`, which the entry's body does not cite",
                "docs/design.md:25  the `**Relies on:**` list of `design@planted@list-not-last` is not the last block of the entry: line 29 follows it",
                "docs/rejected.md:7  `rejected@planted@uncited-design` carries a `**Relies on:**` list",
                // Then a list holding an item that is no reference, its own entry and a repeated
                // item; a list with no item; a near spelling of the label; and, in notes/lists.md,
                // a list outside every entry.
                "docs/design.md:37  the `**Relies on:**` list of `design@planted@malformed-list` holds an item that is not one reference",
                "docs/design.md:38  the `**Relies on:**` list of `design@planted@malformed-list` names the entry itself",
                "docs/design.md:40  the `**Relies on:**` list of `design@planted@malformed-list` names `design@planted@twice-defined` a second time",
                "docs/design.md:46  the `**Relies on:**` list of `design@planted@empty-list` holds no item",
                "docs/design.md:52  `**Relies on**:` reads as the label `**Relies on:**` and is none",
                "notes/lists.md:5  a `**Constrains:**` list stands outside every entry",
            ],
        ),
        (
            "references",
            &[
                // In notes/structure.md, one reference of each shape the resolver tells apart:
                // dangling, unknown anchor, two and four segments, an anchor and a reserved
                // anchor in kind position.
                "notes/structure.md:5  `design@planted@dangling-anchor` is referenced",
                "notes/structure.md:7  `design@nowhere@twice-defined` names `nowhere`",
                "notes/structure.md:9  `design@planted` is malformed",
                "notes/structure.md:11  `design@planted@twice@defined` is malformed",
                "notes/structure.md:13  `planted@notes/p.md` opens with",
                "notes/structure.md:15  `*@notes/p.md` opens with",
                // Then the path shapes: a dangling one, the unanchored bare form, a wrong kind
                // claim, an escape that resolves here, a root pointer reaching inside the
                // component, a generic pointer nothing carries; a dangling tripwire reference, a
                // link outside a navigation home, and the retired `@` escape with its empty head.
                "notes/structure.md:25  `path@planted@notes/missing.md` does not exist",
                "notes/structure.md:27  `notes/missing.md` is shaped like a path",
                "notes/structure.md:29  `path@planted@notes` claims a file and names a directory",
                "notes/structure.md:31  `path@elsewhere@notes/p.md` resolves in this tree",
                "notes/structure.md:33  `path@planted@parts/widget/README.md` reaches inside",
                "notes/structure.md:35  `path@*@notes/void.md` resolves in no component",
                "notes/structure.md:37  `tripwire@planted@nothing` is referenced",
                "notes/structure.md:39  `p.md` is linked from a file that is not a navigation home",
                "notes/structure.md:43  `@notes/p.md` is malformed",
                // In notes/plans.md, the five refusals of the plans layout: a spec, a milestone
                // directory, a slice spec cited by path, a milestone named as a path's anchor,
                // and a pointer from the root reaching inside `plans`.
                "notes/plans.md:6  `path@plans@specs/a-spec/README.md` cites a plan document",
                "notes/plans.md:7  `path@planted@docs/plans/milestones/m-one/` cites a plan document",
                "notes/plans.md:8  `path@plans@milestones/m-one/a-step/README.md` cites a plan document",
                "notes/plans.md:9  `path@m-one@a-step/README.md` names the milestone `m-one`",
                "notes/plans.md:10  `path@planted@docs/plans/README.md` reaches inside",
                // And an item of a plan cited from outside it, which the scoped resolution
                // refuses, and a harvested slice and an item it defines cited from outside its
                // milestone.
                "notes/plans.md:12  `thread@m-one@planted-thread` cites an item",
                "notes/plans.md:14  `spec@m-one@a-landed-step` cites the harvested slice",
                "notes/plans.md:15  `thread@m-one@landed-thread` cites an item",
                // A `rejected` entry no design entry cites, which the orphan check reports.
                "docs/rejected.md:3  the `rejected` entry `uncited-design`",
                // In notes/ids.md, a defined id written outside its reference form, once per lint.
                "notes/ids.md:5  `goal@planted-goal` is a reference written without backticks",
                "notes/ids.md:7  `planted-goal` is written in backticks without its kind",
                "notes/ids.md:9  `planted-goal` is written as a plain word",
                // In docs/goals.md, a design head cited from a goals home, which resolves and is
                // refused there, per `design@check@goals-home-cites-only-goals-and-root-homes`.
                "docs/goals.md:7  `design@planted@twice-defined` is cited in the goals home",
                // Under free/, the files `[walk.citation-free]` matches, one case each. At the
                // level `all`: a reference that resolves and one that dangles, each the level's
                // finding; an id lint, the unanchored path, a malformed span, an anchor in the
                // kind's position, a link and a wrapped span, each named a rewrite in words.
                "free/all-resolves.md:3  `design@planted@twice-defined` is a reference, in a file",
                "free/all-dangles.md:3  `design@planted@no-such-decision` is a reference, in a file",
                "free/all-ids.md:3  `goal@planted-goal` is a reference written without backticks",
                "free/all-ids.md:5  `planted-goal` is written in backticks without its kind",
                "free/all-ids.md:7  `planted-goal` is written as a plain word",
                "free/all-path.md:3  `notes/p.md` is shaped like a path",
                "free/all-forms.md:3  `design@planted` is malformed",
                "free/all-forms.md:5  `planted@notes/p.md` opens with",
                "free/all-forms.md:7  `../notes/p.md` is linked from a file that is not a navigation home",
                "free/all-forms.md:9  `design@planted@twice-defined` crosses a line break",
                // At the level `entries`: what names an entry or an anchor of the project, and an
                // admitted span that dangles; the id lints and the other lints, as in any file.
                "free/entries-refused.md:3  `design@planted@twice-defined` names an entry",
                "free/entries-refused.md:5  `issue@planted@a-well-formed-one` names an entry",
                "free/entries-refused.md:7  `planned@planted@free/later.md` is a `planned` reference",
                "free/entries-refused.md:9  `path@planted@notes/p.md` names an anchor",
                "free/entries-refused.md:11  `register@planted@design` names an anchor",
                "free/entries-admitted.md:15  `path@*@nowhere.md` resolves in no component",
                "free/entries-ids.md:3  `planted-goal` is written in backticks without its kind",
                "free/entries-ids.md:5  `planted-goal` is written as a plain word",
                "free/entries-forms.md:3  `notes/p.md` is shaped like a path",
                "free/entries-forms.md:5  `planted@notes/p.md` opens with",
                "free/entries-forms.md:7  `../notes/p.md` is linked from a file that is not a navigation home",
                "free/entries-forms.md:9  `design@planted` is malformed",
                "free/entries-forms.md:11  `goal@planted-goal` is a reference written without backticks",
                "free/entries-forms.md:13  `design@planted@twice-defined` crosses a line break",
                "free/entries-forms.md:16  `path@elsewhere@another-project/README.md` crosses a line break",
                "free/entries-forms.md:19  `path@elsewhere@another-project/README.md` is a reference written without backticks",
                // And the dangling span of the file no glob matches.
                "free/unmatched.md:5  `design@planted@no-such-decision` is referenced",
                // And, in this copy that holds no generated file, the three READMEs' links to an
                // index that is not there.
                "docs/plans/milestones/README.md:3  `index.md` does not exist",
                "docs/plans/milestones/m-one/README.md:3  `index.md` does not exist",
                "docs/plans/specs/README.md:3  `index.md` does not exist",
            ],
        ),
        (
            "registers",
            &[
                // One defect per shape assertion over what is there: an undeclared kind, a
                // missing owed subsection, an undeclared group, a file of another suffix, and
                // frontmatter that does not parse.
                "docs/open-issues/a-wrong-kind.md  `kind: nonesuch` is no accepted value",
                "docs/open-issues/a-missing-subsection.md  this issue entry carries no level-three subsection",
                "docs/open-issues/an-undeclared-group  `an-undeclared-group` is a subdirectory",
                "docs/open-issues/nonsense.txt  `docs/open-issues/nonsense.txt` is not an entry",
                "docs/open-issues/two-kinds.md  the frontmatter of this issue entry does not parse",
                // And, in this copy that holds no generated file, a missing index for each of
                // the six homes.
                "docs/open-issues/index.md  the issue directory `docs/open-issues`",
                "parts/widget/docs/open-issues/index.md  the issue directory `parts/widget/docs/open-issues`",
                "parts/gizmo/docs/open-issues/index.md  the issue directory `parts/gizmo/docs/open-issues`",
                "agent-config/open-issues/index.md  the issue directory `agent-config/open-issues`",
                "docs/plans/specs/index.md  the spec directory `docs/plans/specs`",
                "docs/plans/milestones/index.md  the milestone directory `docs/plans/milestones`",
                "docs/plans/milestones/m-one/index.md  the spec directory `docs/plans/milestones/m-one`",
            ],
        ),
        (
            "generated",
            &[
                // Seven register indexes, four issue homes, the two plans homes and the one
                // milestone, and the assembled changelog. This copy holds none of them, so each
                // is reported missing.
                "docs/open-issues/index.md  the generated file is missing",
                "parts/widget/docs/open-issues/index.md  the generated file is missing",
                "parts/gizmo/docs/open-issues/index.md  the generated file is missing",
                "notes/CHANGELOG.md  the generated file is missing",
                "agent-config/open-issues/index.md  the generated file is missing",
                "docs/plans/specs/index.md  the generated file is missing",
                "docs/plans/milestones/index.md  the generated file is missing",
                "docs/plans/milestones/m-one/index.md  the generated file is missing",
            ],
        ),
        (
            "changelog",
            &[
                // Each shown to discriminate by a mutation of `path@check@src/check/changelog/`,
                // run over `every_check_has_a_row_and_the_run_is_their_sum`, each caught: in
                // `grammar`, the order's `=> v < p,` made `=> true,`; each of the tests of an empty
                // section, a class that is none and the preamble made `false`; the cause of an
                // entry with no place, `no_place(table, &crate_.component, section.heading, entry)`,
                // made `None::<crate::model::changelog::NoPlace>`; the `unclassed` test made
                // `false && ...`; in `bump.rs`, `if !admitted.contains(version) {` made
                // `if admitted.contains(version) {`; and in `include.rs`, the arm
                // `(Some(Ok(false)), _) =>` made `(Some(Ok(true)), _) =>`. In `model`'s
                // `path@model@src/changelogs/render.rs`, fn `place`, named in prose per
                // `issue@model@a-rust-item-named-in-prose-has-no-checked-form`, each caught too:
                // `if !table.categories().contains(&tag.category) {` made `if false {`, and
                // `if !table.admits(&tag.category, component) {` made `if false {`.
                //
                // In parts/widget/CHANGELOG.md, one defect per rule of the grammar: an undeclared
                // category, a category the Component is not admitted to, a class that is none, a
                // section out of order, an entry with no tag in a classed version, and a section
                // with no entry.
                "parts/widget/CHANGELOG.md:12  `Nonesuch` is no category",
                "parts/widget/CHANGELOG.md:13  the category `Workflow` is restricted to `gizmo`",
                "parts/widget/CHANGELOG.md:14  `mjor` is no class",
                "parts/widget/CHANGELOG.md:20  the section `## 0.2.0` is out of order",
                "parts/widget/CHANGELOG.md:23  the entry carries no category and no class",
                "parts/widget/CHANGELOG.md:25  the section `## 0.1.5` holds no entry",
                // In parts/gizmo/CHANGELOG.md, a preamble that does not name the assembled file,
                // and a minor release after 0.2.1 numbered 0.4.0; in its Cargo.toml, an `include`
                // that packages no changelog.
                "parts/gizmo/CHANGELOG.md:1  the preamble, the lines above the first version heading, differs",
                "parts/gizmo/CHANGELOG.md:13  `0.4.0` follows `0.2.1`",
                "parts/gizmo/Cargo.toml  the `include` of `planted-gizmo` packages no CHANGELOG.md",
            ],
        ),
    ];

    #[test]
    fn every_check_has_a_row_and_the_run_is_their_sum() {
        // Read off `CHECKS` rather than off `PLANTED`, so a check added to the library with no
        // planted defect fails here instead of being absent from both. And nothing is invented
        // by running them together: each fragment starts one finding and each finding starts
        // with one fragment, so the whole run is the rows' findings and nothing else.
        for name in CHECKS {
            // Every mock but `unsound` declares no harness, so `agents` finds nothing here: its
            // defects are built by its unit tests and by the binary tests in a copy, since a binary
            // run over a mock that served the harness would list every file of the shipped set.
            if name == "agents" {
                continue;
            }
            assert!(
                PLANTED.iter().any(|(n, _)| *n == name),
                "{name} has no row: every check owes a planted defect"
            );
        }
        let whole = none();
        for (name, fragments) in PLANTED {
            for fragment in fragments {
                let hits = whole.iter().filter(|f| f.starts_with(fragment)).count();
                assert_eq!(
                    hits, 1,
                    "{name}: {fragment:?} matches {hits} findings, in {whole:#?}"
                );
            }
        }
        for finding in &whole {
            let matched: Vec<(&str, &str)> = PLANTED
                .iter()
                .flat_map(|(name, fragments)| fragments.iter().map(move |f| (*name, *f)))
                .filter(|(_, f)| finding.starts_with(f))
                .collect();
            assert_eq!(matched.len(), 1, "{finding:?} is matched by {matched:#?}");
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

    /// The comparison is exact to the byte: an index that differs from its regeneration by
    /// one trailing line break alone is out of date.
    #[test]
    fn an_index_that_differs_by_a_trailing_line_break_is_out_of_date() {
        let path = PathBuf::from(CURRENT[0]);
        let edited = edited("trailing-break", |c| {
            let text = format!("{}\n", c[&path]);
            c.insert(path.clone(), text);
        });
        let hits: Vec<&String> = edited
            .iter()
            .filter(|f| f.contains("out of date"))
            .collect();
        assert_eq!(hits.len(), 1, "{edited:#?}");
        assert!(hits[0].starts_with(CURRENT[0]), "{hits:#?}");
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
            edited
                .iter()
                .any(|f| f.starts_with(CURRENT[0]) && f.contains("out of date")),
            "{edited:#?}"
        );
    }

    #[test]
    fn a_generated_file_that_is_absent_is_reported_as_missing() {
        let gone = none();
        assert_eq!(
            gone.iter().filter(|f| f.contains("is missing")).count(),
            8,
            "the seven register indexes and the assembled changelog: {gone:#?}"
        );
    }

    /// `design@model@plan-document-kinds`: a plan document is cited by its kind, so each `path`
    /// citation of one is refused with the kind form that resolves, from any anchor; and a
    /// pointer from the root at a file of `plans` that is no plan document reaches inside it.
    #[test]
    fn a_plan_document_cited_by_its_path_is_refused_with_the_form_that_resolves() {
        let (_scratch, manifest) = current();
        let here: Vec<(u32, String, String)> = super::findings(&manifest)
            .into_iter()
            .filter(|f| f.path().expect("a path") == Path::new("notes/plans.md"))
            .map(|f| {
                (
                    f.line().unwrap_or(0),
                    f.custom().expect("a custom").what.clone(),
                    f.custom().expect("a custom").action.clone(),
                )
            })
            .collect();
        let at = |line: u32| -> (String, String) {
            let hit = here.iter().find(|(l, _, _)| *l == line);
            let (_, what, action) = hit.unwrap_or_else(|| panic!("line {line}: {here:#?}"));
            (what.clone(), action.clone())
        };
        let (what, action) = at(6);
        assert!(what.contains("cites a plan document by its path"), "{what}");
        assert!(action.contains("`spec@plans@a-spec`"), "{action}");
        let (what, action) = at(7);
        assert!(what.contains("cites a plan document by its path"), "{what}");
        assert!(action.contains("`milestone@plans@m-one`"), "{action}");
        let (what, action) = at(8);
        assert!(what.contains("cites a plan document by its path"), "{what}");
        assert!(action.contains("`spec@m-one@a-step`"), "{action}");
        let (what, action) = at(9);
        assert!(
            what.contains("names the milestone `m-one`, which carries no path kind"),
            "{what}"
        );
        assert!(action.contains("`spec@m-one@<slice>`"), "{action}");
        let (what, _) = at(10);
        assert!(what.contains("reaches inside the anchor `plans`"), "{what}");
        // An item of a plan cited from outside it is refused, and the repair cites the plan whole.
        let (what, action) = at(12);
        assert!(
            what.contains("cites an item of the plan `m-one` from outside it"),
            "{what}"
        );
        assert!(action.contains("`milestone@plans@m-one`"), "{action}");
        // A harvested slice and an item it defines, cited from outside the milestone, are each
        // refused, and each repair cites the milestone whole.
        let (what, action) = at(14);
        assert!(
            what.contains("cites the harvested slice `a-landed-step` of the milestone `m-one`"),
            "{what}"
        );
        assert!(action.contains("`milestone@plans@m-one`"), "{action}");
        let (what, action) = at(15);
        assert!(
            what.contains("cites an item of the plan `m-one` from outside it"),
            "{what}"
        );
        assert!(action.contains("`milestone@plans@m-one`"), "{action}");
        assert_eq!(here.len(), 8, "{here:#?}");
    }

    ///
    /// The files under free/ repeat several defects at a citation-free level, and the tests of the
    /// levels read them, so this reads every other file.
    fn one(needle: &str) -> String {
        let all = findings();
        let hits: Vec<&String> = all
            .iter()
            .filter(|f| !f.starts_with("free/") && f.contains(needle))
            .collect();
        assert_eq!(hits.len(), 1, "expected exactly one {needle:?} in {all:#?}");
        hits[0].clone()
    }

    /// A file-register index is judged the same way, and by its own bytes.
    ///
    /// The hand edit is in the rows rather than in the banner, because the banner is the one
    /// line a generator that produced nothing at all would still get right.
    #[test]
    fn a_hand_edited_file_register_index_is_reported_at_the_line_that_was_edited() {
        let path = PathBuf::from("parts/widget/docs/open-issues/index.md");
        let edited = edited("hand-edited", |c| {
            let text = c[&path].replace("| todo |", "| defect |");
            c.insert(path.clone(), text);
        });
        let hits: Vec<&String> = edited
            .iter()
            .filter(|f| f.contains("out of date"))
            .collect();
        assert_eq!(hits.len(), 1, "{edited:#?}");
        // The banner, the blank line, the count, the blank line, the header, the rule, the
        // row: the edit is in the row and the finding names it.
        assert!(
            hits[0].starts_with("parts/widget/docs/open-issues/index.md:7"),
            "{}",
            hits[0]
        );
    }

    #[test]
    fn a_reference_whose_id_the_anchor_does_not_define_is_reported() {
        let f = one("`design@planted@dangling-anchor` is referenced");
        assert!(f.starts_with("notes/structure.md:5"), "{f}");
        assert!(f.contains("defines no design `dangling-anchor`"), "{f}");
    }

    #[test]
    fn a_reference_naming_an_anchor_that_is_not_declared_is_reported() {
        // A different repair from the one above, and the finding says which: the id exists,
        // and the anchor segment is what nothing resolves.
        let f = one("`design@nowhere@twice-defined` names `nowhere`");
        assert!(f.starts_with("notes/structure.md:7"), "{f}");
    }

    #[test]
    fn a_malformed_reference_is_reported_naming_the_segment_count() {
        let two = one("`design@planted` is malformed");
        assert!(two.starts_with("notes/structure.md:9"), "{two}");
        let four = one("`design@planted@twice@defined` is malformed");
        assert!(four.starts_with("notes/structure.md:11"), "{four}");
    }

    #[test]
    fn an_anchor_in_kind_position_is_reported_for_a_component_and_a_reserved_word() {
        let old = one("`planted@notes/p.md` opens with `planted`");
        assert!(old.starts_with("notes/structure.md:13"), "{old}");
        let reserved = one("`*@notes/p.md` opens with `*`");
        assert!(reserved.starts_with("notes/structure.md:15"), "{reserved}");
    }

    /// The claim: a backticked `#<id>` naming an entry, qualified or not, and a bare entry
    /// number, are read by no check. Observed failing before the lint was removed: lines 17
    /// and 19 were each reported as the retired slug reference form.
    #[test]
    fn a_hash_slug_span_and_a_bare_entry_number_are_read_by_no_check() {
        let all = findings();
        for line in [17, 19, 21] {
            let at = format!("notes/structure.md:{line} ");
            assert!(!all.iter().any(|f| f.starts_with(&at)), "{line}: {all:#?}");
        }
    }

    /// The claim: each lint on a defined id reports its planted defect, a reference-shaped
    /// token outside backticks, an id in backticks alone and an id as a plain word, each naming
    /// the reference it is written for.
    #[test]
    fn each_lint_on_a_defined_id_reports_its_planted_defect() {
        let token = one("`goal@planted-goal` is a reference written without backticks");
        assert!(token.starts_with("notes/ids.md:5"), "{token}");
        let bare = one("`planted-goal` is written in backticks without its kind");
        assert!(bare.starts_with("notes/ids.md:7"), "{bare}");
        assert!(bare.contains("names `goal@planted-goal`"), "{bare}");
        let plain = one("`planted-goal` is written as a plain word");
        assert!(plain.starts_with("notes/ids.md:9"), "{plain}");
    }

    #[test]
    fn a_reference_across_a_component_boundary_resolves() {
        // Line 23 of that document points at the decision the component below the root
        // records, and the component's own design document points back. Neither is a
        // finding, and every finding matching a fragment of `PLANTED` is what asserts that
        // they produce none.
        let all = findings();
        assert!(
            !all.iter().any(|f| f.contains("widget-decision")),
            "a qualified reference that resolves must be silent: {all:#?}"
        );
    }

    #[test]
    fn an_empty_head_in_front_of_a_path_shape_is_malformed_rather_than_silent() {
        let f = one("`@notes/p.md` is malformed: the kind segment is empty");
        assert!(f.starts_with("notes/structure.md:43"), "{f}");
    }

    #[test]
    fn a_path_that_does_not_resolve_is_reported() {
        // Named rather than matched on "does not exist": a declared tracker that is not there
        // says the same words, and a needle matching both would pass while checking neither.
        // The whole fragment `does not exist, at` that the failure table of
        // `agent@knowledge-architect-routing-reviewer` quotes, which
        // `design@knowledge-architect@printed-output-internal-unless-named` names.
        assert!(
            one("`path@planted@notes/missing.md` does not exist, at `notes/missing.md`")
                .starts_with("notes/structure.md:25")
        );
    }

    #[test]
    fn each_shape_of_the_path_kind_is_enforced_over_a_real_walk() {
        // One planted defect per path check, end to end; the unit tests carry the shapes,
        // and this asserts the walk delivers each to its check.
        assert!(one("names no anchor").contains("notes/missing.md"));
        assert!(one("claims a file and names a directory").contains("path@planted@notes"));
        assert!(one("resolves in this tree").contains("path@elsewhere@notes/p.md"));
        assert!(one("reaches inside the anchor `widget`").starts_with("notes/structure.md:33"));
        assert!(one("resolves in no component").contains("path@*@notes/void.md"));
        assert!(one("not a navigation home").contains("p.md"));
    }

    #[test]
    fn a_reference_to_another_register_is_resolved_in_that_register() {
        let f = one("`tripwire@planted@nothing` is referenced");
        assert!(f.starts_with("notes/structure.md:37"), "{f}");
        assert!(f.contains("defines no tripwire `nothing`"), "{f}");
    }

    #[test]
    fn every_shape_a_file_register_asserts_has_a_planted_defect() {
        // One per shape assertion, over a real walk: the missing index, a kind the closed
        // list does not hold, a missing owed subsection, a subdirectory that is no declared
        // group, and a file of another suffix inside the instance. The retired file shape
        // and an id no reference can spell are `unsound`'s.
        assert!(one("has no index.md").starts_with("docs/open-issues/index.md"));
        assert!(one("no accepted value").starts_with("docs/open-issues/a-wrong-kind.md"));
        assert!(one("no level-three subsection `What would close it`")
            .starts_with("docs/open-issues/a-missing-subsection.md"));
        assert!(one("is no declared group").contains("an-undeclared-group"));
        assert!(one("is not an entry of the issue register").contains("nonsense.txt"));
        assert!(one("does not parse: line 3 declares `kind` a second time")
            .starts_with("docs/open-issues/two-kinds.md"));
    }

    /// Every finding over a copy of the project whose file is under free/, whole.
    fn free_findings() -> Vec<Finding> {
        let (_scratch, manifest) = current();
        super::findings(&manifest)
            .into_iter()
            .filter(|f| f.path().expect("a path").starts_with("free"))
            .collect()
    }

    /// The findings of `free` at the file `rel`, as `line  what`.
    fn at(free: &[Finding], rel: &str) -> Vec<String> {
        free.iter()
            .filter(|f| f.path().expect("a path") == Path::new(rel))
            .map(|f| {
                format!(
                    "{}  {}",
                    f.line().unwrap_or(0),
                    f.custom().expect("a custom").what
                )
            })
            .collect()
    }

    /// The repair of the one finding of `free` at `rel` and `line`.
    fn repair(free: &[Finding], rel: &str, line: u32) -> String {
        let hits: Vec<&Finding> = free
            .iter()
            .filter(|f| f.path().expect("a path") == Path::new(rel) && f.line() == Some(line))
            .collect();
        assert_eq!(hits.len(), 1, "{rel}:{line} in {free:#?}");
        hits[0].custom().expect("a custom").action.clone()
    }

    /// The claim: a reference in a file at the level `all` is the level's
    /// finding whether or not it resolves, and the same two spans in a file no glob matches are
    /// nothing and a dangling reference. Mutation checked, caught: in `judge_part`, a reference
    /// resolved before the level is asked, its cause reported and the span left.
    #[test]
    fn a_reference_in_an_all_file_is_a_finding_whether_or_not_it_resolves() {
        let free = free_findings();
        let level = "is a reference, in a file [walk.citation-free] all declares free of citations";
        assert_eq!(
            at(&free, "free/all-resolves.md"),
            vec![format!("3  `design@planted@twice-defined` {level}")]
        );
        assert_eq!(
            at(&free, "free/all-dangles.md"),
            vec![format!("3  `design@planted@no-such-decision` {level}")]
        );
        assert_eq!(
            at(&free, "free/unmatched.md"),
            vec![
                "5  `design@planted@no-such-decision` is referenced and `planted` defines no \
                 design `no-such-decision`"
                    .to_string()
            ]
        );
    }

    /// The claim: a placeholder, a span holding an angle bracket, passes at both levels.
    /// Mutation checked, caught: the angle brackets dropped from the second class of `AT_SPAN` in
    /// `path@model@src/scan.rs`, so the placeholder is read as a reference.
    #[test]
    fn a_placeholder_passes_at_both_levels() {
        let free = free_findings();
        assert_eq!(at(&free, "free/all-placeholder.md"), Vec::<String>::new());
        assert_eq!(
            at(&free, "free/entries-placeholder.md"),
            Vec::<String>::new()
        );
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
        let level = "in a file [walk.citation-free] entries declares free of citations of the \
                     project's entries and anchors";
        assert_eq!(
            at(&free, "free/entries-refused.md"),
            vec![
                format!(
                    "3  `design@planted@twice-defined` names an entry of this project, {level}"
                ),
                format!(
                    "5  `issue@planted@a-well-formed-one` names an entry of this project, {level}"
                ),
                format!(
                    "7  `planned@planted@free/later.md` is a `planned` reference, a form legal \
                     only in a plan document, {level}"
                ),
                format!("9  `path@planted@notes/p.md` names an anchor of this project, {level}"),
                format!("11  `register@planted@design` names an anchor of this project, {level}"),
            ]
        );
        assert_eq!(
            at(&free, "free/entries-admitted.md"),
            vec!["15  `path@*@nowhere.md` resolves in no component".to_string()]
        );
    }

    /// The claim: the id lints read a citation-free file, a backticked span and a plain
    /// word that are a defined id reported at both levels, and at both levels the repair is a
    /// rewrite in words, which names no reference to the entry: at the level `entries` that
    /// reference is what the file refuses too. Mutations checked, each caught, in
    /// `citation_free::repairs_at`: its arm of the level `entries` made to leave every repair,
    /// `(Level::Entries, _) => return,`; its arm of the level `all` the same,
    /// `(Level::All, _) => return,`; and the advice to rename dropped from a plain word's repair.
    #[test]
    fn the_id_lints_read_a_citation_free_file_and_name_a_rewrite_at_both_levels() {
        let free = free_findings();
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

    /// The claim: the unanchored-path lint reads a citation-free file, and at the level
    /// `all` its repair is a rewrite in words, not the `path` form. Mutation checked, caught: in
    /// `citation_free::repairs_at`, the arm of the level `all` made to leave an unanchored path's
    /// repair, `(Level::All, Observation::UnanchoredPath(_)) => return,` before the arm of every
    /// other finding, so it names the `path` form.
    #[test]
    fn the_unanchored_path_lint_names_a_rewrite_in_an_all_file() {
        let free = free_findings();
        assert_eq!(
            at(&free, "free/all-path.md"),
            vec!["3  `notes/p.md` is shaped like a path and names no anchor".to_string()]
        );
        let action = repair(&free, "free/all-path.md", 3);
        assert!(
            action.starts_with("rewrite the sentence in words"),
            "{action}"
        );
        assert!(!action.contains("path@<anchor>"), "{action}");
    }

    /// The claim: no repair a finding under free/ names is the span with its backticks
    /// removed, and in a file at the level `all` each names a rewrite in words, a malformed
    /// span's, an anchor in the kind's position's, a link's and a wrapped span's included, a
    /// link's being the rewrite of the link. Tested on the repair text of each finding. Mutations
    /// checked, each caught, in `citation_free::repairs_at`: a wrapped span's findings left as they
    /// are at the level `all`, `(Level::All, Observation::WrappedSpan(_)) => return,` before the
    /// arm of every other finding; and a link's findings named `ALL_REPAIR`, the arm of a link at
    /// the level `all` removed.
    #[test]
    fn no_repair_of_a_citation_free_file_is_the_span_without_its_backticks() {
        let free = free_findings();
        assert!(!free.is_empty());
        for f in &free {
            // The span with its backticks removed is the span in the repair's text outside
            // backticks: a reference the repair names in backticks keeps them.
            let span = f
                .custom()
                .expect("a custom")
                .what
                .split('`')
                .nth(1)
                .expect("a finding names its span");
            let plain: String = f
                .custom()
                .expect("a custom")
                .action
                .split('`')
                .step_by(2)
                .collect();
            assert!(!plain.contains(span), "{f}");
            let rel = f.path().expect("a path").to_string_lossy();
            if rel.starts_with("free/all-") {
                assert!(
                    f.custom()
                        .expect("a custom")
                        .action
                        .starts_with("rewrite the "),
                    "{f}"
                );
                assert!(
                    !f.custom()
                        .expect("a custom")
                        .action
                        .contains("path@<anchor>"),
                    "{f}"
                );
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
    /// that dangles name a rewrite in words, and a link the rewrite of the link; a wrapped span and
    /// a reference outside backticks that the level admits keep their repair, which names the span
    /// itself. Mutations checked, each caught, in `citation_free::repairs_at`: the arm of a link at
    /// the level `entries` removed, so a link is named `ENTRIES_REPAIR`; the guard that keeps an
    /// admitted wrapped span's repair made never to hold, `if false`; the same for a reference
    /// outside backticks; and the test of the level in `admitted` made to admit every span,
    /// `refused_at_entries(&candidate, anchors).is_none()` made `true`.
    #[test]
    fn no_repair_at_the_level_entries_names_a_form_it_refuses() {
        let free = free_findings();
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
        assert!(repair(&free, "free/entries-forms.md", 7).starts_with("rewrite the link in words"));
        assert!(repair(&free, "free/entries-forms.md", 16).starts_with("keep the span on one line"));
        assert!(repair(&free, "free/entries-forms.md", 19)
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
        let all = findings();
        assert!(
            !all.iter().any(|f| f.contains("a-well-formed-one.md")),
            "{all:#?}"
        );
    }
}
