use super::*;
use crate::{Manifest, Model};
use std::path::Path;

fn project() -> Anchors {
    let manifest = Manifest::parse(
        Path::new("/nowhere"),
        r#"
[project]
handbook = 'v1'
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

#[test]
fn applications_name_the_declaration_that_depends_on_a_premise() {
    let anchors = project();
    let model = Model::from_documents(vec![
        (
            "docs/design/README.md".into(),
            "# Design\n\
             - `design-area@sample@changes`"
                .into(),
        ),
        (
            "docs/design/changes.md".into(),
            "# Changes\n\
             ## Update `subject:update-copies`\n\
             ### When `assumption:single-writer`\n\
             One writer."
                .into(),
        ),
        (
            "parts/engine/docs/design/README.md".into(),
            "# Design\n\
             - `design-area@engine@storage`"
                .into(),
        ),
        (
            "parts/engine/docs/design/storage/README.md".into(),
            "# Storage\n\
             - `design-area@engine@storage/cache`"
                .into(),
        ),
        (
            "parts/engine/docs/design/storage/cache.md".into(),
            "# Cache\n\
             ## Reuse `subject:reuse-copies`\n\
             ### Check `principle:compare-first`\n\
             Compare.\n\n\
             - `relies-on` `assumption@single-writer`\n\
             \x20\x20A second writer could invalidate the comparison.\n\
             ### Another section\n\
             Separate prose."
                .into(),
        ),
    ]);
    let entities = Entities::build(&model, &anchors);
    let readings = Foundations::read(&anchors, &entities).unwrap();
    let principle = readings
        .render(DeclarationKind::Principle, Some("compare-first"))
        .unwrap();
    assert!(
        principle.contains("design-area@engine@storage/cache"),
        "{principle}"
    );
    assert!(!principle.contains("Separate prose"));
    let assumption = readings.render(DeclarationKind::Assumption, None).unwrap();
    assert!(
        assumption
            .contains("Check `principle@compare-first` in Reuse `design@engine@reuse-copies`"),
        "{assumption}"
    );
    assert!(assumption.contains("A second writer"));
    assert!(readings
        .render(DeclarationKind::Principle, Some("single-writer"))
        .is_none());
}
