//! `model` driven through its public API over whole projects, not over strings.
//!
//! A mock project under `path@testing@tests/projects/` is a complete project: it carries its
//! own `knowledge-architect.toml` and its own documents, and it declares no table but the built-in ones.
//! That is what makes these tests worth more than the in-memory ones: a fixture written as a
//! string cannot exercise the walk, the exclusions, or a layout different from this repository's.
//!
//! These tests build their models under this repository's own worktree, so git answers about
//! the mock's files out of this repository's own listing, which is
//! `--cached --others --exclude-standard`: a new fixture file is in it whether or not it is
//! staged, an ignore rule is what takes one out, and a deletion has to be staged or the path
//! stays in the listing with no bytes behind it.

mod links;

use std::path::{Path, PathBuf};

use km::document::Observation;
use km::{Manifest, Model};
use knowledge_architect_model as km;

fn mock(name: &str) -> Manifest {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/projects")
        .join(name);
    Manifest::load(&root).expect("the mock project's manifest")
}

fn model(name: &str) -> Model {
    Model::build(&mock(name), &[]).expect("a model of the mock project")
}

fn walked(model: &Model) -> Vec<String> {
    let mut names: Vec<String> = model
        .documents()
        .iter()
        .map(|d| km::slashed(&d.rel))
        .collect();
    names.sort();
    names
}

#[test]
fn the_walk_obeys_the_project_that_declares_it() {
    let names = walked(&model("minimal"));
    assert_eq!(
        names,
        vec![
            "AGENTS.md".to_string(),
            "README.md".to_string(),
            "code/lib.rs".to_string(),
            "docs/assumptions.md".to_string(),
            "docs/design.md".to_string(),
            "docs/goals.md".to_string(),
            "docs/open-issues/README.md".to_string(),
            "docs/open-issues/the-mock-has-one-issue.md".to_string(),
            "docs/plans/README.md".to_string(),
            "docs/plans/milestones/README.md".to_string(),
            "docs/plans/specs/README.md".to_string(),
            "docs/principles.md".to_string(),
            "docs/rejected.md".to_string(),
            "docs/tripwires.md".to_string(),
            "notes/a.md".to_string(),
            "notes/b.md".to_string(),
            "notes/decisions.md".to_string(),
            "notes/open-issues/README.md".to_string(),
            "notes/open-issues/the-notes-are-not-a-component.md".to_string(),
            "notes/readings/README.md".to_string(),
            "notes/readings/one-concern/a-reading-the-mock-records.md".to_string(),
        ],
        "the walk should hold every markdown and Rust file, minus every exclusion and \
         every generated index"
    );
}

/// The indexes of the plans homes and of each milestone leave the walk too: the walk asks for
/// the generated paths with git's listing, which places the milestones. So do a milestone's
/// harvested slice, the one frozen location, and every `.txt` file of a plan's directory, its
/// search/ and its transcript. Mutations checked: `Model::build` asking with an empty listing,
/// which walks the milestone's index; the frozen files left out of `generated` in `Model::build`,
/// which walks the harvested slice.
#[test]
fn the_plans_indexes_are_outside_the_walk() {
    let names = walked(&model("dirhome"));
    let plans: Vec<&String> = names
        .iter()
        .filter(|n| n.starts_with("docs/plans/"))
        .collect();
    assert_eq!(
        plans,
        vec![
            "docs/plans/README.md",
            "docs/plans/milestones/README.md",
            "docs/plans/milestones/a-milestone/README.md",
            "docs/plans/milestones/a-milestone/a-step/README.md",
            "docs/plans/milestones/a-milestone/a-step/deliberation.md",
            "docs/plans/milestones/a-milestone/b-step/README.md",
            "docs/plans/milestones/a-milestone/b-step/deliberation.md",
            "docs/plans/milestones/a-milestone/deliberation.md",
            "docs/plans/specs/README.md",
            "docs/plans/specs/a-spec/README.md",
            "docs/plans/specs/a-spec/deliberation.md",
        ]
    );
}

