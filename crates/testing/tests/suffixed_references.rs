//! References whose id or path ends in a line number or a fragment, such as `:12` or `#top`,
//! checked over a whole project. If only the suffix fails, the repair says to drop it. A form that
//! resolves as written passes.
//!
//! The causes and their texts are tested beside the resolver. These tests show which cause a run
//! reports, and that it asks git properly which paths are ignored.

mod mocks;

use mocks::copy_tree;
use std::path::{Path, PathBuf};
use std::process::Command;

use knowledge_architect_check::commands::Gathered;
use knowledge_architect_check::{
    CitationFreeRepair, Finding, Found, LevelRepair, Manifest, Model, Position, ReferencesFinding,
    Region, Source,
};
use knowledge_architect_model::resolve::Cause;
use knowledge_architect_testing::run_with;

fn git(dir: &Path, args: &[&str]) {
    // A suite that a commit hook starts inherits these variables, which lead to the outer
    // repository.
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

fn write(dir: &Path, rel: &str, text: &str) {
    let path = dir.join(rel);
    std::fs::create_dir_all(path.parent().expect("a parent")).expect("a directory");
    std::fs::write(path, text).expect("a written file");
}

/// A copy of the mock `core` with an ignored file, gen/out.md, and `documents`. It lies in the
/// target directory under a random name and is removed when its guard is dropped.
fn project(tag: &str, documents: &[(&str, &str)]) -> (tempfile::TempDir, Manifest) {
    // Cargo makes this directory when it builds the test, and not again once it is removed.
    let target_tmp = Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::create_dir_all(target_tmp).expect("the target's directory for tests");
    let scratch =
        tempfile::TempDir::with_prefix_in(format!("klarch-suffixed-references-{tag}-"), target_tmp)
            .expect("a scratch directory");
    let dir = scratch.path();
    copy_tree(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/projects/core"),
        dir,
    );
    write(
        dir,
        ".gitignore",
        "/.knowledge-architect/worktrees/\n/.knowledge-architect/local.md\ngen/\n",
    );
    write(dir, "gen/out.md", "Built.\n");
    for (rel, text) in documents {
        write(dir, rel, text);
    }
    git(dir, &["init", "-q"]);
    git(dir, &["-c", "core.excludesFile=/dev/null", "add", "-A"]);
    let manifest = Manifest::load(dir).expect("the copy's manifest");
    (scratch, manifest)
}

/// The findings of a run over `manifest` on the document `rel`.
fn findings_in(manifest: &Manifest, rel: &str) -> Vec<Finding> {
    let model = Model::build(manifest, &[]).expect("a model");
    let gathered = Gathered::over(manifest, &model).expect("what a run reads");
    run_with(&model, manifest, &gathered.inputs(), &[])
        .findings
        .into_iter()
        .filter(|f: &Finding| f.path().expect("a path") == Path::new(rel))
        .collect()
}

/// The finding that `span`, at line `line` of `rel`, resolves to nothing for `cause`. It expects
/// that no level of `[walk.citation-free]` matches `rel`.
fn unresolved(rel: &str, line: u32, span: &str, cause: Cause) -> Finding {
    let at = Position { line, column: None };
    Finding::References(Found {
        kind: ReferencesFinding::Unresolved {
            span: span.to_string(),
            cause,
            file: PathBuf::from(rel),
            goals_home: false,
            level: LevelRepair {
                repair: CitationFreeRepair::None,
                rename: false,
            },
        },
        source: Some(Source::File {
            commit: None,
            path: PathBuf::from(rel),
            region: Some(Region { start: at, end: at }),
        }),
        fix: None,
    })
}

/// An entry, a register or a path that exists and is cited with a suffix. The repair gives the form
/// without the suffix, which someone can copy.
#[test]
fn each_resolution_path_names_the_repair_of_a_suffix() {
    let spans = [
        (
            "design@core-mock@one-decision#top",
            "design@core-mock@one-decision",
        ),
        (
            "design@core-mock@one-decision:12",
            "design@core-mock@one-decision",
        ),
        ("register@core-mock@design:3", "register@core-mock@design"),
        ("path@core-mock@README.md:3", "path@core-mock@README.md"),
        ("path@core-mock@README.md#top", "path@core-mock@README.md"),
        ("path@*@README.md:3", "path@*@README.md"),
    ];
    let text: String = spans
        .iter()
        .map(|(span, _)| format!("See `{span}`.\n"))
        .collect();
    let (_scratch, m) = project("located", &[("notes.md", &format!("# Notes\n\n{text}"))]);
    let want: Vec<Finding> = spans
        .iter()
        .zip(3..)
        .map(|((span, form), line)| {
            unresolved(
                "notes.md",
                line,
                span,
                Cause::Located {
                    form: form.to_string(),
                },
            )
        })
        .collect();
    assert_eq!(findings_in(&m, "notes.md"), want);
}

/// Two references that resolve as written, suffix included: a path in an ignored directory, and a
/// planned path whose file does not exist yet. The other planned path points into an existing file.
/// It is reported, which shows that the run read the working document.
#[test]
fn a_suffixed_reference_whose_written_form_resolves_passes() {
    let plans = "# Plans\n\nIt writes `planned@core-mock@new.md#a-head`.\n\
                 It edits `planned@core-mock@README.md:3`.\n";
    let (_scratch, m) = project(
        "resolves",
        &[
            ("docs/work/README.md", plans),
            (
                "notes.md",
                "# Notes\n\nSee `path@core-mock@gen/out.md:3`.\n",
            ),
        ],
    );
    assert_eq!(findings_in(&m, "notes.md"), []);
    assert_eq!(
        findings_in(&m, "docs/work/README.md"),
        [unresolved(
            "docs/work/README.md",
            4,
            "planned@core-mock@README.md:3",
            Cause::PointsIntoExisting {
                file: "README.md".to_string(),
                form: "path@core-mock@README.md".to_string(),
            },
        )]
    );
}

/// Without its suffix `..#a` climbs out of the root. If the run asked git whether that path is
/// ignored, git would stop it with `outside repository`. The reference has to be refused before.
#[test]
fn a_suffixed_upward_segment_is_a_finding_and_no_failed_run() {
    let (_scratch, m) = project(
        "upward",
        &[(
            "notes.md",
            "# Notes\n\nSee `path@core-mock@..#a`.\nSee `path@*@..:3`.\n",
        )],
    );
    let upward = "an upward segment is anchored at the wrong place by definition";
    assert_eq!(
        findings_in(&m, "notes.md"),
        [
            unresolved(
                "notes.md",
                3,
                "path@core-mock@..#a",
                Cause::Suffixed(Box::new(Cause::Refused { why: upward })),
            ),
            unresolved(
                "notes.md",
                4,
                "path@*@..:3",
                Cause::Suffixed(Box::new(Cause::EveryRefused { why: upward })),
            ),
        ]
    );
}
