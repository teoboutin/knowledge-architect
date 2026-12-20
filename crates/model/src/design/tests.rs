use super::*;
use crate::{
    table::{records, Entities, Kind},
    Manifest,
};
use std::path::Path;

fn project(files: &[(&str, &str)]) -> (Model, Anchors) {
    let manifest = Manifest::parse(
        Path::new("/nowhere"),
        r#"
[project]
checker-version = "fixture"
name = "sample"
legacy-records = true
components = []
[walk]
skip-dirs = []
skip-files = []
"#,
    )
    .unwrap();
    let docs = files
        .iter()
        .map(|(path, text)| (Path::new("docs").join(path), text.to_string()))
        .collect();
    (Model::from_documents(docs), Anchors::declared(&manifest))
}

fn read(model: &Model, anchors: &Anchors) -> DesignRegister {
    DesignRegister::read(model, anchors, anchors.by_name("sample").unwrap()).unwrap()
}

#[test]
fn the_map_orders_even_empty_areas_and_never_hides_an_unlisted_file() {
    let map = "# Map\n## Start here\n- `design-area@sample@z/path`\n- `design-area@sample@a`\n- `design-area@sample@z/path`";
    let (model, anchors) = project(&[
        ("design/b.md", "# B"),
        ("design/a.md", "# A"),
        ("design/z/path.md", "# Z\n\nRead this first."),
        ("design/README.md", map),
    ]);
    let reg = read(&model, &anchors);
    assert_eq!(reg.map.unwrap().1, map);
    assert_eq!(
        reg.areas
            .iter()
            .map(|a| a.id.as_deref().unwrap())
            .collect::<Vec<_>>(),
        ["z/path", "a", "b"]
    );
    assert_eq!(reg.areas[0].introduction, "Read this first.");
    assert!(reg.areas.iter().all(|a| a.groups.is_empty()));
}

#[test]
fn observed_subjects_survive_missing_and_ambiguous_names() {
    let (model, anchors) = project(&[
        (
            "design/README.md",
            "# Order\n- [Last](z.md)\n- [First](a.md)",
        ),
        (
            "design/a.md",
            "# A\n## Old group\n### Another `##same-name`",
        ),
        (
            "design/z.md",
            "# Z\nIntro\n### Missing\n## New group `group:new`\nGroup intro\n### One `##same-name`",
        ),
    ]);
    let reg = read(&model, &anchors);
    let z = &reg.areas[0];
    assert_eq!(z.introduction, "Intro");
    assert_eq!(z.ungrouped[0].body, "### Missing");
    let g = &z.groups[0];
    assert_eq!(g.title, "New group");
    assert_eq!(g.id.as_deref(), Some("new"));
    assert_eq!(g.introduction, "Group intro");
    assert_eq!(reg.areas[1].groups[0].id, None);
    assert_eq!(
        reg.subjects().map(|s| s.id.as_deref()).collect::<Vec<_>>(),
        [None, Some("same-name"), Some("same-name")]
    );
    let entities = Entities::build(&model, &anchors);
    assert_eq!(
        records(&model, &anchors, &entities, &Kind::new("design")).len(),
        1
    );
}

#[test]
fn landmarks_are_local_and_preserve_the_whole_section() {
    let (model, anchors) = project(&[(
        "design.md",
        "# A
### One `##first-subject`
#### Risk `tag:alternative` `tag:warning`
##### Why
```
#### Example
```
#### Check `tag:unknown` `tag:warning` `tag:warning`
Details
### Two `##second-subject`",
    )]);
    let reg = read(&model, &anchors);
    assert_eq!(reg.areas[0].id, None);
    let subject = reg.subjects().next().unwrap();
    let h = &subject.headings;
    assert_eq!(h.len(), 3);
    assert_eq!(h[0].title, "Risk");
    assert_eq!(h[0].tags, [DesignTag::Alternative, DesignTag::Warning]);
    assert_eq!((h[0].site.line, h[0].last), (3, 7));
    assert!(h[1].tags.is_empty());
    assert_eq!((h[1].level, h[1].last), (5, 7));
    assert_eq!(h[2].last, 9);
    assert_eq!(
        h[2].tags,
        [
            DesignTag::Unknown("unknown".to_owned()),
            DesignTag::Warning,
            DesignTag::Warning
        ]
    );
    let entities = Entities::build(&model, &anchors);
    let old = records(&model, &anchors, &entities, &Kind::new("design"));
    assert_eq!(
        subject.body,
        old.iter().find(|r| r.site == subject.site).unwrap().body
    );
}

#[test]
fn the_map_can_start_directly_after_the_introductory_prose() {
    for row in [
        "- [Overview](overview.md)",
        "- `design-area@sample@overview`",
    ] {
        let text = format!("# Map\n\nSee [background](../background.md).\n\n{row}\n");
        let (model, anchors) = project(&[("design/README.md", &text)]);
        assert_eq!(
            read(&model, &anchors).introduction,
            "# Map\n\nSee [background](../background.md)."
        );
    }
}