/// A generated index leaves the walk because the tool derives the set from the register
/// instances, and no manifest row names one.
///
/// Both halves matter. Inside the walk, the rows of a listing would be read as this project's
/// own claims; inside the inverse assertion of `uncovered`, they would be reported as a file no
/// checker reads. The mock declares one `skip-files` row and it names neither index.
#[test]
fn a_generated_index_is_outside_the_walk_and_outside_the_inverse_assertion() {
    let manifest = mock("minimal");
    let model = model("minimal");
    let generated =
        km::generated::generated_paths(&manifest, model.changelog_crates(), model.listing());
    // The issue home of the root and of the location, the readings home, and the two plans
    // homes, which every project carries.
    assert_eq!(generated.len(), 5, "{generated:?}");
    for rel in &generated {
        assert!(
            !manifest.walk().skip_files.contains(rel),
            "{} is declared, not derived",
            rel.display()
        );
    }
    let walked = walked(&model);
    let survey = km::listing::survey(&manifest, &model).expect("a survey of the mock");
    for rel in &generated {
        let name = km::slashed(rel);
        assert!(
            std::path::Path::new(&manifest.root().join(rel)).exists(),
            "{name} should be a file the mock carries"
        );
        assert!(!walked.contains(&name), "{name} should not be walked");
        assert!(
            !survey.outside.iter().any(|(p, _)| p == rel),
            "{name} should not be reported as a file no checker reads"
        );
        assert!(survey.present.contains(rel), "{name} still exists");
    }
}

/// The index of a milestone stays outside the inverse assertion too: its path needs git's listing,
/// which places the milestone, and `minimal` holds none.
#[test]
fn a_milestone_s_index_is_outside_the_inverse_assertion() {
    let manifest = mock("dirhome");
    let model = model("dirhome");
    let survey = km::listing::survey(&manifest, &model).expect("a survey of the mock");
    let index = PathBuf::from("docs/plans/milestones/a-milestone/index.md");
    assert!(survey.present.contains(&index), "{}", index.display());
    assert!(
        !survey.outside.iter().any(|(p, _)| p == &index),
        "{:?}",
        survey.outside
    );
}

#[test]
fn each_of_the_three_exclusion_kinds_removes_its_file() {
    let names = walked(&model("minimal"));
    // A directory name, a path, and a filename — one document each, and each planted with a
    // slug definition that would collide if it were walked.
    assert!(!names.iter().any(|n| n.starts_with("build/")), "skip-dirs");
    assert!(!names.iter().any(|n| n.starts_with("vendor/")), "exclude");
    assert!(
        !names.iter().any(|n| n.ends_with("generated.md")),
        "skip-files"
    );
}

#[test]
fn a_suffix_the_tool_cannot_parse_is_not_walked() {
    // The walk is markdown and Rust, compiled in rather than declared, so the mock's own TOML
    // manifest and its rules text are both outside it whatever the manifest says.
    let names = walked(&model("minimal"));
    assert!(!names.iter().any(|n| n.ends_with(".txt")));
    assert!(!names.iter().any(|n| n.ends_with(".tsv")));
    assert!(!names.iter().any(|n| n.ends_with(".toml")));
}

#[test]
fn the_survey_records_which_paths_are_directories() {
    // The kind is a fact of the listing rather than an inference from entries beneath a
    // path, which could not tell an empty directory from a file.
    let manifest = mock("minimal");
    let model = Model::build(&manifest, &[]).expect("a model");
    let survey = km::listing::survey(&manifest, &model).expect("a survey");
    assert!(survey.directories.contains(&PathBuf::from("docs")));
    assert!(survey.present.contains(&PathBuf::from("docs")));
    assert!(!survey.directories.contains(&PathBuf::from("README.md")));
    assert!(survey.present.contains(&PathBuf::from("README.md")));
}

#[test]
fn a_location_outside_every_component_is_read_by_the_listings() {
    // What a location is for: a directory carrying a subset of the registers and nothing else
    // a component carries. Undeclared, this entry is in no listing and nobody finds it.
    use km::declared::ISSUE_REGISTER;
    use km::table::{Anchors, Entities, Kind};

    let manifest = mock("minimal");
    let model = model("minimal");
    let anchors = Anchors::of(&manifest, model.listing());
    let entities = Entities::build(&model, &anchors);
    let rows = km::table::records(&model, &anchors, &entities, &Kind::new(ISSUE_REGISTER));
    let here: Vec<_> = rows.iter().filter(|r| r.anchor == "notes").collect();
    assert_eq!(here.len(), 1, "{rows:#?}");
    // The kind comes out of the entry's own frontmatter, which is what the register declares,
    // and the anchor is the location rather than the component above it.
    assert_eq!(here[0].metadata.as_deref(), Some("observation"));
    assert_eq!(here[0].title, "The notes are not a component");
    assert_eq!(here[0].id, "the-notes-are-not-a-component");
    assert_eq!(
        here[0].site.file,
        PathBuf::from("notes/open-issues/the-notes-are-not-a-component.md")
    );
    // The component's own instance is a second anchor, so the two are not one listing.
    assert!(rows.iter().any(|r| r.anchor == "minimal"), "{rows:#?}");
}

