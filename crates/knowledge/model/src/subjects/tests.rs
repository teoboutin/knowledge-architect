use super::*;
use crate::design::{DesignTag, HeadingMeaning};
use crate::Model;
use std::path::Path;

fn read(kind: &str, files: &[(&str, &str)]) -> Result<Explanations, Vec<StructureProblem>> {
    inspect(kind, files, false).register
}

fn inspect(kind: &str, files: &[(&str, &str)], legacy: bool) -> SubjectInspection {
    let manifest = crate::Manifest::parse(
        Path::new("/nowhere"),
        &format!(
            r#"
[project]
handbook = 'v1'
name = "project"
checker-version = "fixture"
legacy-records = {legacy}
components = []
[walk]
skip-dirs = []
skip-files = []
"#
        ),
    )
    .unwrap();
    let model = Model::from_documents(
        files
            .iter()
            .map(|(path, text)| (Path::new("docs/home").join(path), text.to_string()))
            .collect(),
    );
    Explanations::read(
        &manifest,
        Path::new("docs/home"),
        "solver",
        kind,
        !files.is_empty(),
        model.documents(),
    )
}

#[test]
fn applicability_stays_with_its_grounding_subject_in_map_order() {
    let files = [
        ("README.md", "# Evidence\nScope\n\n- `grounding-area@solver@time`\n- `grounding-area@solver@errors`"),
        ("errors.md", "# Errors"),
        ("time/README.md", "# Time\nClock conventions\n\n- `grounding-area@solver@time/offset`"),
        ("time/offset.md", "# Offsets\nSetup\n## Drift `subject:clock-drift`\n### Only in winter `tag:applicability`\nObserved\n## Change `subject:clock-change`\n### Results"),
        ("time/material/sample.md", "# Ignored\n## No identifier"),
    ];
    let Explanations::Grounding(register) = read("grounding", &files).unwrap() else {
        panic!()
    };
    assert_eq!(register.opening().unwrap().introduction, "Scope");
    assert_eq!(register.areas()[0].path(), "time");
    assert_eq!(
        register.areas()[0].opening().introduction,
        "Clock conventions"
    );
    let AreaContents::Subareas(children) = register.areas()[0].contents() else {
        panic!()
    };
    assert_eq!(children[0].path(), "time/offset");
    let AreaContents::Subjects(items) = children[0].contents() else {
        panic!()
    };
    assert_eq!(items.len(), 2);
    assert_eq!(items[0].id, "clock-drift");
    assert!(items[0].body.ends_with("Observed"));
    assert_eq!(items[0].headings[0].title, "Only in winter");
    assert_eq!(
        items[0].headings[0].annotation,
        GroundingAnnotation::Applicability
    );
    assert_eq!(
        items[1].headings[0].annotation,
        GroundingAnnotation::Ordinary
    );
}

#[test]
fn missing_maps_do_not_hide_duplicate_subjects_or_missing_landmarks() {
    let problems = read(
        "methods",
        &[
            (
                "a.md",
                "# A\n## Alpha `subject:common-name`\n### A landmark",
            ),
            ("b/c.md", "# C\n## Beta `subject:common-name`"),
        ],
    )
    .unwrap_err();
    assert_eq!(
        problems
            .iter()
            .filter(|p| p.site.file.ends_with("README.md"))
            .count(),
        2
    );
    assert!(problems
        .iter()
        .any(|p| p.site.file.ends_with("c.md") && p.reason.contains("a.md:2")));
    assert!(problems
        .iter()
        .any(|p| p.reason.contains("internal heading")));
}

#[test]
fn only_actual_map_items_can_order_immediate_children_once() {
    for map in [
        "# Root\n\n```\n- `design-area@solver@a`\n```",
        "# Root\n- `design-area@solver@a`\n- `design-area@solver@a`",
        "# Root\n- `design-area@solver@b/a`",
        "- `design-area@solver@a`\n# Root",
    ] {
        assert!(
            read("design", &[("README.md", map), ("a.md", "# A")]).is_err(),
            "{map}"
        );
    }
    assert!(read(
        "design",
        &[
            ("README.md", "# Root\n- `design-area@solver@a`"),
            ("a.md", "# A"),
            ("a/README.md", "# A")
        ]
    )
    .is_err());
}

#[test]
fn design_declarations_are_specialised_and_include_nested_subsections() {
    let leaf = "# A\n## Shared access `subject:shared-access`\n### Share a wrapper `principle:share-wrapper`\n#### Constraints\nImportant\n### Risks `tag:warning`";
    let Explanations::Design(reg) = read(
        "design",
        &[
            ("README.md", "# Root\n- `design-area@solver@a`"),
            ("a.md", leaf),
        ],
    )
    .unwrap() else {
        panic!()
    };
    let AreaContents::Subjects(items) = reg.areas()[0].contents() else {
        panic!()
    };
    assert_eq!(
        items[0].headings[0].declaration().unwrap().body,
        "#### Constraints\nImportant"
    );
    assert_eq!(
        items[0].headings[2].meaning,
        HeadingMeaning::Tagged(DesignTag::Warning)
    );
    assert!(read(
        "methods",
        &[
            ("README.md", "# Root\n- `methods-area@solver@a`"),
            ("a.md", leaf)
        ]
    )
    .is_err());
}

