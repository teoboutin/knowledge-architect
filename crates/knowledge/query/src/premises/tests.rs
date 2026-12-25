use super::*;
use crate::model::table::Anchors;
use crate::Manifest;
use std::path::Path;

const PREMISE: &str = "# Base
## Store results `subject:store-results`
### Outside the rule `tag:implementation-gap`
### Keep the original `principle:keep-original`
#### Copies are still overwritten `tag:implementation-gap`
#### Watch the disk `tag:warning`
### One writer `assumption:one-writer`
Holds today.
- `relies-on` `design@solver@far-away`
## Far away `subject:far-away`
### Not built `tag:implementation-gap`
## Finished `subject:finished-one`
### A risk `tag:warning`";

fn entities(user: &str, premise: &str) -> Entities {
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
    let docs = [
        ("docs/design/README.md", "# Map\n- `design-area@solver@a`"),
        ("docs/design/a.md", premise),
        ("io/docs/design/README.md", "# Map\n- `design-area@io@a`"),
        ("io/docs/design/a.md", user),
        (
            "docs/grounding/README.md",
            "# Map\n- `grounding-area@solver@a`",
        ),
        (
            "docs/grounding/a.md",
            "# Trials\n## Trial `subject:disk-trial`\n### Linux only `tag:applicability`",
        ),
    ];
    let model = crate::Model::from_documents(
        docs.iter()
            .map(|(path, text)| (path.into(), text.to_string()))
            .collect(),
    );
    Entities::build(&model, &Anchors::of(&manifest, model.listing()))
}

/// What the subject `id` of the component `io` brings.
fn uses(entities: &Entities, id: &str) -> Vec<PremiseUse> {
    let rows = crate::subjects::rows(entities, "io", "design").unwrap();
    let row = rows.iter().find(|r| r.id == id).unwrap();
    of_subject(entities, "io", "design", row)
}

fn gaps(usage: &PremiseUse) -> Vec<&str> {
    match &usage.limits {
        Limits::Gaps { headings, .. } => headings.iter().map(String::as_str).collect(),
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_subject_brings_all_its_gaps_and_a_declaration_only_its_own() {
    let entities = entities(
        "# A
## Whole `subject:use-whole`
### Why
- `relies-on` `design@solver@store-results`
## Rule `subject:use-rule`
### Why
- `relies-on` `principle@keep-original`
## Condition `subject:use-condition`
### Why
- `relies-on` `assumption@one-writer`
- `relies-on` `design@solver@finished-one`
Compare `design@solver@far-away`.",
        PREMISE,
    );
    let whole = uses(&entities, "use-whole");
    assert_eq!(whole.len(), 1);
    assert_eq!(
        gaps(&whole[0]),
        ["Outside the rule", "Copies are still overwritten"]
    );
    let rule = uses(&entities, "use-rule");
    assert_eq!(rule.len(), 1);
    assert_eq!(gaps(&rule[0]), ["Copies are still overwritten"]);
    // Neither the assumption nor the finished subject marks a gap of its own. The comparison is no
    // reliance, and the premise of the assumption is a step too far.
    assert_eq!(uses(&entities, "use-condition"), []);
}

#[test]
fn a_declaration_opened_alone_leaves_the_premises_of_its_host_behind() {
    let user = "# A
## Host `subject:the-host`
### Why
- `relies-on` `design@solver@far-away`
### Ask first `principle:ask-first`
- `relies-on` `principle@keep-original`
- `relies-on` `grounding@solver@disk-trial`";
    let entities = entities(user, PREMISE);
    let alone = of_declaration(&entities, "io", "principle", "ask-first");
    assert_eq!(alone.len(), 2);
    assert_eq!(gaps(&alone[0]), ["Copies are still overwritten"]);
    assert_eq!(
        alone[1].limits,
        Limits::Finding {
            title: "Trial".into(),
            conditions: vec!["Linux only".into()]
        }
    );
    let whole = uses(&entities, "the-host");
    assert_eq!(whole.len(), 3);
    assert_eq!(whole[0].source.2, "the-host");
    assert_eq!(whole[1].source.2, "ask-first");
}

#[test]
fn a_premise_shared_by_several_arguments_appears_once_with_each_source() {
    let entities = entities(
        "# A
## One `subject:first-one`
### Why
- `relies-on` `principle@keep-original`
- `relies-on` `grounding@solver@disk-trial`
### Rule `principle:some-rule`
- `relies-on` `principle@keep-original`",
        PREMISE,
    );
    let mut text = "Body.\n".to_string();
    append(&mut text, uses(&entities, "first-one").iter());
    assert_eq!(
        text,
        "Body.

Direct grounding premises

- Trial — `grounding@solver@disk-trial`
  Used by `design@io@first-one`
  - Applicability — Linux only

Implementation gaps in direct premises

- Keep the original — `principle@keep-original`
  Used by `design@io@first-one`, `principle@some-rule`
  - Implementation gap — Copies are still overwritten
"
    );
}

/// Left out, such a premise would read as one without known gaps. The second tag on one heading
/// breaks the whole register.
#[test]
fn an_unreadable_premise_is_visible_as_such() {
    let user = "# A
## One `subject:first-one`
### Why
- `relies-on` `principle@keep-original`
- `relies-on` `design@solver@finished-one`
- `relies-on` `design@io@missing-one`";
    let limits = |premise| -> Vec<Limits> {
        uses(&entities(user, premise), "first-one")
            .into_iter()
            .map(|u| u.limits)
            .collect()
    };
    let sound = limits(PREMISE);
    assert!(matches!(
        sound[..],
        [Limits::Gaps { .. }, Limits::Unavailable]
    ));
    let broken = PREMISE.replace("### A risk", "### A risk `tag:implementation-gap`");
    assert_eq!(limits(&broken), [const { Limits::Unavailable }; 3]);
}