#[test]
fn a_fenced_illustration_is_neither_a_definition_nor_a_reference_in_a_real_file() {
    // The fenced block in that document holds a heading-shaped definition and a placeholder
    // reference, which is what a document explaining the convention holds. Neither is an
    // observation; the real definitions and pointers elsewhere in the project are.
    let model = model("minimal");
    let observed = |f: fn(&Observation) -> Option<String>| -> Vec<String> {
        let mut out: Vec<String> = model
            .documents()
            .iter()
            .flat_map(|d| d.observations.iter())
            .filter_map(|l| f(&l.what))
            .collect();
        out.sort();
        out
    };
    let defs = observed(|o| match o {
        Observation::SlugDef { id, .. } => Some(id.clone()),
        _ => None,
    });
    assert_eq!(
        defs,
        vec![
            "a-note-the-location-keeps".to_string(),
            "mock-anchor".to_string(),
            "mock-goal".to_string(),
            "mock-tripwire".to_string()
        ]
    );
    let spans = observed(|o| match o {
        Observation::Span(s) => Some(s.clone()),
        _ => None,
    });
    assert_eq!(
        spans,
        vec![
            "design@minimal@mock-anchor".to_string(),
            "design@minimal@mock-anchor".to_string(),
            "design@minimal@mock-anchor".to_string(),
            "goal@mock-goal".to_string(),
            "note@notes@a-note-the-location-keeps".to_string(),
            "path@notes@b.md".to_string(),
            "register@notes@note".to_string(),
            "tripwire@minimal@mock-tripwire".to_string(),
        ]
    );
}

/// Every committed file-register index is what the generator writes, in the mocks that are meant to be current.
#[test]
fn every_committed_index_is_what_the_generator_writes() {
    for name in ["minimal", "dirhome", "core"] {
        let manifest = mock(name);
        let model = model(name);
        let survey = km::listing::survey(&manifest, &model).expect("a survey of the mock");
        for (rel, want) in km::generated::file_register_indexes(
            &model,
            &manifest,
            &survey.present,
            &survey.directories,
        ) {
            let have = std::fs::read_to_string(manifest.root().join(&rel)).expect("committed");
            assert_eq!(have, want, "{name}: {}", rel.display());
        }
    }
}

/// An observation carries the line of the file it sits on, its kind and what it names.
#[test]
fn observations_come_out_of_a_real_walk_with_real_line_numbers() {
    let model = model("minimal");
    let at = |file: &str, line: u32| -> Vec<&Observation> {
        model
            .documents()
            .iter()
            .filter(|d| d.rel == Path::new(file))
            .flat_map(|d| d.observations.iter())
            .filter(|o| o.line == line)
            .map(|o| &o.what)
            .collect()
    };
    let span = |file: &str, line: u32, want: &str| {
        assert!(
            at(file, line)
                .iter()
                .any(|o| matches!(o, Observation::Span(s) if s == want)),
            "{file}:{line}: {:?}",
            at(file, line)
        );
    };
    assert!(
        at("docs/design.md", 5).iter().any(|o| matches!(
            o,
            Observation::SlugDef { id, site: km::document::SlugSite::Heading(3), .. } if id == "mock-anchor"
        )),
        "{:?}",
        at("docs/design.md", 5)
    );
    span("docs/design.md", 7, "path@notes@b.md");
    span("notes/a.md", 5, "goal@mock-goal");
    span("code/lib.rs", 1, "design@minimal@mock-anchor");
}

mod unsound {
    use super::*;
    use km::declared::PlanKind;
    use km::document::{SlugSite, Trouble};
    use km::foundation::{foundation, Gathered, Phase};
    use km::table::{Anchors, Entities, Site};
    use km::{
        EntityFinding, EntryRefusal, Misplacement, ModelFinding, NameClash, NumberedDir, Position,
        Region, Source, TreeFinding,
    };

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
    fn file(path: &str) -> Option<Source> {
        Some(Source::File {
            commit: None,
            path: PathBuf::from(path),
            region: None,
        })
    }