#[test]
fn absence_differs_from_existing_files_without_a_map() {
    assert!(read("design", &[]).is_err());
    for kind in ["grounding", "methods"] {
        assert!(read(kind, &[]).is_ok());
        assert!(read(kind, &[("material/raw.md", "data")]).is_err());
    }
}

#[test]
fn the_window_defers_only_design_landmarks_and_preserves_their_locations() {
    let leaf = "# Access\n## Read `subject:read-access`\nShort account.\n## Write `subject:write-access`\n### Conditions";
    for kind in ["design", "grounding", "methods"] {
        let map = format!("# Map\n- `{kind}-area@solver@access`");
        let files = [("README.md", map.as_str()), ("access.md", leaf)];
        for legacy in [true, false] {
            let inspection = inspect(kind, &files, legacy);
            let site = Site {
                file: "docs/home/access.md".into(),
                line: 2,
            };
            if kind == "design" {
                assert_eq!(
                    inspection.missing_design_headings,
                    std::slice::from_ref(&site)
                );
            } else {
                assert!(inspection.missing_design_headings.is_empty());
            }
            if legacy && kind == "design" {
                let Explanations::Design(reg) = inspection.register.unwrap() else {
                    panic!()
                };
                let AreaContents::Subjects(items) = reg.areas()[0].contents() else {
                    panic!()
                };
                assert_eq!(items[0].id, "read-access");
                assert!(items[0].headings.is_empty());
                assert_eq!(items[1].headings.len(), 1);
            } else {
                let problems = inspection.register.unwrap_err();
                assert_eq!(problems.len(), 1);
                assert_eq!(problems[0].site, site);
            }
        }
    }
    let missing_map = inspect("design", &[("access.md", leaf)], true);
    assert!(missing_map.register.is_err());
    assert_eq!(missing_map.missing_design_headings.len(), 1);
}

#[test]
fn competing_area_layouts_preserve_both_sets_of_definitions_for_repair() {
    let inspection = inspect(
        "design",
        &[
            ("README.md", "# Map\n- `design-area@solver@access`"),
            (
                "access.md",
                "# Access\n## Read `subject:read-access`\n### Shared `principle:shared-reader`",
            ),
            (
                "access/README.md",
                "# Access\n- `design-area@solver@access/read`",
            ),
            (
                "access/read.md",
                "# Read\n## Read `subject:read-access`\n### Also shared `principle:shared-reader`",
            ),
        ],
        false,
    );
    let problems = inspection.register.unwrap_err();
    assert_eq!(problems.len(), 3, "{problems:?}");
    let sites = |kind, id: &str| {
        &inspection.definitions[&(
            crate::entity::Kind::new(kind),
            if kind == "principle" {
                "project"
            } else {
                "solver"
            }
            .into(),
            id.into(),
        )]
    };
    for (kind, id, file) in [
        ("design-area", "access", "access/README.md"),
        ("design", "read-access", "access/read.md"),
        ("principle", "shared-reader", "access/read.md"),
    ] {
        let definitions = sites(kind, id);
        assert_eq!(definitions.len(), 2);
        for path in ["access.md", file] {
            assert!(definitions
                .iter()
                .any(|s| s.file == Path::new("docs/home").join(path)));
        }
    }
    assert_eq!(sites("design-area", "access/read").len(), 1);
}

#[test]
fn an_unrecognised_boundary_cannot_extend_the_previous_subject_silently() {
    let check = |tail: &str| {
        let leaf = format!("# A\n## One `subject:first-one`\n### Results\n\n{tail}");
        read(
            "design",
            &[
                ("README.md", "# Map\n- `design-area@solver@a`"),
                ("a.md", &leaf),
            ],
        )
    };
    for bad in [
        "##Two `subject:second-one`",
        "###Rule `principle:second-rule`",
        "<details>\n## Two `subject:second-one`",
    ] {
        assert!(
            check(bad)
                .unwrap_err()
                .iter()
                .any(|p| p.reason.contains("opens no Markdown section")),
            "{bad}"
        );
    }
    check("Mention `subject:second-one`\n\n```\n##Two `subject:second-one`\n```\n\n    ##Two `subject:second-one`\n\n<!--\n##Two `subject:second-one`\n-->").unwrap();
}

