//! `check` over whole projects, through its library. The mocks under `path@testing@tests/projects/`
//! are complete projects, so a run goes through the walk, the exclusions and a layout other than
//! ours, which made-up text would not.
//!
//! A test about a generated file that is absent or edited changes a copy of the mock and runs over
//! that. No test puts together what a run reads, per `design@check@a-new-run-input-breaks-no-caller`.

mod mocks;

use mocks::{copy_tree, source};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{LazyLock, OnceLock};

use knowledge_architect_check::commands::Gathered;
use knowledge_architect_check::{Finding, Manifest, Model, RenderContext};
use knowledge_architect_model as km;
use knowledge_architect_testing::{foundation, run_with, CHECKS};

fn git(dir: &Path, args: &[&str]) {
    // A Git hook or `git rebase -x` can set these, and Git would then work in another repository.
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

/// A copy of a mock in a repository of its own, with its manifest. `state` may change the files
/// before the run. The copy goes when its guard is dropped.
///
/// The name is random, so that two runs over one target directory do not meet.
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

/// The mocks that should pass do, over every built-in check.
#[test]
fn the_conformant_mocks_report_nothing_over_every_built_in_check() {
    for name in ["minimal", "dirhome", "core"] {
        // The copy publishes the handbook and no other generated file. So a stale one that is
        // committed in the mock fails here.
        let (_scratch, manifest) = copy(name, name, |_| {});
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
        GeneratedRepair, IdForm, Label, LevelRefusal, LevelRepair, ListsFinding, Position,
        Preamble, ReferencesFinding, Region, RegistersFinding, Source,
    };

    /// The generated files of this project as they should be, without the handbook: the collected
    /// principles and assumptions, and the assembled changelog.
    fn current_generated(manifest: &Manifest) -> HashMap<PathBuf, String> {
        let model = Model::build(manifest, &[]).expect("a model");
        let anchors = km::table::Anchors::of(manifest, model.listing());
        let entities = km::table::Entities::build(&model, &anchors);
        let readings = km::table::Foundations::read(&anchors, &entities).expect("the declarations");
        let copies = readings
            .generated()
            .map(|(rel, text)| (rel.to_path_buf(), text));
        km::changelog::assembled_file(manifest, &model)
            .into_iter()
            .chain(copies)
            .collect()
    }

    /// Writes `files` into a copy.
    fn write_all(dir: &Path, files: &HashMap<PathBuf, String>) {
        for (rel, text) in files {
            let path = dir.join(rel);
            std::fs::create_dir_all(path.parent().expect("a parent")).expect("a parent directory");
            std::fs::write(path, text).expect("a generated file");
        }
    }

    /// A copy with every generated file current.
    fn current() -> (tempfile::TempDir, Manifest) {
        copy("current", "planted", |dir| {
            write_all(
                dir,
                &current_generated(&Manifest::load(dir).expect("the manifest")),
            );
        })
    }

    /// The findings over a copy whose generated files are current except for what `edit` changes.
    fn edited(tag: &str, edit: impl FnOnce(&mut HashMap<PathBuf, String>)) -> Vec<Finding> {
        let (_scratch, manifest) = copy(tag, "planted", |dir| {
            let mut want = current_generated(&Manifest::load(dir).expect("the manifest"));
            edit(&mut want);
            write_all(dir, &want);
        });
        super::findings(&manifest)
    }

    /// The findings over a copy with no generated file except the handbook, computed once.
    fn none() -> Vec<Finding> {
        static FOUND: OnceLock<Vec<Finding>> = OnceLock::new();
        FOUND
            .get_or_init(|| {
                let (_scratch, manifest) = copy("none", "planted", |dir| {
                    let manifest = Manifest::load(dir).expect("the manifest");
                    for rel in current_generated(&manifest).keys() {
                        let _ = std::fs::remove_file(dir.join(rel));
                    }
                });
                super::findings(&manifest)
            })
            .clone()
    }

    /// The findings over the copy that `current` makes, computed once.
    fn findings() -> Vec<Finding> {
        static FOUND: OnceLock<Vec<Finding>> = OnceLock::new();
        FOUND
            .get_or_init(|| {
                let (_scratch, manifest) = current();
                super::findings(&manifest)
            })
            .clone()
    }

    /// The finding without the `link` of its cause, which no public function builds.
    /// `a_document_named_as_the_anchor_of_a_path_carries_the_link_that_works_inside_it` looks for
    /// the link.
    fn comparable(mut f: Finding) -> Finding {
        if let Finding::References(Found {
            kind:
                ReferencesFinding::Unresolved {
                    cause: Cause::AtDocument { link, .. } | Cause::DocumentByPath { link, .. },
                    ..
                },
            ..
        }) = &mut f
        {
            *link = None;
        }
        f
    }

    /// A line of a file in the tree that the run judged.
    fn line(path: &str, line: u32) -> Option<Source> {
        let at = Position { line, column: None };
        Some(Source::File {
            commit: None,
            path: PathBuf::from(path),
            region: Some(Region { start: at, end: at }),
        })
    }

    /// A whole file of the tree that the run judged.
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

    /// The design area of the root, whose subjects, principles and assumptions rely on others.
    const RECORDED: &str = "docs/design/recorded.md";

    /// The design area with a list under each retired label.
    const RETIRED: &str = "docs/design/retired-lists.md";

    /// A list under a retired label, which the finding quotes as `text`.
    fn retired(label: Label, text: &str, path: &str, at: u32) -> Finding {
        let kind = ListsFinding::RetiredLabel {
            label,
            text: s(text),
        };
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

    /// The repair that the level of a file in `[walk.citation-free]` gives a finding, without the
    /// advice to rename.
    fn level(repair: CitationFreeRepair) -> LevelRepair {
        LevelRepair {
            repair,
            rename: false,
        }
    }

    /// The same with the advice to rename, for an id written as a plain word.
    fn renamed(repair: CitationFreeRepair) -> LevelRepair {
        LevelRepair {
            repair,
            rename: true,
        }
    }

    /// A citation that does not resolve, in a file that holds no goals.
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
            one_file_each: kind == "issue",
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

    /// Every kind, as the finding on an anchor in the kind's place lists them. Add a new kind here
    /// by hand.
    const KINDS: &str =
        "goal, design, grounding, issue, work, design-area, grounding-area, principle, assumption, path, planned, register";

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

    /// The id `planted-goal` written outside its citation, in the way that `how` names.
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

    /// A generated file that is missing, with the fix that writes it.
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

    /// Every defect planted in this project, under the name of the check that reports it. Each
    /// finding is complete, with its place and its fix, as a run over the copy of `none` raises it.
    ///
    /// `every_check_has_a_row_and_the_run_is_their_sum` compares the whole table with that run, so
    /// a finding listed here needs no test of its own. Say in a comment beside it what the case is
    /// for. When a check gains a new kind of finding, nothing here asks for a case, so remember to
    /// plant one. Text that must raise nothing goes in
    /// `what_no_check_may_report_is_there_and_walked`.
    ///
    /// The findings of `agents` are tested in copies of their own. A missing home stops a run in
    /// phase 2 and a misplaced id in phase 3, so `unsound` holds those.
    static PLANTED: LazyLock<[(&str, Vec<Finding>); 5]> = LazyLock::new(|| {
        planted(&Manifest::load(&source("planted")).expect("the mock's manifest"))
    });

    /// Builds `PLANTED`. The expected changelog opening and the text of the fixes come from
    /// `manifest`.
    fn planted(manifest: &Manifest) -> [(&'static str, Vec<Finding>); 5] {
        let generated = current_generated(manifest);
        let table = manifest.changelog().expect("a `[changelog]` table").clone();
        let kept = level(CitationFreeRepair::None);
        let all = level(CitationFreeRepair::All);
        let entries = level(CitationFreeRepair::Entries);
        [
            (
                "lists",
                vec![
                    // docs/design/retired-lists.md. Premises with items, without items and under a
                    // nearly correct label, then a scope on a principle and on an assumption.
                    retired(Label::ReliesOn, "**Relies on:**", RETIRED, 7),
                    retired(Label::ReliesOn, "**Relies on:**", RETIRED, 13),
                    retired(Label::ReliesOn, "**Relies on**:", RETIRED, 19),
                    retired(Label::Constrains, "**Constrains:**", RETIRED, 25),
                    retired(Label::Constrains, "**Constrains:**", RETIRED, 31),
                    // notes/lists.md, outside every entry.
                    retired(Label::Constrains, "**Constrains:**", "notes/lists.md", 5),
                ],
            ),
            (
                "references",
                vec![
                    // notes/structure.md. An undefined subject, an unknown anchor, two and four
                    // segments, then an anchor and `*` in the place of the kind.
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
                            listed: s("planted, widget, gizmo, agent-config"),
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
                    // The same file. Paths and an issue that lead nowhere or are written in the
                    // wrong form, a link outside a navigation document, and the `@` form of earlier
                    // versions, whose kind is empty.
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
                        Cause::InsideDeeperAnchor {
                            owner: s("widget"),
                            form: s("path@widget@README.md"),
                        },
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
                        "issue@planted@no-such-issue",
                        undefined("issue", "no-such-issue", "open-issues home"),
                        "notes/structure.md",
                        37,
                        kept,
                    ),
                    link("p.md", "notes/structure.md", 39, kept),
                    malformed(
                        "@planted@notes/p.md",
                        "the kind segment is empty",
                        "notes/structure.md",
                        43,
                        kept,
                    ),
                    references(
                        ReferencesFinding::UnknownKind {
                            span: s("desing@planted@twice-defined"),
                            head: s("desing"),
                            kinds: s(KINDS),
                            goals_home: false,
                            level: kept,
                        },
                        "notes/structure.md",
                        45,
                    ),
                    // notes/plans.md. A working document has a citation of its own and may not be
                    // cited by path. `plans` was the anchor of earlier versions.
                    unresolved(
                        "path@planted@docs/work/a-spec/README.md",
                        Cause::DocumentByPath {
                            form: s("work@a-spec"),
                            link: None,
                        },
                        "notes/plans.md",
                        6,
                        kept,
                    ),
                    unresolved(
                        "path@planted@docs/work/m-one/",
                        Cause::DocumentByPath {
                            form: s("work@m-one"),
                            link: None,
                        },
                        "notes/plans.md",
                        7,
                        kept,
                    ),
                    unresolved(
                        "path@planted@docs/work/m-one/a-step/README.md",
                        Cause::DocumentByPath {
                            form: s("work@m-one"),
                            link: None,
                        },
                        "notes/plans.md",
                        8,
                        kept,
                    ),
                    unresolved(
                        "path@m-one@a-step/README.md",
                        Cause::AtDocument {
                            name: s("m-one"),
                            link: None,
                        },
                        "notes/plans.md",
                        9,
                        kept,
                    ),
                    references(
                        ReferencesFinding::Malformed {
                            span: s("path@plans@README.md"),
                            why: "the anchor `plans` has retired, and docs/plans/ has become \
                                  docs/work/",
                            repair: "cite a working document as `work@<id>`, their list as \
                                     `register@work`, and its introduction as \
                                     `path@<project>@docs/work/README.md`",
                            goals_home: false,
                            level: kept,
                        },
                        "notes/plans.md",
                        10,
                    ),
                    // A heading of a working document, cited from outside docs/work/.
                    unresolved(
                        "work@m-one@planted-thread",
                        Cause::OutsideWork {
                            document: s("m-one"),
                            form: s("work@m-one"),
                            slug: s("planted-thread"),
                        },
                        "notes/plans.md",
                        12,
                        kept,
                    ),
                    // docs/design/recorded.md. What a subject or an assumption relies on is a
                    // citation too and has to resolve.
                    unresolved(
                        "design@planted@no-such-premise",
                        undefined("design", "no-such-premise", "design home"),
                        RECORDED,
                        19,
                        kept,
                    ),
                    unresolved(
                        "principle@no-such-rule",
                        undefined("principle", "no-such-rule", "register home"),
                        RECORDED,
                        29,
                        kept,
                    ),
                    // notes/ids.md. An id that is defined, written outside its citation in three
                    // ways.
                    unquoted("goal@planted-goal", "notes/ids.md", 5, kept),
                    goal_id(IdForm::Bare, "notes/ids.md", 7, kept),
                    goal_id(IdForm::Plain, "notes/ids.md", 9, kept),
                    // docs/goals.md. The citation resolves, and goals may not hold it, per
                    // `design@check@goals-home-cites-only-goals-and-root-homes`.
                    references(
                        ReferencesFinding::GoalsHomeCitation {
                            span: s("design@planted@twice-defined"),
                            owner: s("planted"),
                            level: kept,
                        },
                        "docs/goals.md",
                        7,
                    ),
                    // free/, the files that `[walk.citation-free]` covers. At the level `all` even
                    // a citation that resolves is refused, and the repair of each other case is a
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
                    // At the level `entries`, a citation of this project's own entries or anchors
                    // is refused. One that the level admits still has to resolve. The other rules
                    // apply as in any file.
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
                        13,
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
                    // The level admits this citation, so it keeps its ordinary repair.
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
                    // A file that no level covers.
                    unresolved(
                        "design@planted@no-such-decision",
                        undefined("design", "no-such-decision", "design home"),
                        "free/unmatched.md",
                        5,
                        kept,
                    ),
                ],
            ),
            (
                "registers",
                vec![
                    // docs/open-issues/. A kind that is not accepted, no introduction, a
                    // supplement that is not last, an undeclared group, a file of another type,
                    // and frontmatter that repeats a key.
                    //
                    // A subject without a heading inside has a test of its own below.
                    registers(
                        RegistersFinding::UnacceptedValue {
                            key: s("kind"),
                            value: s("nonesuch"),
                            register: s("issue"),
                            accepted: strings(&[
                                "defect",
                                "observation",
                                "question",
                                "opportunity",
                                "task",
                            ]),
                        },
                        "docs/open-issues/a-wrong-kind.md",
                    ),
                    registers(
                        RegistersFinding::MissingIntroduction,
                        "docs/open-issues/a-missing-introduction.md",
                    ),
                    registers(
                        RegistersFinding::SupplementNotLast {
                            register: s("issue"),
                            next: s("## Notes"),
                        },
                        "docs/open-issues/a-supplement-not-last.md",
                    ),
                    registers(
                        RegistersFinding::UndeclaredGroup {
                            name: s("an-undeclared-group"),
                            register: s("issue"),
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
                    // The home of the widget has an entry and no README, and that is no defect.
                ],
            ),
            (
                "generated",
                vec![
                    // This copy holds none of the three, so each is missing, and its fix holds the
                    // text that the generator writes.
                    missing(PRINCIPLES, &generated),
                    missing(ASSUMPTIONS, &generated),
                    missing(CHANGELOG, &generated),
                ],
            ),
            (
                "changelog",
                vec![
                    // parts/widget/CHANGELOG.md. An undeclared category, one that the component may
                    // not use, a class that does not exist, a section out of order, an entry
                    // without a tag in a version with classes, and an empty section.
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
                    // parts/gizmo. An opening that does not name the assembled file, a minor
                    // release numbered 0.4.0 after 0.2.1, and a Cargo.toml whose `include` leaves
                    // the changelog out of the package.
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
        // Read from `CHECKS`, so a new check with no planted defect fails here instead of being
        // absent from both.
        for name in CHECKS {
            // `agents` is tested in copies of its own. `versions` compares nothing in a mock, which
            // pins "fixture".
            if name == "agents" || name == "versions" {
                continue;
            }
            assert!(
                table.iter().any(|(n, _)| *n == name),
                "{name} has no row: every check owes a planted defect"
            );
        }
        // A finding knows its check, so one in the wrong row fails.
        for (name, planted) in table {
            for finding in planted {
                assert_eq!(
                    finding.check(),
                    *name,
                    "{finding:#?} sits in the row {name}"
                );
            }
        }
        // Each planted finding is raised once, and nothing else is raised.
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

    /// Text that no check may report. The comparison above would also pass if the text were gone or
    /// its file were not walked, so this test reads each line from a file that the run walked.
    #[test]
    fn what_no_check_may_report_is_there_and_walked() {
        let (_scratch, manifest) = current();
        let model = Model::build(&manifest, &[]).expect("a model");
        for (path, line, text) in [
            // A crate published nowhere owes its changelog no shape.
            ("CHANGELOG.md", 8, "* An item of another list marker."),
            // An issue with nothing wrong, and one in a directory without a README.
            ("docs/open-issues/a-well-formed-one.md", 2, "kind: defect"),
            (
                "parts/widget/docs/open-issues/a-widget-entry.md",
                2,
                "kind: task",
            ),
            // A sentence about the scope of a principle, which is no list.
            (RETIRED, 37, "Constrains: every Component"),
            // Old forms that nothing reads: an id behind a hash sign, and an entry's number.
            ("notes/structure.md", 17, "`planted#twice-defined`"),
            ("notes/structure.md", 19, "`#twice-defined`"),
            ("notes/structure.md", 21, "R99"),
            // A citation of another component that resolves.
            ("notes/structure.md", 23, "`design@widget@widget-decision`"),
            // A placeholder at each level, and a citation in a file no level covers.
            ("free/all-placeholder.md", 3, "`design@<anchor>@<id>`"),
            ("free/entries-placeholder.md", 3, "`design@<anchor>@<id>`"),
            ("free/unmatched.md", 3, "`design@planted@twice-defined`"),
            // What the level `entries` admits.
            ("free/entries-admitted.md", 3, "`path@elsewhere@"),
            ("free/entries-admitted.md", 5, "`path@*@README.md`"),
            ("free/entries-admitted.md", 7, "`register@*@design`"),
            ("free/entries-admitted.md", 11, "`register@goal`"),
            ("free/entries-admitted.md", 9, "`register@work`"),
        ] {
            assert!(
                model.documents().iter().any(|d| d.rel == Path::new(path)),
                "{path} is not walked"
            );
            let file = std::fs::read_to_string(manifest.root().join(path)).expect("a walked file");
            let have = file.lines().nth(line - 1).unwrap_or_default();
            assert!(have.contains(text), "{path}:{line}: {have}");
        }
        assert!(!manifest
            .root()
            .join("parts/widget/docs/open-issues/README.md")
            .exists());
    }

    /// `PLANTED` leaves out the link that would reach the file from inside the working document,
    /// see `comparable`.
    #[test]
    fn a_document_named_as_the_anchor_of_a_path_carries_the_link_that_works_inside_it() {
        let found = findings()
            .into_iter()
            .find(|f| f.path() == Some(Path::new("notes/plans.md")) && f.line() == Some(9));
        assert!(
            matches!(
                &found,
                Some(Finding::References(Found {
                    kind: ReferencesFinding::Unresolved {
                        cause: Cause::AtDocument { link: Some(_), .. },
                        ..
                    },
                    ..
                }))
            ),
            "{found:#?}"
        );
    }

    /// The collected principles and assumptions.
    const PRINCIPLES: &str = "docs/principles.md";
    const ASSUMPTIONS: &str = "docs/assumptions.md";

    /// The assembled changelog. The copy in the mock is stale on purpose, because its first line
    /// still names `klarch index`, the earlier name of `klarch generate`.
    const CHANGELOG: &str = "notes/CHANGELOG.md";

    /// The changelog in the mock has to stay stale by its first line alone, and the two collections
    /// have to stay current. The mock holds no register index either, which earlier versions
    /// generated.
    #[test]
    fn the_committed_changelog_is_stale_by_its_banner_and_no_register_index_remains() {
        let manifest = Manifest::load(&source("planted")).expect("the mock's manifest");
        let want = current_generated(&manifest);
        let mut generated: Vec<&PathBuf> = want.keys().collect();
        generated.sort();
        assert_eq!(
            generated,
            [ASSUMPTIONS, PRINCIPLES, CHANGELOG].map(Path::new)
        );
        let committed =
            |rel: &str| std::fs::read_to_string(manifest.root().join(rel)).expect("committed");
        for rel in [ASSUMPTIONS, PRINCIPLES] {
            assert_eq!(committed(rel), want[Path::new(rel)], "{rel}");
        }
        let have = committed(CHANGELOG);
        assert_ne!(have, want[Path::new(CHANGELOG)]);
        assert_eq!(
            have.replacen("`klarch index`", "`klarch generate`", 1),
            want[Path::new(CHANGELOG)]
        );
        let model = Model::build(&manifest, &[]).expect("a model");
        let reserved = km::generated::register_index_paths(&manifest, model.listing());
        // The four issue homes and docs/work/.
        assert_eq!(reserved.len(), 5, "{reserved:?}");
        for rel in &reserved {
            assert!(!manifest.root().join(rel).exists(), "{}", rel.display());
        }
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

    /// The finding that the assembled changelog is out of date from line `at`, with the fix that
    /// writes it again.
    fn stale_at(at: u32) -> Finding {
        let manifest = Manifest::load(&source("planted")).expect("the mock's manifest");
        Finding::Generated(Found {
            kind: GeneratedFinding::OutOfDate {
                repair: GeneratedRepair::Index,
            },
            source: line(CHANGELOG, at),
            fix: Some(Fix::Write {
                path: PathBuf::from(CHANGELOG),
                text: current_generated(&manifest)[Path::new(CHANGELOG)].clone(),
            }),
        })
    }

    /// The stale changelog of the mock is reported at its first line, the one that differs.
    #[test]
    fn the_committed_changelog_is_out_of_date_from_its_banner() {
        let (_scratch, manifest) = copy("committed", "planted", |_| {});
        let found = super::findings(&manifest);
        assert_eq!(out_of_date(&found), [&stale_at(1)], "{found:#?}");
    }

    /// One more line break at the end is enough to make a generated file out of date.
    #[test]
    fn a_generated_file_that_differs_by_a_trailing_line_break_is_out_of_date() {
        let path = PathBuf::from(CHANGELOG);
        let mut lines = 0;
        let edited = edited("trailing-break", |c| {
            lines = c[&path].lines().count();
            let text = format!("{}\n", c[&path]);
            c.insert(path.clone(), text);
        });
        // The added line break makes an empty last line, and the two texts differ after it.
        let after = u32::try_from(lines + 2).expect("a line number");
        assert_eq!(out_of_date(&edited), [&stale_at(after)], "{edited:#?}");
    }

    /// An edit that keeps the length of the file is found, at its line. The edit is in the body,
    /// because a generator that wrote nothing but the first line would still get that one right.
    #[test]
    fn a_generated_file_edited_to_the_same_length_is_out_of_date_at_the_edited_line() {
        let path = PathBuf::from(CHANGELOG);
        let mut at = 0;
        let edited = edited("same-length", |c| {
            let row = "- minor: the widget moves.";
            at = c[&path]
                .lines()
                .position(|l| l == row)
                .expect("the row is generated")
                + 1;
            let text = c[&path].replacen(row, "- minor: the widget mOves.", 1);
            assert_eq!(text.len(), c[&path].len(), "the edit keeps the length");
            c.insert(path.clone(), text);
        });
        let at = u32::try_from(at).expect("a line number");
        assert_eq!(out_of_date(&edited), [&stale_at(at)], "{edited:#?}");
    }

    /// The findings on generated files, over a copy whose generated files were current before
    /// `edit` changed the tree.
    fn generated_after(tag: &str, edit: impl FnOnce(&Path)) -> Vec<Finding> {
        let (_scratch, manifest) = copy(tag, "planted", |dir| {
            write_all(
                dir,
                &current_generated(&Manifest::load(dir).expect("the manifest")),
            );
            edit(dir);
        });
        super::findings(&manifest)
            .into_iter()
            .filter(|f| matches!(f, Finding::Generated(_)))
            .collect()
    }

    /// Editing a principle in its subject makes the collected copy out of date at the line that
    /// repeats it, and the fix writes the edited sentence there.
    #[test]
    fn an_edited_declaration_makes_its_reading_copy_out_of_date() {
        let before = "It applies to every Component.";
        let after = "It applies to the widget alone.";
        assert_eq!(generated_after("declaration-kept", |_| {}), []);
        let mut at = 0;
        let found = generated_after("declaration-edited", |dir| {
            let copy = std::fs::read_to_string(dir.join(PRINCIPLES)).expect("the reading copy");
            at = copy
                .lines()
                .position(|l| l.contains(before))
                .expect("the copy holds the declaration's text")
                + 1;
            let source = std::fs::read_to_string(dir.join(RECORDED)).expect("the area");
            assert_eq!(source.matches(before).count(), 1);
            std::fs::write(dir.join(RECORDED), source.replace(before, after)).expect("the edit");
        });
        let [Finding::Generated(Found {
            kind: GeneratedFinding::OutOfDate { .. },
            source,
            fix: Some(Fix::Write { path, text }),
        })] = found.as_slice()
        else {
            panic!("one copy out of date: {found:#?}");
        };
        assert_eq!(
            *source,
            line(PRINCIPLES, u32::try_from(at).expect("a line number"))
        );
        assert_eq!(path, Path::new(PRINCIPLES));
        assert!(
            text.contains(after) && !text.contains(before),
            "the fix carries the edit: {text}"
        );
    }

    /// A file that somebody wrote at the path of a collection gets no fix, since its text may exist
    /// nowhere else.
    #[test]
    fn an_authored_register_at_a_reading_copy_s_path_is_never_offered_for_replacement() {
        for rel in [PRINCIPLES, ASSUMPTIONS] {
            let found = generated_after("authored-copy", |dir| {
                std::fs::write(dir.join(rel), "# An authored register\n\nOne rule.\n")
                    .expect("the authored file");
            });
            let [Finding::Generated(Found {
                kind: GeneratedFinding::Foundations(reason),
                fix: None,
                ..
            })] = found.as_slice()
            else {
                panic!("one refusal with no fix: {found:#?}");
            };
            assert!(reason.contains(rel), "{reason}");
        }
    }

    /// A subject with no heading inside it is reported at its own heading, and the other subjects
    /// are not.
    #[test]
    fn a_subject_with_no_internal_heading_is_reported() {
        let structure = |tag: &str| {
            let (_scratch, manifest) = copy(tag, "planted", |dir| {
                let path = dir.join(RECORDED);
                let text = std::fs::read_to_string(&path).expect("the design area");
                let heading = "### Where its other defects are\n\n";
                assert_eq!(text.matches(heading).count(), 1, "{text}");
                std::fs::write(&path, text.replace(heading, "")).expect("a heading removed");
            });
            super::findings(&manifest)
                .iter()
                .filter_map(|f| match f {
                    Finding::Registers(Found {
                        kind: RegistersFinding::NoInternalHeading { .. },
                        source,
                        ..
                    }) => Some(source.clone()),
                    _ => None,
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(structure("no-heading"), [line(RECORDED, 3)]);
    }

    /// The findings under free/ in the copy that `current` makes.
    fn free_findings() -> Vec<Finding> {
        findings()
            .into_iter()
            .filter(|f| f.path().expect("a path").starts_with("free"))
            .collect()
    }

    /// The text of the repair of the one finding of `free` at `rel` and `line`.
    fn repair(free: &[Finding], rel: &str, line: u32) -> String {
        let hits: Vec<&Finding> = free
            .iter()
            .filter(|f| f.path().expect("a path") == Path::new(rel) && f.line() == Some(line))
            .collect();
        assert_eq!(hits.len(), 1, "{rel}:{line} in {free:#?}");
        hits[0].texts(&RenderContext::default()).1
    }

    /// An id in a citation-free file has to be rewritten in words. A repair that named its citation
    /// would lead to the next finding, since the file refuses that too. `PLANTED` compares values
    /// and cannot see this, so the text is read here.
    #[test]
    fn the_id_lints_name_a_rewrite_at_both_levels() {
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

    /// Without its backticks a citation is hidden from the checker and still there for the reader,
    /// so no repair under free/ may propose that. At the level `all` each asks for a rewrite in
    /// words.
    #[test]
    fn no_repair_of_a_citation_free_file_is_the_span_without_its_backticks() {
        let free = free_findings();
        assert!(!free.is_empty());
        for f in &free {
            // Every second piece is text outside backticks, where the span must not appear.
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

    /// Following a repair at the level `entries` must not raise the next finding, so none names a
    /// form that the level refuses. A citation that it admits keeps its ordinary repair.
    #[test]
    fn no_repair_at_the_level_entries_names_a_form_it_refuses() {
        let free = free_findings();
        let file = "free/entries-forms.md";
        let rewritten = [
            ("free/entries-forms.md", 3),
            ("free/entries-forms.md", 5),
            ("free/entries-forms.md", 9),
            ("free/entries-forms.md", 11),
            ("free/entries-forms.md", 13),
            ("free/entries-admitted.md", 13),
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

    /// A citation that a level refuses still counts as judged in the summary. The number is
    /// compared with a copy whose manifest has no `[walk.citation-free]`.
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
}