    /// A site of a definition, as a duplicate names the others.
    fn site(file: &str, line: u32) -> Site {
        Site {
            file: PathBuf::from(file),
            line,
        }
    }

    /// The findings of phase 2 over the project, which is where its run stops, each as its
    /// source and its kind; a finding of another family fails the test.
    fn phase_two() -> Vec<(Option<Source>, TreeFinding)> {
        let manifest = mock("unsound");
        let model = Model::build(&manifest, &[]).expect("a model");
        let gathered = Gathered::over(&manifest, &model).expect("what the phases read");
        assert!(
            manifest.complaints().is_empty(),
            "{:#?}",
            manifest.complaints()
        );
        let stopped = foundation(&model, &manifest, &gathered.inputs()).expect_err("the run stops");
        assert_eq!(stopped.phase, Phase::Tree);
        stopped
            .findings
            .iter()
            .map(|f| match f {
                ModelFinding::Tree(tree) => (tree.source.clone(), tree.kind.clone()),
                other => panic!("a finding of another family: {other:?}"),
            })
            .collect()
    }

    /// The stop holds the order a run prints: phase 2 is one family, `tree`, whose findings are
    /// put in the order of their source, the file's path, then the line.
    #[test]
    fn the_stop_keeps_phase_two_s_order() {
        let found = phase_two();
        let first_files: Vec<&Path> = found
            .iter()
            .map(|(source, _)| source.as_ref().and_then(Source::path).expect("a file"))
            .collect();
        let want: Vec<&str> = vec![
            "agent-config/open-issues",
            "docs/open-issues.md",
            "docs/plans/milestones/Not_An_Id",
            "docs/plans/milestones/a-defective-plan/a-slice-file.md",
            "docs/plans/milestones/a-defective-plan/search/verdicts.md",
            "docs/plans/milestones/held-twice/register.toml",
            "docs/plans/milestones/no-readme",
            "docs/plans/milestones/register.toml",
            "docs/plans/milestones/stray.md",
            "docs/plans/milestones/the-widget",
            "docs/plans/milestones/the-widget.md",
            "docs/plans/specs/a-spec-file.md",
            "docs/plans/specs/agent-config/README.md",
            "docs/plans/specs/held-twice/README.md",
            "docs/plans/stray.md",
            "knowledge-architect.toml",
            "notes/latin1.md",
            "notes/structure.md",
            "parts/the-widget/docs/goals.md",
            "parts/the-widget/docs/tripwires.md",
        ];
        let want: Vec<&Path> = want.into_iter().map(Path::new).collect();
        assert_eq!(first_files, want, "{found:#?}");
    }

    /// The findings of the entity table, phase 3, over the project.
    /// The definition findings of `unsound`, each with its source.
    fn phase_three() -> Vec<(Option<Source>, EntityFinding)> {
        let manifest = mock("unsound");
        let model = Model::build(&manifest, &[]).expect("a model");
        let anchors = Anchors::of(&manifest, model.listing());
        Entities::build(&model, &anchors)
            .definition_findings()
            .iter()
            .map(|f| match f {
                km::ModelFinding::Entities(found) => (found.source.clone(), found.kind.clone()),
                other => panic!("not a finding of the entity table: {other:#?}"),
            })
            .collect()
    }

    /// The one finding of phase 3 that `pick` takes.
    fn one_found(
        all: &[(Option<Source>, EntityFinding)],
        pick: impl Fn(&EntityFinding) -> bool,
    ) -> (Option<Source>, EntityFinding) {
        let hits: Vec<&(Option<Source>, EntityFinding)> =
            all.iter().filter(|(_, k)| pick(k)).collect();
        assert_eq!(hits.len(), 1, "expected exactly one in {all:#?}");
        hits[0].clone()
    }

    /// Whether `k` is the misplaced slug `id`, written where `at` says.
    fn misplaced(k: &EntityFinding, slug: &str, at: &Misplacement) -> bool {
        matches!(k, EntityFinding::MisplacedSlug { id, at: a, .. } if id == slug && a == at)
    }

    /// Whether `k` is the duplicate of the entity `entity`.
    fn duplicate_of(k: &EntityFinding, entity: &str) -> bool {
        matches!(k, EntityFinding::Duplicate { named, .. } if named == entity)
    }