#[test]
fn the_nearest_identity_owns_the_premise_even_under_a_deeper_landmark() {
    let inspection = inspect(
        "design",
        &[
            ("README.md", "# Map\n- `design-area@solver@a`"),
            (
                "a.md",
                "# A
## Clock `subject:clock-choice`
### Conditions `assumption:shared-clock`
#### Across sensors
- `relies-on` `grounding@solver@clock-trial`
  Within one device.
### Other considerations
- `relies-on` `grounding@solver@clock-trial`",
            ),
        ],
        false,
    );
    inspection.register.unwrap();
    let items = inspection.dependencies.items;
    assert_eq!(items.len(), 2);
    assert_eq!(
        items[0].source,
        (
            crate::table::Kind::new("assumption"),
            "project".into(),
            "shared-clock".into()
        )
    );
    assert_eq!(
        items[1].source,
        (
            crate::table::Kind::new("design"),
            "solver".into(),
            "clock-choice".into()
        )
    );
    assert_eq!(items[0].explanation.as_deref(), Some("Within one device."));
    assert_eq!(items[0].target, items[1].target);
}

#[test]
fn grounding_structure_can_be_judged_before_the_premise_is_available() {
    let check = |claim: &str| {
        inspect(
            "grounding",
            &[
                ("README.md", "# Map\n- `grounding-area@solver@a`"),
                (
                    "a.md",
                    &format!("# A\n## Trial `subject:clock-trial`\n### Method\n{claim}"),
                ),
            ],
            false,
        )
    };
    let valid = check("- `relies-on` `grounding@remote@clock-model`");
    valid.register.unwrap();
    assert_eq!(valid.dependencies.items[0].source.2, "clock-trial");
    for invalid in [
        "- `relies-on` `grounding@solver@clock-trial`",
        "- `relies-on` `goal@review`",
        "- `relies-on` `design@solver@clock-choice`\n- `relies-on` `design@solver@clock-choice`",
    ] {
        let invalid = check(invalid);
        assert!(invalid.register.is_err());
        assert_eq!(invalid.dependencies.problems.len(), 1);
    }
}

#[test]
fn a_heading_takes_one_marker_and_a_refused_one_keeps_its_definitions() {
    let check = |heading: &str| {
        inspect(
            "design",
            &[
                ("README.md", "# Map\n- `design-area@solver@a`"),
                (
                    "a.md",
                    &format!(
                        "# A\n## Clock `subject:clock-choice`\n{heading}\n- `relies-on` `goal@x`"
                    ),
                ),
            ],
            false,
        )
    };
    let defined = |inspection: &SubjectInspection, kind: &str| {
        inspection
            .definitions
            .keys()
            .any(|(k, _, id)| k.name() == kind && id == "one-clock")
    };
    let both = "principle:one-clock and tag:warning on one heading";
    let swapped = "tag:warning and principle:one-clock on one heading";
    for (heading, reasons, principle) in [
        (
            "### C `principle:one-clock` `tag:warning`",
            &[both][..],
            true,
        ),
        (
            "### C `tag:warning` `principle:one-clock`",
            &[swapped],
            true,
        ),
        (
            "### C `principle:one-clock` `assumption:one-clock`",
            &["principle:one-clock and assumption:one-clock on one heading"],
            true,
        ),
        (
            "### C `tag:warning` `tag:implementation-gap`",
            &["tag:warning and tag:implementation-gap on one heading"],
            false,
        ),
        (
            "### C `tag:implementation-gap` `tag:implementation-gap`",
            &["repeated marker tag:implementation-gap"],
            false,
        ),
        // Repeating a declaration is one mistake, with no competing definition.
        (
            "### C `principle:one-clock` `principle:one-clock`",
            &["repeated marker principle:one-clock"],
            true,
        ),
        (
            "### C `tag:alternative`",
            &["unknown design tag alternative. Use tag:warning or tag:implementation-gap"],
            false,
        ),
        (
            "#### C `principle:one-clock`",
            &["misplaced marker principle:one-clock. Declare it on a level-three heading"],
            false,
        ),
        // A code span after the marker leaves the marker inside the title.
        (
            "### C `tag:warning` `code`",
            &["misplaced or unsupported marker tag:warning"],
            false,
        ),
    ] {
        let inspection = check(heading);
        let found: Vec<_> = inspection
            .register
            .as_ref()
            .unwrap_err()
            .iter()
            .filter(|p| p.site.line == 3)
            .map(|p| p.reason.as_str())
            .collect();
        assert_eq!(found.len(), reasons.len(), "{heading}: {found:?}");
        for (found, reason) in found.iter().zip(reasons) {
            assert!(found.contains(reason), "{heading}: {found}");
        }
        assert_eq!(defined(&inspection, "principle"), principle, "{heading}");
        assert!(!principle || inspection.definitions.values().all(|s| s.len() == 1));
    }
}
