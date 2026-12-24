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

mod support;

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
            ".knowledge-architect/handbook-src/introduction.md".to_string(),
            ".knowledge-architect/handbook-src/project.md".to_string(),
            "README.md".to_string(),
            "code/lib.rs".to_string(),
            "docs/design/README.md".to_string(),
            "docs/design/recorded.md".to_string(),
            "docs/goals.md".to_string(),
            "docs/open-issues/README.md".to_string(),
            "docs/open-issues/the-mock-has-one-issue.md".to_string(),
            "docs/plans/README.md".to_string(),
            "notes/a.md".to_string(),
            "notes/b.md".to_string(),
            "notes/decisions.md".to_string(),
            "notes/open-issues/README.md".to_string(),
            "notes/open-issues/the-notes-are-not-a-component.md".to_string(),
            "notes/readings/README.md".to_string(),
            "notes/readings/one-concern/a-reading-the-mock-records.md".to_string(),
        ],
        "the walk should hold every markdown and Rust file, minus every exclusion, every \
         generated reading copy and every former register index"
    );
}

/// The walk holds every authored markdown document of a plan, nested ones included, and leaves
/// out the former plans index and every file of a plan's material/, markdown or Rust among them.
#[test]
fn the_plans_index_and_material_are_outside_the_walk() {
    let names = walked(&model("dirhome"));
    let plans: Vec<&String> = names
        .iter()
        .filter(|n| n.starts_with("docs/plans/"))
        .collect();
    assert_eq!(
        plans,
        vec![
            "docs/plans/README.md",
            "docs/plans/a-milestone/README.md",
            "docs/plans/a-milestone/a-step/README.md",
            "docs/plans/a-milestone/a-step/deliberation.md",
            "docs/plans/a-milestone/b-step/README.md",
            "docs/plans/a-milestone/b-step/deliberation.md",
            "docs/plans/a-milestone/deliberation.md",
            "docs/plans/a-spec/README.md",
            "docs/plans/a-spec/deliberation.md",
        ]
    );
}

/// A former register index, which a project may still hold, leaves the walk because the
/// tool derives its reserved path from the register instances, and no manifest row names one;
/// and it is no longer a path the tool generates.
///
/// Both halves matter. Inside the walk, the rows of a listing would be read as this project's
/// own claims, or as an entry with no title; inside the inverse assertion of `uncovered`, they
/// would be reported as a file no checker reads. The mock declares one `skip-files` row and it
/// names neither index.
#[test]
fn a_former_index_is_outside_the_walk_and_outside_the_inverse_assertion() {
    let sandbox = support::Sandbox::new("former-index", "minimal");
    for home in [
        "docs/open-issues",
        "docs/plans",
        "notes/open-issues",
        "notes/readings",
    ] {
        sandbox.write(&format!("{home}/index.md"), "A listing.\n");
    }
    sandbox.stage();
    let manifest = Manifest::load(&sandbox.dir).expect("the copy's manifest");
    let model = Model::build(&manifest, &[]).expect("a model of the copy");
    let reserved = km::generated::register_index_paths(&manifest, model.listing());
    // The issue home of the root and of the location, the readings home, and the plans home,
    // which every project carries.
    assert_eq!(reserved.len(), 4, "{reserved:?}");
    let generated =
        km::generated::generated_paths(&manifest, model.changelog_crates(), model.listing());
    for rel in &reserved {
        assert!(
            !generated.contains(rel),
            "{} is no generation destination",
            rel.display()
        );
    }
    for rel in &reserved {
        assert!(
            !manifest.walk().skip_files.contains(rel),
            "{} is declared, not derived",
            rel.display()
        );
    }
    let walked = walked(&model);
    let survey = km::listing::survey(&manifest, &model).expect("a survey of the mock");
    for rel in &reserved {
        let name = km::slashed(rel);
        assert!(
            std::path::Path::new(&manifest.root().join(rel)).exists(),
            "{name} should be a file the copy carries"
        );
        assert!(!walked.contains(&name), "{name} should not be walked");
        assert!(
            !survey.outside.iter().any(|(p, _)| p == rel),
            "{name} should not be reported as a file no checker reads"
        );
        assert!(survey.present.contains(rel), "{name} still exists");
    }
}