    /// The other sites a duplicate names.
    fn others(k: &EntityFinding) -> &[Site] {
        match k {
            EntityFinding::Duplicate { others, .. } => others,
            other => panic!("not a duplicate: {other:#?}"),
        }
    }

    /// Every assertion of phase 2 has its planted defect in the mock, each one finding of its
    /// kind at its place, and nothing else is reported.
    #[test]
    fn every_phase_two_assertion_has_a_planted_defect_and_nothing_else_is_reported() {
        let p = |path: &str| PathBuf::from(path);
        let s = |text: &str| text.to_string();
        let milestones = |path: &str| TreeFinding::StrayInEntries {
            path: p(path),
            register: s("milestone"),
            listing: s("milestones"),
        };
        let not_anchor = |name: &str, why: EntryRefusal| TreeFinding::EntryNotAnchor {
            register: s("milestone"),
            name: s(name),
            why,
            parent: s("plans"),
        };
        let in_milestone = |path: &str, dir: &str, slice_file: bool| TreeFinding::StrayInPlan {
            path: p(path),
            dir: p(dir),
            kind: PlanKind::Milestone,
            slice_file,
        };
        let spec_name =
            |id: &str, clash: NameClash| TreeFinding::SpecNameTaken { id: s(id), clash };
        let plan = "docs/plans/milestones/a-defective-plan";
        let want: Vec<(Option<Source>, TreeFinding)> = vec![
            // A location carries the registers it declares and nothing else, so a missing home
            // is a finding against the location.
            (
                file("agent-config/open-issues"),
                TreeFinding::NoFileHome {
                    anchor: s("agent-config"),
                    register: s("issue"),
                },
            ),
            (
                file("docs/open-issues.md"),
                TreeFinding::RetiredFileHome {
                    file: p("docs/open-issues.md"),
                    register: s("issue"),
                    dir: p("docs/open-issues"),
                },
            ),
            // The plans layout, each phase 2 because its anchors and entries are read off the
            // tree: one file outside both homes, per `design@model@plans-split-dirs`; a directory
            // with no README, a stray file and two options files in milestones/; and four names
            // `design@model@a-placed-name-reads-as-nothing-else` refuses.
            (
                file("docs/plans/milestones/Not_An_Id"),
                not_anchor("Not_An_Id", EntryRefusal::NotAnId),
            ),
            // A plan document is a directory, so a spec file and a slice file are each a finding
            // whose repair names the directory, and search/ holds `discussion-<n>.txt` and
            // `design-audit-<n>.txt` alone.
            (
                file("docs/plans/milestones/a-defective-plan/a-slice-file.md"),
                in_milestone(
                    "docs/plans/milestones/a-defective-plan/a-slice-file.md",
                    plan,
                    true,
                ),
            ),
            (
                file("docs/plans/milestones/a-defective-plan/search/verdicts.md"),
                TreeFinding::StrayInNumbered {
                    path: p("docs/plans/milestones/a-defective-plan/search/verdicts.md"),
                    dir: NumberedDir::Search,
                },
            ),
            (
                file("docs/plans/milestones/held-twice/register.toml"),
                in_milestone(
                    "docs/plans/milestones/held-twice/register.toml",
                    "docs/plans/milestones/held-twice",
                    false,
                ),
            ),
            (
                file("docs/plans/milestones/no-readme"),
                TreeFinding::NoEntryReadme {
                    path: p("docs/plans/milestones/no-readme"),
                    register: s("milestone"),
                    listing: s("milestones"),
                },
            ),
            (
                file("docs/plans/milestones/register.toml"),
                milestones("docs/plans/milestones/register.toml"),
            ),
            (
                file("docs/plans/milestones/stray.md"),
                milestones("docs/plans/milestones/stray.md"),
            ),
            (
                file("docs/plans/milestones/the-widget"),
                not_anchor("the-widget", EntryRefusal::ComponentName),
            ),
            // A file beside a directory that is no milestone is no retired single file of any
            // home, so the layout check names it.
            (
                file("docs/plans/milestones/the-widget.md"),
                milestones("docs/plans/milestones/the-widget.md"),
            ),
            (
                file("docs/plans/specs/a-spec-file.md"),
                TreeFinding::SpecFile {
                    path: p("docs/plans/specs/a-spec-file.md"),
                },
            ),
            (
                file("docs/plans/specs/agent-config/README.md"),
                spec_name("agent-config", NameClash::Location),
            ),
            (
                file("docs/plans/specs/held-twice/README.md"),
                spec_name("held-twice", NameClash::Milestone),
            ),
            (
                file("docs/plans/stray.md"),
                TreeFinding::StrayInPlans {
                    path: p("docs/plans/stray.md"),
                },
            ),
            (
                file(km::MANIFEST_NAME),
                TreeFinding::DeclaredPathMissing {
                    list: s("[walk] skip-files"),
                    path: p("notes/gone.md"),
                },
            ),
            (
                line("notes/latin1.md", 1),
                TreeFinding::Unparsed {
                    // The reason the standard library gives a text read of bytes that are not
                    // UTF-8.
                    trouble: Trouble::NotText {
                        error: s("stream did not contain valid UTF-8"),
                    },
                },
            ),
            // A setext heading, which markdown reads and the scanner does not, per
            // `design@model@headings-open-with-hash-marks`.
            (line("notes/structure.md", 7), TreeFinding::UnreadHeading),
            // A goals home in a Component, which the root alone carries, holding a goal, per
            // `design@model@goal-register-carried-by-the-root-alone`: its repair moves the goal.
            (
                file("parts/the-widget/docs/goals.md"),
                TreeFinding::ForeignRootHome {
                    home: p("parts/the-widget/docs/goals.md"),
                    register: s("goal"),
                    component: s("the-widget"),
                    holds_entries: true,
                },
            ),
            (
                file("parts/the-widget/docs/tripwires.md"),
                TreeFinding::NoHeadingHome {
                    anchor: s("the-widget"),
                    register: s("tripwire"),
                    file: p("parts/the-widget/docs/tripwires.md"),
                    dir: p("parts/the-widget/docs/tripwires"),
                },
            ),
        ];
        assert_eq!(phase_two(), want);
    }

