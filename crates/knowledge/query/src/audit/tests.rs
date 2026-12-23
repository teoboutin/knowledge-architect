//! A real indexed project exercises the complete-model gate before reading.
use super::*;

fn fixture() -> (tempfile::TempDir, Manifest) {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let write = |path: &str, text: &str| {
        let file = root.join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, text).unwrap();
    };
    write(
        "knowledge-architect.toml",
        r#"[project]
handbook = 'v1'
legacy-records = true
name = "zeta"
checker-version = "fixture"
components = ["alpha"]
[agents]
harness = []
[walk]
skip-dirs = []
skip-files = []
"#,
    );
    for file in [
        "README.md",
        "docs/goals.md",
        "docs/open-issues/README.md",
        "docs/open-issues/index.md",
        "docs/plans/README.md",
        "docs/plans/index.md",
        "alpha/README.md",
        "alpha/docs/open-issues/README.md",
        "alpha/docs/open-issues/index.md",
        "alpha/docs/rejected.md",
    ] {
        write(file, "# Empty\n")
    }
    write(
        "docs/design/README.md",
        "# Map\n\n- `design-area@zeta@z`\n- `design-area@zeta@a`\n",
    );
    write(
        "docs/design/a.md",
        "# A\n\n## Alpha `subject:alpha-head`\n\n### Root `principle:root-rule`\n\n### Premise `assumption:a-premise`\n",
    );
    write(
        "docs/design/z.md",
        "# Z\n\n## Two `subject:zulu-two`\n\n## One `subject:zulu-one`\n",
    );
    write("docs/rejected.md", "### Other `##other-way`\n");
    write(
        "alpha/docs/design/README.md",
        "# Map\n\n- `design-area@alpha@child`\n",
    );
    write(
        "alpha/docs/design/child.md",
        "# Child\n\n## Child `subject:child-head`\n",
    );
    write("alpha/docs/tripwires.md", "## Watch `##child-watch`\n");
    write("docs/tripwires.md","## Z `##z-watch`\n`design@zeta@missing-head`\n## A `##a-watch`\n`design@zeta@zulu-one` and `principle@root-rule` and `assumption@a-premise` and `rejected@zeta@other-way`\n");
    for args in [&["init", "-q"][..], &["add", "-A"]] {
        crate::git::git(root).args(args).output().unwrap();
    }
    let manifest = Manifest::load(root).unwrap();
    (dir, manifest)
}

/// Manifest component order, area map order and heading order all matter.
/// Embedded declarations are read with their host subject.
#[test]
fn design_order() {
    let (dir, m) = fixture();
    let rows = audit_inventory(&m, &[], "design-record").unwrap();
    assert_eq!(
        rows.iter().map(|r| r.0.as_str()).collect::<Vec<_>>(),
        [
            "design@zeta@zulu-two",
            "design@zeta@zulu-one",
            "design@zeta@alpha-head",
            "rejected@zeta@other-way",
            "design@alpha@child-head"
        ]
    );
    assert_eq!(rows[1].1, "docs/design/z.md:5");
    std::fs::write(
        dir.path().join("docs/design/README.md"),
        "# Map\n\n- `design-area@zeta@a`\n- `design-area@zeta@z`\n",
    )
    .unwrap();
    let rows = audit_inventory(&m, &[], "design-record").unwrap();
    assert_eq!(rows[0].0, "design@zeta@alpha-head");
}

/// Every watch remains visible, including those with no surviving guard, and a watch names a
/// guarded assumption with its site as it names a principle.
/// Mutation probe drops the guarded site's location.
#[test]
fn guarded_entries() {
    let (_dir, m) = fixture();
    let rows = audit_inventory(&m, &[], "tripwire").unwrap();
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[0].0, "tripwire@alpha@child-watch");
    assert!(rows[0].1.contains("no guard identified"));
    assert_eq!(rows[1].0, "tripwire@zeta@a-watch");
    assert_eq!(rows[1].1,"docs/tripwires.md:3 — guarding design@zeta@zulu-one at docs/design/z.md:5, principle@root-rule at docs/design/a.md:5, assumption@a-premise at docs/design/a.md:7");
    assert!(rows[2].1.contains("unresolved"));
}

/// A missing subject identifier cannot quietly narrow the corpus. Mutation probe
/// removes the complete-model gate.
#[test]
fn malformed_heading() {
    let (dir, m) = fixture();
    std::fs::write(
        dir.path().join("docs/design/a.md"),
        "# A\n\n## Missing identifier\n",
    )
    .unwrap();
    assert!(audit_inventory(&m, &[], "design-record")
        .unwrap_err()
        .contains("incomplete"));
}
