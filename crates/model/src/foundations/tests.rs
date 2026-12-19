use super::*;
use crate::{table::spelled, Manifest};
use std::path::Path;

fn project() -> Anchors {
    let manifest = Manifest::parse(
        Path::new("/nowhere"),
        r#"
[project]
checker-version = "fixture"
name = "sample"
components = ["parts/engine"]
[registers.notes]
scope = "component"
shape = "heading"
dir = "notes"
level = 3
[walk]
skip-dirs = []
skip-files = []
"#,
    )
    .expect("fixture");
    Anchors::declared(&manifest)
}

/// The kind determines root spelling, layout and policy even before reading a project.
/// A declared level-three heading register has none of the root privileges.
#[test]
fn layout_and_scope_follow_identity() {
    let anchors = project();
    for (kind, name, dir, level, explicit) in [
        (FoundationKind::Goal, "goal", "goals", 3, false),
        (
            FoundationKind::Principle,
            "principle",
            "principles",
            3,
            true,
        ),
        (
            FoundationKind::Assumption,
            "assumption",
            "assumptions",
            3,
            true,
        ),
    ] {
        assert_eq!(
            (
                kind.name(),
                kind.directory(),
                kind.level(),
                kind.requires_list()
            ),
            (name, dir, level, explicit)
        );
        let register = anchors.registers().by_name(name).unwrap();
        assert_eq!(FoundationKind::registered(name), Some(kind));
        assert_eq!(register.dir, dir);
        assert_eq!(register.level, Some(level));
        assert!(anchors.registers().is_root_register(name));
        assert_eq!(spelled(name, "sample", "entry"), format!("{name}@entry"));
    }
    let custom = anchors.registers().by_name("notes").unwrap();
    assert_eq!(custom.level, Some(3));
    assert_eq!(custom.scope, crate::manifest::Scope::Component);
    assert_eq!(FoundationKind::registered("notes"), None);
    assert_eq!(spelled("notes", "engine", "note"), "notes@engine@note");
}

/// Empty, repeated and mixed wildcards cannot construct a scope.
/// Component duplicates collapse while the observed bullets retain both sites.
#[test]
fn selection_requires_a_nonempty_known_set_or_a_single_star() {
    let anchors = project();
    let make = |items: &[&str]| LabelledList {
        line: 5,
        followed_by: None,
        items: items
            .iter()
            .enumerate()
            .map(|(i, name)| crate::records::ListItem {
                line: i as u32 + 6,
                text: format!("`{name}`"),
            })
            .collect(),
    };
    for (names, line) in [
        (&[][..], 5),
        (&["unknown"][..], 6),
        (&["*", "*"][..], 6),
        (&["engine", "*"][..], 7),
    ] {
        let errors = Applicability::from_list(&anchors, &make(names)).unwrap_err();
        assert_eq!(errors[0].line, line);
    }
    assert!(Applicability::from_list(&anchors, &make(&["*"]))
        .unwrap()
        .is_universal());
    let selected = Applicability::from_list(&anchors, &make(&["engine", "engine"])).unwrap();
    assert!(selected.includes("engine"));
    assert!(!selected.includes("sample"));
    assert_eq!(selected.declaration().unwrap().items.len(), 2);
}

/// A damaged neighbour or a hidden example cannot invalidate the first entry.
/// A second and a near label in the same section must both survive projection.
#[test]
fn problems_belong_to_their_own_section() {
    let anchors = project();
    let text = format!(
        "# Principles

### First `##alpha`
{label}
- `engine`

~~~
{label}
~~~
<!--
{label}
-->

### Second `##beta`
{label}
- `engine`

{label}
- `unknown`

{near}

### Last `##gamma`
",
        label = APPLIES_TO_LABEL,
        near = APPLIES_TO_LABEL.trim_matches('*')
    );
    let model = Model::from_documents(vec![
        (
            "docs/goals.md".into(),
            "# Goals\n\n### Purpose `##purpose`\n".into(),
        ),
        ("docs/principles.md".into(), text),
    ]);
    let entities = Entities::build(&model, &anchors);
    let read = |kind: FoundationKind| kind.entries(&model, &anchors, &entities);
    let goals = read(FoundationKind::Goal);
    assert!(goals[0].applicability().unwrap().is_universal());
    let entries = read(FoundationKind::Principle);
    assert_eq!(entries.len(), 3);
    assert!(entries[0].applicability().unwrap().includes("engine"));
    let bad = entries[1].applicability().unwrap_err();
    assert_eq!(
        bad,
        [
            ScopeProblem {
                line: 18,
                reason: ScopeReason::Repeated(15)
            },
            ScopeProblem {
                line: 19,
                reason: ScopeReason::InvalidComponent("`unknown`".into())
            },
            ScopeProblem {
                line: 21,
                reason: ScopeReason::NearLabel
            },
        ]
    );
    assert_eq!(entries[2].applicability().unwrap_err()[0].line, 23);
}

/// Each reading survives damage to the other on the same definition.
#[test]
fn applicability_and_reliance_fail_independently() {
    use crate::table::{reliance, RelianceReason};

    let anchors = project();
    let text = format!(
        "# Principles

### A scoped entry `##alpha`
{APPLIES_TO_LABEL}
- `engine`

**Relies on**:
- `principle@beta`

### A dependent entry `##beta`
See `principle@alpha`.

**Relies on:**

- `principle@alpha`
"
    );
    let model = Model::from_documents(vec![("docs/principles.md".into(), text)]);
    let entities = Entities::build(&model, &anchors);
    let entries = FoundationKind::Principle.entries(&model, &anchors, &entities);
    let premises = |entry: &FoundationEntry| {
        let r = entry.record();
        let key = (
            Kind::new(entry.kind().name()),
            r.anchor.clone(),
            r.id.clone(),
        );
        reliance(&model, &anchors, &entities, &key, &r.site)
    };
    let [alpha, beta] = entries.as_slice() else {
        panic!("expected both entries")
    };
    assert!(alpha.applicability().unwrap().includes("engine"));
    let damaged = premises(alpha).unwrap_err();
    assert_eq!(damaged.len(), 1);
    assert_eq!(damaged[0].site.line, 7);
    assert!(matches!(damaged[0].reason, RelianceReason::NearLabel(_)));
    assert_eq!(
        beta.applicability().unwrap_err(),
        [ScopeProblem {
            line: 10,
            reason: ScopeReason::Missing
        }]
    );
    let valid = premises(beta).unwrap().unwrap();
    assert_eq!(valid.items()[0].target().2, "alpha");
}

#[test]
fn retired_scope_invalidates_even_a_current_declaration() {
    let anchors = project();
    let model = Model::from_documents(vec![("docs/assumptions.md".into(),
        "# Assumptions\n\n### Memory `##memory`\n\n**Applies to:**\n- `*`\n\n**Constrains:**\n- `engine`\n\nConstrains: extra\n".into())]);
    let entities = Entities::build(&model, &anchors);
    let entries = FoundationKind::Assumption.entries(&model, &anchors, &entities);
    assert_eq!(
        entries[0].applicability().unwrap_err(),
        [8, 11].map(|line| ScopeProblem {
            line,
            reason: ScopeReason::RetiredLabel
        })
    );
}