#[test]
fn a_declaration_owns_its_subsections_but_stops_at_a_sibling() {
    let area = "# Access
### Git operations `##shared-access`
#### Choose a wrapper `tag:warning` `principle:shared-wrapper`
Keep environment rules together.
##### Which index?
Use the index of the commit.
#### Other approaches
Call Git directly.
#### Caller environment `assumption:local-access`
Git runs on this machine.
### Another subject `##other-subject`
#### Ordinary heading";
    let (model, anchors) = project(&[("design/git.md", area)]);
    let register = read(&model, &anchors);
    assert!(register.misplaced.is_empty());
    let subject = register.subjects().next().unwrap();
    let heading = &subject.headings[0];
    assert_eq!(heading.title, "Choose a wrapper");
    assert_eq!(heading.tags, [DesignTag::Warning]);
    let principle = subject.declaration_at(3).unwrap();
    assert_eq!(principle.kind, DeclarationKind::Principle);
    assert_eq!(principle.id, "shared-wrapper");
    assert_eq!(
        principle.body,
        "Keep environment rules together.\n##### Which index?\nUse the index of the commit."
    );
    assert_eq!(subject.declaration_at(6), Some(principle));
    assert_eq!(subject.declaration_at(7), None);
    assert_eq!(subject.declaration_at(8), None);
    let premise = subject.declaration_at(10).unwrap();
    assert_eq!(premise.kind, DeclarationKind::Assumption);
    assert_eq!(premise.body, "Git runs on this machine.");
    assert_eq!(subject.declaration_at(11), None);
}

#[test]
fn misplaced_declarations_cannot_steal_a_passage() {
    let area = "# Experiment
#### Outside `principle:outside-subject`
### A choice `##a-choice`
#### Guidance `principle:check-inputs`
##### Nested `assumption:nested-premise`
Text
#### More `principle:early-marker` with more words
```
#### Example `assumption:only-an-example`
```";
    let (model, anchors) = project(&[("design/one.md", area)]);
    let register = read(&model, &anchors);
    assert_eq!(
        register
            .misplaced
            .iter()
            .map(|(site, _)| site.line)
            .collect::<Vec<_>>(),
        [2, 5, 7]
    );
    let subject = register.subjects().next().unwrap();
    assert_eq!(subject.declaration_at(6).unwrap().id, "check-inputs");
    assert_eq!(subject.declaration_at(9), None);
}

fn dependencies(area: &str) -> crate::table::DirectReliances {
    let (model, anchors) = project(&[("design/one.md", area)]);
    crate::table::direct_reliances(&model, &anchors, &read(&model, &anchors))
}

#[test]
fn direct_reliance_keeps_explanations_with_the_exact_source() {
    let claims = dependencies(
        r#"# Area
### A choice `##my-choice`
- `relies-on` `principle@sharing`
  Also see `design@sample@another-choice`.
  It answers a related question.
Outside the explanation.

#### Conditions `assumption:shared-install`
##### What callers see
- `relies-on` `principle@sharing`
  One installation.

  Second paragraph.
#### Unrelated section
- `relies-on` `assumption@shared-install`
"#,
    );
    assert_eq!(claims.problems, []);
    let rows = claims
        .items
        .iter()
        .map(|r| {
            (
                r.source.0.name(),
                r.source.2.as_str(),
                r.target.0.name(),
                r.target.2.as_str(),
                r.explanation.as_deref(),
                r.site.line,
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(
        rows,
        [
            (
                "design",
                "my-choice",
                "principle",
                "sharing",
                Some("Also see `design@sample@another-choice`.\nIt answers a related question."),
                3
            ),
            (
                "assumption",
                "shared-install",
                "principle",
                "sharing",
                Some("One installation."),
                10
            ),
            (
                "design",
                "my-choice",
                "assumption",
                "shared-install",
                None,
                15
            ),
        ]
    );
}

#[test]
fn only_real_items_can_declare_reliance() {
    let claims = dependencies(
        r#"# Area
### Subject `##my-choice`
```markdown
- `relies-on` `principle@in-fence`
```
<!--
- `relies-on` `principle@parked`
-->
<div>
- `relies-on` `principle@in-html`
</div>

- `principle@mentioned` is helpful.
- An example of `relies-on` in text.
- `relies-on` `principle@real-one`
"#,
    );
    assert_eq!(claims.problems, []);
    assert_eq!(claims.items.len(), 1);
    assert_eq!(claims.items[0].target.2, "real-one");
}

#[test]
fn a_malformed_declaration_never_consumes_the_next_claim() {
    use crate::table::RelianceReason::*;
    let claims = dependencies(
        r#"# Area
- `relies-on` `principle@my-rule`
### A choice `##my-choice`
- `relies-on` `design@sample@my-choice`
- `relies-on` `goal@other-goal`
- `relies-on` `principle@my-rule` trailing prose
- `relies-on` `no-reference`
- relies-on `principle@my-rule`
- `relies-on` `principle@my-rule`
#### Another part
- `relies-on` `principle@my-rule`
## A new group `group:more`
- `relies-on` `principle@other-rule`
"#,
    );
    assert_eq!(claims.items.len(), 1);
    assert_eq!(claims.items[0].site.line, 9);
    let problems = claims
        .problems
        .iter()
        .map(|p| &p.reason)
        .collect::<Vec<_>>();
    assert!(
        matches!(
            problems.as_slice(),
            [
                Elsewhere,
                NamesItself,
                WrongKind(_),
                NearLabel(_),
                NotAReference(_),
                NearLabel(_),
                NamedTwice(_),
                Elsewhere
            ]
        ),
        "{problems:?}"
    );
}
