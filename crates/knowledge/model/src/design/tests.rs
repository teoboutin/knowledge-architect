use super::*;
use crate::{
    subjects::{AreaContents, Explanations},
    table::{records, Anchors, Entities, Kind},
    Manifest, Model,
};
use std::path::Path;

fn project(files: &[(&str, &str)]) -> (Model, Anchors) {
    let manifest = Manifest::parse(
        Path::new("/nowhere"),
        r#"
[project]
handbook = 'v1'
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

/// Read the subjects of the one area `one` under a sound map.
fn with_subjects(area: &str, check: impl FnOnce(&Model, &Anchors, &[DesignSubject])) {
    let (model, anchors) = project(&[
        ("design/README.md", "# Map\n\n- `design-area@sample@one`"),
        ("design/one.md", area),
    ]);
    let entities = Entities::build(&model, &anchors);
    let inspection = entities.subjects("sample", "design").unwrap();
    let Explanations::Design(register) = inspection.register.as_ref().unwrap() else {
        panic!("not a design register")
    };
    let AreaContents::Subjects(subjects) = register.areas()[0].contents() else {
        panic!("not a leaf")
    };
    check(&model, &anchors, subjects);
}

#[test]
fn landmarks_keep_their_tags_and_extents_and_the_whole_section() {
    let area = "# A
## One `subject:first-subject`
### Unmet part `tag:implementation-gap`
#### Why
```
### Example
```
### Check `tag:warning`
Details
## Two `subject:second-subject`
### Ordinary";
    with_subjects(area, |model, anchors, subjects| {
        let subject = &subjects[0];
        let h = &subject.headings;
        assert_eq!(h.len(), 3);
        assert_eq!(h[0].title, "Unmet part");
        assert_eq!(
            h[0].meaning,
            HeadingMeaning::Tagged(DesignTag::ImplementationGap)
        );
        assert_eq!((h[0].site.line, h[0].last), (3, 7));
        assert_eq!(h[1].meaning, HeadingMeaning::Ordinary);
        assert_eq!((h[1].level, h[1].last), (4, 7));
        assert_eq!(h[2].meaning, HeadingMeaning::Tagged(DesignTag::Warning));
        assert_eq!(h[2].last, 9);
        // The record view of the same subject reads the same section.
        let entities = Entities::build(model, anchors);
        let rows = records(model, anchors, &entities, &Kind::new("design"));
        assert_eq!(rows.len(), 2);
        let row = rows.iter().find(|r| r.site == subject.site).unwrap();
        assert_eq!((&row.title, &row.body), (&subject.title, &subject.body));
    });
}

#[test]
fn a_declaration_owns_its_subsections_but_stops_at_a_sibling() {
    let area = "# Access
## Git operations `subject:shared-access`
### Choose a wrapper `principle:shared-wrapper`
Keep environment rules together.
#### Which index? `tag:implementation-gap`
Use the index of the commit.
### Other approaches
Call Git directly.
### Caller environment `assumption:local-access`
Git runs on this machine.
## Another subject `subject:other-subject`
### Ordinary heading";
    with_subjects(area, |_, _, subjects| {
        let subject = &subjects[0];
        let heading = &subject.headings[0];
        assert_eq!(heading.title, "Choose a wrapper");
        assert!(heading.contains(5) && !heading.contains(7));
        let gaps: Vec<_> = subject.tagged(DesignTag::ImplementationGap).collect();
        assert_eq!(gaps.len(), 1);
        assert_eq!(gaps[0].title, "Which index?");
        assert_eq!(subject.tagged(DesignTag::Warning).count(), 0);
        let principle = subject.declaration_at(3).unwrap();
        assert_eq!(principle.kind, DeclarationKind::Principle);
        assert_eq!(principle.id, "shared-wrapper");
        assert_eq!(
            principle.body,
            "Keep environment rules together.\n#### Which index? `tag:implementation-gap`\nUse the index of the commit."
        );
        assert_eq!(subject.declaration_at(6), Some(principle));
        assert_eq!(subject.declaration_at(7), None);
        assert_eq!(subject.declaration_at(8), None);
        let premise = subject.declaration_at(10).unwrap();
        assert_eq!(premise.kind, DeclarationKind::Assumption);
        assert_eq!(premise.body, "Git runs on this machine.");
        assert_eq!(subject.declaration_at(11), None);
    });
}

fn dependencies(area: &str) -> crate::table::DirectReliances {
    let (model, anchors) = project(&[("design/one.md", area)]);
    crate::subjects::Explanations::inspect(
        &anchors,
        Path::new("docs/design"),
        "sample",
        "design",
        true,
        model.documents(),
    )
    .dependencies
}

#[test]
fn direct_reliance_keeps_explanations_with_the_exact_source() {
    let claims = dependencies(
        r#"# Area
## A choice `subject:my-choice`
- `relies-on` `principle@sharing`
  Also see `design@sample@another-choice`.
  It answers a related question.
Outside the explanation.

### Conditions `assumption:shared-install`
#### What callers see
- `relies-on` `principle@sharing`
  One installation.

  Second paragraph.
### Unrelated section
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
## Subject `subject:my-choice`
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
## A choice `subject:my-choice`
- `relies-on` `design@sample@my-choice`
- `relies-on` `goal@other-goal`
- `relies-on` `principle@my-rule` trailing prose
- `relies-on` `no-reference`
- relies-on `principle@my-rule`
- `relies-on` `principle@my-rule`
### Another part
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
