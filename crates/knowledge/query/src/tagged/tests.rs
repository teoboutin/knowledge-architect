use super::*;
use crate::model::table::Anchors;
use crate::Manifest;
use std::path::Path;

const LEAF: &str = "# Time
Clock premise.
## Sync the clocks `subject:sync-clocks`
### Overview
#### Drift is ignored `tag:implementation-gap`
### One clock `principle:one-clock`
#### Between devices
##### Two devices still differ `tag:implementation-gap`
### Leap seconds `tag:warning`
## Plain subject `subject:plain-one`
### Reason";

const OTHER: &str = "# Zones\n## Zones `subject:time-zones`\n### Later `tag:implementation-gap`";

fn entities(docs: &[(&str, &str)]) -> Entities {
    let manifest = Manifest::parse(
        Path::new("/nowhere"),
        r#"
[project]
handbook = 'v1'
name = "solver"
checker-version = "fixture"
components = [{ path = "io", description = "Files" }]
[walk]
skip-dirs = []
skip-files = []
"#,
    )
    .unwrap();
    let model = crate::Model::from_documents(
        docs.iter()
            .map(|(path, text)| (path.into(), text.to_string()))
            .collect(),
    );
    Entities::build(&model, &Anchors::of(&manifest, model.listing()))
}

/// The maps disagree with alphabetical order on purpose.
fn sound(leaf: &str) -> Entities {
    entities(&[
        (
            "docs/design/README.md",
            "# Map\n- `design-area@solver@time`\n- `design-area@solver@area`\n- `design-area@solver@timeline`",
        ),
        (
            "docs/design/time/README.md",
            "# Time\n- `design-area@solver@time/zones`\n- `design-area@solver@time/clock`",
        ),
        ("docs/design/time/zones.md", OTHER),
        ("docs/design/time/clock.md", leaf),
        (
            "docs/design/area.md",
            "# Area\n## Area `subject:area-one`\n### Why",
        ),
        (
            "docs/design/timeline.md",
            "# Line\n## Line `subject:time-line`\n### Undrawn `tag:implementation-gap`",
        ),
        ("io/docs/design/README.md", "# Map\n- `design-area@io@a`"),
        (
            "io/docs/design/a.md",
            "# A\n## Read `subject:read-files`\n### Lost data `tag:warning`",
        ),
    ])
}

fn registers(anchors: Vec<&str>) -> Scope<'_> {
    Scope {
        register: "design",
        anchors,
        area: None,
    }
}

fn found<'a>(selection: &'a Selection<'a>) -> Vec<(&'a str, &'a str, Vec<&'a str>, usize)> {
    selection
        .subjects
        .iter()
        .map(|s| {
            (
                s.anchor,
                s.row.id,
                s.outline.iter().map(|h| h.title).collect(),
                s.matches,
            )
        })
        .collect()
}

#[test]
fn matches_keep_authored_order_and_the_headings_around_them() {
    let entities = sound(LEAF);
    let read = |components: &[&'static str], tag| {
        select(&entities, &registers(components.to_vec()), tag)
            .unwrap()
            .unwrap()
    };
    let gaps = read(&["solver", "io"], DesignTag::ImplementationGap);
    assert_eq!(gaps.examined, 6);
    assert_eq!(
        found(&gaps),
        [
            ("solver", "time-zones", vec!["Later"], 1),
            (
                "solver",
                "sync-clocks",
                vec![
                    "Overview",
                    "Drift is ignored",
                    "One clock",
                    "Between devices",
                    "Two devices still differ",
                ],
                2,
            ),
            ("solver", "time-line", vec!["Undrawn"], 1),
        ]
    );
    let warnings = read(&["solver", "io"], DesignTag::Warning);
    assert_eq!(
        found(&warnings),
        [
            ("solver", "sync-clocks", vec!["Leap seconds"], 1),
            ("io", "read-files", vec!["Lost data"], 1),
        ]
    );
    assert_eq!(found(&read(&["io"], DesignTag::ImplementationGap)).len(), 0);
}

#[test]
fn an_area_includes_nested_areas_and_leaves_out_similar_names() {
    let entities = sound(LEAF);
    let read = |path| {
        select(
            &entities,
            &Scope {
                area: Some(path),
                ..registers(vec!["solver"])
            },
            DesignTag::ImplementationGap,
        )
        .unwrap()
    };
    let ids = |path| -> Vec<String> {
        read(path)
            .unwrap()
            .subjects
            .iter()
            .map(|s| s.row.id.to_owned())
            .collect()
    };
    assert_eq!(ids("time"), ["time-zones", "sync-clocks"]);
    assert_eq!(ids("time/clock"), ["sync-clocks"]);
    // An area without a match is an answer. An unknown area is not.
    assert_eq!(ids("area"), [""; 0]);
    assert!(read("clock").is_none());
}

#[test]
fn a_register_needing_repair_withholds_the_inventory_of_a_wider_scope() {
    let broken = LEAF.replace("`tag:warning`", "`tag:warning` `tag:implementation-gap`");
    let entities = sound(&broken);
    let read = |components| select(&entities, &registers(components), DesignTag::Warning);
    let error = read(vec!["io", "solver"]).err().unwrap();
    assert!(error.contains("docs/design/time/clock.md:9"), "{error}");
    assert_eq!(read(vec!["io"]).unwrap().unwrap().subjects.len(), 1);
}

#[test]
fn the_outline_identifies_component_subject_and_position() {
    let entities = sound(LEAF);
    let scope = Scope {
        area: Some("time/clock"),
        ..registers(vec!["solver"])
    };
    let tag = DesignTag::ImplementationGap;
    let selection = select(&entities, &scope, tag).unwrap().unwrap();
    assert_eq!(
        render(&selection, "design", "REF", tag),
        "REF  headings marked `tag:implementation-gap`: 2, in 1 of 2 subjects

solver
- Sync the clocks — `design@solver@sync-clocks` — docs/design/time/clock.md:3
  - Overview — docs/design/time/clock.md:4
    - Drift is ignored `tag:implementation-gap` — docs/design/time/clock.md:5
  - One clock `principle:one-clock` — docs/design/time/clock.md:6
    - Between devices — docs/design/time/clock.md:7
      - Two devices still differ `tag:implementation-gap` — docs/design/time/clock.md:8
"
    );
}
