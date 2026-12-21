use super::*;
use crate::design::DesignTag;
use crate::Model;
use std::path::Path;

fn read(kind: &str, files: &[(&str, &str)]) -> Result<Explanations, Vec<StructureProblem>> {
    let model = Model::from_documents(
        files
            .iter()
            .map(|(path, text)| (Path::new("docs/home").join(path), text.to_string()))
            .collect(),
    );
    Explanations::read(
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
        items[0].headings[0].declaration.as_ref().unwrap().body,
        "#### Constraints\nImportant"
    );
    assert_eq!(items[0].headings[2].tags, [DesignTag::Warning]);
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