/// A plan's material stays in the listing, so a link into it resolves, and out of the walk, so it
/// defines nothing and nothing in it is reported. Several of these files hold a citation of
/// nothing or a second definition. Each is named here, since a file that went missing would raise
/// nothing either.
#[test]
fn a_plan_s_material_is_present_and_unwalked() {
    let manifest = mock("dirhome");
    let model = model("dirhome");
    let survey = km::listing::survey(&manifest, &model).expect("a survey of the mock");
    let mut material: Vec<&PathBuf> = survey
        .present
        .iter()
        .filter(|p| !survey.directories.contains(*p))
        .filter(|p| km::listing::plan_material(&manifest, p))
        .collect();
    material.sort();
    // Each path from its document's own directory on.
    let names: Vec<String> = material
        .iter()
        .map(|p| km::slashed(&p.iter().skip(2).collect::<PathBuf>()))
        .collect();
    assert_eq!(
        names,
        [
            "a-milestone/material/a-step/search/design-audit-1.txt",
            "a-milestone/material/a-step/search/discussion-1.txt",
            "a-milestone/material/a-step/transcripts/1.txt",
            "a-milestone/material/harvested/a-landed-step/README.md",
            "a-milestone/material/harvested/a-landed-step/deliberation.md",
            "a-milestone/material/harvested/a-landed-step/search/discussion.txt",
            "a-milestone/material/harvested/a-landed-step/tool.rs",
            "a-milestone/material/harvested/a-landed-step/transcript.txt",
            "a-milestone/material/search/discussion-1.txt",
            "a-milestone/material/transcripts/1.txt",
            "a-spec/material/search/discussion-1.txt",
            "a-spec/material/transcripts/1.txt",
        ]
    );
    let walked = walked(&model);
    for rel in material {
        assert!(rel.starts_with("docs/plans"), "{}", rel.display());
        assert!(!walked.contains(&km::slashed(rel)), "{}", rel.display());
    }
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
    // The fenced block in that document holds a heading-shaped definition of each form and a
    // placeholder reference, which is what a document explaining the convention holds. None is an
    // observation; the real definitions and pointers elsewhere in the project are.
    use km::table::{Anchors, Entities, Kind};

    let manifest = mock("minimal");
    let model = model("minimal");
    let anchors = Anchors::of(&manifest, model.listing());
    let entities = Entities::build(&model, &anchors);
    let subjects: Vec<&str> = entities
        .of_kind(&Kind::new("design"))
        .iter()
        .map(|(_, id, _)| *id)
        .collect();
    assert_eq!(subjects, ["mock-anchor"]);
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
            "mock-goal".to_string()
        ]
    );
    let spans = observed(|o| match o {
        Observation::Span(s) => Some(s.clone()),
        _ => None,
    });
    assert_eq!(
        spans,
        vec![
            "design-area@minimal@recorded".to_string(),
            "design@minimal@mock-anchor".to_string(),
            "design@minimal@mock-anchor".to_string(),
            "goal@mock-goal".to_string(),
            "note@notes@a-note-the-location-keeps".to_string(),
            "path@notes@b.md".to_string(),
            "register@notes@note".to_string(),
        ]
    );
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
        at("docs/goals.md", 3).iter().any(|o| matches!(
            o,
            Observation::SlugDef { id, site: km::document::SlugSite::Heading(3), .. } if id == "mock-goal"
        )),
        "{:?}",
        at("docs/goals.md", 3)
    );
    assert!(
        at("docs/design/recorded.md", 3).iter().any(|o| matches!(
            o,
            Observation::Heading { level: 2, text } if text.ends_with("`subject:mock-anchor`")
        )),
        "{:?}",
        at("docs/design/recorded.md", 3)
    );
    span("docs/design/recorded.md", 7, "path@notes@b.md");
    span("notes/a.md", 5, "goal@mock-goal");
    span("code/lib.rs", 1, "design@minimal@mock-anchor");
}

/// The claim: a premise belongs to the nearest enclosing declaration, the subject above its
/// embedded principle and the principle inside it, and carries the explanation written with it. A
/// subject and a declaration it holds may rely on each other.
#[test]
fn a_premise_belongs_to_the_declaration_that_holds_it() {
    use km::table::{Anchors, Entities};

    let manifest = mock("dirhome");
    let model = model("dirhome");
    let anchors = Anchors::of(&manifest, model.listing());
    let entities = Entities::build(&model, &anchors);
    let inspection = entities
        .subjects("dirhome", "design")
        .expect("the design home");
    assert!(inspection.register.is_ok(), "{:#?}", inspection.register);
    assert!(inspection.missing_headings.is_empty());
    let premises: Vec<(&str, &str, u32, Option<&str>)> = inspection
        .dependencies
        .items
        .iter()
        .map(|p| {
            (
                p.source.2.as_str(),
                p.target.2.as_str(),
                p.site.line,
                p.explanation.as_deref(),
            )
        })
        .collect();
    assert_eq!(
        premises,
        [
            ("dir-anchor", "readers-start-anywhere", 5, None),
            (
                "explain-beside-the-decision",
                "dir-anchor",
                15,
                Some("The decision shows a reader reaching an explanation without the map.")
            ),
            (
                "explain-beside-the-decision",
                "readers-start-anywhere",
                17,
                None
            ),
        ]
    );
}