    #[test]
    fn a_slug_defined_twice_in_one_instance_is_reported_at_both_sites() {
        // A rename that left one behind. The reader who opens either copy is told about the
        // other.
        let all = phase_three();
        let dup: Vec<&(Option<Source>, EntityFinding)> = all
            .iter()
            .filter(|(_, k)| duplicate_of(k, "design@unsound@twice-defined"))
            .collect();
        assert_eq!(dup.len(), 2, "{all:#?}");
        assert!(
            dup.iter()
                .any(|(at, k)| *at == line("docs/design/planted.md", 3)
                    && others(k) == [site("docs/design/planted.md", 7)]),
            "{dup:#?}"
        );
        assert!(
            dup.iter()
                .any(|(at, k)| *at == line("docs/design/planted.md", 7)
                    && others(k) == [site("docs/design/planted.md", 3)]),
            "{dup:#?}"
        );
    }

    #[test]
    fn a_misplaced_definition_is_reported_where_it_stands_and_defines_nothing() {
        // Four shapes over a real walk: a level-four heading, a line head and a table cell
        // inside the design home, and a level-three heading in a file that is no register
        // home.
        let all = phase_three();
        let at = |slug: &str, how: Misplacement| one_found(&all, |k| misplaced(k, slug, &how)).0;
        assert_eq!(
            at("too-deep", Misplacement::Level(4)),
            line("docs/design/planted.md", 9)
        );
        assert_eq!(
            at("line-head", Misplacement::LineHead),
            line("docs/design/planted.md", 11)
        );
        assert_eq!(
            at("in-a-cell", Misplacement::Cell),
            line("docs/design/planted.md", 17)
        );
        let stray = Misplacement::NoHome {
            file: PathBuf::from("notes/structure.md"),
            owner: "unsound".to_string(),
        };
        assert_eq!(at("stray-anchor", stray), line("notes/structure.md", 3));
        assert_eq!(
            at("twice-defined", Misplacement::Inline),
            line("notes/structure.md", 5)
        );
        let (file, _) = one_found(&all, |k| {
            matches!(k, EntityFinding::UnspellableEntryFile { .. })
        });
        assert_eq!(file, self::file("docs/open-issues/Not_An_Id.md"));
        // A plan's items: a slug outside its item sections, and one id defined in a milestone's
        // README and in its slice spec, which share one namespace.
        let (item, _) = one_found(&all, |k| {
            matches!(
                k,
                EntityFinding::MisplacedItem { id, at: SlugSite::Heading(_), .. }
                    if id == "not-an-item"
            )
        });
        assert_eq!(
            item.as_ref().and_then(Source::path),
            Some(Path::new(
                "docs/plans/milestones/a-defective-plan/README.md"
            )),
            "{item:#?}"
        );
        let twice = all
            .iter()
            .filter(|(_, k)| duplicate_of(k, "thread@a-defective-plan@defined-twice"))
            .count();
        assert_eq!(twice, 2, "{all:#?}");
        // A live item reusing the id of an item a harvested slice defines is reported at the live
        // site alone: the frozen file defines, and reports nothing.
        let (frozen, _) = one_found(&all, |k| {
            duplicate_of(k, "thread@a-defective-plan@frozen-twice")
        });
        assert_eq!(
            frozen.as_ref().and_then(Source::path),
            Some(Path::new(
                "docs/plans/milestones/a-defective-plan/a-step/deliberation.md"
            )),
            "{frozen:#?}"
        );
        // An id of one segment, reported where it is defined, per
        // `design@model@two-segment-ids`.
        let (lonely, _) = one_found(
            &all,
            |k| matches!(k, EntityFinding::OneSegment { id } if id == "lonely"),
        );
        assert_eq!(
            lonely.as_ref().and_then(Source::path),
            Some(Path::new("docs/design/planted.md")),
            "{lonely:#?}"
        );
        assert!(
            lonely.as_ref().and_then(Source::line).is_some(),
            "{lonely:#?}"
        );
        // The goal in the Component's goals home defines nothing at phase 3, since the root alone
        // carries the register; phase 2 stops a run first, with the repair.
        let widget = Misplacement::NoHome {
            file: PathBuf::from("parts/the-widget/docs/goals.md"),
            owner: "the-widget".to_string(),
        };
        one_found(&all, |k| misplaced(k, "widget-goal", &widget));
        assert_eq!(all.len(), 15, "{all:#?}");
    }

    #[test]
    fn a_heading_at_the_register_level_with_no_slug_is_reported_and_defines_nothing() {
        // A tripwire or a decision written without its slug reads as an entry, and nothing
        // lists it. The design register's level is three; the level-one title and the
        // level-four heading beside it owe nothing.
        let all = phase_three();
        let (at, lost) = one_found(&all, |k| {
            matches!(
                k,
                EntityFinding::UnsluggedEntry { .. }
                    | EntityFinding::UnsluggedItem { .. }
                    | EntityFinding::UnsluggedSection { .. }
            )
        });
        assert_eq!(at, line("docs/design/planted.md", 13));
        assert!(
            matches!(
                &lost,
                EntityFinding::UnsluggedEntry { level: 3, register, .. } if register == "design"
            ),
            "{lost:#?}"
        );
    }

    /// The negative half of the gate: the projects that reach phase 4 have nothing in the
    /// first three, so a stop is never mistaken for a pass and a pass never hides a stop.
    #[test]
    fn planted_and_dirhome_are_complete_through_phase_three() {
        for name in ["planted", "dirhome"] {
            let manifest = mock(name);
            let model = Model::build(&manifest, &[]).expect("a model");
            let gathered = Gathered::over(&manifest, &model).expect("what the phases read");
            let outcome = foundation(&model, &manifest, &gathered.inputs());
            assert!(outcome.is_ok(), "{name}: {:#?}", outcome.err());
        }
    }
}

mod checker {
    use super::links::link_dir;
    use super::*;

    /// The root is canonicalised before the prefix test, so a checkout reached through a
    /// symlink still finds the checker's directory inside it. Without the canonicalisation
    /// the joined path starts with the link and the real directory starts with its target,
    /// and nothing is exempt.
    #[test]
    fn a_symlinked_root_still_finds_the_checker_directory_inside_it() {
        let real = mock("planted").root().to_path_buf();
        let scratch =
            tempfile::TempDir::with_prefix("klarch-symlinked-root-").expect("a scratch directory");
        let link = scratch.path().join("link");
        link_dir(&real, &link);
        let manifest = Manifest::load(&link).expect("the manifest through the symlink");
        let model = Model::build(&manifest, &[real.join("code").as_path()]).expect("a model");
        assert!(model.checker_files() >= 1, "{:?}", model.checker_sources());
    }
}