/// The claim: an area divided further is read through the map of each level, and each area is
/// named by its whole path.
#[test]
fn a_nested_area_is_named_by_its_whole_path() {
    use km::table::{Anchors, Entities, Kind};

    let manifest = mock("planted");
    let model = model("planted");
    let anchors = Anchors::of(&manifest, model.listing());
    let entities = Entities::build(&model, &anchors);
    let here = |kind: &str| -> Vec<String> {
        entities
            .of_kind(&Kind::new(kind))
            .iter()
            .filter(|(anchor, _, _)| *anchor == "widget")
            .map(|(_, id, _)| id.to_string())
            .collect()
    };
    assert_eq!(
        here("design-area"),
        ["own-decisions", "own-decisions/names"]
    );
    assert_eq!(here("design"), ["widget-decision"]);
}

mod unsound {
    use super::*;
    use km::document::Trouble;
    use km::foundation::{foundation, Gathered, Phase};
    use km::table::{Anchors, Entities, Site};
    use km::{
        EntityFinding, EntryRefusal, Misplacement, ModelFinding, Position, Region, Source,
        TreeFinding,
    };

    /// The goals home's document of defects, and the design home's.
    const GOALS: &str = "docs/goals/planted.md";
    const SUBJECTS: &str = "docs/design/planted.md";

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
            "agent-config/decisions.md",
            "docs/open-issues.md",
            "docs/plans/Not_An_Id",
            "docs/plans/a-spec-file.md",
            "docs/plans/agent-config",
            "docs/plans/held-twice/register.toml",
            "docs/plans/no-readme",
            "docs/plans/register.toml",
            "docs/plans/stray.md",
            "docs/plans/the-widget",
            "docs/plans/the-widget.md",
            "knowledge-architect.toml",
            "notes/latin1.md",
            "notes/structure.md",
            "parts/the-widget/docs/design.md",
            "parts/the-widget/docs/goals.md",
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
        let in_plans = |path: &str| TreeFinding::StrayInEntries {
            path: p(path),
            register: s("plan"),
            listing: s("plans"),
        };
        let not_anchor = |name: &str, why: EntryRefusal| TreeFinding::EntryNotAnchor {
            register: s("plan"),
            name: s(name),
            why,
            parent: s("plans"),
        };
        let want: Vec<(Option<Source>, TreeFinding)> = vec![
            // A location carries the registers it declares and nothing else, so a missing
            // heading home is a finding against the location. Its issue directory is absent
            // too, which is no finding: a file register holding no entry needs no directory. Its
            // missing design map is phase 3's, read with the subjects.
            (
                file("agent-config/decisions.md"),
                TreeFinding::NoHeadingHome {
                    anchor: s("agent-config"),
                    register: s("note"),
                    file: p("agent-config/decisions.md"),
                    dir: p("agent-config/decisions"),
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
            // tree: a directory with no README, four files written beside the plans rather than
            // in one, and three names `design@model@anchor-names-unique`
            // refuses. A markdown document anywhere in a plan is an authored document of it, so
            // a-defective-plan's slice file and its search/verdicts.md are no finding.
            (
                file("docs/plans/Not_An_Id"),
                not_anchor("Not_An_Id", EntryRefusal::NotAnId),
            ),
            // A plan written as a file: its repair moves it to `<id>/README.md`.
            (
                file("docs/plans/a-spec-file.md"),
                in_plans("docs/plans/a-spec-file.md"),
            ),
            (
                file("docs/plans/agent-config"),
                not_anchor("agent-config", EntryRefusal::LocationName),
            ),
            // A file of a plan that is no markdown and sits outside its material/.
            (
                file("docs/plans/held-twice/register.toml"),
                TreeFinding::StrayInPlan {
                    path: p("docs/plans/held-twice/register.toml"),
                    plan: p("docs/plans/held-twice"),
                },
            ),
            (
                file("docs/plans/no-readme"),
                TreeFinding::NoEntryReadme {
                    path: p("docs/plans/no-readme"),
                    register: s("plan"),
                    listing: s("plans"),
                },
            ),
            (
                file("docs/plans/register.toml"),
                in_plans("docs/plans/register.toml"),
            ),
            (file("docs/plans/stray.md"), in_plans("docs/plans/stray.md")),
            (
                file("docs/plans/the-widget"),
                not_anchor("the-widget", EntryRefusal::ComponentName),
            ),
            // A plan carries what it holds inside its own directory, so a file beside a directory
            // is never its single-file shape, and the layout check names it.
            (
                file("docs/plans/the-widget.md"),
                in_plans("docs/plans/the-widget.md"),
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
            // A design home in the single file earlier formats allowed.
            (
                file("parts/the-widget/docs/design.md"),
                TreeFinding::RetiredFileHome {
                    file: p("parts/the-widget/docs/design.md"),
                    register: s("design"),
                    dir: p("parts/the-widget/docs/design"),
                },
            ),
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
        ];
        assert_eq!(phase_two(), want);
    }

    #[test]
    fn a_slug_defined_twice_in_one_instance_is_reported_at_both_sites() {
        // A rename that left one behind. The reader who opens either copy is told about the
        // other.
        let all = phase_three();
        for (entity, path, first, second) in [
            ("goal@twice-aimed", GOALS, 3, 7),
            ("design@unsound@twice-defined", SUBJECTS, 3, 9),
            ("principle@twice-ruled", SUBJECTS, 5, 11),
        ] {
            let dup: Vec<&(Option<Source>, EntityFinding)> = all
                .iter()
                .filter(|(_, k)| duplicate_of(k, entity))
                .collect();
            assert_eq!(dup.len(), 2, "{entity}: {all:#?}");
            for (here, other) in [(first, second), (second, first)] {
                assert!(
                    dup.iter()
                        .any(|(at, k)| *at == line(path, here) && others(k) == [site(path, other)]),
                    "{entity}: {dup:#?}"
                );
            }
        }
    }

    #[test]
    fn a_misplaced_definition_is_reported_where_it_stands_and_defines_nothing() {
        // Four shapes over a real walk: a level-four heading, a line head and a table cell
        // inside the goals home, and a level-three heading in a file that is no register
        // home.
        let all = phase_three();
        let at = |slug: &str, how: Misplacement| one_found(&all, |k| misplaced(k, slug, &how)).0;
        assert_eq!(at("too-deep", Misplacement::Level(4)), line(GOALS, 9));
        assert_eq!(at("line-head", Misplacement::LineHead), line(GOALS, 11));
        assert_eq!(at("in-a-cell", Misplacement::Cell), line(GOALS, 17));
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
        // A plan's items: any heading of an authored document may name one, so a slug on a
        // subsection heading of the README defines an item and is no finding; and every authored
        // document of a plan, nested ones included, shares one namespace, so an id defined in two
        // of them is a duplicate at both sites.
        assert!(
            !all.iter().any(|(_, k)| matches!(
                k,
                EntityFinding::MisplacedItem { id, .. } if id == "not-an-item"
            )),
            "{all:#?}"
        );
        let at_both = |entity: &str, want: [&str; 2]| {
            let mut files: Vec<&Path> = all
                .iter()
                .filter(|(_, k)| duplicate_of(k, entity))
                .map(|(at, _)| at.as_ref().and_then(Source::path).expect("a file"))
                .collect();
            files.sort();
            let want: Vec<&Path> = want.into_iter().map(Path::new).collect();
            assert_eq!(files, want, "{entity}: {all:#?}");
        };
        at_both(
            "item@a-defective-plan@defined-twice",
            [
                "docs/plans/a-defective-plan/a-step/deliberation.md",
                "docs/plans/a-defective-plan/deliberation.md",
            ],
        );
        // The archived document cannot create a collision, though it defines the id again.
        let model = model("unsound");
        let archived = model
            .listing()
            .iter()
            .find(|p| p.ends_with("material/harvested/a-landed-step/deliberation.md"))
            .expect("the archived document");
        let text =
            std::fs::read_to_string(mock("unsound").root().join(archived)).expect("its text");
        assert!(text.contains("`##frozen-twice`"), "{text}");
        assert!(!all
            .iter()
            .any(|(_, k)| duplicate_of(k, "item@a-defective-plan@frozen-twice")));
        // An id of one segment, reported where it is defined, per
        // `design@model@two-segment-ids`.
        let (lonely, _) = one_found(
            &all,
            |k| matches!(k, EntityFinding::OneSegment { id } if id == "lonely"),
        );
        assert_eq!(
            lonely.as_ref().and_then(Source::path),
            Some(Path::new(GOALS)),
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
        // A former design slug defines nothing, in a home of subjects or in the retired file.
        for (slug, path, at) in [
            ("old-marker", SUBJECTS, 29),
            ("widget-decision", "parts/the-widget/docs/design.md", 3),
        ] {
            let (found, _) = one_found(
                &all,
                |k| matches!(k, EntityFinding::MisplacedSlug { id, .. } if id == slug),
            );
            assert_eq!(found, line(path, at));
        }
        // Beside the defects of the subject registers, which the next test lists whole.
        let slugs = all
            .iter()
            .filter(|(_, k)| !matches!(k, EntityFinding::SubjectStructure { .. }))
            .count();
        assert_eq!(slugs, 19, "{all:#?}");
    }

    /// Every defect of a design home has its planted case, each a finding at the line to repair,
    /// and nothing else is reported: the maps', the subjects' and their headings', and the
    /// premises'. Each reason is told by a fragment.
    #[test]
    fn every_defect_of_a_design_home_is_reported_where_it_stands() {
        let map = "docs/design/README.md";
        let premises = "docs/design/premises.md";
        let mut want = vec![
            // The location's and the Component's design homes, neither of which has a map.
            ("agent-config/design/README.md", 1, "introduce this area"),
            (
                "parts/the-widget/docs/design/README.md",
                1,
                "introduce this area",
            ),
            // The map: an area it leaves out, one it lists twice and one that is not there.
            (map, 1, "`design-area@unsound@unlisted`"),
            (map, 9, "list planted only once"),
            (map, 10, "no-such-area is not an immediate child"),
            // Two subjects and two rules under one name, reported at the second.
            (SUBJECTS, 9, "design twice-defined already defined at"),
            (SUBJECTS, 11, "principle twice-ruled already defined at"),
            (SUBJECTS, 13, "invalid principle identifier alone"),
            // Under a sound subject, a subject marker below its level, an unknown tag and a tag
            // written twice.
            (
                SUBJECTS,
                17,
                "misplaced or unsupported marker subject:too-deep",
            ),
            (SUBJECTS, 19, "unknown design tag nonesuch"),
            (SUBJECTS, 21, "repeated marker tag:warning"),
            // A subject's heading with no marker, one of one segment, a former group and a former
            // slug.
            (SUBJECTS, 23, "end this heading with a subject identifier"),
            (SUBJECTS, 25, "end this heading with a subject identifier"),
            (SUBJECTS, 27, "end this heading with a subject identifier"),
            (SUBJECTS, 29, "end this heading with a subject identifier"),
            // A premise outside every subject, one of another kind, the subject itself, one named
            // twice, one that is no reference and one whose marker has no backticks. The premises
            // at lines 9, 18 and 19 are sound: an embedded rule may rely on its own subject, and
            // on what that subject relies on.
            (premises, 3, "only inside a subject"),
            (
                premises,
                10,
                "rely on a subject, a principle or an assumption",
            ),
            (premises, 11, "reliance on itself"),
            (premises, 12, "combine the reasons"),
            (premises, 13, "one complete citation in backticks"),
            (premises, 14, "one complete citation in backticks"),
        ];
        want.sort_by_key(|(path, at, _)| (*path, *at));
        let all = phase_three();
        let mut have: Vec<(&Path, u32, &str)> = all
            .iter()
            .filter_map(|(at, k)| match k {
                EntityFinding::SubjectStructure { reason } => {
                    let at = at.as_ref().expect("a source");
                    Some((
                        at.path().expect("a file"),
                        at.line().expect("a line"),
                        reason.as_str(),
                    ))
                }
                _ => None,
            })
            .collect();
        have.sort();
        assert_eq!(have.len(), want.len(), "{have:#?}");
        for ((path, at, reason), (want_path, want_at, fragment)) in have.iter().zip(&want) {
            assert_eq!((*path, *at), (Path::new(want_path), *want_at), "{have:#?}");
            assert!(reason.contains(fragment), "{want_path}:{at}: {reason}");
        }
    }

    #[test]
    fn a_heading_at_the_register_level_with_no_slug_is_reported_and_defines_nothing() {
        // A tripwire or a decision written without its slug reads as an entry, and nothing
        // lists it. The goal register's level is three; the level-one title and the
        // level-four heading beside it owe nothing.
        let all = phase_three();
        let (at, lost) = one_found(&all, |k| {
            matches!(
                k,
                EntityFinding::UnsluggedEntry { .. } | EntityFinding::UnsluggedSection { .. }
            )
        });
        assert_eq!(at, line(GOALS, 13));
        assert!(
            matches!(
                &lost,
                EntityFinding::UnsluggedEntry { level: 3, register, .. } if register == "goal"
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
